#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
// Opaque C types (round 14): c2rust emitted these as extern
// types, which need nightly `extern_types`. They are only ever
// used behind pointers (via the `pub type X = ...` aliases
// below), so zero-sized structs are exactly equivalent.
pub struct _zend_unserialize_data { _private: [u8; 0] }
pub struct _zend_serialize_data { _private: [u8; 0] }
pub struct _zend_strtod_bigint { _private: [u8; 0] }
pub struct _zend_fiber { _private: [u8; 0] }
pub struct _zend_fiber_context { _private: [u8; 0] }
pub struct pcre2_real_general_context_8 { _private: [u8; 0] }
pub struct pcre2_real_compile_context_8 { _private: [u8; 0] }
pub struct pcre2_real_match_context_8 { _private: [u8; 0] }
pub struct pcre2_real_code_8 { _private: [u8; 0] }
pub struct pcre2_real_match_data_8 { _private: [u8; 0] }
pub struct pcre2_real_jit_stack_8 { _private: [u8; 0] }
pub struct php_unserialize_data { _private: [u8; 0] }
pub struct php_serialize_data { _private: [u8; 0] }

extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn mempcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn zend_register_ini_entries_ex(
        ini_entry: *const zend_ini_entry_def,
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_unregister_ini_entries_ex(
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    );
    fn display_ini_entries(module: *mut zend_module_entry);
    fn zend_ini_boolean_displayer_cb(ini_entry: *mut zend_ini_entry, type_0: ::core::ffi::c_int);
    fn OnUpdateBool(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn OnUpdateLong(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_release_fcall_info_cache(fcc: *mut zend_fcall_info_cache);
    fn zend_is_callable_ex(
        callable: *mut zval,
        object: *mut zend_object,
        check_flags: uint32_t,
        callable_name: *mut *mut zend_string,
        fcc: *mut zend_fcall_info_cache,
        error: *mut *mut ::core::ffi::c_char,
    ) -> bool;
    fn zend_fcall_info_init(
        callable: *mut zval,
        check_flags: uint32_t,
        fci: *mut zend_fcall_info,
        fcc: *mut zend_fcall_info_cache,
        callable_name: *mut *mut zend_string,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn zend_call_function(
        fci: *mut zend_fcall_info,
        fci_cache: *mut zend_fcall_info_cache,
    ) -> zend_result;
    fn zend_try_assign_typed_ref_long(ref_0: *mut zend_reference, lval: zend_long) -> zend_result;
    fn zend_try_assign_typed_ref_arr(
        ref_0: *mut zend_reference,
        arr: *mut zend_array,
    ) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_wrong_parameter_type_error(
        num: uint32_t,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_type_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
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
    fn _safe_emalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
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
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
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
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_clean(ht: *mut HashTable);
    fn zend_hash_update(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_add(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_add_new(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_add_new(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_add_new(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_update(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_next_index_insert_new(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_apply_with_argument(
        ht: *mut HashTable,
        apply_func: apply_func_arg_t,
        _: *mut ::core::ffi::c_void,
    );
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_new_pair(val1: *const zval, val2: *const zval) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_ptr_safe_dtor(zval_ptr: *mut zval);
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    static mut executor_globals: zend_executor_globals;
    fn zend_register_bool_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        bval: bool,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn zend_register_long_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        lval: zend_long,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn zend_register_string_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        strval: *const ::core::ffi::c_char,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    #[link_name = "pcre2_compile_context_create_8"]
    fn php_pcre2_compile_context_create(
        _: *mut pcre2_general_context_8,
    ) -> *mut pcre2_compile_context_8;
    #[link_name = "pcre2_compile_8"]
    fn php_pcre2_compile(
        _: PCRE2_SPTR8,
        _: size_t,
        _: uint32_t,
        _: *mut ::core::ffi::c_int,
        _: *mut size_t,
        _: *mut pcre2_compile_context_8,
    ) -> *mut pcre2_code_8;
    #[link_name = "pcre2_jit_stack_assign_8"]
    fn php_pcre2_jit_stack_assign(
        _: *mut pcre2_match_context_8,
        _: php_pcre2_jit_callback,
        _: *mut ::core::ffi::c_void,
    );
    #[link_name = "pcre2_jit_stack_free_8"]
    fn php_pcre2_jit_stack_free(_: *mut pcre2_jit_stack_8);
    #[link_name = "pcre2_get_error_message_8"]
    fn php_pcre2_get_error_message(
        _: ::core::ffi::c_int,
        _: *mut PCRE2_UCHAR8,
        _: size_t,
    ) -> ::core::ffi::c_int;
    #[link_name = "pcre2_maketables_8"]
    fn php_pcre2_maketables(_: *mut pcre2_general_context_8) -> *const uint8_t;
    #[link_name = "pcre2_match_data_create_8"]
    fn php_pcre2_match_data_create(
        _: uint32_t,
        _: *mut pcre2_general_context_8,
    ) -> *mut pcre2_match_data_8;
    #[link_name = "pcre2_match_data_create_from_pattern_8"]
    fn php_pcre2_match_data_create_from_pattern(
        _: *const pcre2_code_8,
        _: *mut pcre2_general_context_8,
    ) -> *mut pcre2_match_data_8;
    #[link_name = "pcre2_match_8"]
    fn php_pcre2_match(
        _: *const pcre2_code_8,
        _: PCRE2_SPTR8,
        _: size_t,
        _: size_t,
        _: uint32_t,
        _: *mut pcre2_match_data_8,
        _: *mut pcre2_match_context_8,
    ) -> ::core::ffi::c_int;
    #[link_name = "pcre2_match_data_free_8"]
    fn php_pcre2_match_data_free(_: *mut pcre2_match_data_8);
    #[link_name = "pcre2_get_mark_8"]
    fn php_pcre2_get_mark(_: *mut pcre2_match_data_8) -> PCRE2_SPTR8;
    #[link_name = "pcre2_pattern_info_8"]
    fn php_pcre2_pattern_info(
        _: *const pcre2_code_8,
        _: uint32_t,
        _: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    #[link_name = "pcre2_get_ovector_pointer_8"]
    fn php_pcre2_get_ovector_pointer(_: *mut pcre2_match_data_8) -> *mut size_t;
    #[link_name = "pcre2_config_8"]
    fn php_pcre2_config(_: uint32_t, _: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    #[link_name = "pcre2_general_context_create_8"]
    fn php_pcre2_general_context_create(
        _: Option<
            unsafe extern "C" fn(size_t, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void,
        >,
        _: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> ()>,
        _: *mut ::core::ffi::c_void,
    ) -> *mut pcre2_general_context_8;
    #[link_name = "pcre2_jit_compile_8"]
    fn php_pcre2_jit_compile(_: *mut pcre2_code_8, _: uint32_t) -> ::core::ffi::c_int;
    #[link_name = "pcre2_jit_match_8"]
    fn php_pcre2_jit_match(
        _: *const pcre2_code_8,
        _: PCRE2_SPTR8,
        _: size_t,
        _: size_t,
        _: uint32_t,
        _: *mut pcre2_match_data_8,
        _: *mut pcre2_match_context_8,
    ) -> ::core::ffi::c_int;
    #[link_name = "pcre2_general_context_free_8"]
    fn php_pcre2_general_context_free(_: *mut pcre2_general_context_8);
    #[link_name = "pcre2_code_free_8"]
    fn php_pcre2_code_free(_: *mut pcre2_code_8);
    #[link_name = "pcre2_compile_context_free_8"]
    fn php_pcre2_compile_context_free(_: *mut pcre2_compile_context_8);
    #[link_name = "pcre2_set_character_tables_8"]
    fn php_pcre2_set_character_tables(
        _: *mut pcre2_compile_context_8,
        _: *const uint8_t,
    ) -> ::core::ffi::c_int;
    #[link_name = "pcre2_set_compile_extra_options_8"]
    fn php_pcre2_set_compile_extra_options(
        _: *mut pcre2_compile_context_8,
        _: uint32_t,
    ) -> ::core::ffi::c_int;
    #[link_name = "pcre2_jit_stack_create_8"]
    fn php_pcre2_jit_stack_create(
        _: size_t,
        _: size_t,
        _: *mut pcre2_general_context_8,
    ) -> *mut pcre2_jit_stack_8;
    #[link_name = "pcre2_match_context_create_8"]
    fn php_pcre2_match_context_create(
        _: *mut pcre2_general_context_8,
    ) -> *mut pcre2_match_context_8;
    #[link_name = "pcre2_match_context_free_8"]
    fn php_pcre2_match_context_free(_: *mut pcre2_match_context_8);
    #[link_name = "pcre2_set_depth_limit_8"]
    fn php_pcre2_set_depth_limit(_: *mut pcre2_match_context_8, _: uint32_t) -> ::core::ffi::c_int;
    #[link_name = "pcre2_set_match_limit_8"]
    fn php_pcre2_set_match_limit(_: *mut pcre2_match_context_8, _: uint32_t) -> ::core::ffi::c_int;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    static mut basic_globals: php_basic_globals;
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
pub type uintptr_t = usize;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_off_t = int64_t;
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
pub type apply_func_arg_t =
    Option<unsafe extern "C" fn(*mut zval, *mut ::core::ffi::c_void) -> ::core::ffi::c_int>;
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
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_constant {
    pub value: zval,
    pub name: *mut zend_string,
    pub filename: *mut zend_string,
    pub attributes: *mut HashTable,
}
pub type zend_constant = _zend_constant;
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
pub type php_stream_statbuf = _php_stream_statbuf;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_statbuf {
    pub sb: zend_stat_t,
}
pub type PCRE2_UCHAR8 = uint8_t;
pub type PCRE2_SPTR8 = *const PCRE2_UCHAR8;
pub type pcre2_general_context_8 = pcre2_real_general_context_8;
pub type pcre2_compile_context_8 = pcre2_real_compile_context_8;
pub type pcre2_match_context_8 = pcre2_real_match_context_8;
pub type pcre2_code_8 = pcre2_real_code_8;
pub type pcre2_match_data_8 = pcre2_real_match_data_8;
pub type pcre2_jit_stack_8 = pcre2_real_jit_stack_8;
pub type php_pcre2_jit_callback =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut pcre2_jit_stack_8>;
pub type pcre_cache_entry = _pcre_cache_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _pcre_cache_entry {
    pub re: *mut pcre2_code_8,
    pub subpats_table: *mut *mut zend_string,
    pub preg_options: uint32_t,
    pub name_count: uint32_t,
    pub capture_count: uint32_t,
    pub compile_options: uint32_t,
    pub refcount: uint32_t,
}
pub type php_pcre_error_code = ::core::ffi::c_uint;
pub const PHP_PCRE_JIT_STACKLIMIT_ERROR: php_pcre_error_code = 6;
pub const PHP_PCRE_BAD_UTF8_OFFSET_ERROR: php_pcre_error_code = 5;
pub const PHP_PCRE_BAD_UTF8_ERROR: php_pcre_error_code = 4;
pub const PHP_PCRE_RECURSION_LIMIT_ERROR: php_pcre_error_code = 3;
pub const PHP_PCRE_BACKTRACK_LIMIT_ERROR: php_pcre_error_code = 2;
pub const PHP_PCRE_INTERNAL_ERROR: php_pcre_error_code = 1;
pub const PHP_PCRE_NO_ERROR: php_pcre_error_code = 0;
pub type zend_pcre_globals = _zend_pcre_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_pcre_globals {
    pub pcre_cache: HashTable,
    pub backtrack_limit: zend_long,
    pub recursion_limit: zend_long,
    pub jit: bool,
    pub error_code: php_pcre_error_code,
    pub unmatched_null_pair: zval,
    pub unmatched_empty_pair: zval,
    pub gctx_zmm: *mut pcre2_general_context_8,
}
pub type php_basic_globals = _php_basic_globals;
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
pub const INT64_MIN: ::core::ffi::c_long =
    -(9223372036854775807 as ::core::ffi::c_long) - 1 as ::core::ffi::c_long;
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
pub const ZEND_LONG_MIN: ::core::ffi::c_long = INT64_MIN;
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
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
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
pub const IS_STR_PERMANENT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const IS_STR_VALID_UTF8: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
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
    if php_zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_add(1);
    }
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
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const empty_fcall_info: zend_fcall_info = _zend_fcall_info {
    size: 0 as size_t,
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
pub const empty_fcall_info_cache: zend_fcall_info_cache = _zend_fcall_info_cache {
    function_handler: ::core::ptr::null_mut::<zend_function>(),
    calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    object: ::core::ptr::null_mut::<zend_object>(),
    closure: ::core::ptr::null_mut::<zend_object>(),
};
#[inline(always)]
unsafe extern "C" fn zend_try_array_init_size(mut zv: *mut zval, mut size: uint32_t) -> *mut zval {
    let mut arr: *mut zend_array = if 0 != 0 {
        if size <= HT_MIN_SIZE as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(size) as *mut zend_array
        }
    } else {
        _zend_new_array(size) as *mut zend_array
    };
    if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut ref_0: *mut zend_reference = (*zv).value.ref_0;
        if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            if zend_try_assign_typed_ref_arr(ref_0, arr) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                return ::core::ptr::null_mut::<zval>();
            }
            return &raw mut (*ref_0).val;
        }
        zv = &raw mut (*ref_0).val as *mut zval;
    }
    zval_ptr_safe_dtor(zv as *mut zval);
    let mut __arr: *mut zend_array = arr;
    let mut __z: *mut zval = zv;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    return zv;
}
#[inline(always)]
unsafe extern "C" fn zend_try_array_init(mut zv: *mut zval) -> *mut zval {
    return zend_try_array_init_size(zv, 0 as uint32_t);
}
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CALLBACK: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CALLBACK_OR_NULL: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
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
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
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
    return zend_parse_arg_str_ex(arg, dest, check_null, arg_num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_array(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
    mut or_object: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
        || php_zend_type_core::value_is_nonzero(or_object as ::core::ffi::c_int)
            && (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
    {
        *dest = arg;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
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
unsafe extern "C" fn zend_parse_arg_func(
    mut arg: *mut zval,
    mut dest_fci: *mut zend_fcall_info,
    mut dest_fcc: *mut zend_fcall_info_cache,
    mut check_null: bool,
    mut error: *mut *mut ::core::ffi::c_char,
    mut free_trampoline: bool,
) -> bool {
    if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        (*dest_fci).size = 0 as size_t;
        (*dest_fcc).function_handler = ::core::ptr::null_mut::<zend_function>();
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    } else if (zend_fcall_info_init(
        arg,
        0 as uint32_t,
        dest_fci,
        dest_fcc,
        ::core::ptr::null_mut::<*mut zend_string>(),
        error,
    ) as ::core::ffi::c_int
        != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    if free_trampoline {
        zend_release_fcall_info_cache(dest_fcc);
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
unsafe extern "C" fn zend_parse_arg_array_ht_or_str(
    mut arg: *mut zval,
    mut dest_ht: *mut *mut HashTable,
    mut dest_str: *mut *mut zend_string,
    mut allow_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        *dest_str = (*arg).value.str_0 as *mut zend_string;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        *dest_ht = (*arg).value.arr as *mut HashTable;
        *dest_str = ::core::ptr::null_mut::<zend_string>();
    } else if php_zend_type_core::value_is_nonzero(allow_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        *dest_str = ::core::ptr::null_mut::<zend_string>();
    } else {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        return zend_parse_arg_str_slow(arg, dest_str, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
}
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
pub const ZSTR_MAX_OVERHEAD: size_t = (24 as size_t)
    .wrapping_add(1 as size_t)
    .wrapping_add(ZEND_MM_ALIGNMENT)
    .wrapping_sub(1 as size_t)
    & ZEND_MM_ALIGNMENT_MASK;
#[inline(always)]
unsafe extern "C" fn zend_string_forget_hash_val(mut s: *mut zend_string) {
    (*s).h = 0 as zend_ulong;
    (*s).gc.u.type_info &=
        !(((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_string_addref(mut s: *mut zend_string) -> uint32_t {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
unsafe extern "C" fn zend_string_safe_falloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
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
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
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
    (*ret).len = n.wrapping_mul(m).wrapping_add(l);
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_safe_alloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_safe_falloc(n, m, l, persistent, false_0 != 0);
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
unsafe extern "C" fn zend_string_finit(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string =
        zend_string_safe_falloc(len, 1 as size_t, 0 as size_t, persistent, fallible);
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
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_finit_fast(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut fallible: bool,
) -> *mut zend_string {
    if len > 1 as size_t {
        return zend_string_finit(str, len, 0 as ::core::ffi::c_int != 0, fallible);
    } else if php_zend_type_core::value_is_zero(len) {
        return zend_empty_string;
    } else {
        return zend_one_char_string[*str as zend_uchar as usize];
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
    return zend_string_frealloc(s, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_fextend(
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
        (*s).len.wrapping_add(1 as size_t),
    );
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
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
pub const ZEND_HASH_APPLY_KEEP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_REMOVE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_STOP: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_hash_add_ptr(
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
    zv = zend_hash_add(ht, key, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_add_new_mem(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = ::core::ptr::null_mut::<::core::ffi::c_void>();
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_add_new(ht, key, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        (*zv).value.ptr = if zval_gc_flags((*ht).gc.u.type_info)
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
        memcpy((*zv).value.ptr, pData, size);
        return (*zv).value.ptr;
    }
    return NULL;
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
unsafe extern "C" fn zend_safe_address(
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
    mut overflow: *mut bool,
) -> size_t {
    // Hand-written (round 14): see fixup-ext_pcre.py step 4c.
    match nmemb.checked_mul(size).and_then(|r| r.checked_add(offset)) {
        Some(res) => {
            *overflow = false;
            res
        }
        None => {
            *overflow = true;
            0 as size_t
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_safe_address_guarded(
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
) -> size_t {
    let mut overflow: bool = false;
    let mut ret: size_t = zend_safe_address(nmemb, size, offset, &raw mut overflow);
    if overflow as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_error_noreturn(
            E_ERROR,
            b"Possible integer overflow in memory allocation (%zu * %zu + %zu)\0" as *const u8
                as *const ::core::ffi::c_char,
            nmemb,
            size,
            offset,
        );
    }
    return ret;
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
pub const PCRE2_ANCHORED: ::core::ffi::c_uint = 0x80000000 as ::core::ffi::c_uint;
pub const PCRE2_NO_UTF_CHECK: ::core::ffi::c_uint = 0x40000000 as ::core::ffi::c_uint;
pub const PCRE2_CASELESS: ::core::ffi::c_uint = 0x8 as ::core::ffi::c_uint;
pub const PCRE2_DOLLAR_ENDONLY: ::core::ffi::c_uint = 0x10 as ::core::ffi::c_uint;
pub const PCRE2_DOTALL: ::core::ffi::c_uint = 0x20 as ::core::ffi::c_uint;
pub const PCRE2_DUPNAMES: ::core::ffi::c_uint = 0x40 as ::core::ffi::c_uint;
pub const PCRE2_EXTENDED: ::core::ffi::c_uint = 0x80 as ::core::ffi::c_uint;
pub const PCRE2_MULTILINE: ::core::ffi::c_uint = 0x400 as ::core::ffi::c_uint;
pub const PCRE2_NO_AUTO_CAPTURE: ::core::ffi::c_uint = 0x2000 as ::core::ffi::c_uint;
pub const PCRE2_UCP: ::core::ffi::c_uint = 0x20000 as ::core::ffi::c_uint;
pub const PCRE2_UNGREEDY: ::core::ffi::c_uint = 0x40000 as ::core::ffi::c_uint;
pub const PCRE2_UTF: ::core::ffi::c_uint = 0x80000 as ::core::ffi::c_uint;
pub const PCRE2_NEVER_BACKSLASH_C: ::core::ffi::c_uint = 0x100000 as ::core::ffi::c_uint;
pub const PCRE2_EXTRA_CASELESS_RESTRICT: ::core::ffi::c_uint = 0x80 as ::core::ffi::c_uint;
pub const PCRE2_JIT_COMPLETE: ::core::ffi::c_uint = 0x1 as ::core::ffi::c_uint;
pub const PCRE2_NOTEMPTY_ATSTART: ::core::ffi::c_uint = 0x8 as ::core::ffi::c_uint;
pub const PCRE2_ERROR_BACKSLASH_C_CALLER_DISABLED: ::core::ffi::c_int = 183 as ::core::ffi::c_int;
pub const PCRE2_ERROR_NOMATCH: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const PCRE2_ERROR_UTF8_ERR1: ::core::ffi::c_int = -(3 as ::core::ffi::c_int);
pub const PCRE2_ERROR_UTF8_ERR21: ::core::ffi::c_int = -(23 as ::core::ffi::c_int);
pub const PCRE2_ERROR_BADOFFSET: ::core::ffi::c_int = -(33 as ::core::ffi::c_int);
pub const PCRE2_ERROR_BADUTFOFFSET: ::core::ffi::c_int = -36;
pub const PCRE2_ERROR_INTERNAL: ::core::ffi::c_int = -(44 as ::core::ffi::c_int);
pub const PCRE2_ERROR_JIT_STACKLIMIT: ::core::ffi::c_int = -46;
pub const PCRE2_ERROR_MATCHLIMIT: ::core::ffi::c_int = -47;
pub const PCRE2_ERROR_NOMEMORY: ::core::ffi::c_int = -(48 as ::core::ffi::c_int);
pub const PCRE2_ERROR_RECURSIONLIMIT: ::core::ffi::c_int = -53;
pub const PCRE2_INFO_ALLOPTIONS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PCRE2_INFO_CAPTURECOUNT: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const PCRE2_INFO_JITSIZE: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const PCRE2_INFO_NAMECOUNT: ::core::ffi::c_int = 17 as ::core::ffi::c_int;
pub const PCRE2_INFO_NAMEENTRYSIZE: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
pub const PCRE2_INFO_NAMETABLE: ::core::ffi::c_int = 19 as ::core::ffi::c_int;
pub const PCRE2_INFO_HASBACKSLASHC: ::core::ffi::c_int = 23 as ::core::ffi::c_int;
pub const PCRE2_CONFIG_JIT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PCRE2_CONFIG_JITTARGET: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PCRE2_CONFIG_UNICODE_VERSION: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const PCRE2_CONFIG_VERSION: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const PCRE2_UNSET: size_t = !(0 as ::core::ffi::c_int as size_t);
pub const PREG_PATTERN_ORDER: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PREG_SET_ORDER: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PREG_OFFSET_CAPTURE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const PREG_UNMATCHED_AS_NULL: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
pub const PREG_SPLIT_NO_EMPTY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const PREG_SPLIT_DELIM_CAPTURE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const PREG_SPLIT_OFFSET_CAPTURE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const PREG_GREP_INVERT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const PREG_JIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const PCRE_CACHE_SIZE: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
#[no_mangle]
pub static mut php_pcre_version: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
#[no_mangle]
pub static mut pcre_globals: zend_pcre_globals = _zend_pcre_globals {
    pcre_cache: _zend_array {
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
    backtrack_limit: 0,
    recursion_limit: 0,
    jit: false,
    error_code: PHP_PCRE_NO_ERROR,
    unmatched_null_pair: _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    },
    unmatched_empty_pair: _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    },
    gctx_zmm: ::core::ptr::null::<pcre2_general_context_8>() as *mut pcre2_general_context_8,
};
pub const PCRE_JIT_STACK_MIN_SIZE: ::core::ffi::c_int =
    32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const PCRE_JIT_STACK_MAX_SIZE: ::core::ffi::c_int =
    192 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
static mut jit_stack: *mut pcre2_jit_stack_8 =
    ::core::ptr::null::<pcre2_jit_stack_8>() as *mut pcre2_jit_stack_8;
static mut gctx: *mut pcre2_general_context_8 =
    ::core::ptr::null::<pcre2_general_context_8>() as *mut pcre2_general_context_8;
static mut cctx: *mut pcre2_compile_context_8 =
    ::core::ptr::null::<pcre2_compile_context_8>() as *mut pcre2_compile_context_8;
static mut mctx: *mut pcre2_match_context_8 =
    ::core::ptr::null::<pcre2_match_context_8>() as *mut pcre2_match_context_8;
static mut mdata: *mut pcre2_match_data_8 =
    ::core::ptr::null::<pcre2_match_data_8>() as *mut pcre2_match_data_8;
static mut mdata_used: bool = 0 as ::core::ffi::c_int != 0;
static mut pcre2_init_ok: uint8_t = 0 as uint8_t;
static mut char_tables: HashTable = _zend_array {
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
unsafe extern "C" fn php_pcre_free_char_table(mut data: *mut zval) {
    let mut ptr: *mut ::core::ffi::c_void = (*data).value.ptr;
    if 1 as ::core::ffi::c_int != 0 {
        free(ptr);
    } else {
        _efree(ptr);
    };
}
unsafe extern "C" fn pcre_handle_exec_error(mut pcre_code: ::core::ffi::c_int) {
    let mut preg_code: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    match pcre_code {
        PCRE2_ERROR_MATCHLIMIT => {
            preg_code = PHP_PCRE_BACKTRACK_LIMIT_ERROR as ::core::ffi::c_int;
        }
        PCRE2_ERROR_RECURSIONLIMIT => {
            preg_code = PHP_PCRE_RECURSION_LIMIT_ERROR as ::core::ffi::c_int;
        }
        PCRE2_ERROR_BADUTFOFFSET => {
            preg_code = PHP_PCRE_BAD_UTF8_OFFSET_ERROR as ::core::ffi::c_int;
        }
        PCRE2_ERROR_JIT_STACKLIMIT => {
            preg_code = PHP_PCRE_JIT_STACKLIMIT_ERROR as ::core::ffi::c_int;
        }
        _ => {
            if pcre_code <= PCRE2_ERROR_UTF8_ERR1 && pcre_code >= PCRE2_ERROR_UTF8_ERR21 {
                preg_code = PHP_PCRE_BAD_UTF8_ERROR as ::core::ffi::c_int;
            } else {
                preg_code = PHP_PCRE_INTERNAL_ERROR as ::core::ffi::c_int;
            }
        }
    }
    pcre_globals.error_code = preg_code as php_pcre_error_code;
}
unsafe extern "C" fn php_pcre_get_error_msg(
    mut error_code: php_pcre_error_code,
) -> *const ::core::ffi::c_char {
    match error_code as ::core::ffi::c_uint {
        0 => return b"No error\0" as *const u8 as *const ::core::ffi::c_char,
        1 => return b"Internal error\0" as *const u8 as *const ::core::ffi::c_char,
        4 => {
            return b"Malformed UTF-8 characters, possibly incorrectly encoded\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        5 => {
            return b"The offset did not correspond to the beginning of a valid UTF-8 code point\0"
                as *const u8 as *const ::core::ffi::c_char;
        }
        2 => {
            return b"Backtrack limit exhausted\0" as *const u8 as *const ::core::ffi::c_char;
        }
        3 => {
            return b"Recursion limit exhausted\0" as *const u8 as *const ::core::ffi::c_char;
        }
        6 => {
            return b"JIT stack limit exhausted\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ => return b"Unknown error\0" as *const u8 as *const ::core::ffi::c_char,
    };
}
unsafe extern "C" fn php_free_pcre_cache(mut data: *mut zval) {
    let mut pce: *mut pcre_cache_entry = (*data).value.ptr as *mut pcre_cache_entry;
    if php_zend_type_core::ptr_is_absent(pce.is_null()) {
        return;
    }
    if php_zend_type_core::ptr_is_present((*pce).subpats_table.is_null()) {
        free_subpats_table(
            (*pce).subpats_table,
            (*pce).capture_count.wrapping_add(1 as uint32_t),
        );
    }
    php_pcre2_code_free((*pce).re);
    free(pce as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn php_pcre_malloc(
    mut size: size_t,
    mut data: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    return if 1 as ::core::ffi::c_int != 0 {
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
}
unsafe extern "C" fn php_pcre_free(
    mut block: *mut ::core::ffi::c_void,
    mut data: *mut ::core::ffi::c_void,
) {
    if 1 as ::core::ffi::c_int != 0 {
        free(block);
    } else {
        _efree(block);
    };
}
unsafe extern "C" fn php_pcre_emalloc(
    mut size: size_t,
    mut data: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    return if 1 as ::core::ffi::c_int != 0 {
        _femalloc(size)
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
}
unsafe extern "C" fn php_pcre_efree(
    mut block: *mut ::core::ffi::c_void,
    mut data: *mut ::core::ffi::c_void,
) {
    _efree(block);
}
pub const PHP_PCRE_PREALLOC_MDATA_SIZE: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
unsafe extern "C" fn php_pcre_init_pcre2(mut jit: uint8_t) {
    if php_zend_type_core::ptr_is_absent(gctx.is_null()) {
        gctx = php_pcre2_general_context_create(
            Some(
                php_pcre_malloc
                    as unsafe extern "C" fn(
                        size_t,
                        *mut ::core::ffi::c_void,
                    ) -> *mut ::core::ffi::c_void,
            ),
            Some(
                php_pcre_free
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                    ) -> (),
            ),
            NULL_0,
        );
        if php_zend_type_core::ptr_is_absent(gctx.is_null()) {
            pcre2_init_ok = 0 as uint8_t;
            return;
        }
    }
    if php_zend_type_core::ptr_is_absent(cctx.is_null()) {
        cctx = php_pcre2_compile_context_create(gctx);
        if php_zend_type_core::ptr_is_absent(cctx.is_null()) {
            pcre2_init_ok = 0 as uint8_t;
            return;
        }
    }
    if php_zend_type_core::ptr_is_absent(mctx.is_null()) {
        mctx = php_pcre2_match_context_create(gctx);
        if php_zend_type_core::ptr_is_absent(mctx.is_null()) {
            pcre2_init_ok = 0 as uint8_t;
            return;
        }
    }
    if php_zend_type_core::value_is_nonzero(jit as ::core::ffi::c_int) && php_zend_type_core::ptr_is_absent(jit_stack.is_null()) {
        jit_stack = php_pcre2_jit_stack_create(
            PCRE_JIT_STACK_MIN_SIZE as size_t,
            PCRE_JIT_STACK_MAX_SIZE as size_t,
            gctx,
        );
        if php_zend_type_core::ptr_is_absent(jit_stack.is_null()) {
            pcre2_init_ok = 0 as uint8_t;
            return;
        }
    }
    if php_zend_type_core::ptr_is_absent(mdata.is_null()) {
        mdata = php_pcre2_match_data_create(PHP_PCRE_PREALLOC_MDATA_SIZE as uint32_t, gctx);
        if php_zend_type_core::ptr_is_absent(mdata.is_null()) {
            pcre2_init_ok = 0 as uint8_t;
            return;
        }
    }
    pcre2_init_ok = 1 as uint8_t;
}
unsafe extern "C" fn php_pcre_shutdown_pcre2() {
    if php_zend_type_core::ptr_is_present(gctx.is_null()) {
        php_pcre2_general_context_free(gctx);
        gctx = ::core::ptr::null_mut::<pcre2_general_context_8>();
    }
    if php_zend_type_core::ptr_is_present(cctx.is_null()) {
        php_pcre2_compile_context_free(cctx);
        cctx = ::core::ptr::null_mut::<pcre2_compile_context_8>();
    }
    if php_zend_type_core::ptr_is_present(mctx.is_null()) {
        php_pcre2_match_context_free(mctx);
        mctx = ::core::ptr::null_mut::<pcre2_match_context_8>();
    }
    if php_zend_type_core::ptr_is_present(jit_stack.is_null()) {
        php_pcre2_jit_stack_free(jit_stack);
        jit_stack = ::core::ptr::null_mut::<pcre2_jit_stack_8>();
    }
    if php_zend_type_core::ptr_is_present(mdata.is_null()) {
        php_pcre2_match_data_free(mdata);
        mdata = ::core::ptr::null_mut::<pcre2_match_data_8>();
    }
    pcre2_init_ok = 0 as uint8_t;
}
pub unsafe extern "C" fn zm_globals_ctor_pcre(mut pcre_globals_0: *mut zend_pcre_globals) {
    _zend_hash_init(
        &raw mut (*pcre_globals_0).pcre_cache,
        0 as uint32_t,
        Some(php_free_pcre_cache as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
    (*pcre_globals_0).backtrack_limit = 0 as zend_long;
    (*pcre_globals_0).recursion_limit = 0 as zend_long;
    (*pcre_globals_0).error_code = PHP_PCRE_NO_ERROR;
    (*pcre_globals_0).unmatched_null_pair.u1.type_info = IS_UNDEF as uint32_t;
    (*pcre_globals_0).unmatched_empty_pair.u1.type_info = IS_UNDEF as uint32_t;
    (*pcre_globals_0).jit = 1 as ::core::ffi::c_int != 0;
    php_pcre_init_pcre2(1 as uint8_t);
    _zend_hash_init(
        &raw mut char_tables,
        1 as uint32_t,
        Some(php_pcre_free_char_table as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
}
unsafe extern "C" fn zm_globals_dtor_pcre(mut pcre_globals_0: *mut zend_pcre_globals) {
    zend_hash_destroy(&raw mut (*pcre_globals_0).pcre_cache);
    php_pcre_shutdown_pcre2();
    zend_hash_destroy(&raw mut char_tables);
}
unsafe extern "C" fn OnUpdateBacktrackLimit(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    OnUpdateLong(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
    if php_zend_type_core::ptr_is_present(mctx.is_null()) {
        php_pcre2_set_match_limit(mctx, pcre_globals.backtrack_limit as uint32_t);
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateRecursionLimit(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    OnUpdateLong(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
    if php_zend_type_core::ptr_is_present(mctx.is_null()) {
        php_pcre2_set_depth_limit(mctx, pcre_globals.recursion_limit as uint32_t);
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateJit(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    OnUpdateBool(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
    if php_zend_type_core::value_is_nonzero(pcre_globals.jit as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(jit_stack.is_null()) {
        php_pcre2_jit_stack_assign(mctx, None, jit_stack as *mut ::core::ffi::c_void);
    } else {
        php_pcre2_jit_stack_assign(mctx, None, NULL_0);
    }
    return SUCCESS as ::core::ffi::c_int;
}
static mut ini_entries: [zend_ini_entry_def; 4] = [_zend_ini_entry_def {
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
}; 4];
unsafe extern "C" fn _pcre2_config_str(mut what: uint32_t) -> *mut ::core::ffi::c_char {
    let mut len: ::core::ffi::c_int = php_pcre2_config(what, NULL_0);
    let mut ret: *mut ::core::ffi::c_char =
        malloc((len + 1 as ::core::ffi::c_int) as size_t) as *mut ::core::ffi::c_char;
    len = php_pcre2_config(what, ret as *mut ::core::ffi::c_void);
    if php_zend_type_core::value_is_zero(len) {
        free(ret as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    return ret;
}
unsafe extern "C" fn zm_info_pcre(mut zend_module: *mut zend_module_entry) {
    let mut flag: uint32_t = 0 as uint32_t;
    let mut jit_target: *mut ::core::ffi::c_char =
        _pcre2_config_str(PCRE2_CONFIG_JITTARGET as uint32_t);
    let mut version: *mut ::core::ffi::c_char = _pcre2_config_str(PCRE2_CONFIG_VERSION as uint32_t);
    let mut unicode: *mut ::core::ffi::c_char =
        _pcre2_config_str(PCRE2_CONFIG_UNICODE_VERSION as uint32_t);
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"PCRE (Perl Compatible Regular Expressions) Support\0" as *const u8
            as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"PCRE Library Version\0" as *const u8 as *const ::core::ffi::c_char,
        version,
    );
    free(version as *mut ::core::ffi::c_void);
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"PCRE Unicode Version\0" as *const u8 as *const ::core::ffi::c_char,
        unicode,
    );
    free(unicode as *mut ::core::ffi::c_void);
    if php_pcre2_config(
        PCRE2_CONFIG_JIT as uint32_t,
        &raw mut flag as *mut ::core::ffi::c_void,
    ) == 0
    {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"PCRE JIT Support\0" as *const u8 as *const ::core::ffi::c_char,
            if php_zend_type_core::value_is_nonzero(flag) {
                b"enabled\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"disabled\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    } else {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"PCRE JIT Support\0" as *const u8 as *const ::core::ffi::c_char,
            b"unknown\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present(jit_target.is_null()) {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"PCRE JIT Target\0" as *const u8 as *const ::core::ffi::c_char,
            jit_target,
        );
    }
    free(jit_target as *mut ::core::ffi::c_void);
    php_info_print_table_end();
    display_ini_entries(zend_module);
}
pub unsafe extern "C" fn zm_startup_pcre(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    if (php_zend_type_core::value_is_zero(pcre2_init_ok)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_pcre_init_pcre2(pcre_globals.jit as uint8_t);
        if php_zend_type_core::value_is_zero(pcre2_init_ok) {
            return FAILURE;
        }
    }
    zend_register_ini_entries_ex(
        &raw const ini_entries as *const zend_ini_entry_def,
        module_number,
        type_0,
    );
    php_pcre_version = _pcre2_config_str(PCRE2_CONFIG_VERSION as uint32_t);
    // NOTE (round 14): register_php_pcre_symbols() is NOT called
    // here — the harness calls it per request (same split as the
    // round-12 password / round-14 hash fixups: the constants
    // table is rebuilt per request, but zm_startup_pcre runs Once).
    return SUCCESS;
}
unsafe extern "C" fn zm_shutdown_pcre(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    zend_unregister_ini_entries_ex(module_number, type_0);
    free(php_pcre_version as *mut ::core::ffi::c_void);
    return SUCCESS;
}
pub unsafe extern "C" fn zm_activate_pcre(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    if (php_zend_type_core::value_is_zero(pcre2_init_ok)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_pcre_init_pcre2(pcre_globals.jit as uint8_t);
        if php_zend_type_core::value_is_zero(pcre2_init_ok) {
            return FAILURE;
        }
    }
    mdata_used = 0 as ::core::ffi::c_int != 0;
    pcre_globals.error_code = PHP_PCRE_NO_ERROR;
    pcre_globals.gctx_zmm = php_pcre2_general_context_create(
        Some(
            php_pcre_emalloc
                as unsafe extern "C" fn(
                    size_t,
                    *mut ::core::ffi::c_void,
                ) -> *mut ::core::ffi::c_void,
        ),
        Some(
            php_pcre_efree
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> (),
        ),
        NULL_0,
    );
    if php_zend_type_core::ptr_is_absent(pcre_globals.gctx_zmm.is_null()) {
        return FAILURE;
    }
    return SUCCESS;
}
pub unsafe extern "C" fn zm_deactivate_pcre(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    let mut pce: *mut pcre_cache_entry = ::core::ptr::null_mut::<pcre_cache_entry>();
    let mut __ht: *const HashTable = &raw mut pcre_globals.pcre_cache;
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
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            pce = (*_z).value.ptr as *mut pcre_cache_entry;
            if php_zend_type_core::ptr_is_present((*pce).subpats_table.is_null()) {
                free_subpats_table(
                    (*pce).subpats_table,
                    (*pce).capture_count.wrapping_add(1 as uint32_t),
                );
                (*pce).subpats_table = ::core::ptr::null_mut::<*mut zend_string>();
            }
        }
        _p = _p.offset(1);
    }
    php_pcre2_general_context_free(pcre_globals.gctx_zmm);
    pcre_globals.gctx_zmm = ::core::ptr::null_mut::<pcre2_general_context_8>();
    zval_ptr_dtor(&raw mut pcre_globals.unmatched_null_pair);
    zval_ptr_dtor(&raw mut pcre_globals.unmatched_empty_pair);
    pcre_globals.unmatched_null_pair.u1.type_info = IS_UNDEF as uint32_t;
    pcre_globals.unmatched_empty_pair.u1.type_info = IS_UNDEF as uint32_t;
    return SUCCESS;
}
unsafe extern "C" fn pcre_clean_cache(
    mut data: *mut zval,
    mut arg: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut pce: *mut pcre_cache_entry = (*data).value.ptr as *mut pcre_cache_entry;
    let mut num_clean: *mut ::core::ffi::c_int = arg as *mut ::core::ffi::c_int;
    if php_zend_type_core::value_is_zero((*pce).refcount) {
        *num_clean -= 1;
        if *num_clean == 0 as ::core::ffi::c_int {
            return ZEND_HASH_APPLY_REMOVE | ZEND_HASH_APPLY_STOP;
        }
        return ZEND_HASH_APPLY_REMOVE;
    } else {
        return ZEND_HASH_APPLY_KEEP;
    };
}
unsafe extern "C" fn free_subpats_table(
    mut subpat_names: *mut *mut zend_string,
    mut num_subpats: uint32_t,
) {
    let mut i: uint32_t = 0;
    i = 0 as uint32_t;
    while i < num_subpats {
        if !(*subpat_names.offset(i as isize)).is_null() {
            zend_string_release_ex(
                *subpat_names.offset(i as isize) as *mut zend_string,
                false_0 != 0,
            );
        }
        i = i.wrapping_add(1);
    }
    _efree(subpat_names as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn make_subpats_table(
    mut name_cnt: uint32_t,
    mut pce: *mut pcre_cache_entry,
) -> *mut *mut zend_string {
    let mut num_subpats: uint32_t = (*pce).capture_count.wrapping_add(1 as uint32_t);
    let mut name_size: uint32_t = 0;
    let mut ni: uint32_t = 0 as uint32_t;
    let mut name_table: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut subpat_names: *mut *mut zend_string = ::core::ptr::null_mut::<*mut zend_string>();
    let mut rc1: ::core::ffi::c_int = 0;
    let mut rc2: ::core::ffi::c_int = 0;
    rc1 = php_pcre2_pattern_info(
        (*pce).re,
        PCRE2_INFO_NAMETABLE as uint32_t,
        &raw mut name_table as *mut ::core::ffi::c_void,
    );
    rc2 = php_pcre2_pattern_info(
        (*pce).re,
        PCRE2_INFO_NAMEENTRYSIZE as uint32_t,
        &raw mut name_size as *mut ::core::ffi::c_void,
    );
    if rc1 < 0 as ::core::ffi::c_int || rc2 < 0 as ::core::ffi::c_int {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Internal pcre2_pattern_info() error %d\0" as *const u8 as *const ::core::ffi::c_char,
            if rc1 < 0 as ::core::ffi::c_int {
                rc1
            } else {
                rc2
            },
        );
        return ::core::ptr::null_mut::<*mut zend_string>();
    }
    subpat_names = _ecalloc(
        num_subpats as size_t,
        ::core::mem::size_of::<*mut zend_string>() as size_t,
    ) as *mut *mut zend_string;
    loop {
        let fresh19 = ni;
        ni = ni.wrapping_add(1);
        if !(fresh19 < name_cnt) {
            break;
        }
        let mut name_idx: ::core::ffi::c_ushort = (0x100 as ::core::ffi::c_int
            * *name_table.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                as ::core::ffi::c_int
            + *name_table.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                as ::core::ffi::c_int)
            as ::core::ffi::c_ushort;
        let mut name: *const ::core::ffi::c_char =
            name_table.offset(2 as ::core::ffi::c_int as isize);
        let ref mut fresh20 = *subpat_names.offset(name_idx as isize);
        *fresh20 = zend_string_init(name, strlen(name), false_0 != 0) as *mut zend_string;
        name_table = name_table.offset(name_size as isize);
    }
    return subpat_names;
}
unsafe extern "C" fn ensure_subpats_table(
    mut name_cnt: uint32_t,
    mut pce: *mut pcre_cache_entry,
) -> *mut *mut zend_string {
    if php_zend_type_core::ptr_is_absent((*pce).subpats_table.is_null()) {
        (*pce).subpats_table = make_subpats_table(name_cnt, pce);
    }
    return (*pce).subpats_table;
}
#[inline(always)]
unsafe extern "C" fn calculate_unit_length(
    mut pce: *mut pcre_cache_entry,
    mut start: *const ::core::ffi::c_char,
) -> size_t {
    let mut unit_len: size_t = 0;
    if php_zend_type_core::flags_any_set((*pce).compile_options, PCRE2_UTF as uint32_t) {
        let mut end: *const ::core::ffi::c_char = start;
        loop {
            end = end.offset(1);
            if !(*end as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                == 0x80 as ::core::ffi::c_int)
            {
                break;
            }
        }
        unit_len = end.offset_from(start) as ::core::ffi::c_long as size_t;
    } else {
        unit_len = 1 as size_t;
    }
    return unit_len;
}
#[no_mangle]
pub unsafe extern "C" fn pcre_get_compiled_regex_cache_ex(
    mut regex: *mut zend_string,
    mut locale_aware: bool,
) -> *mut pcre_cache_entry {
    let mut re: *mut pcre2_code_8 = ::core::ptr::null_mut::<pcre2_code_8>();
    let mut coptions: uint32_t = 0 as uint32_t;
    let mut eoptions: uint32_t = 0 as uint32_t;
    let mut all_options: uint32_t = 0;
    let mut has_backslash_c: uint32_t = 0;
    let mut error: [PCRE2_UCHAR8; 128] = [0; 128];
    let mut erroffset: size_t = 0;
    let mut errnumber: ::core::ffi::c_int = 0;
    let mut delimiter: ::core::ffi::c_char = 0;
    let mut start_delimiter: ::core::ffi::c_char = 0;
    let mut end_delimiter: ::core::ffi::c_char = 0;
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut pp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut pattern: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut pattern_len: size_t = 0;
    let mut poptions: uint32_t = 0 as uint32_t;
    let mut tables: *const uint8_t = ::core::ptr::null::<uint8_t>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut new_entry: pcre_cache_entry = _pcre_cache_entry {
        re: ::core::ptr::null_mut::<pcre2_code_8>(),
        subpats_table: ::core::ptr::null_mut::<*mut zend_string>(),
        preg_options: 0,
        name_count: 0,
        capture_count: 0,
        compile_options: 0,
        refcount: 0,
    };
    let mut rc: ::core::ffi::c_int = 0;
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ret: *mut pcre_cache_entry = ::core::ptr::null_mut::<pcre_cache_entry>();
    if php_zend_type_core::value_is_nonzero(locale_aware as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(basic_globals.ctype_string.is_null()) {
        key = zend_string_concat2(
            &raw mut (*basic_globals.ctype_string).val as *mut ::core::ffi::c_char,
            (*basic_globals.ctype_string).len,
            &raw mut (*regex).val as *mut ::core::ffi::c_char,
            (*regex).len,
        ) as *mut zend_string;
    } else {
        key = regex;
    }
    zv = zend_hash_find(&raw mut pcre_globals.pcre_cache, key as *mut zend_string) as *mut zval;
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        if key != regex {
            zend_string_release_ex(key as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        }
        return (*zv).value.ptr as *mut pcre_cache_entry;
    }
    p = &raw mut (*regex).val as *mut ::core::ffi::c_char;
    let mut end_p: *const ::core::ffi::c_char =
        (&raw mut (*regex).val as *mut ::core::ffi::c_char).offset((*regex).len as isize);
    while *(*__ctype_b_loc()).offset(*p as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
    {
        p = p.offset(1);
    }
    if p >= end_p as *mut ::core::ffi::c_char {
        if key != regex {
            zend_string_release_ex(key as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        }
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Empty regular expression\0" as *const u8 as *const ::core::ffi::c_char,
        );
        pcre_handle_exec_error(PCRE2_ERROR_INTERNAL);
        return ::core::ptr::null_mut::<pcre_cache_entry>();
    }
    let fresh9 = p;
    p = p.offset(1);
    delimiter = *fresh9;
    if *(*__ctype_b_loc()).offset(delimiter as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
        || delimiter as ::core::ffi::c_int == '\\' as i32
        || delimiter as ::core::ffi::c_int == '\0' as i32
    {
        if key != regex {
            zend_string_release_ex(key as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        }
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Delimiter must not be alphanumeric, backslash, or NUL byte\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        pcre_handle_exec_error(PCRE2_ERROR_INTERNAL);
        return ::core::ptr::null_mut::<pcre_cache_entry>();
    }
    start_delimiter = delimiter;
    pp = strchr(
        b"([{< )]}> )]}>\0" as *const u8 as *const ::core::ffi::c_char,
        delimiter as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_present(pp.is_null()) {
        delimiter = *pp.offset(5 as ::core::ffi::c_int as isize);
    }
    end_delimiter = delimiter;
    pp = p;
    if start_delimiter as ::core::ffi::c_int == end_delimiter as ::core::ffi::c_int {
        while pp < end_p as *mut ::core::ffi::c_char {
            if *pp as ::core::ffi::c_int == '\\' as i32
                && pp.offset(1 as ::core::ffi::c_int as isize) < end_p as *mut ::core::ffi::c_char
            {
                pp = pp.offset(1);
            } else if *pp as ::core::ffi::c_int == delimiter as ::core::ffi::c_int {
                break;
            }
            pp = pp.offset(1);
        }
    } else {
        let mut brackets: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        while pp < end_p as *mut ::core::ffi::c_char {
            if *pp as ::core::ffi::c_int == '\\' as i32
                && pp.offset(1 as ::core::ffi::c_int as isize) < end_p as *mut ::core::ffi::c_char
            {
                pp = pp.offset(1);
            } else {
                if *pp as ::core::ffi::c_int == end_delimiter as ::core::ffi::c_int && {
                    brackets -= 1;
                    brackets <= 0 as ::core::ffi::c_int
                } {
                    break;
                }
                if *pp as ::core::ffi::c_int == start_delimiter as ::core::ffi::c_int {
                    brackets += 1;
                }
            }
            pp = pp.offset(1);
        }
    }
    if pp >= end_p as *mut ::core::ffi::c_char {
        if key != regex {
            zend_string_release_ex(key as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        }
        if start_delimiter as ::core::ffi::c_int == end_delimiter as ::core::ffi::c_int {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"No ending delimiter '%c' found\0" as *const u8 as *const ::core::ffi::c_char,
                delimiter as ::core::ffi::c_int,
            );
        } else {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"No ending matching delimiter '%c' found\0" as *const u8
                    as *const ::core::ffi::c_char,
                delimiter as ::core::ffi::c_int,
            );
        }
        pcre_handle_exec_error(PCRE2_ERROR_INTERNAL);
        return ::core::ptr::null_mut::<pcre_cache_entry>();
    }
    pattern_len = pp.offset_from(p) as ::core::ffi::c_long as size_t;
    pattern = _estrndup(p, pattern_len);
    pp = pp.offset(1);
    while pp < end_p as *mut ::core::ffi::c_char {
        let fresh10 = pp;
        pp = pp.offset(1);
        match *fresh10 as ::core::ffi::c_int {
            105 => {
                coptions = (coptions as ::core::ffi::c_uint | PCRE2_CASELESS) as uint32_t;
            }
            109 => {
                coptions = (coptions as ::core::ffi::c_uint | PCRE2_MULTILINE) as uint32_t;
            }
            110 => {
                coptions = (coptions as ::core::ffi::c_uint | PCRE2_NO_AUTO_CAPTURE) as uint32_t;
            }
            115 => {
                coptions = (coptions as ::core::ffi::c_uint | PCRE2_DOTALL) as uint32_t;
            }
            120 => {
                coptions = (coptions as ::core::ffi::c_uint | PCRE2_EXTENDED) as uint32_t;
            }
            65 => {
                coptions = (coptions as ::core::ffi::c_uint | PCRE2_ANCHORED) as uint32_t;
            }
            68 => {
                coptions = (coptions as ::core::ffi::c_uint | PCRE2_DOLLAR_ENDONLY) as uint32_t;
            }
            114 => {
                eoptions =
                    (eoptions as ::core::ffi::c_uint | PCRE2_EXTRA_CASELESS_RESTRICT) as uint32_t;
            }
            85 => {
                coptions = (coptions as ::core::ffi::c_uint | PCRE2_UNGREEDY) as uint32_t;
            }
            117 => {
                coptions = (coptions as ::core::ffi::c_uint | PCRE2_UTF) as uint32_t;
                coptions = (coptions as ::core::ffi::c_uint | PCRE2_UCP) as uint32_t;
                coptions = (coptions as ::core::ffi::c_uint | PCRE2_NEVER_BACKSLASH_C) as uint32_t;
            }
            74 => {
                coptions = (coptions as ::core::ffi::c_uint | PCRE2_DUPNAMES) as uint32_t;
            }
            83 | 88 | 32 | 10 | 13 => {}
            101 | _ => {
                if *pp.offset(-(1 as ::core::ffi::c_int) as isize) != 0 {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Unknown modifier '%c'\0" as *const u8 as *const ::core::ffi::c_char,
                        *pp.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int,
                    );
                } else {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"NUL byte is not a valid modifier\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                pcre_handle_exec_error(PCRE2_ERROR_INTERNAL);
                _efree(pattern as *mut ::core::ffi::c_void);
                if key != regex {
                    zend_string_release_ex(key as *mut zend_string, 0 as ::core::ffi::c_int != 0);
                }
                return ::core::ptr::null_mut::<pcre_cache_entry>();
            }
        }
    }
    if key != regex {
        tables = zend_hash_find_ptr(
            &raw mut char_tables,
            basic_globals.ctype_string as *mut zend_string,
        ) as *mut uint8_t;
        if php_zend_type_core::ptr_is_absent(tables.is_null()) {
            let mut _k: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            tables = php_pcre2_maketables(gctx);
            if php_zend_type_core::ptr_is_absent(tables.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Failed to generate locale character tables\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                pcre_handle_exec_error(PCRE2_ERROR_NOMEMORY);
                zend_string_release_ex(key as *mut zend_string, 0 as ::core::ffi::c_int != 0);
                _efree(pattern as *mut ::core::ffi::c_void);
                return ::core::ptr::null_mut::<pcre_cache_entry>();
            }
            _k = zend_string_init(
                &raw mut (*basic_globals.ctype_string).val as *mut ::core::ffi::c_char,
                (*basic_globals.ctype_string).len,
                1 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            zend_hash_add_ptr(
                &raw mut char_tables,
                _k as *mut zend_string,
                tables as *mut ::core::ffi::c_void,
            );
            zend_string_release(_k as *mut zend_string);
        }
    }
    php_pcre2_set_character_tables(cctx, tables);
    php_pcre2_set_compile_extra_options(cctx, eoptions);
    re = php_pcre2_compile(
        pattern as PCRE2_SPTR8,
        pattern_len,
        coptions,
        &raw mut errnumber,
        &raw mut erroffset,
        cctx,
    );
    if php_zend_type_core::ptr_is_present(re.is_null())
        && php_zend_type_core::flags_are_clear(coptions, PCRE2_NEVER_BACKSLASH_C as uint32_t)
        && php_pcre2_pattern_info(
            re,
            PCRE2_INFO_HASBACKSLASHC as uint32_t,
            &raw mut has_backslash_c as *mut ::core::ffi::c_void,
        ) >= 0 as ::core::ffi::c_int
        && php_zend_type_core::value_is_nonzero(has_backslash_c)
        && php_pcre2_pattern_info(
            re,
            PCRE2_INFO_ALLOPTIONS as uint32_t,
            &raw mut all_options as *mut ::core::ffi::c_void,
        ) >= 0 as ::core::ffi::c_int
        && php_zend_type_core::flags_any_set(all_options, PCRE2_UTF as uint32_t)
    {
        php_pcre2_code_free(re);
        if key != regex {
            zend_string_release_ex(key as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        }
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Compilation failed: using \\C is incompatible with UTF-8 mode\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        pcre_handle_exec_error(PCRE2_ERROR_INTERNAL);
        _efree(pattern as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<pcre_cache_entry>();
    }
    if php_zend_type_core::ptr_is_absent(re.is_null()) {
        if key != regex {
            zend_string_release_ex(key as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        }
        let mut err_msg: *const ::core::ffi::c_char =
            &raw mut error as *mut PCRE2_UCHAR8 as *const ::core::ffi::c_char;
        if errnumber == PCRE2_ERROR_BACKSLASH_C_CALLER_DISABLED {
            err_msg = b"using \\C is incompatible with the 'u' modifier\0" as *const u8
                as *const ::core::ffi::c_char;
        } else {
            php_pcre2_get_error_message(
                errnumber,
                &raw mut error as *mut PCRE2_UCHAR8,
                ::core::mem::size_of::<[PCRE2_UCHAR8; 128]>() as size_t,
            );
        }
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Compilation failed: %s at offset %zu\0" as *const u8 as *const ::core::ffi::c_char,
            err_msg,
            erroffset,
        );
        pcre_handle_exec_error(PCRE2_ERROR_INTERNAL);
        _efree(pattern as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<pcre_cache_entry>();
    }
    if pcre_globals.jit {
        rc = php_pcre2_jit_compile(re, PCRE2_JIT_COMPLETE as uint32_t);
        if (rc >= 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            let mut jit_size: size_t = 0 as size_t;
            if php_pcre2_pattern_info(
                re,
                PCRE2_INFO_JITSIZE as uint32_t,
                &raw mut jit_size as *mut ::core::ffi::c_void,
            ) == 0
                && php_zend_type_core::value_is_positive(jit_size)
            {
                poptions |= PREG_JIT as uint32_t;
            }
        } else if rc == PCRE2_ERROR_NOMEMORY {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Allocation of JIT memory failed, PCRE JIT will be disabled. This is likely caused by security restrictions. Either grant PHP permission to allocate executable memory, or set pcre.jit=0\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            pcre_globals.jit = 0 as ::core::ffi::c_int != 0;
        } else {
            php_pcre2_get_error_message(
                rc,
                &raw mut error as *mut PCRE2_UCHAR8,
                ::core::mem::size_of::<[PCRE2_UCHAR8; 128]>() as size_t,
            );
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"JIT compilation failed: %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut error as *mut PCRE2_UCHAR8,
            );
            pcre_handle_exec_error(PCRE2_ERROR_INTERNAL);
        }
    }
    _efree(pattern as *mut ::core::ffi::c_void);
    if zend_hash_num_elements(&raw mut pcre_globals.pcre_cache) == PCRE_CACHE_SIZE as uint32_t {
        let mut num_clean: ::core::ffi::c_int = PCRE_CACHE_SIZE / 8 as ::core::ffi::c_int;
        zend_hash_apply_with_argument(
            &raw mut pcre_globals.pcre_cache,
            Some(
                pcre_clean_cache
                    as unsafe extern "C" fn(
                        *mut zval,
                        *mut ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
            &raw mut num_clean as *mut ::core::ffi::c_void,
        );
    }
    new_entry.re = re;
    new_entry.preg_options = poptions;
    new_entry.compile_options = coptions;
    new_entry.refcount = 0 as uint32_t;
    new_entry.subpats_table = ::core::ptr::null_mut::<*mut zend_string>();
    rc = php_pcre2_pattern_info(
        re,
        PCRE2_INFO_CAPTURECOUNT as uint32_t,
        &raw mut new_entry.capture_count as *mut ::core::ffi::c_void,
    );
    if rc < 0 as ::core::ffi::c_int {
        if key != regex {
            zend_string_release_ex(key as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        }
        php_pcre2_code_free(new_entry.re);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Internal pcre2_pattern_info() error %d\0" as *const u8 as *const ::core::ffi::c_char,
            rc,
        );
        pcre_handle_exec_error(PCRE2_ERROR_INTERNAL);
        return ::core::ptr::null_mut::<pcre_cache_entry>();
    }
    rc = php_pcre2_pattern_info(
        re,
        PCRE2_INFO_NAMECOUNT as uint32_t,
        &raw mut new_entry.name_count as *mut ::core::ffi::c_void,
    );
    if rc < 0 as ::core::ffi::c_int {
        if key != regex {
            zend_string_release_ex(key as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        }
        php_pcre2_code_free(new_entry.re);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Internal pcre_pattern_info() error %d\0" as *const u8 as *const ::core::ffi::c_char,
            rc,
        );
        pcre_handle_exec_error(PCRE2_ERROR_INTERNAL);
        return ::core::ptr::null_mut::<pcre_cache_entry>();
    }
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*key).gc.u.type_info), IS_STR_PERMANENT as uint32_t) {
        let mut str: *mut zend_string = zend_string_init(
            &raw mut (*key).val as *mut ::core::ffi::c_char,
            (*key).len,
            1 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        ret = zend_hash_add_new_mem(
            &raw mut pcre_globals.pcre_cache,
            str as *mut zend_string,
            &raw mut new_entry as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<pcre_cache_entry>() as size_t,
        ) as *mut pcre_cache_entry;
        zend_string_release(str as *mut zend_string);
    } else {
        ret = zend_hash_add_new_mem(
            &raw mut pcre_globals.pcre_cache,
            key as *mut zend_string,
            &raw mut new_entry as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<pcre_cache_entry>() as size_t,
        ) as *mut pcre_cache_entry;
    }
    if key != regex {
        zend_string_release_ex(key as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn pcre_get_compiled_regex_cache(
    mut regex: *mut zend_string,
) -> *mut pcre_cache_entry {
    return pcre_get_compiled_regex_cache_ex(regex, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn pcre_get_compiled_regex(
    mut regex: *mut zend_string,
    mut capture_count: *mut uint32_t,
) -> *mut pcre2_code_8 {
    let mut pce: *mut pcre_cache_entry = pcre_get_compiled_regex_cache(regex);
    if php_zend_type_core::ptr_is_present(capture_count.is_null()) {
        *capture_count = if php_zend_type_core::ptr_is_present(pce.is_null()) {
            (*pce).capture_count
        } else {
            0 as uint32_t
        };
    }
    return if php_zend_type_core::ptr_is_present(pce.is_null()) {
        (*pce).re
    } else {
        ::core::ptr::null_mut::<pcre2_code_8>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_pcre_create_match_data(
    mut capture_count: uint32_t,
    mut re: *mut pcre2_code_8,
) -> *mut pcre2_match_data_8 {
    if !mdata_used as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut rc: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if php_zend_type_core::value_is_zero(capture_count) {
            rc = php_pcre2_pattern_info(
                re,
                PCRE2_INFO_CAPTURECOUNT as uint32_t,
                &raw mut capture_count as *mut ::core::ffi::c_void,
            );
        }
        if rc >= 0 as ::core::ffi::c_int
            && capture_count.wrapping_add(1 as uint32_t) <= PHP_PCRE_PREALLOC_MDATA_SIZE as uint32_t
        {
            mdata_used = 1 as ::core::ffi::c_int != 0;
            return mdata;
        }
    }
    return php_pcre2_match_data_create_from_pattern(re, gctx);
}
#[no_mangle]
pub unsafe extern "C" fn php_pcre_free_match_data(mut match_data: *mut pcre2_match_data_8) {
    if (match_data != mdata) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_pcre2_match_data_free(match_data);
    } else {
        mdata_used = 0 as ::core::ffi::c_int != 0;
    };
}
unsafe extern "C" fn init_unmatched_null_pair(mut pair: *mut zval) {
    let mut val1: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut val2: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    val1.u1.type_info = IS_NULL as uint32_t;
    let mut __z: *mut zval = &raw mut val2;
    (*__z).value.lval = -(1 as ::core::ffi::c_int) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    let mut __arr: *mut zend_array = zend_new_pair(&raw mut val1, &raw mut val2) as *mut zend_array;
    let mut __z_0: *mut zval = pair;
    (*__z_0).value.arr = __arr as *mut zend_array;
    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
}
unsafe extern "C" fn init_unmatched_empty_pair(mut pair: *mut zval) {
    let mut val1: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut val2: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut val1;
    let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    let mut __z_0: *mut zval = &raw mut val2;
    (*__z_0).value.lval = -(1 as ::core::ffi::c_int) as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    let mut __arr: *mut zend_array = zend_new_pair(&raw mut val1, &raw mut val2) as *mut zend_array;
    let mut __z_1: *mut zval = pair;
    (*__z_1).value.arr = __arr as *mut zend_array;
    (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn populate_match_value_str(
    mut val: *mut zval,
    mut subject: *const ::core::ffi::c_char,
    mut start_offset: size_t,
    mut end_offset: size_t,
) {
    let mut __z: *mut zval = val;
    let mut __s: *mut zend_string = zend_string_init_fast(
        subject.offset(start_offset as isize),
        end_offset.wrapping_sub(start_offset),
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn populate_match_value(
    mut val: *mut zval,
    mut subject: *const ::core::ffi::c_char,
    mut start_offset: size_t,
    mut end_offset: size_t,
    mut unmatched_as_null: bool,
) {
    if PCRE2_UNSET == start_offset {
        if unmatched_as_null {
            (*val).u1.type_info = IS_NULL as uint32_t;
        } else {
            let mut __z: *mut zval = val;
            let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        }
    } else {
        populate_match_value_str(val, subject, start_offset, end_offset);
    };
}
#[inline]
unsafe extern "C" fn add_named(
    subpats: *mut HashTable,
    mut name: *mut zend_string,
    mut val: *mut zval,
    mut unmatched: bool,
) {
    if !unmatched {
        zend_hash_update(subpats, name as *mut zend_string, val as *mut zval);
    } else if zend_hash_add(subpats, name as *mut zend_string, val as *mut zval).is_null() {
        return;
    }
    let mut _pz: *mut zval = val;
    if php_zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
        zval_addref_p(_pz as *mut zval);
    }
}
#[inline]
unsafe extern "C" fn add_offset_pair(
    result: *mut HashTable,
    mut subject: *const ::core::ffi::c_char,
    mut start_offset: size_t,
    mut end_offset: size_t,
    mut name: *mut zend_string,
    mut unmatched_as_null: zend_long,
) {
    let mut match_pair: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if PCRE2_UNSET == start_offset {
        if php_zend_type_core::value_is_nonzero(unmatched_as_null) {
            let mut current_block_11: u64;
            if zval_get_type(&raw mut pcre_globals.unmatched_null_pair) as ::core::ffi::c_int
                == IS_UNDEF
            {
                if (executor_globals.flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    init_unmatched_null_pair(&raw mut match_pair);
                    current_block_11 = 15652330335145281839;
                } else {
                    init_unmatched_null_pair(&raw mut pcre_globals.unmatched_null_pair);
                    current_block_11 = 7815301370352969686;
                }
            } else {
                current_block_11 = 7815301370352969686;
            }
            match current_block_11 {
                7815301370352969686 => {
                    let mut _z1: *mut zval = &raw mut match_pair;
                    let mut _z2: *const zval = &raw mut pcre_globals.unmatched_null_pair;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc).gc);
                    }
                }
                _ => {}
            }
        } else {
            let mut current_block_25: u64;
            if zval_get_type(&raw mut pcre_globals.unmatched_empty_pair) as ::core::ffi::c_int
                == IS_UNDEF
            {
                if (executor_globals.flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    init_unmatched_empty_pair(&raw mut match_pair);
                    current_block_25 = 18153031941552419006;
                } else {
                    init_unmatched_empty_pair(&raw mut pcre_globals.unmatched_empty_pair);
                    current_block_25 = 13472856163611868459;
                }
            } else {
                current_block_25 = 13472856163611868459;
            }
            match current_block_25 {
                13472856163611868459 => {
                    let mut _z1_0: *mut zval = &raw mut match_pair;
                    let mut _z2_0: *const zval = &raw mut pcre_globals.unmatched_empty_pair;
                    let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                    let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                    (*_z1_0).value.counted = _gc_0;
                    (*_z1_0).u1.type_info = _t_0;
                    if php_zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc_0).gc);
                    }
                }
                _ => {}
            }
        }
    } else {
        let mut val1: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut val2: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        populate_match_value_str(&raw mut val1, subject, start_offset, end_offset);
        let mut __z: *mut zval = &raw mut val2;
        (*__z).value.lval = start_offset as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        let mut __arr: *mut zend_array =
            zend_new_pair(&raw mut val1, &raw mut val2) as *mut zend_array;
        let mut __z_0: *mut zval = &raw mut match_pair;
        (*__z_0).value.arr = __arr as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
    }
    if php_zend_type_core::ptr_is_present(name.is_null()) {
        add_named(
            result,
            name,
            &raw mut match_pair,
            start_offset == PCRE2_UNSET,
        );
    }
    zend_hash_next_index_insert_new(result, &raw mut match_pair);
}
unsafe extern "C" fn populate_subpat_array(
    mut subpats_ht: *mut HashTable,
    mut subject: *const ::core::ffi::c_char,
    mut offsets: *mut size_t,
    mut subpat_names: *mut *mut zend_string,
    mut num_subpats: uint32_t,
    mut count: ::core::ffi::c_int,
    mark: PCRE2_SPTR8,
    mut flags: zend_long,
) -> zend_result {
    let mut offset_capture: zend_long = flags & PREG_OFFSET_CAPTURE as zend_long;
    let mut unmatched_as_null: zend_long = flags & PREG_UNMATCHED_AS_NULL as zend_long;
    let mut val: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut i: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_present(subpat_names.is_null()) {
        if php_zend_type_core::value_is_nonzero(offset_capture) {
            i = 0 as ::core::ffi::c_int;
            while i < count {
                add_offset_pair(
                    subpats_ht,
                    subject,
                    *offsets.offset((2 as ::core::ffi::c_int * i) as isize),
                    *offsets
                        .offset((2 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int) as isize),
                    *subpat_names.offset(i as isize),
                    unmatched_as_null,
                );
                if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                    != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return FAILURE;
                }
                i += 1;
            }
            if php_zend_type_core::value_is_nonzero(unmatched_as_null) {
                i = count;
                while (i as uint32_t) < num_subpats {
                    add_offset_pair(
                        subpats_ht,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        PCRE2_UNSET,
                        PCRE2_UNSET,
                        *subpat_names.offset(i as isize),
                        1 as zend_long,
                    );
                    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        return FAILURE;
                    }
                    i += 1;
                }
            }
        } else {
            i = 0 as ::core::ffi::c_int;
            while i < count {
                populate_match_value(
                    &raw mut val,
                    subject,
                    *offsets.offset((2 as ::core::ffi::c_int * i) as isize),
                    *offsets
                        .offset((2 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int) as isize),
                    php_zend_type_core::value_is_nonzero(unmatched_as_null),
                );
                if !(*subpat_names.offset(i as isize)).is_null() {
                    add_named(
                        subpats_ht,
                        *subpat_names.offset(i as isize),
                        &raw mut val,
                        *offsets.offset((2 as ::core::ffi::c_int * i) as isize) == PCRE2_UNSET,
                    );
                }
                zend_hash_next_index_insert_new(subpats_ht, &raw mut val);
                if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                    != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return FAILURE;
                }
                i += 1;
            }
            if php_zend_type_core::value_is_nonzero(unmatched_as_null) {
                i = count;
                while (i as uint32_t) < num_subpats {
                    val.u1.type_info = IS_NULL as uint32_t;
                    if !(*subpat_names.offset(i as isize)).is_null() {
                        zend_hash_add(
                            subpats_ht,
                            *subpat_names.offset(i as isize) as *mut zend_string,
                            &raw mut val,
                        );
                    }
                    zend_hash_next_index_insert_new(subpats_ht, &raw mut val);
                    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        return FAILURE;
                    }
                    i += 1;
                }
            }
        }
    } else if php_zend_type_core::value_is_nonzero(offset_capture) {
        i = 0 as ::core::ffi::c_int;
        while i < count {
            add_offset_pair(
                subpats_ht,
                subject,
                *offsets.offset((2 as ::core::ffi::c_int * i) as isize),
                *offsets.offset((2 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int) as isize),
                ::core::ptr::null_mut::<zend_string>(),
                unmatched_as_null,
            );
            if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return FAILURE;
            }
            i += 1;
        }
        if php_zend_type_core::value_is_nonzero(unmatched_as_null) {
            i = count;
            while (i as uint32_t) < num_subpats {
                add_offset_pair(
                    subpats_ht,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    PCRE2_UNSET,
                    PCRE2_UNSET,
                    ::core::ptr::null_mut::<zend_string>(),
                    1 as zend_long,
                );
                if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                    != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return FAILURE;
                }
                i += 1;
            }
        }
    } else {
        i = 0 as ::core::ffi::c_int;
        while i < count {
            populate_match_value(
                &raw mut val,
                subject,
                *offsets.offset((2 as ::core::ffi::c_int * i) as isize),
                *offsets.offset((2 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int) as isize),
                php_zend_type_core::value_is_nonzero(unmatched_as_null),
            );
            zend_hash_next_index_insert_new(subpats_ht, &raw mut val);
            if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return FAILURE;
            }
            i += 1;
        }
        if php_zend_type_core::value_is_nonzero(unmatched_as_null) {
            val.u1.type_info = IS_NULL as uint32_t;
            i = count;
            while (i as uint32_t) < num_subpats {
                zend_hash_next_index_insert_new(subpats_ht, &raw mut val);
                if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                    != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return FAILURE;
                }
                i += 1;
            }
        }
    }
    if php_zend_type_core::ptr_is_present(mark.is_null()) {
        let mut _s: *const ::core::ffi::c_char = mark as *mut ::core::ffi::c_char;
        let mut __z: *mut zval = &raw mut val;
        let mut __s: *mut zend_string =
            zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        zend_hash_str_add_new(
            subpats_ht,
            b"MARK\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            &raw mut val,
        );
    }
    return (if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        FAILURE as ::core::ffi::c_int
    } else {
        SUCCESS as ::core::ffi::c_int
    }) as zend_result;
}
unsafe extern "C" fn php_do_pcre_match(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut global: bool,
) {
    let mut regex: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut subject: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut pce: *mut pcre_cache_entry = ::core::ptr::null_mut::<pcre_cache_entry>();
    let mut subpats: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut flags: zend_long = 0 as zend_long;
    let mut start_offset: zend_long = 0 as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 5 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_157: u64;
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
                current_block_157 = 12265727859147633668;
            } else {
                current_block_157 = 15089075282327824602;
            }
        } else {
            current_block_157 = 15089075282327824602;
        }
        match current_block_157 {
            12265727859147633668 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut regex, 0 as ::core::ffi::c_int != 0, _i)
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
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_157 = 12265727859147633668;
                        } else {
                            current_block_157 = 1423531122933789233;
                        }
                    } else {
                        current_block_157 = 1423531122933789233;
                    }
                    match current_block_157 {
                        12265727859147633668 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut subject,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_157 = 12265727859147633668;
                                    } else {
                                        current_block_157 = 851619935621435220;
                                    }
                                } else {
                                    current_block_157 = 851619935621435220;
                                }
                                match current_block_157 {
                                    12265727859147633668 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        zend_parse_arg_zval_deref(
                                            _arg,
                                            &raw mut subpats,
                                            0 as ::core::ffi::c_int != 0,
                                        );
                                        _i = _i.wrapping_add(1);
                                        if _optional {
                                            if (_i > _num_args) as ::core::ffi::c_int
                                                as ::core::ffi::c_long
                                                != 0
                                            {
                                                current_block_157 = 12265727859147633668;
                                            } else {
                                                current_block_157 = 14851765859726653900;
                                            }
                                        } else {
                                            current_block_157 = 14851765859726653900;
                                        }
                                        match current_block_157 {
                                            12265727859147633668 => {}
                                            _ => {
                                                _real_arg = _real_arg.offset(1);
                                                _arg = _real_arg;
                                                if !zend_parse_arg_long(
                                                    _arg,
                                                    &raw mut flags,
                                                    &raw mut _dummy,
                                                    0 as ::core::ffi::c_int != 0,
                                                    _i,
                                                )
                                                    as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    _expected_type =
                                                        (if 0 as ::core::ffi::c_int != 0 {
                                                            Z_EXPECTED_LONG_OR_NULL
                                                                as ::core::ffi::c_int
                                                        } else {
                                                            Z_EXPECTED_LONG as ::core::ffi::c_int
                                                        })
                                                            as zend_expected_type;
                                                    _error_code = ZPP_ERROR_WRONG_ARG;
                                                } else {
                                                    _i = _i.wrapping_add(1);
                                                    if _optional {
                                                        if (_i > _num_args) as ::core::ffi::c_int
                                                            as ::core::ffi::c_long
                                                            != 0
                                                        {
                                                            current_block_157 =
                                                                12265727859147633668;
                                                        } else {
                                                            current_block_157 =
                                                                15390340004388940261;
                                                        }
                                                    } else {
                                                        current_block_157 = 15390340004388940261;
                                                    }
                                                    match current_block_157 {
                                                        12265727859147633668 => {}
                                                        _ => {
                                                            _real_arg = _real_arg.offset(1);
                                                            _arg = _real_arg;
                                                            if !zend_parse_arg_long(
                                                                _arg,
                                                                &raw mut start_offset,
                                                                &raw mut _dummy,
                                                                0 as ::core::ffi::c_int != 0,
                                                                _i,
                                                            )
                                                                as ::core::ffi::c_int
                                                                as ::core::ffi::c_long
                                                                != 0
                                                            {
                                                                _expected_type = (if 0
                                                                    as ::core::ffi::c_int
                                                                    != 0
                                                                {
                                                                    Z_EXPECTED_LONG_OR_NULL
                                                                        as ::core::ffi::c_int
                                                                } else {
                                                                    Z_EXPECTED_LONG
                                                                        as ::core::ffi::c_int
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
                                }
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
    pce = pcre_get_compiled_regex_cache(regex);
    if php_zend_type_core::ptr_is_absent(pce.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if start_offset == ZEND_LONG_MIN as zend_long {
        zend_argument_value_error(
            5 as uint32_t,
            b"must be greater than %ld\0" as *const u8 as *const ::core::ffi::c_char,
            ZEND_LONG_MIN,
        );
        return;
    }
    (*pce).refcount = (*pce).refcount.wrapping_add(1);
    php_pcre_match_impl(
        pce,
        subject,
        return_value,
        subpats,
        global,
        flags,
        start_offset as zend_off_t,
    );
    (*pce).refcount = (*pce).refcount.wrapping_sub(1);
}
#[inline(always)]
unsafe extern "C" fn is_known_valid_utf8(
    mut subject_str: *mut zend_string,
    mut start_offset: size_t,
) -> bool {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*subject_str).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if start_offset == (*subject_str).len {
        return 1 as ::core::ffi::c_int != 0;
    }
    return *(&raw mut (*subject_str).val as *mut ::core::ffi::c_char).offset(start_offset as isize)
        as ::core::ffi::c_int
        & 0xc0 as ::core::ffi::c_int
        != 0x80 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_pcre_match_impl(
    mut pce: *mut pcre_cache_entry,
    mut subject_str: *mut zend_string,
    mut return_value: *mut zval,
    mut subpats: *mut zval,
    mut global: bool,
    mut flags: zend_long,
    mut start_offset: zend_off_t,
) {
    let mut current_block: u64;
    let mut result_set: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut match_sets: *mut *mut HashTable = ::core::ptr::null_mut::<*mut HashTable>();
    let mut options: uint32_t = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut num_subpats: uint32_t = 0;
    let mut matched: ::core::ffi::c_int = 0;
    let mut subpat_names: *mut *mut zend_string = ::core::ptr::null_mut::<*mut zend_string>();
    let mut i: size_t = 0;
    let mut subpats_order: uint32_t = 0;
    let mut offset_capture: uint32_t = 0;
    let mut unmatched_as_null: zend_long = 0;
    let mut mark: PCRE2_SPTR8 = ::core::ptr::null::<PCRE2_UCHAR8>();
    let mut marks: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut match_data: *mut pcre2_match_data_8 = ::core::ptr::null_mut::<pcre2_match_data_8>();
    let mut start_offset2: size_t = 0;
    let mut orig_start_offset: size_t = 0;
    let mut old_mdata_used: bool = false;
    let mut subject: *mut ::core::ffi::c_char =
        &raw mut (*subject_str).val as *mut ::core::ffi::c_char;
    let mut subject_len: size_t = (*subject_str).len;
    if php_zend_type_core::ptr_is_present(subpats.is_null()) {
        subpats = zend_try_array_init(subpats);
        if php_zend_type_core::ptr_is_absent(subpats.is_null()) {
            return;
        }
    }
    subpats_order = (if php_zend_type_core::value_is_nonzero(global as ::core::ffi::c_int) {
        PREG_PATTERN_ORDER
    } else {
        0 as ::core::ffi::c_int
    }) as uint32_t;
    if php_zend_type_core::value_is_nonzero(flags) {
        offset_capture = (flags & PREG_OFFSET_CAPTURE as zend_long) as uint32_t;
        unmatched_as_null = flags & PREG_UNMATCHED_AS_NULL as zend_long;
        if flags & 0xff as zend_long != 0 {
            subpats_order = (flags & 0xff as zend_long) as uint32_t;
            if php_zend_type_core::value_is_nonzero(global as ::core::ffi::c_int)
                && (subpats_order < PREG_PATTERN_ORDER as uint32_t
                    || subpats_order > PREG_SET_ORDER as uint32_t)
                || !global && php_zend_type_core::value_is_nonzero(subpats_order)
            {
                zend_argument_value_error(
                    4 as uint32_t,
                    b"must be a PREG_* constant\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
        }
    } else {
        offset_capture = 0 as uint32_t;
        unmatched_as_null = 0 as zend_long;
    }
    if php_zend_type_core::value_is_negative(start_offset) {
        if -start_offset as size_t <= subject_len {
            start_offset2 = subject_len.wrapping_add(start_offset as size_t);
        } else {
            start_offset2 = 0 as size_t;
        }
    } else {
        start_offset2 = start_offset as size_t;
    }
    if start_offset2 > subject_len {
        pcre_handle_exec_error(PCRE2_ERROR_BADOFFSET);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    num_subpats = (*pce).capture_count.wrapping_add(1 as uint32_t);
    subpat_names = ::core::ptr::null_mut::<*mut zend_string>();
    if php_zend_type_core::ptr_is_present(subpats.is_null()) && php_zend_type_core::value_is_positive((*pce).name_count) {
        subpat_names = ensure_subpats_table((*pce).name_count, pce);
        if php_zend_type_core::ptr_is_absent(subpat_names.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    }
    matched = 0 as ::core::ffi::c_int;
    pcre_globals.error_code = PHP_PCRE_NO_ERROR;
    old_mdata_used = mdata_used;
    if !old_mdata_used && num_subpats <= PHP_PCRE_PREALLOC_MDATA_SIZE as uint32_t {
        mdata_used = true_0 != 0;
        match_data = mdata;
    } else {
        match_data = php_pcre2_match_data_create_from_pattern((*pce).re, pcre_globals.gctx_zmm);
        if php_zend_type_core::ptr_is_absent(match_data.is_null()) {
            pcre_globals.error_code = PHP_PCRE_INTERNAL_ERROR;
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    }
    if php_zend_type_core::value_is_nonzero(global as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present(subpats.is_null())
        && subpats_order == PREG_PATTERN_ORDER as uint32_t
    {
        match_sets = _safe_emalloc(
            num_subpats as size_t,
            ::core::mem::size_of::<*mut HashTable>() as size_t,
            0 as size_t,
        ) as *mut *mut HashTable;
        i = 0 as size_t;
        while i < num_subpats as size_t {
            let ref mut fresh21 = *match_sets.offset(i as isize);
            *fresh21 = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= HT_MIN_SIZE as uint32_t {
                    _zend_new_array_0()
                } else {
                    _zend_new_array(0 as uint32_t)
                }
            } else {
                _zend_new_array(0 as uint32_t)
            };
            i = i.wrapping_add(1);
        }
    }
    let offsets: *mut size_t = php_pcre2_get_ovector_pointer(match_data) as *mut size_t;
    orig_start_offset = start_offset2;
    options = (if php_zend_type_core::flags_any_set((*pce).compile_options, PCRE2_UTF as uint32_t)
        && !is_known_valid_utf8(subject_str, orig_start_offset)
    {
        0 as ::core::ffi::c_uint
    } else {
        PCRE2_NO_UTF_CHECK
    }) as uint32_t;
    if php_zend_type_core::flags_any_set((*pce).preg_options, PREG_JIT as uint32_t) && php_zend_type_core::value_is_nonzero(options) {
        count = php_pcre2_jit_match(
            (*pce).re,
            subject as PCRE2_SPTR8,
            subject_len,
            start_offset2,
            PCRE2_NO_UTF_CHECK as uint32_t,
            match_data,
            mctx,
        );
    } else {
        count = php_pcre2_match(
            (*pce).re,
            subject as PCRE2_SPTR8,
            subject_len,
            start_offset2,
            options,
            match_data,
            mctx,
        );
    }
    's_384: loop {
        if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            current_block = 9222318796790462976;
            break;
        }
        if count >= 0 as ::core::ffi::c_int {
            if (count == 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_NOTICE,
                    b"Matched, but too many substrings\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                count = num_subpats as ::core::ffi::c_int;
            }
            loop {
                matched += 1;
                if php_zend_type_core::ptr_is_present(subpats.is_null()) {
                    if (*offsets.offset(1 as ::core::ffi::c_int as isize)
                        < *offsets.offset(0 as ::core::ffi::c_int as isize))
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        if php_zend_type_core::ptr_is_present(match_sets.is_null()) {
                            i = 0 as size_t;
                            while i < num_subpats as size_t {
                                zend_array_destroy(*match_sets.offset(i as isize));
                                i = i.wrapping_add(1);
                            }
                            _efree(match_sets as *mut ::core::ffi::c_void);
                        }
                        if php_zend_type_core::ptr_is_present(marks.is_null()) {
                            zend_array_destroy(marks);
                        }
                        if match_data != mdata {
                            php_pcre2_match_data_free(match_data);
                        }
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Get subpatterns list failed\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        return;
                    }
                    if global {
                        if subpats_order == PREG_PATTERN_ORDER as uint32_t {
                            if php_zend_type_core::value_is_nonzero(offset_capture) {
                                i = 0 as size_t;
                                while i < count as size_t {
                                    add_offset_pair(
                                        *match_sets.offset(i as isize),
                                        subject,
                                        *offsets.offset((2 as size_t).wrapping_mul(i) as isize),
                                        *offsets.offset(
                                            (2 as size_t).wrapping_mul(i).wrapping_add(1 as size_t)
                                                as isize,
                                        ),
                                        ::core::ptr::null_mut::<zend_string>(),
                                        unmatched_as_null,
                                    );
                                    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                                        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                                            as ::core::ffi::c_uint)
                                        as ::core::ffi::c_int
                                        as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block = 9222318796790462976;
                                        break 's_384;
                                    }
                                    i = i.wrapping_add(1);
                                }
                            } else {
                                i = 0 as size_t;
                                while i < count as size_t {
                                    let mut val: zval = _zval_struct {
                                        value: _zend_value { lval: 0 },
                                        u1: C2RustUnnamed_0 { type_info: 0 },
                                        u2: C2RustUnnamed { next: 0 },
                                    };
                                    populate_match_value(
                                        &raw mut val,
                                        subject,
                                        *offsets.offset((2 as size_t).wrapping_mul(i) as isize),
                                        *offsets.offset(
                                            (2 as size_t).wrapping_mul(i).wrapping_add(1 as size_t)
                                                as isize,
                                        ),
                                        php_zend_type_core::value_is_nonzero(unmatched_as_null),
                                    );
                                    zend_hash_next_index_insert_new(
                                        *match_sets.offset(i as isize),
                                        &raw mut val,
                                    );
                                    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                                        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                                            as ::core::ffi::c_uint)
                                        as ::core::ffi::c_int
                                        as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block = 9222318796790462976;
                                        break 's_384;
                                    }
                                    i = i.wrapping_add(1);
                                }
                            }
                            mark = php_pcre2_get_mark(match_data);
                            if php_zend_type_core::ptr_is_present(mark.is_null()) {
                                if php_zend_type_core::ptr_is_absent(marks.is_null()) {
                                    marks = if 0 != 0 {
                                        if 0 as ::core::ffi::c_int as uint32_t
                                            <= HT_MIN_SIZE as uint32_t
                                        {
                                            _zend_new_array_0()
                                        } else {
                                            _zend_new_array(0 as uint32_t)
                                        }
                                    } else {
                                        _zend_new_array(0 as uint32_t)
                                    };
                                }
                                let mut tmp: zval = _zval_struct {
                                    value: _zend_value { lval: 0 },
                                    u1: C2RustUnnamed_0 { type_info: 0 },
                                    u2: C2RustUnnamed { next: 0 },
                                };
                                let mut _s: *const ::core::ffi::c_char =
                                    mark as *mut ::core::ffi::c_char;
                                let mut __z: *mut zval = &raw mut tmp;
                                let mut __s: *mut zend_string =
                                    zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0)
                                        as *mut zend_string;
                                (*__z).value.str_0 = __s as *mut zend_string;
                                (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                                zend_hash_index_add_new(
                                    marks,
                                    (matched - 1 as ::core::ffi::c_int) as zend_ulong,
                                    &raw mut tmp,
                                );
                            }
                            if (count as uint32_t) < num_subpats {
                                let mut i_0: ::core::ffi::c_int = count;
                                while (i_0 as uint32_t) < num_subpats {
                                    if php_zend_type_core::value_is_nonzero(offset_capture) {
                                        add_offset_pair(
                                            *match_sets.offset(i_0 as isize),
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                            PCRE2_UNSET,
                                            PCRE2_UNSET,
                                            ::core::ptr::null_mut::<zend_string>(),
                                            unmatched_as_null,
                                        );
                                    } else if php_zend_type_core::value_is_nonzero(unmatched_as_null) {
                                        let mut tmp_0: zval = _zval_struct {
                                            value: _zend_value { lval: 0 },
                                            u1: C2RustUnnamed_0 { type_info: 0 },
                                            u2: C2RustUnnamed { next: 0 },
                                        };
                                        tmp_0.u1.type_info = IS_NULL as uint32_t;
                                        zend_hash_next_index_insert_new(
                                            *match_sets.offset(i_0 as isize),
                                            &raw mut tmp_0,
                                        );
                                    } else {
                                        let mut tmp_1: zval = _zval_struct {
                                            value: _zend_value { lval: 0 },
                                            u1: C2RustUnnamed_0 { type_info: 0 },
                                            u2: C2RustUnnamed { next: 0 },
                                        };
                                        let mut __z_0: *mut zval = &raw mut tmp_1;
                                        let mut __s_0: *mut zend_string =
                                            zend_empty_string as *mut zend_string;
                                        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                                        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                                        zend_hash_next_index_insert_new(
                                            *match_sets.offset(i_0 as isize),
                                            &raw mut tmp_1,
                                        );
                                    }
                                    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                                        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                                            as ::core::ffi::c_uint)
                                        as ::core::ffi::c_int
                                        as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block = 9222318796790462976;
                                        break 's_384;
                                    }
                                    i_0 += 1;
                                }
                            }
                        } else {
                            mark = php_pcre2_get_mark(match_data);
                            let mut __arr: *mut zend_array = if 0 != 0 {
                                if (count
                                    + (if php_zend_type_core::ptr_is_present(mark.is_null()) {
                                        1 as ::core::ffi::c_int
                                    } else {
                                        0 as ::core::ffi::c_int
                                    })) as uint32_t
                                    <= 8 as uint32_t
                                {
                                    _zend_new_array_0() as *mut zend_array
                                } else {
                                    _zend_new_array(
                                        (count
                                            + (if php_zend_type_core::ptr_is_present(mark.is_null()) {
                                                1 as ::core::ffi::c_int
                                            } else {
                                                0 as ::core::ffi::c_int
                                            })) as uint32_t,
                                    ) as *mut zend_array
                                }
                            } else {
                                _zend_new_array(
                                    (count
                                        + (if php_zend_type_core::ptr_is_present(mark.is_null()) {
                                            1 as ::core::ffi::c_int
                                        } else {
                                            0 as ::core::ffi::c_int
                                        })) as uint32_t,
                                ) as *mut zend_array
                            };
                            let mut __z_1: *mut zval = &raw mut result_set;
                            (*__z_1).value.arr = __arr as *mut zend_array;
                            (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
                            let mut result: zend_result = populate_subpat_array(
                                result_set.value.arr as *mut HashTable,
                                subject,
                                offsets,
                                subpat_names,
                                num_subpats,
                                count,
                                mark,
                                flags,
                            );
                            if (result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                zval_ptr_dtor(&raw mut result_set);
                                current_block = 9222318796790462976;
                                break 's_384;
                            } else {
                                zend_hash_next_index_insert_new(
                                    (*subpats).value.arr as *mut HashTable,
                                    &raw mut result_set,
                                );
                            }
                        }
                    } else {
                        mark = php_pcre2_get_mark(match_data);
                        let mut result_0: zend_result = populate_subpat_array(
                            (*subpats).value.arr as *mut HashTable,
                            subject,
                            offsets,
                            subpat_names,
                            num_subpats,
                            count,
                            mark,
                            flags,
                        );
                        if (result_0 as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block = 9222318796790462976;
                            break 's_384;
                        } else {
                            current_block = 11844752514624976770;
                            break 's_384;
                        }
                    }
                }
                start_offset2 = *offsets.offset(1 as ::core::ffi::c_int as isize);
                if !(start_offset2 == *offsets.offset(0 as ::core::ffi::c_int as isize)) {
                    current_block = 6692429041597365501;
                    break;
                }
                count = php_pcre2_match(
                    (*pce).re,
                    subject as PCRE2_SPTR8,
                    subject_len,
                    start_offset2,
                    PCRE2_NO_UTF_CHECK as uint32_t
                        | PCRE2_NOTEMPTY_ATSTART as uint32_t
                        | PCRE2_ANCHORED as uint32_t,
                    match_data,
                    mctx,
                );
                if count >= 0 as ::core::ffi::c_int {
                    if !global {
                        current_block = 11844752514624976770;
                        break 's_384;
                    }
                } else if count == PCRE2_ERROR_NOMATCH {
                    current_block = 13876735945283890807;
                    break;
                } else {
                    current_block = 6459005658170581998;
                    break;
                }
            }
            match current_block {
                6459005658170581998 => {}
                _ => {
                    match current_block {
                        13876735945283890807 => {
                            if !(start_offset2 < subject_len) {
                                current_block = 11844752514624976770;
                                break;
                            }
                            let mut unit_len: size_t =
                                calculate_unit_length(pce, subject.offset(start_offset2 as isize));
                            start_offset2 = start_offset2.wrapping_add(unit_len);
                        }
                        _ => {}
                    }
                    if !global {
                        current_block = 11844752514624976770;
                        break;
                    }
                    if php_zend_type_core::flags_any_set((*pce).preg_options, PREG_JIT as uint32_t) {
                        if start_offset2 > subject_len {
                            pcre_handle_exec_error(PCRE2_ERROR_BADOFFSET);
                            current_block = 11844752514624976770;
                            break;
                        } else {
                            count = php_pcre2_jit_match(
                                (*pce).re,
                                subject as PCRE2_SPTR8,
                                subject_len,
                                start_offset2,
                                PCRE2_NO_UTF_CHECK as uint32_t,
                                match_data,
                                mctx,
                            );
                            continue;
                        }
                    } else {
                        count = php_pcre2_match(
                            (*pce).re,
                            subject as PCRE2_SPTR8,
                            subject_len,
                            start_offset2,
                            PCRE2_NO_UTF_CHECK as uint32_t,
                            match_data,
                            mctx,
                        );
                        continue;
                    }
                }
            }
        } else if count == PCRE2_ERROR_NOMATCH {
            current_block = 11844752514624976770;
            break;
        }
        pcre_handle_exec_error(count);
        current_block = 11844752514624976770;
        break;
    }
    match current_block {
        9222318796790462976 => {
            if match_data != mdata {
                php_pcre2_match_data_free(match_data);
            }
            if php_zend_type_core::ptr_is_present(match_sets.is_null()) {
                i = 0 as size_t;
                while i < num_subpats as size_t {
                    zend_array_destroy(*match_sets.offset(i as isize));
                    i = i.wrapping_add(1);
                }
                _efree(match_sets as *mut ::core::ffi::c_void);
            }
            if php_zend_type_core::ptr_is_present(marks.is_null()) {
                zend_array_destroy(marks);
            }
            if php_zend_type_core::ptr_is_present(subpats.is_null()) {
                zend_hash_clean((*subpats).value.arr as *mut HashTable);
            }
            return;
        }
        _ => {
            if match_data != mdata {
                php_pcre2_match_data_free(match_data);
            }
            mdata_used = old_mdata_used;
            if php_zend_type_core::ptr_is_present(match_sets.is_null()) {
                if php_zend_type_core::ptr_is_present(subpat_names.is_null()) {
                    i = 0 as size_t;
                    while i < num_subpats as size_t {
                        let mut wrapper: zval = _zval_struct {
                            value: _zend_value { lval: 0 },
                            u1: C2RustUnnamed_0 { type_info: 0 },
                            u2: C2RustUnnamed { next: 0 },
                        };
                        let mut __arr_0: *mut zend_array =
                            *match_sets.offset(i as isize) as *mut zend_array;
                        let mut __z_2: *mut zval = &raw mut wrapper;
                        (*__z_2).value.arr = __arr_0 as *mut zend_array;
                        (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
                        if !(*subpat_names.offset(i as isize)).is_null() {
                            zend_hash_update(
                                (*subpats).value.arr as *mut HashTable,
                                *subpat_names.offset(i as isize) as *mut zend_string,
                                &raw mut wrapper,
                            );
                            zend_gc_addref(&raw mut (**match_sets.offset(i as isize)).gc);
                        }
                        zend_hash_next_index_insert_new(
                            (*subpats).value.arr as *mut HashTable,
                            &raw mut wrapper,
                        );
                        i = i.wrapping_add(1);
                    }
                } else {
                    i = 0 as size_t;
                    while i < num_subpats as size_t {
                        let mut wrapper_0: zval = _zval_struct {
                            value: _zend_value { lval: 0 },
                            u1: C2RustUnnamed_0 { type_info: 0 },
                            u2: C2RustUnnamed { next: 0 },
                        };
                        let mut __arr_1: *mut zend_array =
                            *match_sets.offset(i as isize) as *mut zend_array;
                        let mut __z_3: *mut zval = &raw mut wrapper_0;
                        (*__z_3).value.arr = __arr_1 as *mut zend_array;
                        (*__z_3).u1.type_info = IS_ARRAY_EX as uint32_t;
                        zend_hash_next_index_insert_new(
                            (*subpats).value.arr as *mut HashTable,
                            &raw mut wrapper_0,
                        );
                        i = i.wrapping_add(1);
                    }
                }
                _efree(match_sets as *mut ::core::ffi::c_void);
                if php_zend_type_core::ptr_is_present(marks.is_null()) {
                    let mut tmp_2: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut __arr_2: *mut zend_array = marks as *mut zend_array;
                    let mut __z_4: *mut zval = &raw mut tmp_2;
                    (*__z_4).value.arr = __arr_2 as *mut zend_array;
                    (*__z_4).u1.type_info = IS_ARRAY_EX as uint32_t;
                    zend_hash_str_update(
                        (*subpats).value.arr as *mut HashTable,
                        b"MARK\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        &raw mut tmp_2,
                    );
                }
            }
            if pcre_globals.error_code as ::core::ffi::c_uint
                == PHP_PCRE_NO_ERROR as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if php_zend_type_core::flags_any_set((*pce).compile_options, PCRE2_UTF as uint32_t)
                    && php_zend_type_core::flags_are_clear(zval_gc_flags((*subject_str).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                    && php_zend_type_core::value_is_zero(orig_start_offset)
                {
                    (*subject_str).gc.u.type_info |=
                        (((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                }
                let mut __z_5: *mut zval = return_value;
                (*__z_5).value.lval = matched as zend_long;
                (*__z_5).u1.type_info = IS_LONG as uint32_t;
            } else {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
            }
            return;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_preg_match(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_do_pcre_match(execute_data, return_value, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zflf_preg_match_2(
    mut return_value: *mut zval,
    mut arg1: *mut zval,
    mut arg2: *mut zval,
) {
    let mut pce: *mut pcre_cache_entry = ::core::ptr::null_mut::<pcre_cache_entry>();
    let mut current_block: u64;
    let mut regex_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut subject_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut regex: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut subject: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zval_get_type(arg1) as ::core::ffi::c_int == IS_STRING {
        regex = (*arg1).value.str_0 as *mut zend_string;
        current_block = 1054647088692577877;
    } else {
        let mut _z1: *mut zval = &raw mut regex_tmp;
        let mut _z2: *const zval = arg1;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        arg1 = &raw mut regex_tmp;
        if !zend_parse_arg_str_ex(
            arg1,
            &raw mut regex,
            false_0 != 0,
            1 as uint32_t,
            true_0 != 0,
        ) {
            zend_wrong_parameter_type_error(1 as uint32_t, Z_EXPECTED_STRING, arg1);
            current_block = 17035933629268290404;
        } else {
            current_block = 1054647088692577877;
        }
    }
    match current_block {
        1054647088692577877 => {
            if zval_get_type(arg2) as ::core::ffi::c_int == IS_STRING {
                subject = (*arg2).value.str_0 as *mut zend_string;
                current_block = 17281240262373992796;
            } else {
                let mut _z1_0: *mut zval = &raw mut subject_tmp;
                let mut _z2_0: *const zval = arg2;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if php_zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc_0).gc);
                }
                arg2 = &raw mut subject_tmp;
                if !zend_parse_arg_str_ex(
                    arg2,
                    &raw mut subject,
                    false_0 != 0,
                    2 as uint32_t,
                    true_0 != 0,
                ) {
                    zend_wrong_parameter_type_error(2 as uint32_t, Z_EXPECTED_STRING, arg2);
                    current_block = 17035933629268290404;
                } else {
                    current_block = 17281240262373992796;
                }
            }
            match current_block {
                17035933629268290404 => {}
                _ => {
                    pce = ::core::ptr::null_mut::<pcre_cache_entry>();
                    pce = pcre_get_compiled_regex_cache(regex);
                    if php_zend_type_core::ptr_is_absent(pce.is_null()) {
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    } else {
                        (*pce).refcount = (*pce).refcount.wrapping_add(1);
                        php_pcre_match_impl(
                            pce,
                            subject,
                            return_value,
                            ::core::ptr::null_mut::<zval>(),
                            false_0 != 0,
                            0 as zend_long,
                            0 as zend_off_t,
                        );
                        (*pce).refcount = (*pce).refcount.wrapping_sub(1);
                    }
                }
            }
        }
        _ => {}
    }
    if (arg1 == &raw mut regex_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg1 as *mut zval);
    }
    if (arg2 == &raw mut subject_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg2 as *mut zval);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_preg_match_all(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_do_pcre_match(execute_data, return_value, true_0 != 0);
}
unsafe extern "C" fn preg_get_backref(
    mut str: *mut *mut ::core::ffi::c_char,
    mut backref: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut in_brace: ::core::ffi::c_char = 0 as ::core::ffi::c_char;
    let mut walk: *mut ::core::ffi::c_char = *str;
    if *walk.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return 0 as ::core::ffi::c_int;
    }
    if *walk as ::core::ffi::c_int == '$' as i32
        && *walk.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '{' as i32
    {
        in_brace = 1 as ::core::ffi::c_char;
        walk = walk.offset(1);
    }
    walk = walk.offset(1);
    if *walk as ::core::ffi::c_int >= '0' as i32 && *walk as ::core::ffi::c_int <= '9' as i32 {
        *backref = *walk as ::core::ffi::c_int - '0' as i32;
        walk = walk.offset(1);
    } else {
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(*walk as ::core::ffi::c_int)
        && *walk as ::core::ffi::c_int >= '0' as i32
        && *walk as ::core::ffi::c_int <= '9' as i32
    {
        *backref = *backref * 10 as ::core::ffi::c_int + *walk as ::core::ffi::c_int - '0' as i32;
        walk = walk.offset(1);
    }
    if php_zend_type_core::value_is_nonzero(in_brace) {
        if *walk as ::core::ffi::c_int != '}' as i32 {
            return 0 as ::core::ffi::c_int;
        } else {
            walk = walk.offset(1);
        }
    }
    *str = walk;
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn preg_do_repl_func(
    mut fci: *mut zend_fcall_info,
    mut fcc: *mut zend_fcall_info_cache,
    mut subject: *const ::core::ffi::c_char,
    mut offsets: *mut size_t,
    mut subpat_names: *mut *mut zend_string,
    mut num_subpats: uint32_t,
    mut count: ::core::ffi::c_int,
    mark: PCRE2_SPTR8,
    mut flags: zend_long,
) -> *mut zend_string {
    let mut result_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut arg: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __arr: *mut zend_array = if 0 != 0 {
        if (count
            + (if php_zend_type_core::ptr_is_present(mark.is_null()) {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            })) as uint32_t
            <= 8 as uint32_t
        {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(
                (count
                    + (if php_zend_type_core::ptr_is_present(mark.is_null()) {
                        1 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            ) as *mut zend_array
        }
    } else {
        _zend_new_array(
            (count
                + (if php_zend_type_core::ptr_is_present(mark.is_null()) {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        ) as *mut zend_array
    };
    let mut __z: *mut zval = &raw mut arg;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    let mut result: zend_result = populate_subpat_array(
        arg.value.arr as *mut HashTable,
        subject,
        offsets,
        subpat_names,
        num_subpats,
        count,
        mark,
        flags,
    );
    if (result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zval_ptr_dtor(&raw mut arg);
        return ::core::ptr::null_mut::<zend_string>();
    }
    (*fci).retval = &raw mut retval;
    (*fci).param_count = 1 as uint32_t;
    (*fci).params = &raw mut arg;
    zend_call_function(fci, fcc);
    zval_ptr_dtor(&raw mut arg);
    if (zval_get_type(&raw mut retval) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return retval.value.str_0 as *mut zend_string;
    } else if (php_zend_type_core::value_is_nonzero(zval_get_type(&raw mut retval) as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        result_str = zval_try_get_string_func(&raw mut retval);
    }
    zval_ptr_dtor(&raw mut retval);
    return result_str;
}
#[no_mangle]
pub unsafe extern "C" fn php_pcre_replace(
    mut regex: *mut zend_string,
    mut subject_str: *mut zend_string,
    mut subject: *const ::core::ffi::c_char,
    mut subject_len: size_t,
    mut replace_str: *mut zend_string,
    mut limit: size_t,
    mut replace_count: *mut size_t,
) -> *mut zend_string {
    let mut pce: *mut pcre_cache_entry = ::core::ptr::null_mut::<pcre_cache_entry>();
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return ::core::ptr::null_mut::<zend_string>();
    }
    pce = pcre_get_compiled_regex_cache(regex);
    if php_zend_type_core::ptr_is_absent(pce.is_null()) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    (*pce).refcount = (*pce).refcount.wrapping_add(1);
    result = php_pcre_replace_impl(
        pce,
        subject_str,
        subject,
        subject_len,
        replace_str,
        limit,
        replace_count,
    );
    (*pce).refcount = (*pce).refcount.wrapping_sub(1);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn php_pcre_replace_impl(
    mut pce: *mut pcre_cache_entry,
    mut subject_str: *mut zend_string,
    mut subject: *const ::core::ffi::c_char,
    mut subject_len: size_t,
    mut replace_str: *mut zend_string,
    mut limit: size_t,
    mut replace_count: *mut size_t,
) -> *mut zend_string {
    let mut current_block: u64;
    let mut options: uint32_t = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut num_subpats: uint32_t = 0;
    let mut new_len: size_t = 0;
    let mut alloc_len: size_t = 0;
    let mut match_len: size_t = 0;
    let mut backref: ::core::ffi::c_int = 0;
    let mut start_offset: size_t = 0;
    let mut last_end_offset: size_t = 0;
    let mut walkbuf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut walk: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut walk_last: ::core::ffi::c_char = 0;
    let mut match_0: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut piece: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut replace_end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut result_len: size_t = 0;
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut match_data: *mut pcre2_match_data_8 = ::core::ptr::null_mut::<pcre2_match_data_8>();
    let mut old_mdata_used: bool = false;
    num_subpats = (*pce).capture_count.wrapping_add(1 as uint32_t);
    alloc_len = 0 as size_t;
    result = ::core::ptr::null_mut::<zend_string>();
    match_0 = ::core::ptr::null::<::core::ffi::c_char>();
    start_offset = 0 as size_t;
    last_end_offset = 0 as size_t;
    result_len = 0 as size_t;
    pcre_globals.error_code = PHP_PCRE_NO_ERROR;
    old_mdata_used = mdata_used;
    if !old_mdata_used && num_subpats <= PHP_PCRE_PREALLOC_MDATA_SIZE as uint32_t {
        mdata_used = true_0 != 0;
        match_data = mdata;
    } else {
        match_data = php_pcre2_match_data_create_from_pattern((*pce).re, pcre_globals.gctx_zmm);
        if php_zend_type_core::ptr_is_absent(match_data.is_null()) {
            pcre_globals.error_code = PHP_PCRE_INTERNAL_ERROR;
            return ::core::ptr::null_mut::<zend_string>();
        }
    }
    options = (if php_zend_type_core::flags_any_set((*pce).compile_options, PCRE2_UTF as uint32_t) {
        0 as ::core::ffi::c_uint
    } else {
        PCRE2_NO_UTF_CHECK
    }) as uint32_t;
    let offsets: *mut size_t = php_pcre2_get_ovector_pointer(match_data) as *mut size_t;
    if php_zend_type_core::flags_any_set((*pce).preg_options, PREG_JIT as uint32_t) && php_zend_type_core::value_is_nonzero(options) {
        count = php_pcre2_jit_match(
            (*pce).re,
            subject as PCRE2_SPTR8,
            subject_len,
            start_offset,
            PCRE2_NO_UTF_CHECK as uint32_t,
            match_data,
            mctx,
        );
    } else {
        count = php_pcre2_match(
            (*pce).re,
            subject as PCRE2_SPTR8,
            subject_len,
            start_offset,
            options,
            match_data,
            mctx,
        );
    }
    's_118: loop {
        piece = subject.offset(last_end_offset as isize);
        if count >= 0 as ::core::ffi::c_int && php_zend_type_core::value_is_positive(limit) {
            let mut simple_string: bool = false;
            if (count == 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_NOTICE,
                    b"Matched, but too many substrings\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                count = num_subpats as ::core::ffi::c_int;
            }
            loop {
                if (*offsets.offset(1 as ::core::ffi::c_int as isize)
                    < *offsets.offset(0 as ::core::ffi::c_int as isize))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    pcre_globals.error_code = PHP_PCRE_INTERNAL_ERROR;
                    if php_zend_type_core::ptr_is_present(result.is_null()) {
                        zend_string_release_ex(
                            result as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        result = ::core::ptr::null_mut::<zend_string>();
                    }
                    break 's_118;
                } else {
                    if php_zend_type_core::ptr_is_present(replace_count.is_null()) {
                        *replace_count = (*replace_count).wrapping_add(1);
                    }
                    match_0 =
                        subject.offset(*offsets.offset(0 as ::core::ffi::c_int as isize) as isize);
                    new_len = result_len
                        .wrapping_add(*offsets.offset(0 as ::core::ffi::c_int as isize))
                        .wrapping_sub(last_end_offset);
                    walk = &raw mut (*replace_str).val as *mut ::core::ffi::c_char;
                    replace_end = walk.offset((*replace_str).len as isize);
                    walk_last = 0 as ::core::ffi::c_char;
                    simple_string = 1 as ::core::ffi::c_int != 0;
                    while walk < replace_end as *mut ::core::ffi::c_char {
                        if '\\' as i32 == *walk as ::core::ffi::c_int
                            || '$' as i32 == *walk as ::core::ffi::c_int
                        {
                            simple_string = 0 as ::core::ffi::c_int != 0;
                            if walk_last as ::core::ffi::c_int == '\\' as i32 {
                                walk = walk.offset(1);
                                walk_last = 0 as ::core::ffi::c_char;
                                continue;
                            } else if preg_get_backref(&raw mut walk, &raw mut backref) != 0 {
                                if backref < count {
                                    new_len =
                                        new_len.wrapping_add(
                                            (*offsets.offset(
                                                ((backref << 1 as ::core::ffi::c_int)
                                                    + 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ))
                                            .wrapping_sub(*offsets.offset(
                                                (backref << 1 as ::core::ffi::c_int) as isize,
                                            )),
                                        );
                                }
                                continue;
                            }
                        }
                        new_len = new_len.wrapping_add(1);
                        walk = walk.offset(1);
                        walk_last = *walk.offset(-(1 as ::core::ffi::c_int) as isize);
                    }
                    if new_len >= alloc_len {
                        alloc_len =
                            zend_safe_address_guarded(2 as size_t, new_len, ZSTR_MAX_OVERHEAD)
                                .wrapping_sub(ZSTR_MAX_OVERHEAD);
                        if php_zend_type_core::ptr_is_absent(result.is_null()) {
                            result = zend_string_falloc(alloc_len, false_0 != 0, true_0 != 0)
                                as *mut zend_string;
                            if php_zend_type_core::ptr_is_absent(result.is_null()) {
                                current_block = 12177043289193671865;
                                break;
                            }
                        } else {
                            let mut extended_result: *mut zend_string = zend_string_fextend(
                                result as *mut zend_string,
                                alloc_len,
                                false_0 != 0,
                                true_0 != 0,
                            )
                                as *mut zend_string;
                            if php_zend_type_core::ptr_is_absent(extended_result.is_null()) {
                                zend_string_release(result as *mut zend_string);
                                result = ::core::ptr::null_mut::<zend_string>();
                                current_block = 12177043289193671865;
                                break;
                            } else {
                                result = extended_result;
                            }
                        }
                    }
                    if php_zend_type_core::value_is_positive(match_0.offset_from(piece) as ::core::ffi::c_long)
                    {
                        memcpy(
                            (&raw mut (*result).val as *mut ::core::ffi::c_char)
                                .offset(result_len as isize)
                                as *mut ::core::ffi::c_char
                                as *mut ::core::ffi::c_void,
                            piece as *const ::core::ffi::c_void,
                            match_0.offset_from(piece) as ::core::ffi::c_long as size_t,
                        );
                        result_len = result_len.wrapping_add(match_0.offset_from(piece)
                            as ::core::ffi::c_long
                            as size_t);
                    }
                    if simple_string {
                        memcpy(
                            (&raw mut (*result).val as *mut ::core::ffi::c_char)
                                .offset(result_len as isize)
                                as *mut ::core::ffi::c_char
                                as *mut ::core::ffi::c_void,
                            &raw mut (*replace_str).val as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            (*replace_str).len.wrapping_add(1 as size_t),
                        );
                        result_len = result_len.wrapping_add((*replace_str).len);
                    } else {
                        walkbuf = (&raw mut (*result).val as *mut ::core::ffi::c_char)
                            .offset(result_len as isize);
                        walk = &raw mut (*replace_str).val as *mut ::core::ffi::c_char;
                        walk_last = 0 as ::core::ffi::c_char;
                        while walk < replace_end as *mut ::core::ffi::c_char {
                            if '\\' as i32 == *walk as ::core::ffi::c_int
                                || '$' as i32 == *walk as ::core::ffi::c_int
                            {
                                if walk_last as ::core::ffi::c_int == '\\' as i32 {
                                    let fresh6 = walk;
                                    walk = walk.offset(1);
                                    *walkbuf.offset(-(1 as ::core::ffi::c_int as isize)) = *fresh6;
                                    walk_last = 0 as ::core::ffi::c_char;
                                    continue;
                                } else if preg_get_backref(&raw mut walk, &raw mut backref) != 0 {
                                    if backref < count {
                                        if *offsets
                                            .offset((backref << 1 as ::core::ffi::c_int) as isize)
                                            < SIZE_MAX as size_t
                                        {
                                            match_len = (*offsets.offset(
                                                ((backref << 1 as ::core::ffi::c_int)
                                                    + 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ))
                                            .wrapping_sub(*offsets.offset(
                                                (backref << 1 as ::core::ffi::c_int) as isize,
                                            ));
                                            walkbuf = zend_mempcpy(
                                                walkbuf as *mut ::core::ffi::c_void,
                                                subject.offset(*offsets.offset(
                                                    (backref << 1 as ::core::ffi::c_int) as isize,
                                                )
                                                    as isize)
                                                    as *const ::core::ffi::c_void,
                                                match_len,
                                            )
                                                as *mut ::core::ffi::c_char;
                                        }
                                    }
                                    continue;
                                }
                            }
                            let fresh7 = walk;
                            walk = walk.offset(1);
                            let fresh8 = walkbuf;
                            walkbuf = walkbuf.offset(1);
                            *fresh8 = *fresh7;
                            walk_last = *walk.offset(-(1 as ::core::ffi::c_int) as isize);
                        }
                        *walkbuf = '\0' as i32 as ::core::ffi::c_char;
                        result_len = result_len.wrapping_add(
                            walkbuf.offset_from(
                                (&raw mut (*result).val as *mut ::core::ffi::c_char)
                                    .offset(result_len as isize),
                            ) as ::core::ffi::c_long as size_t,
                        );
                    }
                    limit = limit.wrapping_sub(1);
                    last_end_offset = *offsets.offset(1 as ::core::ffi::c_int as isize);
                    start_offset = last_end_offset;
                    if !(start_offset == *offsets.offset(0 as ::core::ffi::c_int as isize)) {
                        current_block = 11674240781755647963;
                        break;
                    }
                    count = php_pcre2_match(
                        (*pce).re,
                        subject as PCRE2_SPTR8,
                        subject_len,
                        start_offset,
                        PCRE2_NO_UTF_CHECK as uint32_t
                            | PCRE2_NOTEMPTY_ATSTART as uint32_t
                            | PCRE2_ANCHORED as uint32_t,
                        match_data,
                        mctx,
                    );
                    piece = subject.offset(start_offset as isize);
                    if count >= 0 as ::core::ffi::c_int && php_zend_type_core::value_is_positive(limit) {
                        continue;
                    }
                    if count == PCRE2_ERROR_NOMATCH || php_zend_type_core::value_is_zero(limit) {
                        current_block = 1852451392920375136;
                        break;
                    } else {
                        current_block = 12177043289193671865;
                        break;
                    }
                }
            }
            match current_block {
                12177043289193671865 => {}
                _ => {
                    match current_block {
                        1852451392920375136 => {
                            if start_offset < subject_len {
                                let mut unit_len: size_t = calculate_unit_length(pce, piece);
                                start_offset = start_offset.wrapping_add(unit_len);
                                current_block = 11674240781755647963;
                            } else {
                                current_block = 4221871259303009899;
                            }
                        }
                        _ => {}
                    }
                    match current_block {
                        4221871259303009899 => {}
                        _ => {
                            if php_zend_type_core::flags_any_set((*pce).preg_options, PREG_JIT as uint32_t) {
                                count = php_pcre2_jit_match(
                                    (*pce).re,
                                    subject as PCRE2_SPTR8,
                                    subject_len,
                                    start_offset,
                                    PCRE2_NO_UTF_CHECK as uint32_t,
                                    match_data,
                                    mctx,
                                );
                            } else {
                                count = php_pcre2_match(
                                    (*pce).re,
                                    subject as PCRE2_SPTR8,
                                    subject_len,
                                    start_offset,
                                    PCRE2_NO_UTF_CHECK as uint32_t,
                                    match_data,
                                    mctx,
                                );
                            }
                            continue;
                        }
                    }
                }
            }
        } else if count == PCRE2_ERROR_NOMATCH || php_zend_type_core::value_is_zero(limit) {
            current_block = 4221871259303009899;
        } else {
            current_block = 12177043289193671865;
        }
        match current_block {
            12177043289193671865 => {
                pcre_handle_exec_error(count);
                if php_zend_type_core::ptr_is_present(result.is_null()) {
                    zend_string_release_ex(
                        result as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    result = ::core::ptr::null_mut::<zend_string>();
                }
                break;
            }
            _ => {
                if php_zend_type_core::ptr_is_absent(result.is_null()) && php_zend_type_core::ptr_is_present(subject_str.is_null()) {
                    result = zend_string_copy(subject_str as *mut zend_string) as *mut zend_string;
                    break;
                } else {
                    alloc_len = result_len
                        .wrapping_add(subject_len)
                        .wrapping_sub(last_end_offset);
                    if php_zend_type_core::ptr_is_present(result.is_null()) {
                        result = zend_string_realloc(
                            result as *mut zend_string,
                            alloc_len,
                            0 as ::core::ffi::c_int != 0,
                        ) as *mut zend_string;
                    } else {
                        result = zend_string_alloc(alloc_len, 0 as ::core::ffi::c_int != 0)
                            as *mut zend_string;
                    }
                    memcpy(
                        (&raw mut (*result).val as *mut ::core::ffi::c_char)
                            .offset(result_len as isize)
                            as *mut ::core::ffi::c_void,
                        piece as *const ::core::ffi::c_void,
                        subject_len.wrapping_sub(last_end_offset),
                    );
                    result_len = result_len.wrapping_add(subject_len.wrapping_sub(last_end_offset));
                    *(&raw mut (*result).val as *mut ::core::ffi::c_char)
                        .offset(result_len as isize) = '\0' as i32 as ::core::ffi::c_char;
                    (*result).len = result_len;
                    break;
                }
            }
        }
    }
    if match_data != mdata {
        php_pcre2_match_data_free(match_data);
    }
    mdata_used = old_mdata_used;
    return result;
}
unsafe extern "C" fn php_pcre_replace_func_impl(
    mut pce: *mut pcre_cache_entry,
    mut subject_str: *mut zend_string,
    mut fci: *mut zend_fcall_info,
    mut fcc: *mut zend_fcall_info_cache,
    mut limit: size_t,
    mut replace_count: *mut size_t,
    mut flags: zend_long,
) -> *mut zend_string {
    let mut new_len: size_t = 0;
    let mut eval_result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut current_block: u64;
    let mut options: uint32_t = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut subpat_names: *mut *mut zend_string = ::core::ptr::null_mut::<*mut zend_string>();
    let mut num_subpats: uint32_t = 0;
    let mut alloc_len: size_t = 0;
    let mut start_offset: size_t = 0;
    let mut last_end_offset: size_t = 0;
    let mut match_0: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut piece: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut result_len: size_t = 0;
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut match_data: *mut pcre2_match_data_8 = ::core::ptr::null_mut::<pcre2_match_data_8>();
    let mut old_mdata_used: bool = false;
    num_subpats = (*pce).capture_count.wrapping_add(1 as uint32_t);
    if php_zend_type_core::value_is_positive((*pce).name_count) {
        subpat_names = ensure_subpats_table((*pce).name_count, pce);
        if php_zend_type_core::ptr_is_absent(subpat_names.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return ::core::ptr::null_mut::<zend_string>();
        }
    } else {
        subpat_names = ::core::ptr::null_mut::<*mut zend_string>();
    }
    alloc_len = 0 as size_t;
    result = ::core::ptr::null_mut::<zend_string>();
    match_0 = ::core::ptr::null::<::core::ffi::c_char>();
    start_offset = 0 as size_t;
    last_end_offset = 0 as size_t;
    result_len = 0 as size_t;
    pcre_globals.error_code = PHP_PCRE_NO_ERROR;
    old_mdata_used = mdata_used;
    if !old_mdata_used && num_subpats <= PHP_PCRE_PREALLOC_MDATA_SIZE as uint32_t {
        mdata_used = 1 as ::core::ffi::c_int != 0;
        match_data = mdata;
    } else {
        match_data = php_pcre2_match_data_create_from_pattern((*pce).re, pcre_globals.gctx_zmm);
        if php_zend_type_core::ptr_is_absent(match_data.is_null()) {
            pcre_globals.error_code = PHP_PCRE_INTERNAL_ERROR;
            mdata_used = old_mdata_used;
            return ::core::ptr::null_mut::<zend_string>();
        }
    }
    options = (if php_zend_type_core::flags_any_set((*pce).compile_options, PCRE2_UTF as uint32_t) {
        0 as ::core::ffi::c_uint
    } else {
        PCRE2_NO_UTF_CHECK
    }) as uint32_t;
    let offsets: *mut size_t = php_pcre2_get_ovector_pointer(match_data) as *mut size_t;
    if php_zend_type_core::flags_any_set((*pce).preg_options, PREG_JIT as uint32_t) && php_zend_type_core::value_is_nonzero(options) {
        count = php_pcre2_jit_match(
            (*pce).re,
            &raw mut (*subject_str).val as *mut ::core::ffi::c_char as PCRE2_SPTR8,
            (*subject_str).len,
            start_offset,
            PCRE2_NO_UTF_CHECK as uint32_t,
            match_data,
            mctx,
        );
    } else {
        count = php_pcre2_match(
            (*pce).re,
            &raw mut (*subject_str).val as *mut ::core::ffi::c_char as PCRE2_SPTR8,
            (*subject_str).len,
            start_offset,
            options,
            match_data,
            mctx,
        );
    }
    's_145: loop {
        piece = (&raw mut (*subject_str).val as *mut ::core::ffi::c_char)
            .offset(last_end_offset as isize);
        if count >= 0 as ::core::ffi::c_int && php_zend_type_core::value_is_nonzero(limit) {
            if (count == 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_NOTICE,
                    b"Matched, but too many substrings\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                count = num_subpats as ::core::ffi::c_int;
            }
            loop {
                if (*offsets.offset(1 as ::core::ffi::c_int as isize)
                    < *offsets.offset(0 as ::core::ffi::c_int as isize))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    pcre_globals.error_code = PHP_PCRE_INTERNAL_ERROR;
                    if php_zend_type_core::ptr_is_present(result.is_null()) {
                        zend_string_release_ex(
                            result as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        result = ::core::ptr::null_mut::<zend_string>();
                    }
                    break 's_145;
                } else {
                    if php_zend_type_core::ptr_is_present(replace_count.is_null()) {
                        *replace_count = (*replace_count).wrapping_add(1);
                    }
                    match_0 = (&raw mut (*subject_str).val as *mut ::core::ffi::c_char)
                        .offset(*offsets.offset(0 as ::core::ffi::c_int as isize) as isize);
                    new_len = result_len
                        .wrapping_add(*offsets.offset(0 as ::core::ffi::c_int as isize))
                        .wrapping_sub(last_end_offset);
                    eval_result = preg_do_repl_func(
                        fci,
                        fcc,
                        &raw mut (*subject_str).val as *mut ::core::ffi::c_char,
                        offsets,
                        subpat_names,
                        num_subpats,
                        count,
                        php_pcre2_get_mark(match_data),
                        flags,
                    );
                    if php_zend_type_core::ptr_is_absent(eval_result.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        current_block = 7032148940451389444;
                        break;
                    }
                    new_len = zend_safe_address_guarded(
                        1 as size_t,
                        (*eval_result).len.wrapping_add(ZSTR_MAX_OVERHEAD),
                        new_len,
                    )
                    .wrapping_sub(ZSTR_MAX_OVERHEAD);
                    if new_len >= alloc_len {
                        alloc_len =
                            zend_safe_address_guarded(2 as size_t, new_len, ZSTR_MAX_OVERHEAD)
                                .wrapping_sub(ZSTR_MAX_OVERHEAD);
                        if php_zend_type_core::ptr_is_absent(result.is_null()) {
                            result = zend_string_falloc(alloc_len, false_0 != 0, true_0 != 0)
                                as *mut zend_string;
                            if php_zend_type_core::ptr_is_absent(result.is_null()) {
                                zend_string_release_ex(
                                    eval_result as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                current_block = 7032148940451389444;
                                break;
                            }
                        } else {
                            let mut extended_result: *mut zend_string = zend_string_fextend(
                                result as *mut zend_string,
                                alloc_len,
                                false_0 != 0,
                                true_0 != 0,
                            )
                                as *mut zend_string;
                            if php_zend_type_core::ptr_is_absent(extended_result.is_null()) {
                                zend_string_release_ex(
                                    eval_result as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                zend_string_release(result as *mut zend_string);
                                result = ::core::ptr::null_mut::<zend_string>();
                                current_block = 7032148940451389444;
                                break;
                            } else {
                                result = extended_result;
                            }
                        }
                    }
                    if php_zend_type_core::value_is_positive(match_0.offset_from(piece) as ::core::ffi::c_long)
                    {
                        memcpy(
                            (&raw mut (*result).val as *mut ::core::ffi::c_char)
                                .offset(result_len as isize)
                                as *mut ::core::ffi::c_void,
                            piece as *const ::core::ffi::c_void,
                            match_0.offset_from(piece) as ::core::ffi::c_long as size_t,
                        );
                        result_len = result_len.wrapping_add(match_0.offset_from(piece)
                            as ::core::ffi::c_long
                            as size_t);
                    }
                    memcpy(
                        (&raw mut (*result).val as *mut ::core::ffi::c_char)
                            .offset(result_len as isize)
                            as *mut ::core::ffi::c_void,
                        &raw mut (*eval_result).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        (*eval_result).len,
                    );
                    result_len = result_len.wrapping_add((*eval_result).len);
                    zend_string_release_ex(
                        eval_result as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    limit = limit.wrapping_sub(1);
                    last_end_offset = *offsets.offset(1 as ::core::ffi::c_int as isize);
                    start_offset = last_end_offset;
                    if !(start_offset == *offsets.offset(0 as ::core::ffi::c_int as isize)) {
                        current_block = 12027283704867122503;
                        break;
                    }
                    count = php_pcre2_match(
                        (*pce).re,
                        &raw mut (*subject_str).val as *mut ::core::ffi::c_char as PCRE2_SPTR8,
                        (*subject_str).len,
                        start_offset,
                        PCRE2_NO_UTF_CHECK as uint32_t
                            | PCRE2_NOTEMPTY_ATSTART as uint32_t
                            | PCRE2_ANCHORED as uint32_t,
                        match_data,
                        mctx,
                    );
                    piece = (&raw mut (*subject_str).val as *mut ::core::ffi::c_char)
                        .offset(start_offset as isize);
                    if count >= 0 as ::core::ffi::c_int && php_zend_type_core::value_is_nonzero(limit) {
                        continue;
                    }
                    if count == PCRE2_ERROR_NOMATCH || php_zend_type_core::value_is_zero(limit) {
                        current_block = 307447392441238883;
                        break;
                    } else {
                        current_block = 7032148940451389444;
                        break;
                    }
                }
            }
            match current_block {
                7032148940451389444 => {}
                _ => {
                    match current_block {
                        307447392441238883 => {
                            if start_offset < (*subject_str).len {
                                let mut unit_len: size_t = calculate_unit_length(pce, piece);
                                start_offset = start_offset.wrapping_add(unit_len);
                                current_block = 12027283704867122503;
                            } else {
                                current_block = 2475737343679326698;
                            }
                        }
                        _ => {}
                    }
                    match current_block {
                        2475737343679326698 => {}
                        _ => {
                            if php_zend_type_core::flags_any_set((*pce).preg_options, PREG_JIT as uint32_t) {
                                count = php_pcre2_jit_match(
                                    (*pce).re,
                                    &raw mut (*subject_str).val as *mut ::core::ffi::c_char
                                        as PCRE2_SPTR8,
                                    (*subject_str).len,
                                    start_offset,
                                    PCRE2_NO_UTF_CHECK as uint32_t,
                                    match_data,
                                    mctx,
                                );
                            } else {
                                count = php_pcre2_match(
                                    (*pce).re,
                                    &raw mut (*subject_str).val as *mut ::core::ffi::c_char
                                        as PCRE2_SPTR8,
                                    (*subject_str).len,
                                    start_offset,
                                    PCRE2_NO_UTF_CHECK as uint32_t,
                                    match_data,
                                    mctx,
                                );
                            }
                            continue;
                        }
                    }
                }
            }
        } else if count == PCRE2_ERROR_NOMATCH || php_zend_type_core::value_is_zero(limit) {
            current_block = 2475737343679326698;
        } else {
            current_block = 7032148940451389444;
        }
        match current_block {
            7032148940451389444 => {
                pcre_handle_exec_error(count);
                if php_zend_type_core::ptr_is_present(result.is_null()) {
                    zend_string_release_ex(
                        result as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    result = ::core::ptr::null_mut::<zend_string>();
                }
                break;
            }
            _ => {
                if php_zend_type_core::ptr_is_absent(result.is_null()) {
                    result = zend_string_copy(subject_str as *mut zend_string) as *mut zend_string;
                    break;
                } else {
                    let mut segment_len: size_t = (*subject_str).len.wrapping_sub(last_end_offset);
                    alloc_len = result_len.wrapping_add(segment_len);
                    result = zend_string_realloc(
                        result as *mut zend_string,
                        alloc_len,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    memcpy(
                        (&raw mut (*result).val as *mut ::core::ffi::c_char)
                            .offset(result_len as isize)
                            as *mut ::core::ffi::c_void,
                        piece as *const ::core::ffi::c_void,
                        segment_len,
                    );
                    result_len = result_len.wrapping_add(segment_len);
                    *(&raw mut (*result).val as *mut ::core::ffi::c_char)
                        .offset(result_len as isize) = '\0' as i32 as ::core::ffi::c_char;
                    (*result).len = result_len;
                    break;
                }
            }
        }
    }
    if match_data != mdata {
        php_pcre2_match_data_free(match_data);
    }
    mdata_used = old_mdata_used;
    return result;
}
#[inline(always)]
unsafe extern "C" fn php_pcre_replace_func(
    mut regex: *mut zend_string,
    mut subject_str: *mut zend_string,
    mut fci: *mut zend_fcall_info,
    mut fcc: *mut zend_fcall_info_cache,
    mut limit: size_t,
    mut replace_count: *mut size_t,
    mut flags: zend_long,
) -> *mut zend_string {
    let mut pce: *mut pcre_cache_entry = ::core::ptr::null_mut::<pcre_cache_entry>();
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    pce = pcre_get_compiled_regex_cache(regex);
    if php_zend_type_core::ptr_is_absent(pce.is_null()) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    (*pce).refcount = (*pce).refcount.wrapping_add(1);
    result = php_pcre_replace_func_impl(pce, subject_str, fci, fcc, limit, replace_count, flags);
    (*pce).refcount = (*pce).refcount.wrapping_sub(1);
    return result;
}
unsafe extern "C" fn php_pcre_replace_array(
    mut regex: *mut HashTable,
    mut replace_str: *mut zend_string,
    mut replace_ht: *mut HashTable,
    mut subject_str: *mut zend_string,
    mut limit: size_t,
    mut replace_count: *mut size_t,
) -> *mut zend_string {
    let mut regex_entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    zend_string_addref(subject_str as *mut zend_string);
    if php_zend_type_core::ptr_is_present(replace_ht.is_null()) {
        let mut replace_idx: uint32_t = 0 as uint32_t;
        let mut __ht: *const HashTable = regex;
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
                regex_entry = _z;
                let mut tmp_regex_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                let mut regex_str: *mut zend_string =
                    zval_get_tmp_string(regex_entry as *mut zval, &raw mut tmp_regex_str);
                let mut replace_entry_str: *mut zend_string =
                    ::core::ptr::null_mut::<zend_string>();
                let mut tmp_replace_entry_str: *mut zend_string =
                    ::core::ptr::null_mut::<zend_string>();
                let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
                loop {
                    if replace_idx == (*replace_ht).nNumUsed {
                        replace_entry_str = zend_empty_string as *mut zend_string;
                        tmp_replace_entry_str = ::core::ptr::null_mut::<zend_string>();
                        break;
                    } else {
                        zv = ((*replace_ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
                            .offset(
                                (replace_idx as usize).wrapping_mul(
                                    (::core::mem::size_of::<zval>() as usize).wrapping_add(
                                        ((!(*replace_ht).u.flags
                                            & ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                                                as uint32_t)
                                            as usize)
                                            .wrapping_mul(
                                                (::core::mem::size_of::<Bucket>() as usize)
                                                    .wrapping_sub(
                                                        ::core::mem::size_of::<zval>() as usize
                                                    )
                                                    .wrapping_div(
                                                        ((1 as ::core::ffi::c_int)
                                                            << 2 as ::core::ffi::c_int)
                                                            as usize,
                                                    ),
                                            ),
                                    ),
                                ) as isize,
                            ) as *mut zval;
                        replace_idx = replace_idx.wrapping_add(1);
                        if !(zval_get_type(zv) as ::core::ffi::c_int != IS_UNDEF) {
                            continue;
                        }
                        replace_entry_str =
                            zval_get_tmp_string(zv as *mut zval, &raw mut tmp_replace_entry_str);
                        break;
                    }
                }
                result = php_pcre_replace(
                    regex_str,
                    subject_str,
                    &raw mut (*subject_str).val as *mut ::core::ffi::c_char,
                    (*subject_str).len,
                    replace_entry_str,
                    limit,
                    replace_count,
                );
                zend_tmp_string_release(tmp_replace_entry_str);
                zend_tmp_string_release(tmp_regex_str);
                zend_string_release_ex(
                    subject_str as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                subject_str = result;
                if php_zend_type_core::ptr_is_absent(result.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    break;
                }
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
    } else {
        let mut __ht_0: *const HashTable = regex;
        let mut _count_0: uint32_t = (*__ht_0).nNumUsed;
        let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
            ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                (::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_div(HASH_FLAG_PACKED as size_t),
            ),
        );
        let mut _z_0: *mut zval = (*__ht_0).c2rust_unnamed.arPacked as *mut zval;
        while php_zend_type_core::value_is_positive(_count_0) {
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                regex_entry = _z_0;
                let mut tmp_regex_str_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                let mut regex_str_0: *mut zend_string =
                    zval_get_tmp_string(regex_entry as *mut zval, &raw mut tmp_regex_str_0);
                result = php_pcre_replace(
                    regex_str_0,
                    subject_str,
                    &raw mut (*subject_str).val as *mut ::core::ffi::c_char,
                    (*subject_str).len,
                    replace_str,
                    limit,
                    replace_count,
                );
                zend_tmp_string_release(tmp_regex_str_0);
                zend_string_release_ex(
                    subject_str as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                subject_str = result;
                if php_zend_type_core::ptr_is_absent(result.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    break;
                }
            }
            _z_0 = (_z_0 as *mut ::core::ffi::c_char).offset(_size_0 as isize) as *mut zval;
            _count_0 = _count_0.wrapping_sub(1);
        }
    }
    return subject_str;
}
#[inline(always)]
unsafe extern "C" fn php_replace_in_subject(
    mut regex_str: *mut zend_string,
    mut regex_ht: *mut HashTable,
    mut replace_str: *mut zend_string,
    mut replace_ht: *mut HashTable,
    mut subject: *mut zend_string,
    mut limit: size_t,
    mut replace_count: *mut size_t,
) -> *mut zend_string {
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_present(regex_str.is_null()) {
        result = php_pcre_replace(
            regex_str,
            subject,
            &raw mut (*subject).val as *mut ::core::ffi::c_char,
            (*subject).len,
            replace_str,
            limit,
            replace_count,
        );
    } else {
        result = php_pcre_replace_array(
            regex_ht,
            replace_str,
            replace_ht,
            subject,
            limit,
            replace_count,
        );
    }
    return result;
}
unsafe extern "C" fn php_replace_in_subject_func(
    mut regex_str: *mut zend_string,
    mut regex_ht: *const HashTable,
    mut fci: *mut zend_fcall_info,
    mut fcc: *mut zend_fcall_info_cache,
    mut subject: *mut zend_string,
    mut limit: size_t,
    mut replace_count: *mut size_t,
    mut flags: zend_long,
) -> *mut zend_string {
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_present(regex_str.is_null()) {
        result = php_pcre_replace_func(regex_str, subject, fci, fcc, limit, replace_count, flags);
        return result;
    } else {
        let mut regex_entry: *mut zval = ::core::ptr::null_mut::<zval>();
        zend_string_addref(subject as *mut zend_string);
        let mut __ht: *const HashTable = regex_ht;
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
                regex_entry = _z;
                let mut tmp_regex_entry_str: *mut zend_string =
                    ::core::ptr::null_mut::<zend_string>();
                let mut regex_entry_str: *mut zend_string =
                    zval_try_get_tmp_string(regex_entry as *mut zval, &raw mut tmp_regex_entry_str);
                if php_zend_type_core::ptr_is_absent(regex_entry_str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    break;
                }
                result = php_pcre_replace_func(
                    regex_entry_str,
                    subject,
                    fci,
                    fcc,
                    limit,
                    replace_count,
                    flags,
                );
                zend_tmp_string_release(tmp_regex_entry_str);
                zend_string_release(subject as *mut zend_string);
                subject = result;
                if php_zend_type_core::ptr_is_absent(result.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    break;
                }
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
        return subject;
    };
}
unsafe extern "C" fn php_preg_replace_func_impl(
    mut return_value: *mut zval,
    mut regex_str: *mut zend_string,
    mut regex_ht: *const HashTable,
    mut fci: *mut zend_fcall_info,
    mut fcc: *mut zend_fcall_info_cache,
    mut subject_str: *mut zend_string,
    mut subject_ht: *const HashTable,
    mut limit_val: zend_long,
    mut flags: zend_long,
) -> size_t {
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut replace_count: size_t = 0 as size_t;
    if php_zend_type_core::ptr_is_present(subject_str.is_null()) {
        result = php_replace_in_subject_func(
            regex_str,
            regex_ht,
            fci,
            fcc,
            subject_str,
            limit_val as size_t,
            &raw mut replace_count,
            flags,
        );
        if php_zend_type_core::ptr_is_present(result.is_null()) {
            let mut __z: *mut zval = return_value;
            let mut __s: *mut zend_string = result;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info =
                (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
        } else {
            (*return_value).u1.type_info = IS_NULL as uint32_t;
        }
    } else {
        let mut subject_entry: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut zv: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut string_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut num_key: zend_ulong = 0;
        let mut __arr: *mut zend_array = if 0 != 0 {
            if zend_hash_num_elements(subject_ht) <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(zend_hash_num_elements(subject_ht)) as *mut zend_array
            }
        } else {
            _zend_new_array(zend_hash_num_elements(subject_ht)) as *mut zend_array
        };
        let mut __z_0: *mut zval = return_value;
        (*__z_0).value.arr = __arr as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
        let mut return_value_ht: *mut HashTable = (*return_value).value.arr as *mut HashTable;
        let mut __ht: *const HashTable = subject_ht;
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
        let mut __z_1: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize)
            as *mut zval;
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z_1;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z_1 = __z_1.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z_1 as *mut Bucket;
                __z_1 = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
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
                num_key = __h;
                string_key = __key;
                subject_entry = _z;
                let mut tmp_subject_entry_str: *mut zend_string =
                    ::core::ptr::null_mut::<zend_string>();
                let mut subject_entry_str: *mut zend_string = zval_try_get_tmp_string(
                    subject_entry as *mut zval,
                    &raw mut tmp_subject_entry_str,
                );
                if php_zend_type_core::ptr_is_absent(subject_entry_str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    break;
                }
                result = php_replace_in_subject_func(
                    regex_str,
                    regex_ht,
                    fci,
                    fcc,
                    subject_entry_str,
                    limit_val as size_t,
                    &raw mut replace_count,
                    flags,
                );
                if php_zend_type_core::ptr_is_present(result.is_null()) {
                    let mut __z_2: *mut zval = &raw mut zv;
                    let mut __s_0: *mut zend_string = result;
                    (*__z_2).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_2).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                    {
                        IS_INTERNED_STRING_EX
                    } else {
                        IS_STRING_EX
                    }) as uint32_t;
                    if php_zend_type_core::ptr_is_present(string_key.is_null()) {
                        zend_hash_add_new(
                            return_value_ht,
                            string_key as *mut zend_string,
                            &raw mut zv,
                        );
                    } else {
                        zend_hash_index_add_new(return_value_ht, num_key, &raw mut zv);
                    }
                }
                zend_tmp_string_release(tmp_subject_entry_str);
            }
            _count = _count.wrapping_sub(1);
        }
    }
    return replace_count;
}
unsafe extern "C" fn _preg_replace_common(
    mut return_value: *mut zval,
    mut regex_ht: *mut HashTable,
    mut regex_str: *mut zend_string,
    mut replace_ht: *mut HashTable,
    mut replace_str: *mut zend_string,
    mut subject_ht: *mut HashTable,
    mut subject_str: *mut zend_string,
    mut limit: zend_long,
    mut zcount: *mut zval,
    mut is_filter: bool,
) {
    let mut replace_count: size_t = 0 as size_t;
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut old_replace_count: size_t = 0;
    if php_zend_type_core::ptr_is_present(replace_ht.is_null()) && php_zend_type_core::ptr_is_absent(regex_ht.is_null()) {
        zend_argument_type_error(
            1 as uint32_t,
            b"must be of type array when argument #2 ($replacement) is an array, string given\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present(subject_str.is_null()) {
        old_replace_count = replace_count;
        result = php_replace_in_subject(
            regex_str,
            regex_ht,
            replace_str,
            replace_ht,
            subject_str,
            limit as size_t,
            &raw mut replace_count,
        );
        if php_zend_type_core::ptr_is_present(result.is_null()) {
            if !is_filter || replace_count > old_replace_count {
                let mut __z: *mut zval = return_value;
                let mut __s: *mut zend_string = result;
                (*__z).value.str_0 = __s as *mut zend_string;
                (*__z).u1.type_info =
                    (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                        IS_INTERNED_STRING_EX
                    } else {
                        IS_STRING_EX
                    }) as uint32_t;
            } else {
                zend_string_release_ex(result as *mut zend_string, 0 as ::core::ffi::c_int != 0);
                (*return_value).u1.type_info = IS_NULL as uint32_t;
            }
        } else {
            (*return_value).u1.type_info = IS_NULL as uint32_t;
        }
    } else {
        let mut subject_entry: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut zv: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut string_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut num_key: zend_ulong = 0;
        let mut __arr: *mut zend_array = if 0 != 0 {
            if zend_hash_num_elements(subject_ht) <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(zend_hash_num_elements(subject_ht)) as *mut zend_array
            }
        } else {
            _zend_new_array(zend_hash_num_elements(subject_ht)) as *mut zend_array
        };
        let mut __z_0: *mut zval = return_value;
        (*__z_0).value.arr = __arr as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
        let mut return_value_ht: *mut HashTable = (*return_value).value.arr as *mut HashTable;
        let mut __ht: *const HashTable = subject_ht;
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
        let mut __z_1: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize)
            as *mut zval;
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z_1;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z_1 = __z_1.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z_1 as *mut Bucket;
                __z_1 = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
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
                num_key = __h;
                string_key = __key;
                subject_entry = _z;
                old_replace_count = replace_count;
                let mut tmp_subject_entry_str: *mut zend_string =
                    ::core::ptr::null_mut::<zend_string>();
                let mut subject_entry_str: *mut zend_string =
                    zval_get_tmp_string(subject_entry as *mut zval, &raw mut tmp_subject_entry_str);
                result = php_replace_in_subject(
                    regex_str,
                    regex_ht,
                    replace_str,
                    replace_ht,
                    subject_entry_str,
                    limit as size_t,
                    &raw mut replace_count,
                );
                if php_zend_type_core::ptr_is_present(result.is_null()) {
                    if !is_filter || replace_count > old_replace_count {
                        let mut __z_2: *mut zval = &raw mut zv;
                        let mut __s_0: *mut zend_string = result;
                        (*__z_2).value.str_0 = __s_0 as *mut zend_string;
                        (*__z_2).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                        {
                            IS_INTERNED_STRING_EX
                        } else {
                            IS_STRING_EX
                        }) as uint32_t;
                        if php_zend_type_core::ptr_is_present(string_key.is_null()) {
                            zend_hash_add_new(
                                return_value_ht,
                                string_key as *mut zend_string,
                                &raw mut zv,
                            );
                        } else {
                            zend_hash_index_add_new(return_value_ht, num_key, &raw mut zv);
                        }
                    } else {
                        zend_string_release_ex(
                            result as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                    }
                }
                zend_tmp_string_release(tmp_subject_entry_str);
            }
            _count = _count.wrapping_sub(1);
        }
    }
    if php_zend_type_core::ptr_is_present(zcount.is_null()) {
        let mut current_block_83: u64;
        let mut _zv: *mut zval = zcount;
        if 1 as ::core::ffi::c_int != 0
            || (zval_get_type(_zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            let mut ref_0: *mut zend_reference = (*_zv).value.ref_0;
            if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                zend_try_assign_typed_ref_long(ref_0, replace_count as zend_long);
                current_block_83 = 18383263831861166299;
            } else {
                _zv = &raw mut (*ref_0).val as *mut zval;
                current_block_83 = 15514718523126015390;
            }
        } else {
            current_block_83 = 15514718523126015390;
        }
        match current_block_83 {
            15514718523126015390 => {
                zval_ptr_safe_dtor(_zv as *mut zval);
                let mut __z_3: *mut zval = _zv;
                (*__z_3).value.lval = replace_count as zend_long;
                (*__z_3).u1.type_info = IS_LONG as uint32_t;
            }
            _ => {}
        }
    }
}
unsafe extern "C" fn preg_replace_common(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut is_filter: bool,
) {
    let mut regex_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut replace_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut subject_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut regex_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut replace_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut subject_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut limit: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    let mut zcount: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 3 as uint32_t;
    let mut _max_num_args: uint32_t = 5 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_160: u64;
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
                current_block_160 = 7198204517578597543;
            } else {
                current_block_160 = 12147880666119273379;
            }
        } else {
            current_block_160 = 12147880666119273379;
        }
        match current_block_160 {
            7198204517578597543 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_array_ht_or_str(
                    _arg,
                    &raw mut regex_ht,
                    &raw mut regex_str,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_160 = 7198204517578597543;
                        } else {
                            current_block_160 = 13678349939556791712;
                        }
                    } else {
                        current_block_160 = 13678349939556791712;
                    }
                    match current_block_160 {
                        7198204517578597543 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_array_ht_or_str(
                                _arg,
                                &raw mut replace_ht,
                                &raw mut replace_str,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_160 = 7198204517578597543;
                                    } else {
                                        current_block_160 = 726525485109251713;
                                    }
                                } else {
                                    current_block_160 = 726525485109251713;
                                }
                                match current_block_160 {
                                    7198204517578597543 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_array_ht_or_str(
                                            _arg,
                                            &raw mut subject_ht,
                                            &raw mut subject_str,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_ARRAY_OR_STRING_OR_NULL
                                                    as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _optional = 1 as ::core::ffi::c_int != 0;
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    current_block_160 = 7198204517578597543;
                                                } else {
                                                    current_block_160 = 4751196792806374320;
                                                }
                                            } else {
                                                current_block_160 = 4751196792806374320;
                                            }
                                            match current_block_160 {
                                                7198204517578597543 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_long(
                                                        _arg,
                                                        &raw mut limit,
                                                        &raw mut _dummy,
                                                        0 as ::core::ffi::c_int != 0,
                                                        _i,
                                                    )
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        _expected_type = (if 0 as ::core::ffi::c_int
                                                            != 0
                                                        {
                                                            Z_EXPECTED_LONG_OR_NULL
                                                                as ::core::ffi::c_int
                                                        } else {
                                                            Z_EXPECTED_LONG as ::core::ffi::c_int
                                                        })
                                                            as zend_expected_type;
                                                        _error_code = ZPP_ERROR_WRONG_ARG;
                                                    } else {
                                                        _i = _i.wrapping_add(1);
                                                        if _optional {
                                                            if (_i > _num_args)
                                                                as ::core::ffi::c_int
                                                                as ::core::ffi::c_long
                                                                != 0
                                                            {
                                                                current_block_160 =
                                                                    7198204517578597543;
                                                            } else {
                                                                current_block_160 =
                                                                    7157669805658135323;
                                                            }
                                                        } else {
                                                            current_block_160 = 7157669805658135323;
                                                        }
                                                        match current_block_160 {
                                                            7198204517578597543 => {}
                                                            _ => {
                                                                _real_arg = _real_arg.offset(1);
                                                                _arg = _real_arg;
                                                                zend_parse_arg_zval_deref(
                                                                    _arg,
                                                                    &raw mut zcount,
                                                                    0 as ::core::ffi::c_int != 0,
                                                                );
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    _preg_replace_common(
        return_value,
        regex_ht,
        regex_str,
        replace_ht,
        replace_str,
        subject_ht,
        subject_str,
        limit,
        zcount,
        is_filter,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_preg_replace(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    preg_replace_common(execute_data, return_value, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zflf_preg_replace_3(
    mut return_value: *mut zval,
    mut arg1: *mut zval,
    mut arg2: *mut zval,
    mut arg3: *mut zval,
) {
    let mut current_block: u64;
    let mut regex_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut replace_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut subject_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut regex_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut replace_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut subject_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut regex_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut replace_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut subject_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if zval_get_type(arg1) as ::core::ffi::c_int == IS_STRING {
        regex_ht = ::core::ptr::null_mut::<HashTable>();
        regex_str = (*arg1).value.str_0 as *mut zend_string;
        current_block = 11584701595673473500;
    } else if (zval_get_type(arg1) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        regex_ht = (*arg1).value.arr as *mut HashTable;
        regex_str = ::core::ptr::null_mut::<zend_string>();
        current_block = 11584701595673473500;
    } else {
        regex_ht = ::core::ptr::null_mut::<HashTable>();
        let mut _z1: *mut zval = &raw mut regex_tmp;
        let mut _z2: *const zval = arg1;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        arg1 = &raw mut regex_tmp;
        if !zend_flf_parse_arg_str_slow(arg1, &raw mut regex_str, 1 as uint32_t) {
            zend_wrong_parameter_type_error(1 as uint32_t, Z_EXPECTED_ARRAY_OR_STRING, arg1);
            current_block = 16203797167131938757;
        } else {
            current_block = 11584701595673473500;
        }
    }
    match current_block {
        11584701595673473500 => {
            if zval_get_type(arg2) as ::core::ffi::c_int == IS_STRING {
                replace_ht = ::core::ptr::null_mut::<HashTable>();
                replace_str = (*arg2).value.str_0 as *mut zend_string;
                current_block = 6450597802325118133;
            } else if (zval_get_type(arg2) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                replace_ht = (*arg2).value.arr as *mut HashTable;
                replace_str = ::core::ptr::null_mut::<zend_string>();
                current_block = 6450597802325118133;
            } else {
                replace_ht = ::core::ptr::null_mut::<HashTable>();
                let mut _z1_0: *mut zval = &raw mut replace_tmp;
                let mut _z2_0: *const zval = arg2;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if php_zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc_0).gc);
                }
                arg2 = &raw mut replace_tmp;
                if !zend_flf_parse_arg_str_slow(arg2, &raw mut replace_str, 2 as uint32_t) {
                    zend_wrong_parameter_type_error(
                        2 as uint32_t,
                        Z_EXPECTED_ARRAY_OR_STRING,
                        arg2,
                    );
                    current_block = 16203797167131938757;
                } else {
                    current_block = 6450597802325118133;
                }
            }
            match current_block {
                16203797167131938757 => {}
                _ => {
                    if zval_get_type(arg3) as ::core::ffi::c_int == IS_STRING {
                        subject_ht = ::core::ptr::null_mut::<HashTable>();
                        subject_str = (*arg3).value.str_0 as *mut zend_string;
                        current_block = 11441799814184323368;
                    } else if (zval_get_type(arg3) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        subject_ht = (*arg3).value.arr as *mut HashTable;
                        subject_str = ::core::ptr::null_mut::<zend_string>();
                        current_block = 11441799814184323368;
                    } else {
                        subject_ht = ::core::ptr::null_mut::<HashTable>();
                        let mut _z1_1: *mut zval = &raw mut subject_tmp;
                        let mut _z2_1: *const zval = arg3;
                        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                        (*_z1_1).value.counted = _gc_1;
                        (*_z1_1).u1.type_info = _t_1;
                        if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
                            zend_gc_addref(&raw mut (*_gc_1).gc);
                        }
                        arg3 = &raw mut subject_tmp;
                        if !zend_flf_parse_arg_str_slow(arg3, &raw mut subject_str, 3 as uint32_t) {
                            zend_wrong_parameter_type_error(
                                3 as uint32_t,
                                Z_EXPECTED_ARRAY_OR_STRING,
                                arg3,
                            );
                            current_block = 16203797167131938757;
                        } else {
                            current_block = 11441799814184323368;
                        }
                    }
                    match current_block {
                        16203797167131938757 => {}
                        _ => {
                            _preg_replace_common(
                                return_value,
                                regex_ht,
                                regex_str,
                                replace_ht,
                                replace_str,
                                subject_ht,
                                subject_str,
                                -(1 as ::core::ffi::c_int) as zend_long,
                                ::core::ptr::null_mut::<zval>(),
                                false_0 != 0,
                            );
                        }
                    }
                }
            }
        }
        _ => {}
    }
    if (arg1 == &raw mut regex_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg1 as *mut zval);
    }
    if (arg2 == &raw mut replace_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg2 as *mut zval);
    }
    if (arg3 == &raw mut subject_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg3 as *mut zval);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_preg_replace_callback(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zcount: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut regex_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut regex_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut subject_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut subject_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut limit: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    let mut flags: zend_long = 0 as zend_long;
    let mut replace_count: size_t = 0;
    let mut fci: zend_fcall_info = empty_fcall_info;
    let mut fcc: zend_fcall_info_cache = empty_fcall_info_cache;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 3 as uint32_t;
    let mut _max_num_args: uint32_t = 6 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_192: u64;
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
                current_block_192 = 7147782476509834402;
            } else {
                current_block_192 = 1109700713171191020;
            }
        } else {
            current_block_192 = 1109700713171191020;
        }
        match current_block_192 {
            7147782476509834402 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_array_ht_or_str(
                    _arg,
                    &raw mut regex_ht,
                    &raw mut regex_str,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_192 = 7147782476509834402;
                        } else {
                            current_block_192 = 12556861819962772176;
                        }
                    } else {
                        current_block_192 = 12556861819962772176;
                    }
                    match current_block_192 {
                        7147782476509834402 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_func(
                                _arg,
                                &raw mut fci,
                                &raw mut fcc,
                                0 as ::core::ffi::c_int != 0,
                                &raw mut _error,
                                1 as ::core::ffi::c_int != 0,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                if php_zend_type_core::ptr_is_absent(_error.is_null()) {
                                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                        Z_EXPECTED_FUNC_OR_NULL as ::core::ffi::c_int
                                    } else {
                                        Z_EXPECTED_FUNC as ::core::ffi::c_int
                                    })
                                        as zend_expected_type;
                                    _error_code = ZPP_ERROR_WRONG_ARG;
                                } else {
                                    _error_code = if 0 as ::core::ffi::c_int != 0 {
                                        ZPP_ERROR_WRONG_CALLBACK_OR_NULL
                                    } else {
                                        ZPP_ERROR_WRONG_CALLBACK
                                    };
                                }
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_192 = 7147782476509834402;
                                    } else {
                                        current_block_192 = 9879896046554623444;
                                    }
                                } else {
                                    current_block_192 = 9879896046554623444;
                                }
                                match current_block_192 {
                                    7147782476509834402 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_array_ht_or_str(
                                            _arg,
                                            &raw mut subject_ht,
                                            &raw mut subject_str,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_ARRAY_OR_STRING_OR_NULL
                                                    as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _optional = 1 as ::core::ffi::c_int != 0;
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    current_block_192 = 7147782476509834402;
                                                } else {
                                                    current_block_192 = 12079920068676227593;
                                                }
                                            } else {
                                                current_block_192 = 12079920068676227593;
                                            }
                                            match current_block_192 {
                                                7147782476509834402 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_long(
                                                        _arg,
                                                        &raw mut limit,
                                                        &raw mut _dummy,
                                                        0 as ::core::ffi::c_int != 0,
                                                        _i,
                                                    )
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        _expected_type = (if 0 as ::core::ffi::c_int
                                                            != 0
                                                        {
                                                            Z_EXPECTED_LONG_OR_NULL
                                                                as ::core::ffi::c_int
                                                        } else {
                                                            Z_EXPECTED_LONG as ::core::ffi::c_int
                                                        })
                                                            as zend_expected_type;
                                                        _error_code = ZPP_ERROR_WRONG_ARG;
                                                    } else {
                                                        _i = _i.wrapping_add(1);
                                                        if _optional {
                                                            if (_i > _num_args)
                                                                as ::core::ffi::c_int
                                                                as ::core::ffi::c_long
                                                                != 0
                                                            {
                                                                current_block_192 =
                                                                    7147782476509834402;
                                                            } else {
                                                                current_block_192 =
                                                                    939350892795860671;
                                                            }
                                                        } else {
                                                            current_block_192 = 939350892795860671;
                                                        }
                                                        match current_block_192 {
                                                            7147782476509834402 => {}
                                                            _ => {
                                                                _real_arg = _real_arg.offset(1);
                                                                _arg = _real_arg;
                                                                zend_parse_arg_zval_deref(
                                                                    _arg,
                                                                    &raw mut zcount,
                                                                    0 as ::core::ffi::c_int != 0,
                                                                );
                                                                _i = _i.wrapping_add(1);
                                                                if _optional {
                                                                    if (_i > _num_args)
                                                                        as ::core::ffi::c_int
                                                                        as ::core::ffi::c_long
                                                                        != 0
                                                                    {
                                                                        current_block_192 =
                                                                            7147782476509834402;
                                                                    } else {
                                                                        current_block_192 =
                                                                            6644752249785531703;
                                                                    }
                                                                } else {
                                                                    current_block_192 =
                                                                        6644752249785531703;
                                                                }
                                                                match current_block_192 {
                                                                    7147782476509834402 => {}
                                                                    _ => {
                                                                        _real_arg =
                                                                            _real_arg.offset(1);
                                                                        _arg = _real_arg;
                                                                        if !zend_parse_arg_long(
                                                                            _arg,
                                                                            &raw mut flags,
                                                                            &raw mut _dummy,
                                                                            0 as ::core::ffi::c_int
                                                                                != 0,
                                                                            _i,
                                                                        )
                                                                            as ::core::ffi::c_int
                                                                            as ::core::ffi::c_long
                                                                            != 0
                                                                        {
                                                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                                                            } else {
                                                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                                                            }) as zend_expected_type;
                                                                            _error_code =
                                                                                ZPP_ERROR_WRONG_ARG;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    replace_count = php_preg_replace_func_impl(
        return_value,
        regex_str,
        regex_ht,
        &raw mut fci,
        &raw mut fcc,
        subject_str,
        subject_ht,
        limit,
        flags,
    );
    if php_zend_type_core::ptr_is_present(zcount.is_null()) {
        let mut current_block_210: u64;
        let mut _zv_5: *mut zval = zcount;
        if 1 as ::core::ffi::c_int != 0
            || (zval_get_type(_zv_5) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            let mut ref_0: *mut zend_reference = (*_zv_5).value.ref_0;
            if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                zend_try_assign_typed_ref_long(ref_0, replace_count as zend_long);
                current_block_210 = 3394879260523277635;
            } else {
                _zv_5 = &raw mut (*ref_0).val as *mut zval;
                current_block_210 = 6930811285952240378;
            }
        } else {
            current_block_210 = 6930811285952240378;
        }
        match current_block_210 {
            6930811285952240378 => {
                zval_ptr_safe_dtor(_zv_5 as *mut zval);
                let mut __z_5: *mut zval = _zv_5;
                (*__z_5).value.lval = replace_count as zend_long;
                (*__z_5).u1.type_info = IS_LONG as uint32_t;
            }
            _ => {}
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_preg_replace_callback_array(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut current_block: u64;
    let mut replace: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zcount: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut pattern: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut subject_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut subject_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut str_idx_regex: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut limit: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    let mut flags: zend_long = 0 as zend_long;
    let mut replace_count: size_t = 0 as size_t;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 5 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_158: u64;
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
                current_block_158 = 7848525887314104415;
            } else {
                current_block_158 = 5601891728916014340;
            }
        } else {
            current_block_158 = 5601891728916014340;
        }
        match current_block_158 {
            7848525887314104415 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_array_ht(
                    _arg,
                    &raw mut pattern,
                    0 as ::core::ffi::c_int != 0,
                    0 as ::core::ffi::c_int != 0,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_ARRAY as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_158 = 7848525887314104415;
                        } else {
                            current_block_158 = 3689906465960840878;
                        }
                    } else {
                        current_block_158 = 3689906465960840878;
                    }
                    match current_block_158 {
                        7848525887314104415 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_array_ht_or_str(
                                _arg,
                                &raw mut subject_ht,
                                &raw mut subject_str,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_158 = 7848525887314104415;
                                    } else {
                                        current_block_158 = 16108440464692313034;
                                    }
                                } else {
                                    current_block_158 = 16108440464692313034;
                                }
                                match current_block_158 {
                                    7848525887314104415 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut limit,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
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
                                        } else {
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    current_block_158 = 7848525887314104415;
                                                } else {
                                                    current_block_158 = 4983594971376015098;
                                                }
                                            } else {
                                                current_block_158 = 4983594971376015098;
                                            }
                                            match current_block_158 {
                                                7848525887314104415 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    zend_parse_arg_zval_deref(
                                                        _arg,
                                                        &raw mut zcount,
                                                        0 as ::core::ffi::c_int != 0,
                                                    );
                                                    _i = _i.wrapping_add(1);
                                                    if _optional {
                                                        if (_i > _num_args) as ::core::ffi::c_int
                                                            as ::core::ffi::c_long
                                                            != 0
                                                        {
                                                            current_block_158 = 7848525887314104415;
                                                        } else {
                                                            current_block_158 =
                                                                16981061190961355901;
                                                        }
                                                    } else {
                                                        current_block_158 = 16981061190961355901;
                                                    }
                                                    match current_block_158 {
                                                        7848525887314104415 => {}
                                                        _ => {
                                                            _real_arg = _real_arg.offset(1);
                                                            _arg = _real_arg;
                                                            if !zend_parse_arg_long(
                                                                _arg,
                                                                &raw mut flags,
                                                                &raw mut _dummy,
                                                                0 as ::core::ffi::c_int != 0,
                                                                _i,
                                                            )
                                                                as ::core::ffi::c_int
                                                                as ::core::ffi::c_long
                                                                != 0
                                                            {
                                                                _expected_type = (if 0
                                                                    as ::core::ffi::c_int
                                                                    != 0
                                                                {
                                                                    Z_EXPECTED_LONG_OR_NULL
                                                                        as ::core::ffi::c_int
                                                                } else {
                                                                    Z_EXPECTED_LONG
                                                                        as ::core::ffi::c_int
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
                                }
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
    if php_zend_type_core::ptr_is_present(subject_ht.is_null()) {
        zend_gc_try_addref(&raw mut (*subject_ht).gc);
    } else {
        zend_gc_try_addref(&raw mut (*subject_str).gc);
    }
    let mut __ht: *const HashTable = pattern;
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
    let mut __z_4: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize)
        as *mut zval;
    let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
    loop {
        if !(php_zend_type_core::value_is_positive(_count)) {
            current_block = 8198132709790508511;
            break;
        }
        let mut _z: *mut zval = __z_4;
        if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            __z_4 = __z_4.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z_4 as *mut Bucket;
            __z_4 = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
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
            str_idx_regex = __key;
            replace = _z;
            if php_zend_type_core::ptr_is_absent(str_idx_regex.is_null()) {
                zend_argument_type_error(
                    1 as uint32_t,
                    b"must contain only string patterns as keys\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                current_block = 651697475994141967;
                break;
            } else {
                let mut fcc: zend_fcall_info_cache = empty_fcall_info_cache;
                let mut fci: zend_fcall_info = empty_fcall_info;
                fci.size = ::core::mem::size_of::<zend_fcall_info>() as usize as size_t;
                let mut _z1: *mut zval = &raw mut fci.function_name;
                let mut _z2: *const zval = replace;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                if !zend_is_callable_ex(
                    replace,
                    ::core::ptr::null_mut::<zend_object>(),
                    0 as uint32_t,
                    ::core::ptr::null_mut::<*mut zend_string>(),
                    &raw mut fcc,
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                ) {
                    zend_argument_type_error(
                        1 as uint32_t,
                        b"must contain only valid callbacks\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    current_block = 651697475994141967;
                    break;
                } else {
                    let mut retval: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    replace_count = replace_count.wrapping_add(php_preg_replace_func_impl(
                        &raw mut retval,
                        str_idx_regex,
                        ::core::ptr::null::<HashTable>(),
                        &raw mut fci,
                        &raw mut fcc,
                        subject_str,
                        subject_ht,
                        limit,
                        flags,
                    ));
                    zend_release_fcall_info_cache(&raw mut fcc);
                    match zval_get_type(&raw mut retval) as ::core::ffi::c_int {
                        IS_ARRAY => {
                            zend_array_release(subject_ht as *mut zend_array);
                            subject_ht = retval.value.arr as *mut HashTable;
                        }
                        IS_STRING => {
                            zend_string_release(subject_str as *mut zend_string);
                            subject_str = retval.value.str_0 as *mut zend_string;
                        }
                        IS_NULL => {
                            (*return_value).u1.type_info = IS_NULL as uint32_t;
                            current_block = 651697475994141967;
                            break;
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                        current_block = 651697475994141967;
                        break;
                    }
                }
            }
        }
        _count = _count.wrapping_sub(1);
    }
    match current_block {
        651697475994141967 => {
            if php_zend_type_core::ptr_is_present(subject_ht.is_null()) {
                zend_array_release(subject_ht as *mut zend_array);
            } else {
                zend_string_release(subject_str as *mut zend_string);
            }
            return;
        }
        _ => {
            if php_zend_type_core::ptr_is_present(zcount.is_null()) {
                let mut current_block_219: u64;
                let mut _zv_4: *mut zval = zcount;
                if 1 as ::core::ffi::c_int != 0
                    || (zval_get_type(_zv_4) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                {
                    let mut ref_0: *mut zend_reference = (*_zv_4).value.ref_0;
                    if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        zend_try_assign_typed_ref_long(ref_0, replace_count as zend_long);
                        current_block_219 = 16304063406973696512;
                    } else {
                        _zv_4 = &raw mut (*ref_0).val as *mut zval;
                        current_block_219 = 4746208608892471902;
                    }
                } else {
                    current_block_219 = 4746208608892471902;
                }
                match current_block_219 {
                    4746208608892471902 => {
                        zval_ptr_safe_dtor(_zv_4 as *mut zval);
                        let mut __z_5: *mut zval = _zv_4;
                        (*__z_5).value.lval = replace_count as zend_long;
                        (*__z_5).u1.type_info = IS_LONG as uint32_t;
                    }
                    _ => {}
                }
            }
            if php_zend_type_core::ptr_is_present(subject_ht.is_null()) {
                let mut __arr_4: *mut zend_array = subject_ht as *mut zend_array;
                let mut __z_6: *mut zval = return_value;
                (*__z_6).value.arr = __arr_4 as *mut zend_array;
                (*__z_6).u1.type_info = IS_ARRAY_EX as uint32_t;
                if php_zend_type_core::flags_any_set(zval_gc_flags((*subject_ht).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t)
                {
                    (*return_value).u1.v.type_flags = 0 as uint8_t;
                }
                return;
            } else {
                let mut __z_7: *mut zval = return_value;
                let mut __s: *mut zend_string = subject_str;
                (*__z_7).value.str_0 = __s as *mut zend_string;
                (*__z_7).u1.type_info =
                    (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                        IS_INTERNED_STRING_EX
                    } else {
                        IS_STRING_EX
                    }) as uint32_t;
                return;
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_preg_filter(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    preg_replace_common(execute_data, return_value, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_preg_split(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut regex: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut subject: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut limit_val: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    let mut flags: zend_long = 0 as zend_long;
    let mut pce: *mut pcre_cache_entry = ::core::ptr::null_mut::<pcre_cache_entry>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_129: u64;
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
                current_block_129 = 13454018412769612774;
            } else {
                current_block_129 = 5601891728916014340;
            }
        } else {
            current_block_129 = 5601891728916014340;
        }
        match current_block_129 {
            13454018412769612774 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut regex, 0 as ::core::ffi::c_int != 0, _i)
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
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_129 = 13454018412769612774;
                        } else {
                            current_block_129 = 3689906465960840878;
                        }
                    } else {
                        current_block_129 = 3689906465960840878;
                    }
                    match current_block_129 {
                        13454018412769612774 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut subject,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_129 = 13454018412769612774;
                                    } else {
                                        current_block_129 = 6033931424626438518;
                                    }
                                } else {
                                    current_block_129 = 6033931424626438518;
                                }
                                match current_block_129 {
                                    13454018412769612774 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut limit_val,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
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
                                        } else {
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    current_block_129 = 13454018412769612774;
                                                } else {
                                                    current_block_129 = 3812947724376655173;
                                                }
                                            } else {
                                                current_block_129 = 3812947724376655173;
                                            }
                                            match current_block_129 {
                                                13454018412769612774 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_long(
                                                        _arg,
                                                        &raw mut flags,
                                                        &raw mut _dummy,
                                                        0 as ::core::ffi::c_int != 0,
                                                        _i,
                                                    )
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        _expected_type = (if 0 as ::core::ffi::c_int
                                                            != 0
                                                        {
                                                            Z_EXPECTED_LONG_OR_NULL
                                                                as ::core::ffi::c_int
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
    pce = pcre_get_compiled_regex_cache(regex);
    if php_zend_type_core::ptr_is_absent(pce.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*pce).refcount = (*pce).refcount.wrapping_add(1);
    php_pcre_split_impl(pce, subject, return_value, limit_val, flags);
    (*pce).refcount = (*pce).refcount.wrapping_sub(1);
}
#[no_mangle]
pub unsafe extern "C" fn php_pcre_split_impl(
    mut pce: *mut pcre_cache_entry,
    mut subject_str: *mut zend_string,
    mut return_value: *mut zval,
    mut limit_val: zend_long,
    mut flags: zend_long,
) {
    let mut offsets: *mut size_t = ::core::ptr::null_mut::<size_t>();
    let mut current_block: u64;
    let mut options: uint32_t = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut start_offset: size_t = 0;
    let mut last_match_offset: size_t = 0;
    let mut no_empty: uint32_t = 0;
    let mut delim_capture: uint32_t = 0;
    let mut offset_capture: uint32_t = 0;
    let mut num_subpats: uint32_t = 0;
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut match_data: *mut pcre2_match_data_8 = ::core::ptr::null_mut::<pcre2_match_data_8>();
    let mut old_mdata_used: bool = false;
    let mut subject: *mut ::core::ffi::c_char =
        &raw mut (*subject_str).val as *mut ::core::ffi::c_char;
    no_empty = (flags & PREG_SPLIT_NO_EMPTY as zend_long) as uint32_t;
    delim_capture = (flags & PREG_SPLIT_DELIM_CAPTURE as zend_long) as uint32_t;
    offset_capture = (flags & PREG_SPLIT_OFFSET_CAPTURE as zend_long) as uint32_t;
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
    let mut return_value_ht: *mut HashTable = (*return_value).value.arr as *mut HashTable;
    num_subpats = (*pce).capture_count.wrapping_add(1 as uint32_t);
    start_offset = 0 as size_t;
    last_match_offset = 0 as size_t;
    pcre_globals.error_code = PHP_PCRE_NO_ERROR;
    if limit_val == -(1 as ::core::ffi::c_int) as zend_long {
        current_block = 6057473163062296781;
    } else if php_zend_type_core::value_is_zero(limit_val) {
        limit_val = -(1 as ::core::ffi::c_int) as zend_long;
        current_block = 6057473163062296781;
    } else if limit_val <= 1 as zend_long {
        current_block = 4631121099549531995;
    } else {
        current_block = 6057473163062296781;
    }
    match current_block {
        6057473163062296781 => {
            old_mdata_used = mdata_used;
            if !old_mdata_used && num_subpats <= PHP_PCRE_PREALLOC_MDATA_SIZE as uint32_t {
                mdata_used = true_0 != 0;
                match_data = mdata;
            } else {
                match_data =
                    php_pcre2_match_data_create_from_pattern((*pce).re, pcre_globals.gctx_zmm);
                if php_zend_type_core::ptr_is_absent(match_data.is_null()) {
                    pcre_globals.error_code = PHP_PCRE_INTERNAL_ERROR;
                    zval_ptr_dtor(return_value as *mut zval);
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
            }
            options = (if php_zend_type_core::flags_any_set((*pce).compile_options, PCRE2_UTF as uint32_t) {
                0 as ::core::ffi::c_uint
            } else {
                PCRE2_NO_UTF_CHECK
            }) as uint32_t;
            offsets = php_pcre2_get_ovector_pointer(match_data) as *mut size_t;
            if php_zend_type_core::flags_any_set((*pce).preg_options, PREG_JIT as uint32_t) && php_zend_type_core::value_is_nonzero(options) {
                count = php_pcre2_jit_match(
                    (*pce).re,
                    subject as PCRE2_SPTR8,
                    (*subject_str).len,
                    start_offset,
                    PCRE2_NO_UTF_CHECK as uint32_t,
                    match_data,
                    mctx,
                );
            } else {
                count = php_pcre2_match(
                    (*pce).re,
                    subject as PCRE2_SPTR8,
                    (*subject_str).len,
                    start_offset,
                    options,
                    match_data,
                    mctx,
                );
            }
            let mut current_block_73: u64;
            's_183: loop {
                if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                    != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    pcre_globals.error_code = PHP_PCRE_INTERNAL_ERROR;
                    break;
                } else {
                    if count >= 0 as ::core::ffi::c_int {
                        if (count == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0
                        {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_NOTICE,
                                b"Matched, but too many substrings\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            count = num_subpats as ::core::ffi::c_int;
                        }
                        loop {
                            if (*offsets.offset(1 as ::core::ffi::c_int as isize)
                                < *offsets.offset(0 as ::core::ffi::c_int as isize))
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                pcre_globals.error_code = PHP_PCRE_INTERNAL_ERROR;
                                break 's_183;
                            } else {
                                if php_zend_type_core::value_is_zero(no_empty)
                                    || *offsets.offset(0 as ::core::ffi::c_int as isize)
                                        != last_match_offset
                                {
                                    if php_zend_type_core::value_is_nonzero(offset_capture) {
                                        add_offset_pair(
                                            return_value_ht,
                                            subject,
                                            last_match_offset,
                                            *offsets.offset(0 as ::core::ffi::c_int as isize),
                                            ::core::ptr::null_mut::<zend_string>(),
                                            0 as zend_long,
                                        );
                                    } else {
                                        populate_match_value_str(
                                            &raw mut tmp,
                                            subject,
                                            last_match_offset,
                                            *offsets.offset(0 as ::core::ffi::c_int as isize),
                                        );
                                        zend_hash_next_index_insert_new(
                                            return_value_ht,
                                            &raw mut tmp,
                                        );
                                    }
                                    if limit_val != -(1 as ::core::ffi::c_int) as zend_long {
                                        limit_val -= 1;
                                    }
                                }
                                if php_zend_type_core::value_is_nonzero(delim_capture) {
                                    let mut i: size_t = 0;
                                    i = 1 as size_t;
                                    while i < count as size_t {
                                        if php_zend_type_core::value_is_zero(no_empty)
                                            || *offsets
                                                .offset((2 as size_t).wrapping_mul(i) as isize)
                                                != *offsets.offset(
                                                    (2 as size_t)
                                                        .wrapping_mul(i)
                                                        .wrapping_add(1 as size_t)
                                                        as isize,
                                                )
                                        {
                                            if php_zend_type_core::value_is_nonzero(offset_capture) {
                                                add_offset_pair(
                                                    return_value_ht,
                                                    subject,
                                                    *offsets.offset(
                                                        (2 as size_t).wrapping_mul(i) as isize
                                                    ),
                                                    *offsets.offset(
                                                        (2 as size_t)
                                                            .wrapping_mul(i)
                                                            .wrapping_add(1 as size_t)
                                                            as isize,
                                                    ),
                                                    ::core::ptr::null_mut::<zend_string>(),
                                                    0 as zend_long,
                                                );
                                            } else {
                                                populate_match_value_str(
                                                    &raw mut tmp,
                                                    subject,
                                                    *offsets.offset(
                                                        (2 as size_t).wrapping_mul(i) as isize
                                                    ),
                                                    *offsets.offset(
                                                        (2 as size_t)
                                                            .wrapping_mul(i)
                                                            .wrapping_add(1 as size_t)
                                                            as isize,
                                                    ),
                                                );
                                                zend_hash_next_index_insert_new(
                                                    return_value_ht,
                                                    &raw mut tmp,
                                                );
                                            }
                                        }
                                        i = i.wrapping_add(1);
                                    }
                                }
                                last_match_offset =
                                    *offsets.offset(1 as ::core::ffi::c_int as isize);
                                start_offset = last_match_offset;
                                if !(start_offset
                                    == *offsets.offset(0 as ::core::ffi::c_int as isize))
                                {
                                    current_block_73 = 6033931424626438518;
                                    break;
                                }
                                if limit_val != -(1 as ::core::ffi::c_int) as zend_long
                                    && limit_val <= 1 as zend_long
                                {
                                    break 's_183;
                                }
                                count = php_pcre2_match(
                                    (*pce).re,
                                    subject as PCRE2_SPTR8,
                                    (*subject_str).len,
                                    start_offset,
                                    PCRE2_NO_UTF_CHECK as uint32_t
                                        | PCRE2_NOTEMPTY_ATSTART as uint32_t
                                        | PCRE2_ANCHORED as uint32_t,
                                    match_data,
                                    mctx,
                                );
                                if count >= 0 as ::core::ffi::c_int {
                                    continue;
                                }
                                if count == PCRE2_ERROR_NOMATCH {
                                    current_block_73 = 7189308829251266000;
                                    break;
                                } else {
                                    current_block_73 = 5554076410273963660;
                                    break;
                                }
                            }
                        }
                        match current_block_73 {
                            5554076410273963660 => {}
                            _ => {
                                match current_block_73 {
                                    7189308829251266000 => {
                                        if !(start_offset < (*subject_str).len) {
                                            break;
                                        }
                                        start_offset =
                                            start_offset.wrapping_add(calculate_unit_length(
                                                pce,
                                                subject.offset(start_offset as isize),
                                            ));
                                    }
                                    _ => {}
                                }
                                if limit_val != -(1 as ::core::ffi::c_int) as zend_long
                                    && limit_val <= 1 as zend_long
                                {
                                    break;
                                }
                                if php_zend_type_core::flags_any_set((*pce).preg_options, PREG_JIT as uint32_t) {
                                    count = php_pcre2_jit_match(
                                        (*pce).re,
                                        subject as PCRE2_SPTR8,
                                        (*subject_str).len,
                                        start_offset,
                                        PCRE2_NO_UTF_CHECK as uint32_t,
                                        match_data,
                                        mctx,
                                    );
                                } else {
                                    count = php_pcre2_match(
                                        (*pce).re,
                                        subject as PCRE2_SPTR8,
                                        (*subject_str).len,
                                        start_offset,
                                        PCRE2_NO_UTF_CHECK as uint32_t,
                                        match_data,
                                        mctx,
                                    );
                                }
                                continue;
                            }
                        }
                    } else if count == PCRE2_ERROR_NOMATCH {
                        break;
                    }
                    pcre_handle_exec_error(count);
                    break;
                }
            }
            if match_data != mdata {
                php_pcre2_match_data_free(match_data);
            }
            mdata_used = old_mdata_used;
            if pcre_globals.error_code as ::core::ffi::c_uint
                != PHP_PCRE_NO_ERROR as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                zval_ptr_dtor(return_value as *mut zval);
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        }
        _ => {}
    }
    start_offset = last_match_offset;
    if php_zend_type_core::value_is_zero(no_empty) || start_offset < (*subject_str).len {
        if php_zend_type_core::value_is_nonzero(offset_capture) {
            add_offset_pair(
                return_value_ht,
                subject,
                start_offset,
                (*subject_str).len,
                ::core::ptr::null_mut::<zend_string>(),
                0 as zend_long,
            );
        } else {
            if php_zend_type_core::value_is_zero(start_offset) {
                let mut __z_0: *mut zval = &raw mut tmp;
                let mut __s: *mut zend_string = subject_str;
                (*__z_0).value.str_0 = __s as *mut zend_string;
                if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                    (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                } else {
                    zend_gc_addref(&raw mut (*__s).gc);
                    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
                }
            } else {
                populate_match_value_str(&raw mut tmp, subject, start_offset, (*subject_str).len);
            }
            zend_hash_next_index_insert_new(return_value_ht, &raw mut tmp);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_preg_quote(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut delim: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut in_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut in_str_end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut out_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut extra_len: size_t = 0;
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut q: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut delim_char: ::core::ffi::c_char = '\0' as i32 as ::core::ffi::c_char;
    let mut c: ::core::ffi::c_char = 0;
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
                current_block_71 = 10809827304263610514;
            } else {
                current_block_71 = 2668756484064249700;
            }
        } else {
            current_block_71 = 2668756484064249700;
        }
        match current_block_71 {
            10809827304263610514 => {}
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
                            current_block_71 = 10809827304263610514;
                        } else {
                            current_block_71 = 9627623479216730126;
                        }
                    } else {
                        current_block_71 = 9627623479216730126;
                    }
                    match current_block_71 {
                        10809827304263610514 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut delim,
                                1 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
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
    if php_zend_type_core::value_is_zero((*str).len) {
        let mut __z_1: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_1).value.str_0 = __s as *mut zend_string;
        (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    }
    in_str = &raw mut (*str).val as *mut ::core::ffi::c_char;
    in_str_end = in_str.offset((*str).len as isize);
    if php_zend_type_core::ptr_is_present(delim.is_null()) {
        delim_char = *(&raw mut (*delim).val as *mut ::core::ffi::c_char)
            .offset(0 as ::core::ffi::c_int as isize);
    }
    extra_len = 0 as size_t;
    p = in_str;
    loop {
        c = *p;
        match c as ::core::ffi::c_int {
            46 | 92 | 43 | 42 | 63 | 91 | 94 | 93 | 36 | 40 | 41 | 123 | 125 | 61 | 33 | 62
            | 60 | 124 | 58 | 45 | 35 => {
                extra_len = extra_len.wrapping_add(1);
            }
            0 => {
                extra_len = extra_len.wrapping_add(3 as size_t);
            }
            _ => {
                if c as ::core::ffi::c_int == delim_char as ::core::ffi::c_int {
                    extra_len = extra_len.wrapping_add(1);
                }
            }
        }
        p = p.offset(1);
        if !(p != in_str_end) {
            break;
        }
    }
    if php_zend_type_core::value_is_zero(extra_len) {
        let mut __z_2: *mut zval = return_value;
        let mut __s_0: *mut zend_string = str;
        (*__z_2).value.str_0 = __s_0 as *mut zend_string;
        if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z_2).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s_0).gc);
            (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
        }
        return;
    }
    out_str = zend_string_safe_alloc(
        1 as size_t,
        (*str).len,
        extra_len,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    q = &raw mut (*out_str).val as *mut ::core::ffi::c_char;
    p = in_str;
    loop {
        c = *p;
        match c as ::core::ffi::c_int {
            46 | 92 | 43 | 42 | 63 | 91 | 94 | 93 | 36 | 40 | 41 | 123 | 125 | 61 | 33 | 62
            | 60 | 124 | 58 | 45 | 35 => {
                let fresh11 = q;
                q = q.offset(1);
                *fresh11 = '\\' as i32 as ::core::ffi::c_char;
                let fresh12 = q;
                q = q.offset(1);
                *fresh12 = c;
            }
            0 => {
                let fresh13 = q;
                q = q.offset(1);
                *fresh13 = '\\' as i32 as ::core::ffi::c_char;
                let fresh14 = q;
                q = q.offset(1);
                *fresh14 = '0' as i32 as ::core::ffi::c_char;
                let fresh15 = q;
                q = q.offset(1);
                *fresh15 = '0' as i32 as ::core::ffi::c_char;
                let fresh16 = q;
                q = q.offset(1);
                *fresh16 = '0' as i32 as ::core::ffi::c_char;
            }
            _ => {
                if c as ::core::ffi::c_int == delim_char as ::core::ffi::c_int {
                    let fresh17 = q;
                    q = q.offset(1);
                    *fresh17 = '\\' as i32 as ::core::ffi::c_char;
                }
                let fresh18 = q;
                q = q.offset(1);
                *fresh18 = c;
            }
        }
        p = p.offset(1);
        if !(p != in_str_end) {
            break;
        }
    }
    *q = '\0' as i32 as ::core::ffi::c_char;
    let mut __z_3: *mut zval = return_value;
    let mut __s_1: *mut zend_string = out_str;
    (*__z_3).value.str_0 = __s_1 as *mut zend_string;
    (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_preg_grep(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut regex: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut input: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut flags: zend_long = 0 as zend_long;
    let mut pce: *mut pcre_cache_entry = ::core::ptr::null_mut::<pcre_cache_entry>();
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
    let mut current_block_100: u64;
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
                current_block_100 = 11995618668192240200;
            } else {
                current_block_100 = 12147880666119273379;
            }
        } else {
            current_block_100 = 12147880666119273379;
        }
        match current_block_100 {
            11995618668192240200 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut regex, 0 as ::core::ffi::c_int != 0, _i)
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
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_100 = 11995618668192240200;
                        } else {
                            current_block_100 = 14220266465818359136;
                        }
                    } else {
                        current_block_100 = 14220266465818359136;
                    }
                    match current_block_100 {
                        11995618668192240200 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_array(
                                _arg,
                                &raw mut input,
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
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_100 = 11995618668192240200;
                                    } else {
                                        current_block_100 = 7318352876044315808;
                                    }
                                } else {
                                    current_block_100 = 7318352876044315808;
                                }
                                match current_block_100 {
                                    11995618668192240200 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut flags,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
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
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    pce = pcre_get_compiled_regex_cache(regex);
    if php_zend_type_core::ptr_is_absent(pce.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*pce).refcount = (*pce).refcount.wrapping_add(1);
    php_pcre_grep_impl(pce, input, return_value, flags);
    (*pce).refcount = (*pce).refcount.wrapping_sub(1);
}
#[no_mangle]
pub unsafe extern "C" fn php_pcre_grep_impl(
    mut pce: *mut pcre_cache_entry,
    mut input: *mut zval,
    mut return_value: *mut zval,
    mut flags: zend_long,
) {
    let mut entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut num_subpats: uint32_t = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut options: uint32_t = 0;
    let mut string_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut num_key: zend_ulong = 0;
    let mut invert: bool = false;
    let mut old_mdata_used: bool = false;
    let mut match_data: *mut pcre2_match_data_8 = ::core::ptr::null_mut::<pcre2_match_data_8>();
    invert = if php_zend_type_core::flags_any_set(flags, PREG_GREP_INVERT as zend_long) {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0;
    num_subpats = (*pce).capture_count.wrapping_add(1 as uint32_t);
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
    let mut return_value_ht: *mut HashTable = (*return_value).value.arr as *mut HashTable;
    pcre_globals.error_code = PHP_PCRE_NO_ERROR;
    old_mdata_used = mdata_used;
    if !old_mdata_used && num_subpats <= PHP_PCRE_PREALLOC_MDATA_SIZE as uint32_t {
        mdata_used = true_0 != 0;
        match_data = mdata;
    } else {
        match_data = php_pcre2_match_data_create_from_pattern((*pce).re, pcre_globals.gctx_zmm);
        if php_zend_type_core::ptr_is_absent(match_data.is_null()) {
            pcre_globals.error_code = PHP_PCRE_INTERNAL_ERROR;
            return;
        }
    }
    options = (if php_zend_type_core::flags_any_set((*pce).compile_options, PCRE2_UTF as uint32_t) {
        0 as ::core::ffi::c_uint
    } else {
        PCRE2_NO_UTF_CHECK
    }) as uint32_t;
    let mut __ht: *const HashTable = (*input).value.arr;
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
    let mut __z_0: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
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
            __z_0 = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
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
            num_key = __h;
            string_key = __key;
            entry = _z;
            let mut tmp_subject_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut subject_str: *mut zend_string =
                zval_get_tmp_string(entry as *mut zval, &raw mut tmp_subject_str);
            if php_zend_type_core::flags_any_set((*pce).preg_options, PREG_JIT as uint32_t) && php_zend_type_core::value_is_nonzero(options) {
                count = php_pcre2_jit_match(
                    (*pce).re,
                    &raw mut (*subject_str).val as *mut ::core::ffi::c_char as PCRE2_SPTR8,
                    (*subject_str).len,
                    0 as size_t,
                    PCRE2_NO_UTF_CHECK as uint32_t,
                    match_data,
                    mctx,
                );
            } else {
                count = php_pcre2_match(
                    (*pce).re,
                    &raw mut (*subject_str).val as *mut ::core::ffi::c_char as PCRE2_SPTR8,
                    (*subject_str).len,
                    0 as size_t,
                    options,
                    match_data,
                    mctx,
                );
            }
            if count >= 0 as ::core::ffi::c_int {
                if (count == 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_NOTICE,
                        b"Matched, but too many substrings\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                if !invert {
                    let mut _pz: *mut zval = entry;
                    if php_zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                        zval_addref_p(_pz as *mut zval);
                    }
                    if php_zend_type_core::ptr_is_present(string_key.is_null()) {
                        zend_hash_update(
                            return_value_ht,
                            string_key as *mut zend_string,
                            entry as *mut zval,
                        );
                    } else {
                        zend_hash_index_update(return_value_ht, num_key, entry as *mut zval);
                    }
                }
            } else if count == PCRE2_ERROR_NOMATCH {
                if invert {
                    let mut _pz_0: *mut zval = entry;
                    if php_zend_type_core::value_is_nonzero((*_pz_0).u1.v.type_flags as ::core::ffi::c_int) {
                        zval_addref_p(_pz_0 as *mut zval);
                    }
                    if php_zend_type_core::ptr_is_present(string_key.is_null()) {
                        zend_hash_update(
                            return_value_ht,
                            string_key as *mut zend_string,
                            entry as *mut zval,
                        );
                    } else {
                        zend_hash_index_update(return_value_ht, num_key, entry as *mut zval);
                    }
                }
            } else {
                pcre_handle_exec_error(count);
                zend_tmp_string_release(tmp_subject_str);
                break;
            }
            zend_tmp_string_release(tmp_subject_str);
        }
        _count = _count.wrapping_sub(1);
    }
    if match_data != mdata {
        php_pcre2_match_data_free(match_data);
    }
    mdata_used = old_mdata_used;
}
#[no_mangle]
pub unsafe extern "C" fn zif_preg_last_error(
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
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = pcre_globals.error_code as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_preg_last_error_msg(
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
    let mut _s: *const ::core::ffi::c_char = php_pcre_get_error_msg(pcre_globals.error_code);
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub static mut pcre_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: ::core::ptr::null::<_zend_module_dep>(),
        name: b"pcre\0" as *const u8 as *const ::core::ffi::c_char,
        functions: &raw const ext_functions as *const _zend_function_entry,
        module_startup_func: Some(
            zm_startup_pcre
                as unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
        ),
        module_shutdown_func: Some(
            zm_shutdown_pcre
                as unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
        ),
        request_startup_func: Some(
            zm_activate_pcre
                as unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
        ),
        request_shutdown_func: Some(
            zm_deactivate_pcre
                as unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
        ),
        info_func: Some(zm_info_pcre as unsafe extern "C" fn(*mut zend_module_entry) -> ()),
        version: PHP_PCRE_VERSION.as_ptr(),
        globals_size: ::core::mem::size_of::<zend_pcre_globals>() as size_t,
        globals_ptr: &raw const pcre_globals as *mut zend_pcre_globals as *mut ::core::ffi::c_void,
        globals_ctor: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_pcre_globals) -> ()>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        >(Some(
            zm_globals_ctor_pcre as unsafe extern "C" fn(*mut zend_pcre_globals) -> (),
        )),
        globals_dtor: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_pcre_globals) -> ()>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        >(Some(
            zm_globals_dtor_pcre as unsafe extern "C" fn(*mut zend_pcre_globals) -> (),
        )),
        post_deactivate_func: None,
        module_started: 0 as ::core::ffi::c_int,
        type_0: 0 as ::core::ffi::c_uchar,
        handle: NULL_0,
        module_number: 0 as ::core::ffi::c_int,
        build_id: b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
#[no_mangle]
pub unsafe extern "C" fn php_pcre_mctx() -> *mut pcre2_match_context_8 {
    return mctx;
}
#[no_mangle]
pub unsafe extern "C" fn php_pcre_gctx() -> *mut pcre2_general_context_8 {
    return gctx;
}
#[no_mangle]
pub unsafe extern "C" fn php_pcre_cctx() -> *mut pcre2_compile_context_8 {
    return cctx;
}
#[no_mangle]
pub unsafe extern "C" fn php_pcre_pce_incref(mut pce: *mut pcre_cache_entry) {
    (*pce).refcount = (*pce).refcount.wrapping_add(1);
}
#[no_mangle]
pub unsafe extern "C" fn php_pcre_pce_decref(mut pce: *mut pcre_cache_entry) {
    (*pce).refcount = (*pce).refcount.wrapping_sub(1);
}
#[no_mangle]
pub unsafe extern "C" fn php_pcre_pce_re(mut pce: *mut pcre_cache_entry) -> *mut pcre2_code_8 {
    return (*pce).re;
}
pub const PHP_PCRE_VERSION: [::core::ffi::c_char; 11] = PHP_VERSION;
static mut arginfo_preg_match: [zend_internal_arg_info; 6] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut arginfo_preg_replace: [zend_internal_arg_info; 6] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut arginfo_preg_replace_callback: [zend_internal_arg_info; 7] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 7];
static mut arginfo_preg_replace_callback_array: [zend_internal_arg_info; 6] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 6];
static mut arginfo_preg_split: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_preg_quote: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_preg_grep: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_preg_last_error: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_preg_last_error_msg: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut frameless_function_infos_preg_match: [zend_frameless_function_info; 2] = unsafe {
    [
        zend_frameless_function_info {
            handler: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> ()>,
                *mut ::core::ffi::c_void,
            >(Some(
                zflf_preg_match_2 as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> (),
            )),
            num_args: 2 as uint32_t,
        },
        zend_frameless_function_info {
            handler: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
            num_args: 0,
        },
    ]
};
static mut frameless_function_infos_preg_replace: [zend_frameless_function_info; 2] = unsafe {
    [
        zend_frameless_function_info {
            handler: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval, *mut zval) -> ()>,
                *mut ::core::ffi::c_void,
            >(Some(
                zflf_preg_replace_3
                    as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval, *mut zval) -> (),
            )),
            num_args: 3 as uint32_t,
        },
        zend_frameless_function_info {
            handler: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
            num_args: 0,
        },
    ]
};
pub static mut ext_functions: [zend_function_entry; 12] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 12];
pub unsafe extern "C" fn register_php_pcre_symbols(mut module_number: ::core::ffi::c_int) {
    zend_register_long_constant(
        b"PREG_PATTERN_ORDER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t).wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PREG_SET_ORDER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PREG_OFFSET_CAPTURE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PREG_UNMATCHED_AS_NULL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PREG_SPLIT_NO_EMPTY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PREG_SPLIT_DELIM_CAPTURE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PREG_SPLIT_OFFSET_CAPTURE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PREG_GREP_INVERT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PREG_NO_ERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t).wrapping_sub(1 as size_t),
        PHP_PCRE_NO_ERROR as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PREG_INTERNAL_ERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t).wrapping_sub(1 as size_t),
        PHP_PCRE_INTERNAL_ERROR as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PREG_BACKTRACK_LIMIT_ERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t).wrapping_sub(1 as size_t),
        PHP_PCRE_BACKTRACK_LIMIT_ERROR as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PREG_RECURSION_LIMIT_ERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t).wrapping_sub(1 as size_t),
        PHP_PCRE_RECURSION_LIMIT_ERROR as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PREG_BAD_UTF8_ERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t).wrapping_sub(1 as size_t),
        PHP_PCRE_BAD_UTF8_ERROR as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PREG_BAD_UTF8_OFFSET_ERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t).wrapping_sub(1 as size_t),
        PHP_PCRE_BAD_UTF8_OFFSET_ERROR as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PREG_JIT_STACKLIMIT_ERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t).wrapping_sub(1 as size_t),
        PHP_PCRE_JIT_STACKLIMIT_ERROR as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PCRE_VERSION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        php_pcre_version,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PCRE_VERSION_MAJOR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t).wrapping_sub(1 as size_t),
        10 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PCRE_VERSION_MINOR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t).wrapping_sub(1 as size_t),
        // Round 22: restored to 44 — the binary now links PCRE2
        // 10.44 from ~/.local/pcre2 (see build.rs), the same version
        // as the oracle's bundled pcre2lib, so PCRE_VERSION reports
        // "10.44" and version-gated tests (e.g. the caseless-restrict
        // test, which needs >= 10.43) run instead of skipping.
        44 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_bool_constant(
        b"PCRE_JIT_SUPPORT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
}
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const PHP_VERSION: [::core::ffi::c_char; 11] =
    unsafe { ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"8.5.14-dev\0") };
unsafe extern "C" fn run_static_initializers() {
    ini_entries = [
        _zend_ini_entry_def {
            name: b"pcre.backtrack_limit\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBacktrackLimit
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 56 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut pcre_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1000000\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"pcre.recursion_limit\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateRecursionLimit
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 64 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut pcre_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"100000\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"pcre.jit\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateJit
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 72 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut pcre_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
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
    ext_functions = [
        _zend_function_entry {
            fname: b"preg_match\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_preg_match as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_preg_match as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: &raw const frameless_function_infos_preg_match
                as *const zend_frameless_function_info,
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"preg_match_all\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_preg_match_all as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_preg_match as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"preg_replace\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_preg_replace as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_preg_replace as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: &raw const frameless_function_infos_preg_replace
                as *const zend_frameless_function_info,
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"preg_filter\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_preg_filter as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_preg_replace as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"preg_replace_callback\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_preg_replace_callback
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_preg_replace_callback as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"preg_replace_callback_array\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_preg_replace_callback_array
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_preg_replace_callback_array
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"preg_split\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_preg_split as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_preg_split as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"preg_quote\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_preg_quote as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_preg_quote as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"preg_grep\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_preg_grep as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_preg_grep as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"preg_last_error\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_preg_last_error
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_preg_last_error as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"preg_last_error_msg\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_preg_last_error_msg
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_preg_last_error_msg as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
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
    arginfo_preg_last_error_msg = [_zend_internal_arg_info {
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
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_preg_last_error = [_zend_internal_arg_info {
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
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_preg_grep = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"pattern\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"array\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_preg_quote = [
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
            name: b"str\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"delimiter\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_preg_split = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"pattern\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"subject\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"limit\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_preg_replace_callback_array = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"pattern\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"subject\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"limit\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"count\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_preg_replace_callback = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"pattern\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"callback\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
        _zend_internal_arg_info {
            name: b"subject\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"limit\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"count\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_preg_replace = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"pattern\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"replacement\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"subject\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"limit\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"count\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
    arginfo_preg_match = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"pattern\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"subject\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"matches\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
