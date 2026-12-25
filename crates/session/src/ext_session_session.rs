#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_strtod_bigint {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_encoding {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber_context {
    _private: [u8; 0],
}
#[repr(C)]
pub struct php_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct php_serialize_data {
    _private: [u8; 0],
}
extern "C" {
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn strtoll(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_longlong;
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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strpbrk(
        __s: *const ::core::ffi::c_char,
        __accept: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    static std_object_handlers: zend_object_handlers;
    fn _zend_bailout(filename: *const ::core::ffi::c_char, lineno: uint32_t) -> !;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_type_error(format: *const ::core::ffi::c_char, ...);
    fn zend_register_auto_global(
        name: *mut zend_string,
        jit: bool,
        auto_global_callback: zend_auto_global_callback,
    ) -> zend_result;
    fn zend_register_ini_entries_ex(
        ini_entry: *const zend_ini_entry_def,
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_unregister_ini_entries_ex(
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    );
    fn zend_alter_ini_entry(
        name: *mut zend_string,
        new_value: *mut zend_string,
        modify_type: ::core::ffi::c_int,
        stage: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_alter_ini_entry_ex(
        name: *mut zend_string,
        new_value: *mut zend_string,
        modify_type: ::core::ffi::c_int,
        stage: ::core::ffi::c_int,
        force_change: bool,
    ) -> zend_result;
    fn zend_alter_ini_entry_chars(
        name: *mut zend_string,
        value: *const ::core::ffi::c_char,
        value_length: size_t,
        modify_type: ::core::ffi::c_int,
        stage: ::core::ffi::c_int,
    ) -> zend_result;
    fn display_ini_entries(module: *mut zend_module_entry);
    fn zend_ini_string(
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        orig: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn zend_ini_parse_bool(str: *mut zend_string) -> bool;
    fn zend_ini_parse_quantity_warn(
        value: *mut zend_string,
        setting: *mut zend_string,
    ) -> zend_long;
    fn zend_ini_boolean_displayer_cb(
        ini_entry: *mut zend_ini_entry,
        type_0: ::core::ffi::c_int,
    );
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
    fn OnUpdateLongGEZero(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn OnUpdateReal(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn OnUpdateString(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn OnUpdateStr(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn OnUpdateStrNotEmpty(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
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
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
    );
    fn add_assoc_null_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
    );
    fn add_assoc_bool_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        b: bool,
    );
    fn add_assoc_str_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *mut zend_string,
    );
    fn add_assoc_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
    fn add_assoc_zval_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        value: *mut zval,
    );
    fn add_next_index_str(arg: *mut zval, str: *mut zend_string) -> zend_result;
    fn zend_delete_global_variable(name: *mut zend_string) -> zend_result;
    fn zend_wrong_parameters_none_error();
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
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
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
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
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
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn zend_hash_clean(ht: *mut HashTable);
    fn zend_hash_update(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_update_ind(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn stat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn is_numeric_str_function(
        str: *const zend_string,
        lval: *mut zend_long,
        dval: *mut ::core::ffi::c_double,
    ) -> uint8_t;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_long_to_str(num: zend_long) -> *mut zend_string;
    fn __sigsetjmp(
        __env: *mut __jmp_buf_tag,
        __savemask: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn get_active_function_name() -> *const ::core::ffi::c_char;
    fn zend_get_executed_filename_ex() -> *mut zend_string;
    fn zend_get_executed_lineno() -> uint32_t;
    fn zend_get_constant_str(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
    ) -> *mut zval;
    fn zend_register_long_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        lval: zend_long,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn zend_register_stringl_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        strval: *const ::core::ffi::c_char,
        strlen_0: size_t,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn ap_php_slprintf(
        buf: *mut ::core::ffi::c_char,
        len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn php_output_get_start_filename() -> *const ::core::ffi::c_char;
    fn php_output_get_start_lineno() -> ::core::ffi::c_int;
    fn gettimeofday(
        __tv: *mut timeval,
        __tz: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    static mut core_globals: _php_core_globals;
    fn php_check_open_basedir(path: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    static mut sapi_module: sapi_module_struct;
    static mut sapi_globals: sapi_globals_struct;
    fn sapi_header_op(
        op: sapi_header_op_enum,
        arg: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn sapi_add_header_ex(
        header_line: *const ::core::ffi::c_char,
        header_line_len: size_t,
        duplicate: bool,
        replace: bool,
    ) -> ::core::ffi::c_int;
    fn sapi_get_request_time() -> ::core::ffi::c_double;
    static mut php_rfc1867_callback: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_uint,
            *mut ::core::ffi::c_void,
            *mut *mut ::core::ffi::c_void,
        ) -> zend_result,
    >;
    fn time(__timer: *mut time_t) -> time_t;
    fn gmtime_r(__timer: *const time_t, __tp: *mut tm) -> *mut tm;
    fn php_url_scanner_adapt_single_url(
        url: *const ::core::ffi::c_char,
        urllen: size_t,
        name: *const ::core::ffi::c_char,
        value: *const ::core::ffi::c_char,
        newlen: *mut size_t,
        encode: bool,
    ) -> *mut ::core::ffi::c_char;
    fn php_url_scanner_add_session_var(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        value: *const ::core::ffi::c_char,
        value_len: size_t,
        encode: bool,
    ) -> zend_result;
    fn php_url_scanner_reset_session_var(
        name: *mut zend_string,
        encode: ::core::ffi::c_int,
    ) -> zend_result;
    fn register_user_shutdown_function(
        function_name: *const ::core::ffi::c_char,
        function_len: size_t,
        shutdown_function_entry: *mut php_shutdown_function_entry,
    ) -> bool;
    fn remove_user_shutdown_function(
        function_name: *const ::core::ffi::c_char,
        function_len: size_t,
    ) -> bool;
    fn append_user_shutdown_function(
        shutdown_function_entry: *mut php_shutdown_function_entry,
    ) -> bool;
    fn php_random_bytes(
        bytes: *mut ::core::ffi::c_void,
        size: size_t,
        should_throw: bool,
    ) -> zend_result;
    fn php_var_serialize(
        buf: *mut smart_str,
        struc: *mut zval,
        data: *mut php_serialize_data_t,
    );
    fn php_var_unserialize(
        rval: *mut zval,
        p: *mut *const ::core::ffi::c_uchar,
        max: *const ::core::ffi::c_uchar,
        var_hash: *mut php_unserialize_data_t,
    ) -> ::core::ffi::c_int;
    fn php_var_serialize_init() -> php_serialize_data_t;
    fn php_var_serialize_set_incomplete_classes_only(
        d: php_serialize_data_t,
        incomplete_classes_only: bool,
    );
    fn php_var_serialize_destroy(d: php_serialize_data_t);
    fn php_var_unserialize_init() -> php_unserialize_data_t;
    fn php_var_unserialize_destroy(d: php_unserialize_data_t);
    fn php_var_unserialize_set_incomplete_classes_only(
        d: php_unserialize_data_t,
        incomplete_classes_only: bool,
    );
    fn var_tmp_var(var_hashx: *mut php_unserialize_data_t) -> *mut zval;
    fn zim_SessionHandler_open(
        execute_data: *mut zend_execute_data,
        return_value: *mut zval,
    );
    fn zim_SessionHandler_close(
        execute_data: *mut zend_execute_data,
        return_value: *mut zval,
    );
    fn zim_SessionHandler_read(
        execute_data: *mut zend_execute_data,
        return_value: *mut zval,
    );
    fn zim_SessionHandler_write(
        execute_data: *mut zend_execute_data,
        return_value: *mut zval,
    );
    fn zim_SessionHandler_destroy(
        execute_data: *mut zend_execute_data,
        return_value: *mut zval,
    );
    fn zim_SessionHandler_gc(
        execute_data: *mut zend_execute_data,
        return_value: *mut zval,
    );
    fn zim_SessionHandler_create_sid(
        execute_data: *mut zend_execute_data,
        return_value: *mut zval,
    );
    fn php_random_generate_fallback_seed() -> uint64_t;
    static php_random_algo_pcgoneseq128xslrr64: php_random_algo;
    fn php_random_range(
        engine: php_random_algo_with_state,
        min: zend_long,
        max: zend_long,
    ) -> zend_long;
    fn php_random_pcgoneseq128xslrr64_seed128(
        s: *mut php_random_status_state_pcgoneseq128xslrr64,
        seed: php_random_uint128_t,
    );
    fn php_format_date(
        format: *const ::core::ffi::c_char,
        format_len: size_t,
        ts: time_t,
        localtime: bool,
    ) -> *mut zend_string;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn php_url_encode(s: *const ::core::ffi::c_char, len: size_t) -> *mut zend_string;
    static ps_mod_files: ps_module;
    static ps_mod_user: ps_module;
    fn zend_add_attribute(
        attributes: *mut *mut HashTable,
        name: *mut zend_string,
        argc: uint32_t,
        flags: uint32_t,
        offset: uint32_t,
        lineno: uint32_t,
    ) -> *mut zend_attribute;
}
pub type __uint128_t = u128;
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
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type ssize_t = isize;
pub type time_t = __time_t;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type ptrdiff_t = isize;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_off_t = int64_t;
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
pub type llist_dtor_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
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
pub struct tm {
    pub tm_sec: ::core::ffi::c_int,
    pub tm_min: ::core::ffi::c_int,
    pub tm_hour: ::core::ffi::c_int,
    pub tm_mday: ::core::ffi::c_int,
    pub tm_mon: ::core::ffi::c_int,
    pub tm_year: ::core::ffi::c_int,
    pub tm_wday: ::core::ffi::c_int,
    pub tm_yday: ::core::ffi::c_int,
    pub tm_isdst: ::core::ffi::c_int,
    pub tm_gmtoff: ::core::ffi::c_long,
    pub tm_zone: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
pub type zend_string_init_interned_func_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
>;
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
pub struct _zend_ini_parser_param {
    pub ini_parser_cb: zend_ini_parser_cb_t,
    pub arg: *mut ::core::ffi::c_void,
}
pub type zend_ini_parser_cb_t = Option<
    unsafe extern "C" fn(
        *mut zval,
        *mut zval,
        *mut zval,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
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
pub type zend_auto_global_callback = Option<
    unsafe extern "C" fn(*mut zend_string) -> bool,
>;
pub type zend_module_dep = _zend_module_dep;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream {
    pub ops: *const php_stream_ops,
    pub abstract_0: *mut ::core::ffi::c_void,
    pub readfilters: php_stream_filter_chain,
    pub writefilters: php_stream_filter_chain,
    pub wrapper: *mut php_stream_wrapper,
    pub wrapperthis: *mut ::core::ffi::c_void,
    pub wrapperdata: zval,
    pub is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error: [u8; 2],
    pub mode: [::core::ffi::c_char; 16],
    pub flags: uint32_t,
    pub res: *mut zend_resource,
    pub stdiocast: *mut FILE,
    pub orig_path: *mut ::core::ffi::c_char,
    pub ctx: *mut zend_resource,
    pub position: zend_off_t,
    pub readbuf: *mut ::core::ffi::c_uchar,
    pub readbuflen: size_t,
    pub readpos: zend_off_t,
    pub writepos: zend_off_t,
    pub chunk_size: size_t,
    pub enclosing_stream: *mut _php_stream,
}
// Hand-written bitfield accessors (round 489): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_stream {
    pub fn is_persistent(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1
    }
    pub fn set_is_persistent(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn in_free(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 1) & 3
    }
    pub fn set_in_free(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 1)) | ((value & 3) << 1);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn eof(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 3) & 1
    }
    pub fn set_eof(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn __exposed(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 4) & 1
    }
    pub fn set___exposed(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 5) & 3
    }
    pub fn set_fclose_stdiocast(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 5)) | ((value & 3) << 5);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn has_buffered_data(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 7) & 1
    }
    pub fn set_has_buffered_data(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast_flush_in_progress(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 8) & 1
    }
    pub fn set_fclose_stdiocast_flush_in_progress(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fatal_error(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 9) & 1
    }
    pub fn set_fatal_error(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 9)) | ((value & 1) << 9);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
}
pub type php_stream_wrapper = _php_stream_wrapper;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_wrapper {
    pub wops: *const php_stream_wrapper_ops,
    pub abstract_0: *mut ::core::ffi::c_void,
    pub is_url: ::core::ffi::c_int,
}
pub type php_stream_wrapper_ops = _php_stream_wrapper_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_wrapper_ops {
    pub stream_opener: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut *mut zend_string,
            *mut php_stream_context,
        ) -> *mut php_stream,
    >,
    pub stream_closer: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *mut php_stream,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_stat: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *mut php_stream,
            *mut php_stream_statbuf,
        ) -> ::core::ffi::c_int,
    >,
    pub url_stat: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_statbuf,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub dir_opener: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut *mut zend_string,
            *mut php_stream_context,
        ) -> *mut php_stream,
    >,
    pub label: *const ::core::ffi::c_char,
    pub unlink: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub rename: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_mkdir: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_rmdir: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_metadata: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_void,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
}
pub type php_stream_context = _php_stream_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_context {
    pub notifier: *mut php_stream_notifier,
    pub options: zval,
    pub res: *mut zend_resource,
}
pub type php_stream_notifier = _php_stream_notifier;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_notifier {
    pub func: php_stream_notification_func,
    pub dtor: Option<unsafe extern "C" fn(*mut php_stream_notifier) -> ()>,
    pub ptr: *mut ::core::ffi::c_void,
    pub mask: ::core::ffi::c_int,
    pub progress: size_t,
    pub progress_max: size_t,
}
pub type php_stream_notification_func = Option<
    unsafe extern "C" fn(
        *mut php_stream_context,
        ::core::ffi::c_int,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_char,
        ::core::ffi::c_int,
        size_t,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
pub type php_stream = _php_stream;
pub type php_stream_statbuf = _php_stream_statbuf;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_statbuf {
    pub sb: zend_stat_t,
}
pub type php_stream_filter_chain = _php_stream_filter_chain;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter_chain {
    pub head: *mut php_stream_filter,
    pub tail: *mut php_stream_filter,
    pub stream: *mut php_stream,
}
pub type php_stream_filter = _php_stream_filter;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter {
    pub fops: *const php_stream_filter_ops,
    pub abstract_0: zval,
    pub next: *mut php_stream_filter,
    pub prev: *mut php_stream_filter,
    pub is_persistent: ::core::ffi::c_int,
    pub chain: *mut php_stream_filter_chain,
    pub buffer: php_stream_bucket_brigade,
    pub res: *mut zend_resource,
}
pub type php_stream_bucket_brigade = _php_stream_bucket_brigade;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_bucket_brigade {
    pub head: *mut php_stream_bucket,
    pub tail: *mut php_stream_bucket,
}
pub type php_stream_bucket = _php_stream_bucket;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_bucket {
    pub next: *mut php_stream_bucket,
    pub prev: *mut php_stream_bucket,
    pub brigade: *mut php_stream_bucket_brigade,
    pub buf: *mut ::core::ffi::c_char,
    pub buflen: size_t,
    pub own_buf: bool,
    pub is_persistent: bool,
    pub refcount: ::core::ffi::c_int,
}
pub type php_stream_filter_ops = _php_stream_filter_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter_ops {
    pub filter: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut php_stream_filter,
            *mut php_stream_bucket_brigade,
            *mut php_stream_bucket_brigade,
            *mut size_t,
            ::core::ffi::c_int,
        ) -> php_stream_filter_status_t,
    >,
    pub dtor: Option<unsafe extern "C" fn(*mut php_stream_filter) -> ()>,
    pub label: *const ::core::ffi::c_char,
}
pub type php_stream_filter_status_t = ::core::ffi::c_uint;
pub const PSFS_PASS_ON: php_stream_filter_status_t = 2;
pub const PSFS_FEED_ME: php_stream_filter_status_t = 1;
pub const PSFS_ERR_FATAL: php_stream_filter_status_t = 0;
pub type php_stream_ops = _php_stream_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_ops {
    pub write: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *const ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub read: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub close: Option<
        unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub flush: Option<unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int>,
    pub label: *const ::core::ffi::c_char,
    pub seek: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            zend_off_t,
            ::core::ffi::c_int,
            *mut zend_off_t,
        ) -> ::core::ffi::c_int,
    >,
    pub cast: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            ::core::ffi::c_int,
            *mut *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
    pub stat: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut php_stream_statbuf,
        ) -> ::core::ffi::c_int,
    >,
    pub set_option: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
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
pub struct sapi_header_struct {
    pub header: *mut ::core::ffi::c_char,
    pub header_len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_headers_struct {
    pub headers: zend_llist,
    pub http_response_code: ::core::ffi::c_int,
    pub send_default_content_type: ::core::ffi::c_uchar,
    pub mimetype: *mut ::core::ffi::c_char,
    pub http_status_line: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_post_entry {
    pub content_type: *mut ::core::ffi::c_char,
    pub content_type_len: uint32_t,
    pub post_reader: Option<unsafe extern "C" fn() -> ()>,
    pub post_handler: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_char, *mut ::core::ffi::c_void) -> (),
    >,
}
pub type sapi_post_entry = _sapi_post_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_module_struct {
    pub name: *mut ::core::ffi::c_char,
    pub pretty_name: *mut ::core::ffi::c_char,
    pub startup: Option<
        unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int,
    >,
    pub shutdown: Option<
        unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int,
    >,
    pub activate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub deactivate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub ub_write: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
    >,
    pub flush: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub get_stat: Option<unsafe extern "C" fn() -> *mut zend_stat_t>,
    pub getenv: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            size_t,
        ) -> *mut ::core::ffi::c_char,
    >,
    pub sapi_error: Option<
        unsafe extern "C" fn(::core::ffi::c_int, *const ::core::ffi::c_char, ...) -> (),
    >,
    pub header_handler: Option<
        unsafe extern "C" fn(
            *mut sapi_header_struct,
            sapi_header_op_enum,
            *mut sapi_headers_struct,
        ) -> ::core::ffi::c_int,
    >,
    pub send_headers: Option<
        unsafe extern "C" fn(*mut sapi_headers_struct) -> ::core::ffi::c_int,
    >,
    pub send_header: Option<
        unsafe extern "C" fn(*mut sapi_header_struct, *mut ::core::ffi::c_void) -> (),
    >,
    pub read_post: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_char, size_t) -> size_t,
    >,
    pub read_cookies: Option<unsafe extern "C" fn() -> *mut ::core::ffi::c_char>,
    pub register_server_variables: Option<unsafe extern "C" fn(*mut zval) -> ()>,
    pub log_message: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, ::core::ffi::c_int) -> (),
    >,
    pub get_request_time: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_double) -> zend_result,
    >,
    pub terminate_process: Option<unsafe extern "C" fn() -> ()>,
    pub php_ini_path_override: *mut ::core::ffi::c_char,
    pub default_post_reader: Option<unsafe extern "C" fn() -> ()>,
    pub treat_data: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut ::core::ffi::c_char,
            *mut zval,
        ) -> (),
    >,
    pub executable_location: *mut ::core::ffi::c_char,
    pub php_ini_ignore: ::core::ffi::c_int,
    pub php_ini_ignore_cwd: ::core::ffi::c_int,
    pub get_fd: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub force_http_10: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub get_target_uid: Option<unsafe extern "C" fn(*mut uid_t) -> ::core::ffi::c_int>,
    pub get_target_gid: Option<unsafe extern "C" fn(*mut gid_t) -> ::core::ffi::c_int>,
    pub input_filter: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *const ::core::ffi::c_char,
            *mut *mut ::core::ffi::c_char,
            size_t,
            *mut size_t,
        ) -> ::core::ffi::c_uint,
    >,
    pub ini_defaults: Option<unsafe extern "C" fn(*mut HashTable) -> ()>,
    pub phpinfo_as_text: ::core::ffi::c_int,
    pub ini_entries: *const ::core::ffi::c_char,
    pub additional_functions: *const zend_function_entry,
    pub input_filter_init: Option<unsafe extern "C" fn() -> ::core::ffi::c_uint>,
    pub pre_request_init: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
}
pub type sapi_header_op_enum = ::core::ffi::c_uint;
pub const SAPI_HEADER_SET_STATUS: sapi_header_op_enum = 5;
pub const SAPI_HEADER_DELETE_ALL: sapi_header_op_enum = 4;
pub const SAPI_HEADER_DELETE_PREFIX: sapi_header_op_enum = 3;
pub const SAPI_HEADER_DELETE: sapi_header_op_enum = 2;
pub const SAPI_HEADER_ADD: sapi_header_op_enum = 1;
pub const SAPI_HEADER_REPLACE: sapi_header_op_enum = 0;
pub type sapi_module_struct = _sapi_module_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_request_info {
    pub request_method: *const ::core::ffi::c_char,
    pub query_string: *mut ::core::ffi::c_char,
    pub cookie_data: *mut ::core::ffi::c_char,
    pub content_length: zend_long,
    pub path_translated: *mut ::core::ffi::c_char,
    pub request_uri: *mut ::core::ffi::c_char,
    pub request_body: *mut _php_stream,
    pub content_type: *const ::core::ffi::c_char,
    pub headers_only: bool,
    pub no_headers: bool,
    pub headers_read: bool,
    pub post_entry: *mut sapi_post_entry,
    pub content_type_dup: *mut ::core::ffi::c_char,
    pub auth_user: *mut ::core::ffi::c_char,
    pub auth_password: *mut ::core::ffi::c_char,
    pub auth_digest: *mut ::core::ffi::c_char,
    pub argv0: *mut ::core::ffi::c_char,
    pub current_user: *mut ::core::ffi::c_char,
    pub current_user_length: ::core::ffi::c_int,
    pub argc: ::core::ffi::c_int,
    pub argv: *mut *mut ::core::ffi::c_char,
    pub proto_num: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_request_parse_body_context {
    pub throw_exceptions: bool,
    pub options_cache: [C2RustUnnamed_15; 5],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub set: bool,
    pub value: zend_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_globals_struct {
    pub server_context: *mut ::core::ffi::c_void,
    pub request_info: sapi_request_info,
    pub sapi_headers: sapi_headers_struct,
    pub read_post_bytes: int64_t,
    pub post_read: ::core::ffi::c_uchar,
    pub headers_sent: ::core::ffi::c_uchar,
    pub global_stat: zend_stat_t,
    pub default_mimetype: *mut ::core::ffi::c_char,
    pub default_charset: *mut ::core::ffi::c_char,
    pub rfc1867_uploaded_files: *mut HashTable,
    pub post_max_size: zend_long,
    pub options: ::core::ffi::c_int,
    pub sapi_started: bool,
    pub global_request_time: ::core::ffi::c_double,
    pub known_post_content_types: HashTable,
    pub callback_func: zval,
    pub fci_cache: zend_fcall_info_cache,
    pub request_parse_body_context: sapi_request_parse_body_context,
}
pub type sapi_globals_struct = _sapi_globals_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_header_line {
    pub line: *const ::core::ffi::c_char,
    pub line_len: size_t,
    pub c2rust_unnamed: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
    pub response_code: zend_long,
    pub header_len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _multipart_event_start {
    pub content_length: size_t,
}
pub type multipart_event_start = _multipart_event_start;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _multipart_event_formdata {
    pub post_bytes_processed: size_t,
    pub name: *mut ::core::ffi::c_char,
    pub value: *mut *mut ::core::ffi::c_char,
    pub length: size_t,
    pub newlength: *mut size_t,
}
pub type multipart_event_formdata = _multipart_event_formdata;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _multipart_event_file_start {
    pub post_bytes_processed: size_t,
    pub name: *mut ::core::ffi::c_char,
    pub filename: *mut *mut ::core::ffi::c_char,
}
pub type multipart_event_file_start = _multipart_event_file_start;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _multipart_event_file_data {
    pub post_bytes_processed: size_t,
    pub offset: zend_off_t,
    pub data: *mut ::core::ffi::c_char,
    pub length: size_t,
    pub newlength: *mut size_t,
}
pub type multipart_event_file_data = _multipart_event_file_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _multipart_event_file_end {
    pub post_bytes_processed: size_t,
    pub temp_filename: *mut ::core::ffi::c_char,
    pub cancel_upload: ::core::ffi::c_int,
}
pub type multipart_event_file_end = _multipart_event_file_end;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _multipart_event_end {
    pub post_bytes_processed: size_t,
}
pub type multipart_event_end = _multipart_event_end;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_shutdown_function_entry {
    pub fci_cache: zend_fcall_info_cache,
    pub params: *mut zval,
    pub param_count: uint32_t,
}
pub type php_shutdown_function_entry = _php_shutdown_function_entry;
pub type php_serialize_data_t = *mut php_serialize_data;
pub type php_unserialize_data_t = *mut php_unserialize_data;
pub type php_random_uint128_t = __uint128_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_random_status_state_pcgoneseq128xslrr64 {
    pub state: php_random_uint128_t,
}
pub type php_random_status_state_pcgoneseq128xslrr64 = _php_random_status_state_pcgoneseq128xslrr64;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_random_result {
    pub result: uint64_t,
    pub size: size_t,
}
pub type php_random_result = _php_random_result;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_random_algo {
    pub state_size: size_t,
    pub generate: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> php_random_result,
    >,
    pub range: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, zend_long, zend_long) -> zend_long,
    >,
    pub serialize: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut HashTable) -> bool,
    >,
    pub unserialize: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut HashTable) -> bool,
    >,
}
pub type php_random_algo = _php_random_algo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_random_algo_with_state {
    pub algo: *const php_random_algo,
    pub state: *mut ::core::ffi::c_void,
}
pub type php_random_algo_with_state = _php_random_algo_with_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ps_module_struct {
    pub s_name: *const ::core::ffi::c_char,
    pub s_open: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
        ) -> zend_result,
    >,
    pub s_close: Option<
        unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> zend_result,
    >,
    pub s_read: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
            *mut *mut zend_string,
            zend_long,
        ) -> zend_result,
    >,
    pub s_write: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
            *mut zend_string,
            zend_long,
        ) -> zend_result,
    >,
    pub s_destroy: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
        ) -> zend_result,
    >,
    pub s_gc: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            zend_long,
            *mut zend_long,
        ) -> zend_long,
    >,
    pub s_create_sid: Option<
        unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> *mut zend_string,
    >,
    pub s_validate_sid: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
        ) -> zend_result,
    >,
    pub s_update_timestamp: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
            *mut zend_string,
            zend_long,
        ) -> zend_result,
    >,
}
pub type ps_module = ps_module_struct;
pub type php_session_status = ::core::ffi::c_uint;
pub const php_session_active: php_session_status = 2;
pub const php_session_none: php_session_status = 1;
pub const php_session_disabled: php_session_status = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_session_rfc1867_progress {
    pub sid: zval,
    pub key: smart_str,
    pub update_step: zend_long,
    pub next_update: zend_long,
    pub next_update_time: ::core::ffi::c_double,
    pub cancel_upload: bool,
    pub apply_trans_sid: bool,
    pub content_length: size_t,
    pub data: zval,
    pub files: zval,
    pub post_bytes_processed: *mut zval,
    pub current_file_bytes_processed: *mut zval,
    pub current_file: zval,
}
pub type php_session_rfc1867_progress = _php_session_rfc1867_progress;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_ps_globals {
    pub save_path: *mut zend_string,
    pub session_name: *mut zend_string,
    pub id: *mut zend_string,
    pub extern_referer_chk: *mut ::core::ffi::c_char,
    pub cache_limiter: *mut zend_string,
    pub cookie_lifetime: zend_long,
    pub cookie_path: *mut zend_string,
    pub cookie_domain: *mut zend_string,
    pub cookie_samesite: *mut zend_string,
    pub cookie_secure: bool,
    pub cookie_httponly: bool,
    pub cookie_partitioned: bool,
    pub mod_0: *const ps_module,
    pub default_mod: *const ps_module,
    pub mod_data: *mut ::core::ffi::c_void,
    pub session_status: php_session_status,
    pub session_started_filename: *mut zend_string,
    pub session_started_lineno: uint32_t,
    pub module_number: ::core::ffi::c_int,
    pub random_state: php_random_status_state_pcgoneseq128xslrr64,
    pub random: php_random_algo_with_state,
    pub gc_probability: zend_long,
    pub gc_divisor: zend_long,
    pub gc_maxlifetime: zend_long,
    pub cache_expire: zend_long,
    pub mod_user_names: C2RustUnnamed_17,
    pub mod_user_class_name: *mut zend_string,
    pub mod_user_implemented: bool,
    pub mod_user_is_open: bool,
    pub auto_start: bool,
    pub use_cookies: bool,
    pub use_only_cookies: bool,
    pub use_trans_sid: bool,
    pub send_cookie: bool,
    pub define_sid: bool,
    pub serializer: *const ps_serializer_struct,
    pub http_session_vars: zval,
    pub sid_length: zend_long,
    pub sid_bits_per_character: zend_long,
    pub rfc1867_progress: *mut php_session_rfc1867_progress,
    pub rfc1867_prefix: *mut zend_string,
    pub rfc1867_name: *mut zend_string,
    pub rfc1867_freq: zend_long,
    pub rfc1867_min_freq: ::core::ffi::c_double,
    pub rfc1867_enabled: bool,
    pub rfc1867_cleanup: bool,
    pub use_strict_mode: bool,
    pub lazy_write: bool,
    pub in_save_handler: bool,
    pub set_handler: bool,
    pub random_seeded: bool,
    pub session_vars: *mut zend_string,
    pub in_rfc1867_update: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ps_serializer_struct {
    pub name: *const ::core::ffi::c_char,
    pub encode: Option<unsafe extern "C" fn() -> *mut zend_string>,
    pub decode: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> zend_result,
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub ps_open: zval,
    pub ps_close: zval,
    pub ps_read: zval,
    pub ps_write: zval,
    pub ps_destroy: zval,
    pub ps_gc: zval,
    pub ps_create_sid: zval,
    pub ps_validate_sid: zval,
    pub ps_update_timestamp: zval,
}
pub type php_ps_globals = _php_ps_globals;
pub type zend_ps_globals = php_ps_globals;
pub type ps_serializer = ps_serializer_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_session_cache_limiter_t {
    pub name: *mut ::core::ffi::c_char,
    pub func: Option<unsafe extern "C" fn() -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_attribute_arg {
    pub name: *mut zend_string,
    pub value: zval,
}
pub type zend_attribute = _zend_attribute;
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
#[inline]
unsafe extern "C" fn atol(
    mut __nptr: *const ::core::ffi::c_char,
) -> ::core::ffi::c_long {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    );
}
#[inline]
unsafe extern "C" fn atoll(
    mut __nptr: *const ::core::ffi::c_char,
) -> ::core::ffi::c_longlong {
    return strtoll(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    );
}
pub const INT64_MAX: i64 = i64::MAX;
pub const ZEND_LONG_MAX: zend_long = zend_long::MAX;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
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
pub const GC_REFERENCE: ::core::ffi::c_int = IS_REFERENCE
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
pub const IS_REFERENCE_EX: ::core::ffi::c_int = IS_REFERENCE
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
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MODULE_DEP_OPTIONAL: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZEND_INI_USER: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_STARTUP: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_ACTIVATE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_DEACTIVATE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_RUNTIME: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_HTACCESS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 5 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn add_assoc_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    add_assoc_long_ex(arg, key, strlen(key), n);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_bool(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut b: bool,
) {
    add_assoc_bool_ex(arg, key, strlen(key), b);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_str(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *mut zend_string,
) {
    add_assoc_str_ex(arg, key, strlen(key), str);
}
#[inline(always)]
unsafe extern "C" fn add_next_index_zval(
    mut arg: *mut zval,
    mut value: *mut zval,
) -> zend_result {
    return (if !zend_hash_next_index_insert(
            (*arg).value.arr as *mut HashTable,
            value as *mut zval,
        )
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
pub const empty_fcall_info_cache: zend_fcall_info_cache = _zend_fcall_info_cache {
    function_handler: ::core::ptr::null_mut::<zend_function>(),
    calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    object: ::core::ptr::null_mut::<zend_object>(),
    closure: ::core::ptr::null_mut::<zend_object>(),
};
#[inline(always)]
unsafe extern "C" fn zend_str_has_nul_byte(mut str: *const zend_string) -> bool {
    return (*str).len != strlen(&raw const (*str).val as *const ::core::ffi::c_char);
}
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
    if check_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 3 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = 1 as ::core::ffi::c_int != 0;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 2 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = 0 as ::core::ffi::c_int != 0;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = 1 as ::core::ffi::c_int != 0;
        *dest = 0 as ::core::ffi::c_int != 0;
    } else if frameless {
        return zend_flf_parse_arg_bool_slow(arg, dest, arg_num)
    } else {
        return zend_parse_arg_bool_slow(arg, dest, arg_num)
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
unsafe extern "C" fn zend_parse_arg_str_ex(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = (*arg).value.str_0 as *mut zend_string;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *dest = ::core::ptr::null_mut::<zend_string>();
    } else if frameless {
        return zend_flf_parse_arg_str_slow(arg, dest, arg_num)
    } else {
        return zend_parse_arg_str_slow(arg, dest, arg_num)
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
unsafe extern "C" fn zend_parse_arg_array_ht_or_long(
    mut arg: *mut zval,
    mut dest_ht: *mut *mut HashTable,
    mut dest_long: *mut zend_long,
    mut is_null: *mut bool,
    mut allow_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if allow_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest_ht = (*arg).value.arr as *mut HashTable;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        *dest_long = (*arg).value.lval;
    } else if php_zend_type_core::value_is_nonzero(allow_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        *is_null = 1 as ::core::ffi::c_int != 0;
    } else {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        return zend_parse_arg_long_slow(arg, dest_long, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_string_forget_hash_val(mut s: *mut zend_string) {
    (*s).h = 0 as zend_ulong;
    (*s).gc.u.type_info
        &= !(((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
            as uint32_t;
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
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
}
#[inline(always)]
unsafe extern "C" fn zend_string_dup(
    mut s: *mut zend_string,
    mut persistent: bool,
) -> *mut zend_string {
    if php_zend_type_core::flags_any_set(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return s
    } else {
        return zend_string_init(
            &raw mut (*s).val as *mut ::core::ffi::c_char,
            (*s).len,
            persistent,
        )
    };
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
            as ::core::ffi::c_long != 0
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
            }) != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
            {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            };
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_string_release_ex(
    mut s: *mut zend_string,
    mut persistent: bool,
) {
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
            &raw const (*s1).val as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0;
}
#[inline(always)]
unsafe extern "C" fn zend_string_equal_content(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return (*s1).len == (*s2).len
        && php_zend_type_core::value_is_nonzero(zend_string_equal_val(s1, s2) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return s1 == s2 || php_zend_type_core::value_is_nonzero(zend_string_equal_content(s1, s2) as ::core::ffi::c_int);
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_exists(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> bool {
    return !zend_hash_find(ht, key).is_null();
}
#[inline(always)]
unsafe extern "C" fn _zend_handle_numeric_str(
    mut key: *const ::core::ffi::c_char,
    mut length: size_t,
    mut idx: *mut zend_ulong,
) -> bool {
    let mut tmp: *const ::core::ffi::c_char = key;
    if (*tmp as ::core::ffi::c_int > '9' as i32) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return 0 as ::core::ffi::c_int != 0
    } else if (*tmp as ::core::ffi::c_int) < '0' as i32 {
        if *tmp as ::core::ffi::c_int != '-' as i32 {
            return 0 as ::core::ffi::c_int != 0;
        }
        tmp = tmp.offset(1);
        if *tmp as ::core::ffi::c_int > '9' as i32
            || (*tmp as ::core::ffi::c_int) < '0' as i32
        {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    return _zend_handle_numeric_str_ex(key, length, idx);
}
#[inline(always)]
unsafe extern "C" fn zend_symtable_find(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut zval {
    let mut idx: zend_ulong = 0;
    if _zend_handle_numeric_str(
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len,
        &raw mut idx,
    ) {
        return zend_hash_index_find(ht, idx)
    } else {
        return zend_hash_find(ht, key)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL_0 };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL_0 };
}
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_str(mut zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        _efree((*zval_ptr).value.str_0 as *mut ::core::ffi::c_void);
    }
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
unsafe extern "C" fn zval_get_string(mut op: *mut zval) -> *mut zend_string {
    return if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_string_copy((*op).value.str_0 as *mut zend_string) as *mut zend_string
    } else {
        zval_get_string_func(op)
    };
}
#[inline(always)]
unsafe extern "C" fn zval_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
pub const TRACK_VARS_GET: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const TRACK_VARS_COOKIE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const MULTIPART_EVENT_START: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
pub const MULTIPART_EVENT_FORMDATA: ::core::ffi::c_uint = 1 as ::core::ffi::c_uint;
pub const MULTIPART_EVENT_FILE_START: ::core::ffi::c_uint = 2 as ::core::ffi::c_uint;
pub const MULTIPART_EVENT_FILE_DATA: ::core::ffi::c_uint = 3 as ::core::ffi::c_uint;
pub const MULTIPART_EVENT_FILE_END: ::core::ffi::c_uint = 4 as ::core::ffi::c_uint;
pub const MULTIPART_EVENT_END: ::core::ffi::c_uint = 5 as ::core::ffi::c_uint;
pub const PARSE_GET: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PARSE_COOKIE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_INI_USER: ::core::ffi::c_int = ZEND_INI_USER;
pub const PHP_INI_STAGE_RUNTIME: ::core::ffi::c_int = ZEND_INI_STAGE_RUNTIME;
pub const PHP_INI_STAGE_HTACCESS: ::core::ffi::c_int = ZEND_INI_STAGE_HTACCESS;
#[inline]
unsafe extern "C" fn php_random_bytes_throw(
    mut bytes: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> zend_result {
    return php_random_bytes(bytes, size, true_0 != 0);
}
#[inline]
unsafe extern "C" fn php_random_bytes_silent(
    mut bytes: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> zend_result {
    return php_random_bytes(bytes, size, false_0 != 0);
}
#[inline]
unsafe extern "C" fn php_random_uint128_constant(
    mut hi: uint64_t,
    mut lo: uint64_t,
) -> php_random_uint128_t {
    let mut r: php_random_uint128_t = 0;
    r = ((hi as php_random_uint128_t) << 64 as ::core::ffi::c_int)
        .wrapping_add(lo as php_random_uint128_t);
    return r;
}
pub const PHP_SESSION_VERSION: [::core::ffi::c_char; 11] = PHP_VERSION;
#[no_mangle]
pub static mut ps_globals: zend_ps_globals = _php_ps_globals {
    save_path: ::core::ptr::null::<zend_string>() as *mut zend_string,
    session_name: ::core::ptr::null::<zend_string>() as *mut zend_string,
    id: ::core::ptr::null::<zend_string>() as *mut zend_string,
    extern_referer_chk: ::core::ptr::null::<::core::ffi::c_char>()
        as *mut ::core::ffi::c_char,
    cache_limiter: ::core::ptr::null::<zend_string>() as *mut zend_string,
    cookie_lifetime: 0,
    cookie_path: ::core::ptr::null::<zend_string>() as *mut zend_string,
    cookie_domain: ::core::ptr::null::<zend_string>() as *mut zend_string,
    cookie_samesite: ::core::ptr::null::<zend_string>() as *mut zend_string,
    cookie_secure: false,
    cookie_httponly: false,
    cookie_partitioned: false,
    mod_0: ::core::ptr::null::<ps_module>(),
    default_mod: ::core::ptr::null::<ps_module>(),
    mod_data: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    session_status: php_session_disabled,
    session_started_filename: ::core::ptr::null::<zend_string>() as *mut zend_string,
    session_started_lineno: 0,
    module_number: 0,
    random_state: _php_random_status_state_pcgoneseq128xslrr64 {
        state: 0,
    },
    random: _php_random_algo_with_state {
        algo: ::core::ptr::null::<php_random_algo>(),
        state: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    },
    gc_probability: 0,
    gc_divisor: 0,
    gc_maxlifetime: 0,
    cache_expire: 0,
    mod_user_names: C2RustUnnamed_17 {
        ps_open: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        ps_close: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        ps_read: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        ps_write: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        ps_destroy: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        ps_gc: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        ps_create_sid: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        ps_validate_sid: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        ps_update_timestamp: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
    },
    mod_user_class_name: ::core::ptr::null::<zend_string>() as *mut zend_string,
    mod_user_implemented: false,
    mod_user_is_open: false,
    auto_start: false,
    use_cookies: false,
    use_only_cookies: false,
    use_trans_sid: false,
    send_cookie: false,
    define_sid: false,
    serializer: ::core::ptr::null::<ps_serializer_struct>(),
    http_session_vars: _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    },
    sid_length: 0,
    sid_bits_per_character: 0,
    rfc1867_progress: ::core::ptr::null::<php_session_rfc1867_progress>()
        as *mut php_session_rfc1867_progress,
    rfc1867_prefix: ::core::ptr::null::<zend_string>() as *mut zend_string,
    rfc1867_name: ::core::ptr::null::<zend_string>() as *mut zend_string,
    rfc1867_freq: 0,
    rfc1867_min_freq: 0.,
    rfc1867_enabled: false,
    rfc1867_cleanup: false,
    use_strict_mode: false,
    lazy_write: false,
    in_save_handler: false,
    set_handler: false,
    random_seeded: false,
    session_vars: ::core::ptr::null::<zend_string>() as *mut zend_string,
    in_rfc1867_update: false,
};
static mut php_session_rfc1867_orig_callback: Option<
    unsafe extern "C" fn(
        ::core::ffi::c_uint,
        *mut ::core::ffi::c_void,
        *mut *mut ::core::ffi::c_void,
    ) -> zend_result,
> = None;
#[no_mangle]
pub static mut php_session_class_entry: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
#[no_mangle]
pub static mut php_session_iface_entry: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
#[no_mangle]
pub static mut php_session_id_iface_entry: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
#[no_mangle]
pub static mut php_session_update_timestamp_iface_entry: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
pub const PS_MAX_SID_LENGTH: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const SESSION_FORBIDDEN_CHARS: [::core::ffi::c_char; 12] = unsafe {
    ::core::mem::transmute::<
        [u8; 12],
        [::core::ffi::c_char; 12],
    >(*b"=,;.[ \t\r\n\x0B\x0C\0")
};
static mut my_module_number: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn php_rinit_session_globals() {
    ps_globals.id = ::core::ptr::null_mut::<zend_string>();
    ps_globals.session_status = php_session_none;
    ps_globals.in_save_handler = 0 as ::core::ffi::c_int != 0;
    ps_globals.set_handler = 0 as ::core::ffi::c_int != 0;
    ps_globals.mod_data = NULL_1;
    ps_globals.mod_user_is_open = 0 as ::core::ffi::c_int != 0;
    ps_globals.define_sid = 1 as ::core::ffi::c_int != 0;
    ps_globals.session_vars = ::core::ptr::null_mut::<zend_string>();
    ps_globals.module_number = my_module_number;
    ps_globals.in_rfc1867_update = false_0 != 0;
    ps_globals.http_session_vars.u1.type_info = IS_UNDEF as uint32_t;
    ps_globals.session_started_filename = ::core::ptr::null_mut::<zend_string>();
    ps_globals.session_started_lineno = 0 as uint32_t;
}
#[inline]
unsafe extern "C" fn php_session_headers_already_sent_error(
    mut severity: ::core::ffi::c_int,
    mut message: *const ::core::ffi::c_char,
) {
    let mut output_start_filename: *const ::core::ffi::c_char = php_output_get_start_filename();
    let mut output_start_lineno: ::core::ffi::c_int = php_output_get_start_lineno();
    if php_zend_type_core::ptr_is_present(output_start_filename.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            severity,
            b"%s (sent from %s on line %d)\0" as *const u8 as *const ::core::ffi::c_char,
            message,
            output_start_filename,
            output_start_lineno,
        );
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            severity,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            message,
        );
    };
}
#[inline]
unsafe extern "C" fn php_session_session_already_started_error(
    mut severity: ::core::ffi::c_int,
    mut message: *const ::core::ffi::c_char,
) {
    if php_zend_type_core::ptr_is_present(ps_globals.session_started_filename.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            severity,
            b"%s (started from %s on line %u)\0" as *const u8
                as *const ::core::ffi::c_char,
            message,
            &raw mut (*ps_globals.session_started_filename).val
                as *mut ::core::ffi::c_char,
            ps_globals.session_started_lineno,
        );
    } else if ps_globals.auto_start {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            severity,
            b"%s (session started automatically)\0" as *const u8
                as *const ::core::ffi::c_char,
            message,
        );
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            severity,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            message,
        );
    };
}
#[inline]
unsafe extern "C" fn php_session_cleanup_filename() {
    if php_zend_type_core::ptr_is_present(ps_globals.session_started_filename.is_null()) {
        zend_string_release(ps_globals.session_started_filename as *mut zend_string);
        ps_globals.session_started_filename = ::core::ptr::null_mut::<zend_string>();
        ps_globals.session_started_lineno = 0 as uint32_t;
    }
}
unsafe extern "C" fn php_rshutdown_session_globals() {
    if !(zval_get_type(&raw mut ps_globals.http_session_vars) as ::core::ffi::c_int
        == IS_UNDEF)
    {
        zval_ptr_dtor(&raw mut ps_globals.http_session_vars);
        ps_globals.http_session_vars.u1.type_info = IS_UNDEF as uint32_t;
    }
    if php_zend_type_core::ptr_is_present(ps_globals.mod_data.is_null())
        || php_zend_type_core::value_is_nonzero(ps_globals.mod_user_implemented as ::core::ffi::c_int)
    {
        let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
        let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
            __jmpbuf: [0; 8],
            __mask_was_saved: 0,
            __saved_mask: __sigset_t { __val: [0; 16] },
        }; 1];
        executor_globals.bailout = &raw mut __bailout;
        if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
            == 0 as ::core::ffi::c_int
        {
            (*ps_globals.mod_0)
                .s_close
                .expect("non-null function pointer")(&raw mut ps_globals.mod_data);
        }
        executor_globals.bailout = __orig_bailout;
    }
    if php_zend_type_core::ptr_is_present(ps_globals.id.is_null()) {
        zend_string_release_ex(
            ps_globals.id as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
        ps_globals.id = ::core::ptr::null_mut::<zend_string>();
    }
    if php_zend_type_core::ptr_is_present(ps_globals.session_vars.is_null()) {
        zend_string_release_ex(
            ps_globals.session_vars as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
        ps_globals.session_vars = ::core::ptr::null_mut::<zend_string>();
    }
    if php_zend_type_core::ptr_is_present(ps_globals.mod_user_class_name.is_null()) {
        zend_string_release(ps_globals.mod_user_class_name as *mut zend_string);
        ps_globals.mod_user_class_name = ::core::ptr::null_mut::<zend_string>();
    }
    php_session_cleanup_filename();
    ps_globals.session_status = php_session_none;
}
#[no_mangle]
pub unsafe extern "C" fn php_session_destroy() -> zend_result {
    let mut retval: zend_result = SUCCESS;
    if ps_globals.session_status as ::core::ffi::c_uint
        != php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Trying to destroy uninitialized session\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    if php_zend_type_core::ptr_is_present(ps_globals.id.is_null())
        && (*ps_globals.mod_0)
            .s_destroy
            .expect(
                "non-null function pointer",
            )(&raw mut ps_globals.mod_data, ps_globals.id) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
    {
        retval = FAILURE;
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Session object destruction failed\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    php_rshutdown_session_globals();
    php_rinit_session_globals();
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn php_add_session_var(mut name: *mut zend_string) {
    if zval_get_type(&raw mut ps_globals.http_session_vars) as ::core::ffi::c_int
        == IS_REFERENCE
        && zval_get_type(&raw mut (*ps_globals.http_session_vars.value.ref_0).val)
            as ::core::ffi::c_int == IS_ARRAY
    {
        let mut sess_var: *mut zval = &raw mut (*ps_globals
            .http_session_vars
            .value
            .ref_0)
            .val;
        let mut __zv: *mut zval = sess_var;
        let mut _arr: *mut zend_array = (*__zv).value.arr as *mut zend_array;
        if (zend_gc_refcount(&raw mut (*_arr).gc) > 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            let mut __arr: *mut zend_array = zend_array_dup(_arr) as *mut zend_array;
            let mut __z: *mut zval = __zv;
            (*__z).value.arr = __arr as *mut zend_array;
            (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
            zend_gc_try_delref(&raw mut (*_arr).gc);
        }
        if !zend_hash_exists((*sess_var).value.arr, name as *mut zend_string) {
            let mut empty_var: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            empty_var.u1.type_info = IS_NULL as uint32_t;
            zend_hash_update(
                (*sess_var).value.arr as *mut HashTable,
                name as *mut zend_string,
                &raw mut empty_var,
            );
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_set_session_var(
    mut name: *mut zend_string,
    mut state_val: *mut zval,
    mut var_hash: *mut php_unserialize_data_t,
) -> *mut zval {
    if zval_get_type(&raw mut ps_globals.http_session_vars) as ::core::ffi::c_int
        == IS_REFERENCE
        && zval_get_type(&raw mut (*ps_globals.http_session_vars.value.ref_0).val)
            as ::core::ffi::c_int == IS_ARRAY
    {
        let mut sess_var: *mut zval = &raw mut (*ps_globals
            .http_session_vars
            .value
            .ref_0)
            .val;
        let mut __zv: *mut zval = sess_var;
        let mut _arr: *mut zend_array = (*__zv).value.arr as *mut zend_array;
        if (zend_gc_refcount(&raw mut (*_arr).gc) > 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            let mut __arr: *mut zend_array = zend_array_dup(_arr) as *mut zend_array;
            let mut __z: *mut zval = __zv;
            (*__z).value.arr = __arr as *mut zend_array;
            (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
            zend_gc_try_delref(&raw mut (*_arr).gc);
        }
        return zend_hash_update(
            (*sess_var).value.arr as *mut HashTable,
            name as *mut zend_string,
            state_val as *mut zval,
        ) as *mut zval;
    }
    return ::core::ptr::null_mut::<zval>();
}
#[no_mangle]
pub unsafe extern "C" fn php_get_session_var(mut name: *mut zend_string) -> *mut zval {
    if zval_get_type(&raw mut ps_globals.http_session_vars) as ::core::ffi::c_int
        == IS_REFERENCE
        && zval_get_type(&raw mut (*ps_globals.http_session_vars.value.ref_0).val)
            as ::core::ffi::c_int == IS_ARRAY
    {
        return zend_hash_find(
            (*ps_globals.http_session_vars.value.ref_0).val.value.arr,
            name as *mut zend_string,
        ) as *mut zval;
    }
    return ::core::ptr::null_mut::<zval>();
}
#[no_mangle]
pub unsafe extern "C" fn php_get_session_var_str(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
) -> *mut zval {
    if zval_get_type(&raw mut ps_globals.http_session_vars) as ::core::ffi::c_int
        == IS_REFERENCE
        && zval_get_type(&raw mut (*ps_globals.http_session_vars.value.ref_0).val)
            as ::core::ffi::c_int == IS_ARRAY
    {
        return zend_hash_str_find(
            (*ps_globals.http_session_vars.value.ref_0).val.value.arr,
            name,
            name_len,
        ) as *mut zval;
    }
    return ::core::ptr::null_mut::<zval>();
}
unsafe extern "C" fn php_session_track_init() {
    let mut session_vars: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut var_name: *mut zend_string = zend_string_init(
        b"_SESSION\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"_SESSION\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_delete_global_variable(var_name);
    if !(zval_get_type(&raw mut ps_globals.http_session_vars) as ::core::ffi::c_int
        == IS_UNDEF)
    {
        zval_ptr_dtor(&raw mut ps_globals.http_session_vars);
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
    let mut __z: *mut zval = &raw mut session_vars;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    let mut _ref: *mut zend_reference = (if 0 != 0 {
        if ::core::mem::size_of::<zend_reference>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<zend_reference>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<zend_reference>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<zend_reference>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<zend_reference>() as size_t)
    }) as *mut zend_reference;
    zend_gc_set_refcount(&raw mut (*_ref).gc, 1 as uint32_t);
    (*_ref).gc.u.type_info = GC_REFERENCE as uint32_t;
    let mut _z1: *mut zval = &raw mut (*_ref).val;
    let mut _z2: *const zval = &raw mut session_vars;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info as uint32_t;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t as uint32_t;
    (*_ref).sources.ptr = ::core::ptr::null_mut::<_zend_property_info>();
    ps_globals.http_session_vars.value.ref_0 = _ref;
    ps_globals.http_session_vars.u1.type_info = IS_REFERENCE_EX as uint32_t;
    zval_addref_p(&raw mut ps_globals.http_session_vars);
    zend_hash_update_ind(
        &raw mut executor_globals.symbol_table,
        var_name as *mut zend_string,
        &raw mut ps_globals.http_session_vars,
    );
    zend_string_release_ex(var_name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
}
unsafe extern "C" fn php_session_encode() -> *mut zend_string {
    if zval_get_type(&raw mut ps_globals.http_session_vars) as ::core::ffi::c_int
        == IS_REFERENCE
        && zval_get_type(&raw mut (*ps_globals.http_session_vars.value.ref_0).val)
            as ::core::ffi::c_int == IS_ARRAY
    {
        return (*ps_globals.serializer).encode.expect("non-null function pointer")()
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Cannot encode non-existent session\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    return ::core::ptr::null_mut::<zend_string>();
}
unsafe extern "C" fn php_session_cancel_decode() {
    php_session_destroy();
    php_session_track_init();
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"Failed to decode session object. Session has been destroyed\0" as *const u8
            as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn php_session_decode(mut data: *mut zend_string) -> zend_result {
    let mut result: zend_result = SUCCESS;
    let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
    let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: __sigset_t { __val: [0; 16] },
    }; 1];
    executor_globals.bailout = &raw mut __bailout;
    if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
        == 0 as ::core::ffi::c_int
    {
        if (*ps_globals.serializer)
            .decode
            .expect(
                "non-null function pointer",
            )(&raw mut (*data).val as *mut ::core::ffi::c_char, (*data).len)
            as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            php_session_cancel_decode();
            result = FAILURE;
        }
    } else {
        executor_globals.bailout = __orig_bailout;
        php_session_cancel_decode();
        _zend_bailout(
            b"/home/hatch/workspace/php-src/ext/session/session.c\0" as *const u8
                as *const ::core::ffi::c_char,
            308 as uint32_t,
        );
    }
    executor_globals.bailout = __orig_bailout;
    return result;
}
static mut hexconvtab: [::core::ffi::c_char; 65] = unsafe {
    ::core::mem::transmute::<
        [u8; 65],
        [::core::ffi::c_char; 65],
    >(*b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ,-\0")
};
unsafe extern "C" fn bin_to_readable(
    mut in_0: *mut ::core::ffi::c_uchar,
    mut inlen: size_t,
    mut out: *mut ::core::ffi::c_char,
    mut outlen: size_t,
    mut nbits: ::core::ffi::c_char,
) {
    let mut p: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut q: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut w: ::core::ffi::c_ushort = 0;
    let mut mask: ::core::ffi::c_int = 0;
    let mut have: ::core::ffi::c_int = 0;
    p = in_0;
    q = in_0.offset(inlen as isize);
    w = 0 as ::core::ffi::c_ushort;
    have = 0 as ::core::ffi::c_int;
    mask = ((1 as ::core::ffi::c_int) << nbits as ::core::ffi::c_int)
        - 1 as ::core::ffi::c_int;
    loop {
        let fresh4 = outlen;
        outlen = outlen.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh4)) {
            break;
        }
        if have < nbits as ::core::ffi::c_int {
            if p < q {
                let fresh5 = p;
                p = p.offset(1);
                w = (w as ::core::ffi::c_int | (*fresh5 as ::core::ffi::c_int) << have)
                    as ::core::ffi::c_ushort;
                have += 8 as ::core::ffi::c_int;
            } else {
                unreachable!();
            }
        }
        let fresh6 = out;
        out = out.offset(1);
        *fresh6 = hexconvtab[(w as ::core::ffi::c_int & mask) as usize];
        w = (w as ::core::ffi::c_int >> nbits as ::core::ffi::c_int)
            as ::core::ffi::c_ushort;
        have -= nbits as ::core::ffi::c_int;
    }
    *out = '\0' as i32 as ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn php_session_create_id(
    mut mod_data: *mut *mut ::core::ffi::c_void,
) -> *mut zend_string {
    let mut rbuf: [::core::ffi::c_uchar; 256] = [0; 256];
    let mut outid: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_random_bytes_throw(
        &raw mut rbuf as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        ps_globals.sid_length as size_t,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    outid = zend_string_alloc(
        ps_globals.sid_length as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    bin_to_readable(
        &raw mut rbuf as *mut ::core::ffi::c_uchar,
        ps_globals.sid_length as size_t,
        &raw mut (*outid).val as *mut ::core::ffi::c_char,
        (*outid).len,
        ps_globals.sid_bits_per_character as ::core::ffi::c_char,
    );
    return outid;
}
unsafe extern "C" fn php_session_valid_key_len(
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
) -> zend_result {
    if php_zend_type_core::value_is_zero(key_len) || key_len > PS_MAX_SID_LENGTH as size_t {
        return FAILURE;
    }
    let mut i: size_t = 0 as size_t;
    while i < key_len {
        let mut c: ::core::ffi::c_uchar = *key.offset(i as isize)
            as ::core::ffi::c_uchar;
        if !(c as ::core::ffi::c_int >= 'a' as i32
            && c as ::core::ffi::c_int <= 'z' as i32
            || c as ::core::ffi::c_int >= 'A' as i32
                && c as ::core::ffi::c_int <= 'Z' as i32
            || c as ::core::ffi::c_int >= '0' as i32
                && c as ::core::ffi::c_int <= '9' as i32
            || c as ::core::ffi::c_int == ',' as i32
            || c as ::core::ffi::c_int == '-' as i32)
        {
            return FAILURE;
        }
        i = i.wrapping_add(1);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_session_valid_key_ex(
    mut key: *const zend_string,
) -> zend_result {
    return php_session_valid_key_len(
        &raw const (*key).val as *const ::core::ffi::c_char,
        (*key).len,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_session_valid_key(
    mut key: *const ::core::ffi::c_char,
) -> zend_result {
    return php_session_valid_key_len(key, strlen(key));
}
unsafe extern "C" fn php_session_gc(mut immediate: bool) -> zend_long {
    let mut sessions_deleted: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    let mut collect: bool = immediate;
    if php_zend_type_core::ptr_is_present(ps_globals.mod_data.is_null())
        || php_zend_type_core::value_is_nonzero(ps_globals.mod_user_implemented as ::core::ffi::c_int)
    {
        if !collect && php_zend_type_core::value_is_positive(ps_globals.gc_probability) {
            if !ps_globals.random_seeded as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                let mut seed: php_random_uint128_t = 0;
                if php_random_bytes_silent(
                    &raw mut seed as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<php_random_uint128_t>() as size_t,
                ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
                {
                    seed = php_random_uint128_constant(
                        php_random_generate_fallback_seed(),
                        php_random_generate_fallback_seed(),
                    );
                }
                php_random_pcgoneseq128xslrr64_seed128(
                    ps_globals.random.state
                        as *mut php_random_status_state_pcgoneseq128xslrr64,
                    seed,
                );
                ps_globals.random_seeded = true_0 != 0;
            }
            collect = php_random_range(
                ps_globals.random,
                0 as zend_long,
                ps_globals.gc_divisor - 1 as zend_long,
            ) < ps_globals.gc_probability;
        }
        if collect {
            (*ps_globals.mod_0)
                .s_gc
                .expect(
                    "non-null function pointer",
                )(
                &raw mut ps_globals.mod_data,
                ps_globals.gc_maxlifetime,
                &raw mut sessions_deleted,
            );
        }
    }
    return sessions_deleted;
}
unsafe extern "C" fn php_session_initialize() -> zend_result {
    let mut val: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    ps_globals.session_status = php_session_active;
    if php_zend_type_core::ptr_is_absent(ps_globals.mod_0.is_null()) {
        ps_globals.session_status = php_session_disabled;
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"No storage module chosen - failed to initialize session\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    if php_zend_type_core::ptr_is_absent(ps_globals.serializer.is_null()) {
        ps_globals.session_status = php_session_disabled;
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"No session serializer chosen - failed to initialize session\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    if (*ps_globals.mod_0)
        .s_open
        .expect(
            "non-null function pointer",
        )(
        &raw mut ps_globals.mod_data,
        &raw mut (*ps_globals.save_path).val as *mut ::core::ffi::c_char,
        &raw mut (*ps_globals.session_name).val as *mut ::core::ffi::c_char,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        php_session_abort();
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Failed to initialize storage module: %s (path: %s)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*ps_globals.mod_0).s_name,
                &raw mut (*ps_globals.save_path).val as *mut ::core::ffi::c_char,
            );
        }
        return FAILURE;
    }
    if php_zend_type_core::ptr_is_absent(ps_globals.id.is_null())
        || *(&raw mut (*ps_globals.id).val as *mut ::core::ffi::c_char)
            .offset(0 as ::core::ffi::c_int as isize) == 0
    {
        if php_zend_type_core::ptr_is_present(ps_globals.id.is_null()) {
            zend_string_release_ex(
                ps_globals.id as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            ps_globals.id = ::core::ptr::null_mut::<zend_string>();
        }
        ps_globals.id = (*ps_globals.mod_0)
            .s_create_sid
            .expect("non-null function pointer")(&raw mut ps_globals.mod_data);
        if php_zend_type_core::ptr_is_absent(ps_globals.id.is_null()) {
            php_session_abort();
            if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"Failed to create session ID: %s (path: %s)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*ps_globals.mod_0).s_name,
                    &raw mut (*ps_globals.save_path).val as *mut ::core::ffi::c_char,
                );
            }
            return FAILURE;
        }
        if ps_globals.use_cookies {
            ps_globals.send_cookie = 1 as ::core::ffi::c_int != 0;
        }
    } else if php_zend_type_core::value_is_nonzero(ps_globals.use_strict_mode as ::core::ffi::c_int)
        && (*ps_globals.mod_0).s_validate_sid.is_some()
        && (*ps_globals.mod_0)
            .s_validate_sid
            .expect(
                "non-null function pointer",
            )(&raw mut ps_globals.mod_data, ps_globals.id) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
    {
        if php_zend_type_core::ptr_is_present(ps_globals.id.is_null()) {
            zend_string_release_ex(
                ps_globals.id as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            ps_globals.id = ::core::ptr::null_mut::<zend_string>();
        }
        ps_globals.id = (*ps_globals.mod_0)
            .s_create_sid
            .expect("non-null function pointer")(&raw mut ps_globals.mod_data);
        if php_zend_type_core::ptr_is_absent(ps_globals.id.is_null()) {
            php_session_abort();
            if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"Failed to create session ID: %s (path: %s)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*ps_globals.mod_0).s_name,
                    &raw mut (*ps_globals.save_path).val as *mut ::core::ffi::c_char,
                );
            }
            return FAILURE;
        }
        if ps_globals.use_cookies {
            ps_globals.send_cookie = 1 as ::core::ffi::c_int != 0;
        }
    }
    if php_session_reset_id() as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
        php_session_abort();
        return FAILURE;
    }
    php_session_track_init();
    if (*ps_globals.mod_0)
        .s_read
        .expect(
            "non-null function pointer",
        )(
        &raw mut ps_globals.mod_data,
        ps_globals.id,
        &raw mut val,
        ps_globals.gc_maxlifetime,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        php_session_abort();
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Failed to read session data: %s (path: %s)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*ps_globals.mod_0).s_name,
                &raw mut (*ps_globals.save_path).val as *mut ::core::ffi::c_char,
            );
        }
        return FAILURE;
    }
    php_session_gc(0 as ::core::ffi::c_int != 0);
    if php_zend_type_core::ptr_is_present(ps_globals.session_vars.is_null()) {
        zend_string_release_ex(
            ps_globals.session_vars as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
        ps_globals.session_vars = ::core::ptr::null_mut::<zend_string>();
    }
    if php_zend_type_core::ptr_is_present(val.is_null()) {
        if ps_globals.lazy_write {
            ps_globals.session_vars = zend_string_copy(val as *mut zend_string)
                as *mut zend_string;
        }
        php_session_decode(val);
        zend_string_release_ex(val as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
    php_session_cleanup_filename();
    let mut session_started_filename: *mut zend_string = zend_get_executed_filename_ex();
    if php_zend_type_core::ptr_is_present(session_started_filename.is_null()) {
        ps_globals.session_started_filename = zend_string_copy(
            session_started_filename as *mut zend_string,
        ) as *mut zend_string;
        ps_globals.session_started_lineno = zend_get_executed_lineno();
    }
    return SUCCESS;
}
unsafe extern "C" fn php_session_save_current_state(mut write: ::core::ffi::c_int) {
    let mut ret: zend_result = FAILURE;
    if php_zend_type_core::value_is_nonzero(write) {
        if zval_get_type(&raw mut ps_globals.http_session_vars) as ::core::ffi::c_int
            == IS_REFERENCE
            && zval_get_type(&raw mut (*ps_globals.http_session_vars.value.ref_0).val)
                as ::core::ffi::c_int == IS_ARRAY
        {
            let mut handler_class_name: *mut zend_string = ps_globals
                .mod_user_class_name;
            let mut handler_function_name: *const ::core::ffi::c_char = b"write\0"
                as *const u8 as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_present(ps_globals.mod_data.is_null())
                || php_zend_type_core::value_is_nonzero(ps_globals.mod_user_implemented as ::core::ffi::c_int)
            {
                let mut val: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                val = php_session_encode();
                if php_zend_type_core::ptr_is_present(val.is_null()) {
                    if php_zend_type_core::value_is_nonzero(ps_globals.lazy_write as ::core::ffi::c_int)
                        && php_zend_type_core::ptr_is_present(ps_globals.session_vars.is_null())
                        && (*ps_globals.mod_0).s_update_timestamp.is_some()
                        && (*ps_globals.mod_0).s_update_timestamp
                            != Some(
                                php_session_update_timestamp
                                    as unsafe extern "C" fn(
                                        *mut *mut ::core::ffi::c_void,
                                        *mut zend_string,
                                        *mut zend_string,
                                        zend_long,
                                    ) -> zend_result,
                            )
                        && zend_string_equals(val, ps_globals.session_vars)
                            as ::core::ffi::c_int != 0
                    {
                        ret = (*ps_globals.mod_0)
                            .s_update_timestamp
                            .expect(
                                "non-null function pointer",
                            )(
                            &raw mut ps_globals.mod_data,
                            ps_globals.id,
                            val,
                            ps_globals.gc_maxlifetime,
                        );
                        handler_function_name = if php_zend_type_core::ptr_is_present(handler_class_name.is_null()) {
                            b"updateTimestamp\0" as *const u8
                                as *const ::core::ffi::c_char
                        } else {
                            b"update_timestamp\0" as *const u8
                                as *const ::core::ffi::c_char
                        };
                    } else {
                        ret = (*ps_globals.mod_0)
                            .s_write
                            .expect(
                                "non-null function pointer",
                            )(
                            &raw mut ps_globals.mod_data,
                            ps_globals.id,
                            val,
                            ps_globals.gc_maxlifetime,
                        );
                    }
                    zend_string_release_ex(
                        val as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                } else {
                    ret = (*ps_globals.mod_0)
                        .s_write
                        .expect(
                            "non-null function pointer",
                        )(
                        &raw mut ps_globals.mod_data,
                        ps_globals.id,
                        zend_empty_string as *mut zend_string,
                        ps_globals.gc_maxlifetime,
                    );
                }
            }
            if ret as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
                && php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null())
            {
                if !ps_globals.mod_user_implemented {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Failed to write session data (%s). Please verify that the current setting of session.save_path is correct (%s)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*ps_globals.mod_0).s_name,
                        &raw mut (*ps_globals.save_path).val as *mut ::core::ffi::c_char,
                    );
                } else if php_zend_type_core::ptr_is_present(handler_class_name.is_null()) {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Failed to write session data using user defined save handler. (session.save_path: %s, handler: %s::%s)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*ps_globals.save_path).val as *mut ::core::ffi::c_char,
                        &raw mut (*handler_class_name).val as *mut ::core::ffi::c_char,
                        handler_function_name,
                    );
                } else {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Failed to write session data using user defined save handler. (session.save_path: %s, handler: %s)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*ps_globals.save_path).val as *mut ::core::ffi::c_char,
                        handler_function_name,
                    );
                }
            }
        }
    }
    if php_zend_type_core::ptr_is_present(ps_globals.mod_data.is_null())
        || php_zend_type_core::value_is_nonzero(ps_globals.mod_user_implemented as ::core::ffi::c_int)
    {
        (*ps_globals.mod_0)
            .s_close
            .expect("non-null function pointer")(&raw mut ps_globals.mod_data);
    }
}
unsafe extern "C" fn php_session_normalize_vars() {
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut num_key: zend_ulong = 0;
    let mut struc: *mut zval = ::core::ptr::null_mut::<zval>();
    if zval_get_type(&raw mut ps_globals.http_session_vars) as ::core::ffi::c_int
        == IS_REFERENCE
        && zval_get_type(&raw mut (*ps_globals.http_session_vars.value.ref_0).val)
            as ::core::ffi::c_int == IS_ARRAY
    {
        let mut _zv: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut _z1: *mut zval = &raw mut _zv;
        let mut _z2: *const zval = &raw mut (*ps_globals.http_session_vars.value.ref_0)
            .val;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info as uint32_t;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t as uint32_t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        let mut _ht: *mut HashTable = _zv.value.arr as *mut HashTable;
        let mut __ht: *const HashTable = _ht;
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
        let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        let mut _count: uint32_t = ((*__ht).nNumUsed as uint32_t).wrapping_sub(_idx);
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
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                num_key = __h;
                key = __key;
                if php_zend_type_core::ptr_is_absent(key.is_null()) {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Skipping numeric key %ld\0" as *const u8
                            as *const ::core::ffi::c_char,
                        num_key,
                    );
                } else {
                    struc = php_get_session_var(key);
                    if php_zend_type_core::ptr_is_present(struc.is_null()) {
                        if zval_get_type(struc) as ::core::ffi::c_int
                            == 13 as ::core::ffi::c_int
                        {
                            let mut zv: *mut zval = (*struc).value.ptr as *mut zval;
                            let mut _z1_0: *mut zval = struc;
                            let mut _z2_0: *const zval = zv;
                            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                            let mut _t_0: uint32_t = (*_z2_0).u1.type_info as uint32_t;
                            (*_z1_0).value.counted = _gc_0;
                            (*_z1_0).u1.type_info = _t_0 as uint32_t;
                            (*zv).u1.type_info = 0 as uint32_t;
                        }
                    }
                }
            }
            _count = _count.wrapping_sub(1);
        }
        zval_ptr_dtor(&raw mut _zv);
    }
}
unsafe extern "C" fn OnUpdateSaveHandler(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut tmp: *const ps_module = ::core::ptr::null::<ps_module>();
    let mut err_type: ::core::ffi::c_int = E_ERROR;
    if php_zend_type_core::value_is_nonzero(ps_globals.rfc1867_enabled as ::core::ffi::c_int)
        && stage == ZEND_INI_STAGE_RUNTIME
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Session ini settings cannot be changed at runtime when session.upload_progress.enabled is On\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_session_already_started_error(
            E_WARNING,
            b"Session ini settings cannot be changed when a session is active\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent as ::core::ffi::c_int)
        && stage != ZEND_INI_STAGE_DEACTIVATE
    {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session ini settings cannot be changed after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    tmp = _php_find_ps_module(&raw mut (*new_value).val as *mut ::core::ffi::c_char);
    if stage == ZEND_INI_STAGE_RUNTIME {
        err_type = E_WARNING;
    }
    if php_zend_type_core::value_is_nonzero(core_globals.modules_activated as ::core::ffi::c_int) && php_zend_type_core::ptr_is_absent(tmp.is_null()) {
        if stage != ZEND_INI_STAGE_DEACTIVATE {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                err_type,
                b"Session save handler \"%s\" cannot be found\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*new_value).val as *mut ::core::ffi::c_char,
            );
        }
        return FAILURE as ::core::ffi::c_int;
    }
    if !ps_globals.set_handler && tmp == &raw const ps_mod_user {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            err_type,
            b"Session save handler \"user\" cannot be set by ini_set()\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    ps_globals.default_mod = ps_globals.mod_0;
    ps_globals.mod_0 = tmp;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateSerializer(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut tmp: *const ps_serializer = ::core::ptr::null::<ps_serializer>();
    if php_zend_type_core::value_is_nonzero(ps_globals.rfc1867_enabled as ::core::ffi::c_int)
        && stage == ZEND_INI_STAGE_RUNTIME
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Session ini settings cannot be changed at runtime when session.upload_progress.enabled is On\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_session_already_started_error(
            E_WARNING,
            b"Session ini settings cannot be changed when a session is active\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent as ::core::ffi::c_int)
        && stage != ZEND_INI_STAGE_DEACTIVATE
    {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session ini settings cannot be changed after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    tmp = _php_find_ps_serializer(&raw mut (*new_value).val as *mut ::core::ffi::c_char);
    if php_zend_type_core::value_is_nonzero(core_globals.modules_activated as ::core::ffi::c_int) && php_zend_type_core::ptr_is_absent(tmp.is_null()) {
        let mut err_type: ::core::ffi::c_int = 0;
        if stage == ZEND_INI_STAGE_RUNTIME {
            err_type = E_WARNING;
        } else {
            err_type = E_ERROR;
        }
        if stage != ZEND_INI_STAGE_DEACTIVATE {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                err_type,
                b"Serialization handler \"%s\" cannot be found\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*new_value).val as *mut ::core::ffi::c_char,
            );
        }
        return FAILURE as ::core::ffi::c_int;
    }
    ps_globals.serializer = tmp as *const ps_serializer_struct;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateSaveDir(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(ps_globals.rfc1867_enabled as ::core::ffi::c_int)
        && stage == ZEND_INI_STAGE_RUNTIME
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Session ini settings cannot be changed at runtime when session.upload_progress.enabled is On\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_session_already_started_error(
            E_WARNING,
            b"Session ini settings cannot be changed when a session is active\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent as ::core::ffi::c_int)
        && stage != ZEND_INI_STAGE_DEACTIVATE
    {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session ini settings cannot be changed after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if stage == PHP_INI_STAGE_RUNTIME || stage == PHP_INI_STAGE_HTACCESS {
        let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        if !memchr(
                &raw mut (*new_value).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                '\0' as i32,
                (*new_value).len,
            )
            .is_null()
        {
            return FAILURE as ::core::ffi::c_int;
        }
        p = strchr(&raw mut (*new_value).val as *mut ::core::ffi::c_char, ';' as i32);
        if php_zend_type_core::ptr_is_present(p.is_null()) {
            let mut p2: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            p = p.offset(1);
            p2 = strchr(p, ';' as i32);
            if php_zend_type_core::ptr_is_present(p2.is_null()) {
                p = p2.offset(1 as ::core::ffi::c_int as isize);
            }
        } else {
            p = &raw mut (*new_value).val as *mut ::core::ffi::c_char;
        }
        if php_zend_type_core::ptr_is_present(core_globals.open_basedir.is_null()) && php_zend_type_core::value_is_nonzero(*p as ::core::ffi::c_int)
            && php_check_open_basedir(p) != 0
        {
            return FAILURE as ::core::ffi::c_int;
        }
    }
    return OnUpdateStr(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
}
unsafe extern "C" fn OnUpdateName(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(ps_globals.rfc1867_enabled as ::core::ffi::c_int)
        && stage == ZEND_INI_STAGE_RUNTIME
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Session ini settings cannot be changed at runtime when session.upload_progress.enabled is On\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_session_already_started_error(
            E_WARNING,
            b"Session ini settings cannot be changed when a session is active\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent as ::core::ffi::c_int)
        && stage != ZEND_INI_STAGE_DEACTIVATE
    {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session ini settings cannot be changed after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_zero((*new_value).len)
        || php_zend_type_core::value_is_nonzero(zend_str_has_nul_byte(new_value) as ::core::ffi::c_int)
        || is_numeric_str_function(
            new_value,
            ::core::ptr::null_mut::<zend_long>(),
            ::core::ptr::null_mut::<::core::ffi::c_double>(),
        ) as ::core::ffi::c_int != 0
        || !strpbrk(
                &raw mut (*new_value).val as *mut ::core::ffi::c_char,
                SESSION_FORBIDDEN_CHARS.as_ptr(),
            )
            .is_null()
    {
        let mut err_type: ::core::ffi::c_int = 0;
        if stage == ZEND_INI_STAGE_RUNTIME || stage == ZEND_INI_STAGE_ACTIVATE
            || stage == ZEND_INI_STAGE_STARTUP
        {
            err_type = E_WARNING;
        } else {
            err_type = E_ERROR;
        }
        if stage != ZEND_INI_STAGE_DEACTIVATE {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                err_type,
                b"session.name \"%s\" must not be numeric, empty, contain null bytes or any of the following characters \"=,;.[ \\t\\r\\n\\013\\014\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*new_value).val as *mut ::core::ffi::c_char,
            );
        }
        return FAILURE as ::core::ffi::c_int;
    }
    return OnUpdateStrNotEmpty(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
}
unsafe extern "C" fn OnUpdateCookieLifetime(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(ps_globals.rfc1867_enabled as ::core::ffi::c_int)
        && stage == ZEND_INI_STAGE_RUNTIME
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Session ini settings cannot be changed at runtime when session.upload_progress.enabled is On\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_session_already_started_error(
            E_WARNING,
            b"Session ini settings cannot be changed when a session is active\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent as ::core::ffi::c_int)
        && stage != ZEND_INI_STAGE_DEACTIVATE
    {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session ini settings cannot be changed after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    let maxcookie: zend_long = ZEND_LONG_MAX as zend_long - INT_MAX as zend_long
        - 1 as zend_long;
    let mut v: zend_long = atol(&raw mut (*new_value).val as *mut ::core::ffi::c_char)
        as zend_long;
    if php_zend_type_core::value_is_negative(v) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"CookieLifetime cannot be negative\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    } else if v > maxcookie {
        return SUCCESS as ::core::ffi::c_int
    }
    return OnUpdateLongGEZero(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
}
unsafe extern "C" fn OnUpdateSessionLong(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(ps_globals.rfc1867_enabled as ::core::ffi::c_int)
        && stage == ZEND_INI_STAGE_RUNTIME
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Session ini settings cannot be changed at runtime when session.upload_progress.enabled is On\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_session_already_started_error(
            E_WARNING,
            b"Session ini settings cannot be changed when a session is active\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent as ::core::ffi::c_int)
        && stage != ZEND_INI_STAGE_DEACTIVATE
    {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session ini settings cannot be changed after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    return OnUpdateLong(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
}
unsafe extern "C" fn OnUpdateSessionStr(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(ps_globals.rfc1867_enabled as ::core::ffi::c_int)
        && stage == ZEND_INI_STAGE_RUNTIME
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Session ini settings cannot be changed at runtime when session.upload_progress.enabled is On\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_session_already_started_error(
            E_WARNING,
            b"Session ini settings cannot be changed when a session is active\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent as ::core::ffi::c_int)
        && stage != ZEND_INI_STAGE_DEACTIVATE
    {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session ini settings cannot be changed after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    return OnUpdateStr(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
}
unsafe extern "C" fn OnUpdateSessionBool(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(ps_globals.rfc1867_enabled as ::core::ffi::c_int)
        && stage == ZEND_INI_STAGE_RUNTIME
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Session ini settings cannot be changed at runtime when session.upload_progress.enabled is On\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_session_already_started_error(
            E_WARNING,
            b"Session ini settings cannot be changed when a session is active\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent as ::core::ffi::c_int)
        && stage != ZEND_INI_STAGE_DEACTIVATE
    {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session ini settings cannot be changed after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    return OnUpdateBool(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
}
unsafe extern "C" fn OnUpdateSidLength(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut val: zend_long = 0;
    let mut endptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::value_is_nonzero(ps_globals.rfc1867_enabled as ::core::ffi::c_int)
        && stage == ZEND_INI_STAGE_RUNTIME
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Session ini settings cannot be changed at runtime when session.upload_progress.enabled is On\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_session_already_started_error(
            E_WARNING,
            b"Session ini settings cannot be changed when a session is active\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent as ::core::ffi::c_int)
        && stage != ZEND_INI_STAGE_DEACTIVATE
    {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session ini settings cannot be changed after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    val = strtoll(
        &raw mut (*new_value).val as *mut ::core::ffi::c_char,
        &raw mut endptr,
        10 as ::core::ffi::c_int,
    ) as zend_long;
    if val != 32 as zend_long {
        php_error_docref(
            b"session.configuration\0" as *const u8 as *const ::core::ffi::c_char,
            E_DEPRECATED,
            b"session.sid_length INI setting is deprecated\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present(endptr.is_null()) && *endptr as ::core::ffi::c_int == '\0' as i32
        && val >= 22 as zend_long && val <= PS_MAX_SID_LENGTH as zend_long
    {
        ps_globals.sid_length = val;
        return SUCCESS as ::core::ffi::c_int;
    }
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"session.configuration \"session.sid_length\" must be between 22 and 256\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    return FAILURE as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateSidBits(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut val: zend_long = 0;
    let mut endptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::value_is_nonzero(ps_globals.rfc1867_enabled as ::core::ffi::c_int)
        && stage == ZEND_INI_STAGE_RUNTIME
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Session ini settings cannot be changed at runtime when session.upload_progress.enabled is On\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_session_already_started_error(
            E_WARNING,
            b"Session ini settings cannot be changed when a session is active\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent as ::core::ffi::c_int)
        && stage != ZEND_INI_STAGE_DEACTIVATE
    {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session ini settings cannot be changed after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    val = strtoll(
        &raw mut (*new_value).val as *mut ::core::ffi::c_char,
        &raw mut endptr,
        10 as ::core::ffi::c_int,
    ) as zend_long;
    if val != 4 as zend_long {
        php_error_docref(
            b"session.configuration\0" as *const u8 as *const ::core::ffi::c_char,
            E_DEPRECATED,
            b"session.sid_bits_per_character INI setting is deprecated\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present(endptr.is_null()) && *endptr as ::core::ffi::c_int == '\0' as i32
        && val >= 4 as zend_long && val <= 6 as zend_long
    {
        ps_globals.sid_bits_per_character = val;
        return SUCCESS as ::core::ffi::c_int;
    }
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"session.configuration \"session.sid_bits_per_character\" must be between 4 and 6\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    return FAILURE as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateSessionGcProbability(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(ps_globals.rfc1867_enabled as ::core::ffi::c_int)
        && stage == ZEND_INI_STAGE_RUNTIME
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Session ini settings cannot be changed at runtime when session.upload_progress.enabled is On\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_session_already_started_error(
            E_WARNING,
            b"Session ini settings cannot be changed when a session is active\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent as ::core::ffi::c_int)
        && stage != ZEND_INI_STAGE_DEACTIVATE
    {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session ini settings cannot be changed after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    let mut tmp: zend_long = zend_ini_parse_quantity_warn(new_value, (*entry).name);
    if php_zend_type_core::value_is_negative(tmp) {
        php_error_docref(
            b"session.gc_probability\0" as *const u8 as *const ::core::ffi::c_char,
            E_WARNING,
            b"session.gc_probability must be greater than or equal to 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    let mut p: *mut zend_long = (mh_arg2 as *mut ::core::ffi::c_char)
        .offset(mh_arg1 as size_t as isize) as *mut zend_long;
    *p = tmp;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateSessionDivisor(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(ps_globals.rfc1867_enabled as ::core::ffi::c_int)
        && stage == ZEND_INI_STAGE_RUNTIME
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Session ini settings cannot be changed at runtime when session.upload_progress.enabled is On\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_session_already_started_error(
            E_WARNING,
            b"Session ini settings cannot be changed when a session is active\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent as ::core::ffi::c_int)
        && stage != ZEND_INI_STAGE_DEACTIVATE
    {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session ini settings cannot be changed after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    let mut tmp: zend_long = zend_ini_parse_quantity_warn(new_value, (*entry).name);
    if php_zend_type_core::value_is_nonpositive(tmp) {
        php_error_docref(
            b"session.gc_divisor\0" as *const u8 as *const ::core::ffi::c_char,
            E_WARNING,
            b"session.gc_divisor must be greater than 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    let mut p: *mut zend_long = (mh_arg2 as *mut ::core::ffi::c_char)
        .offset(mh_arg1 as size_t as isize) as *mut zend_long;
    *p = tmp;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateRfc1867Freq(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut tmp: ::core::ffi::c_int = atoll(
        &raw mut (*new_value).val as *mut ::core::ffi::c_char,
    ) as ::core::ffi::c_int;
    if tmp < 0 as ::core::ffi::c_int {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"session.upload_progress.freq must be greater than or equal to 0\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_positive((*new_value).len)
        && *(&raw mut (*new_value).val as *mut ::core::ffi::c_char)
            .offset((*new_value).len.wrapping_sub(1 as size_t) as isize)
            as ::core::ffi::c_int == '%' as i32
    {
        if tmp > 100 as ::core::ffi::c_int {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"session.upload_progress.freq must be less than or equal to 100%%\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return FAILURE as ::core::ffi::c_int;
        }
        ps_globals.rfc1867_freq = -tmp as zend_long;
    } else {
        ps_globals.rfc1867_freq = tmp as zend_long;
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateUseOnlyCookies(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(ps_globals.rfc1867_enabled as ::core::ffi::c_int)
        && stage == ZEND_INI_STAGE_RUNTIME
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Session ini settings cannot be changed at runtime when session.upload_progress.enabled is On\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_session_already_started_error(
            E_WARNING,
            b"Session ini settings cannot be changed when a session is active\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent as ::core::ffi::c_int)
        && stage != ZEND_INI_STAGE_DEACTIVATE
    {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session ini settings cannot be changed after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    let mut p: *mut bool = (mh_arg2 as *mut ::core::ffi::c_char)
        .offset(mh_arg1 as size_t as isize) as *mut bool;
    *p = zend_ini_parse_bool(new_value);
    if !*p {
        php_error_docref(
            b"session.configuration\0" as *const u8 as *const ::core::ffi::c_char,
            E_DEPRECATED,
            b"Disabling session.use_only_cookies INI setting is deprecated\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateUseTransSid(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(ps_globals.rfc1867_enabled as ::core::ffi::c_int)
        && stage == ZEND_INI_STAGE_RUNTIME
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Session ini settings cannot be changed at runtime when session.upload_progress.enabled is On\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_session_already_started_error(
            E_WARNING,
            b"Session ini settings cannot be changed when a session is active\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent as ::core::ffi::c_int)
        && stage != ZEND_INI_STAGE_DEACTIVATE
    {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session ini settings cannot be changed after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    let mut p: *mut bool = (mh_arg2 as *mut ::core::ffi::c_char)
        .offset(mh_arg1 as size_t as isize) as *mut bool;
    *p = zend_ini_parse_bool(new_value);
    if *p {
        php_error_docref(
            b"session.configuration\0" as *const u8 as *const ::core::ffi::c_char,
            E_DEPRECATED,
            b"Enabling session.use_trans_sid INI setting is deprecated\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateRefererCheck(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(ps_globals.rfc1867_enabled as ::core::ffi::c_int)
        && stage == ZEND_INI_STAGE_RUNTIME
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Session ini settings cannot be changed at runtime when session.upload_progress.enabled is On\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_session_already_started_error(
            E_WARNING,
            b"Session ini settings cannot be changed when a session is active\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent as ::core::ffi::c_int)
        && stage != ZEND_INI_STAGE_DEACTIVATE
    {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session ini settings cannot be changed after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero((*new_value).len) {
        php_error_docref(
            b"session.configuration\0" as *const u8 as *const ::core::ffi::c_char,
            E_DEPRECATED,
            b"Usage of session.referer_check INI setting is deprecated\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    return OnUpdateString(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
}
pub static mut ini_entries: [zend_ini_entry_def; 32] = [_zend_ini_entry_def {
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
}; 32];
unsafe extern "C" fn php_session_unserialize_init(
    mut var_hash: *mut php_unserialize_data_t,
) {
    *var_hash = php_var_unserialize_init();
    if ps_globals.in_rfc1867_update {
        php_var_unserialize_set_incomplete_classes_only(*var_hash, true_0 != 0);
    }
}
unsafe extern "C" fn php_session_serialize_init(
    mut var_hash: *mut php_serialize_data_t,
) {
    *var_hash = php_var_serialize_init();
    if ps_globals.in_rfc1867_update {
        php_var_serialize_set_incomplete_classes_only(*var_hash, true_0 != 0);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ps_srlzr_encode_php_serialize() -> *mut zend_string {
    let mut buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut var_hash: php_serialize_data_t = ::core::ptr::null_mut::<
        php_serialize_data,
    >();
    if zval_get_type(&raw mut ps_globals.http_session_vars) as ::core::ffi::c_int
        == IS_REFERENCE
        && zval_get_type(&raw mut (*ps_globals.http_session_vars.value.ref_0).val)
            as ::core::ffi::c_int == IS_ARRAY
    {
        php_session_serialize_init(&raw mut var_hash);
        php_var_serialize(
            &raw mut buf,
            &raw mut (*ps_globals.http_session_vars.value.ref_0).val,
            &raw mut var_hash,
        );
        php_var_serialize_destroy(var_hash);
    }
    return buf.s;
}
#[no_mangle]
pub unsafe extern "C" fn ps_srlzr_decode_php_serialize(
    mut val: *const ::core::ffi::c_char,
    mut vallen: size_t,
) -> zend_result {
    let mut endptr: *const ::core::ffi::c_char = val.offset(vallen as isize);
    let mut session_vars: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut var_hash: php_unserialize_data_t = ::core::ptr::null_mut::<
        php_unserialize_data,
    >();
    let mut result: bool = false;
    let mut var_name: *mut zend_string = zend_string_init(
        b"_SESSION\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"_SESSION\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    session_vars.u1.type_info = IS_NULL as uint32_t;
    php_session_unserialize_init(&raw mut var_hash);
    result = php_var_unserialize(
        &raw mut session_vars,
        &raw mut val as *mut *const ::core::ffi::c_uchar,
        endptr as *const ::core::ffi::c_uchar,
        &raw mut var_hash,
    ) != 0;
    php_var_unserialize_destroy(var_hash);
    if !result {
        zval_ptr_dtor(&raw mut session_vars);
        session_vars.u1.type_info = IS_NULL as uint32_t;
    }
    if !(zval_get_type(&raw mut ps_globals.http_session_vars) as ::core::ffi::c_int
        == IS_UNDEF)
    {
        zval_ptr_dtor(&raw mut ps_globals.http_session_vars);
    }
    if zval_get_type(&raw mut session_vars) as ::core::ffi::c_int == IS_NULL {
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z: *mut zval = &raw mut session_vars;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    }
    let mut _ref: *mut zend_reference = (if 0 != 0 {
        if ::core::mem::size_of::<zend_reference>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<zend_reference>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<zend_reference>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<zend_reference>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<zend_reference>() as size_t)
    }) as *mut zend_reference;
    zend_gc_set_refcount(&raw mut (*_ref).gc, 1 as uint32_t);
    (*_ref).gc.u.type_info = GC_REFERENCE as uint32_t;
    let mut _z1: *mut zval = &raw mut (*_ref).val;
    let mut _z2: *const zval = &raw mut session_vars;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info as uint32_t;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t as uint32_t;
    (*_ref).sources.ptr = ::core::ptr::null_mut::<_zend_property_info>();
    ps_globals.http_session_vars.value.ref_0 = _ref;
    ps_globals.http_session_vars.u1.type_info = IS_REFERENCE_EX as uint32_t;
    zval_addref_p(&raw mut ps_globals.http_session_vars);
    zend_hash_update_ind(
        &raw mut executor_globals.symbol_table,
        var_name as *mut zend_string,
        &raw mut ps_globals.http_session_vars,
    );
    zend_string_release_ex(var_name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    return (if result as ::core::ffi::c_int != 0 || php_zend_type_core::value_is_zero(vallen) {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
pub const PS_BIN_NR_OF_BITS: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const PS_BIN_UNDEF: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << PS_BIN_NR_OF_BITS - 1 as ::core::ffi::c_int;
pub const PS_BIN_MAX: ::core::ffi::c_int = PS_BIN_UNDEF - 1 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn ps_srlzr_encode_php_binary() -> *mut zend_string {
    let mut buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut var_hash: php_serialize_data_t = ::core::ptr::null_mut::<
        php_serialize_data,
    >();
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut num_key: zend_ulong = 0;
    let mut struc: *mut zval = ::core::ptr::null_mut::<zval>();
    php_session_serialize_init(&raw mut var_hash);
    let mut _zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _z1: *mut zval = &raw mut _zv;
    let mut _z2: *const zval = &raw mut (*ps_globals.http_session_vars.value.ref_0).val;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info as uint32_t;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t as uint32_t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    let mut _ht: *mut HashTable = _zv.value.arr as *mut HashTable;
    let mut __ht: *const HashTable = _ht;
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
    let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
        as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
    let mut _count: uint32_t = ((*__ht).nNumUsed as uint32_t).wrapping_sub(_idx);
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
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            num_key = __h;
            key = __key;
            if php_zend_type_core::ptr_is_absent(key.is_null()) {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Skipping numeric key %ld\0" as *const u8
                        as *const ::core::ffi::c_char,
                    num_key,
                );
            } else {
                struc = php_get_session_var(key);
                if php_zend_type_core::ptr_is_present(struc.is_null()) {
                    if !((*key).len
                        > (((1 as ::core::ffi::c_int)
                            << 8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            - 1 as ::core::ffi::c_int) as size_t)
                    {
                        smart_str_appendc(
                            &raw mut buf,
                            (*key).len as ::core::ffi::c_uchar as ::core::ffi::c_char,
                        );
                        smart_str_append(&raw mut buf, key);
                        php_var_serialize(&raw mut buf, struc, &raw mut var_hash);
                    }
                }
            }
        }
        _count = _count.wrapping_sub(1);
    }
    zval_ptr_dtor(&raw mut _zv);
    smart_str_0(&raw mut buf);
    php_var_serialize_destroy(var_hash);
    return buf.s;
}
#[no_mangle]
pub unsafe extern "C" fn ps_srlzr_decode_php_binary(
    mut val: *const ::core::ffi::c_char,
    mut vallen: size_t,
) -> zend_result {
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut endptr: *const ::core::ffi::c_char = val.offset(vallen as isize);
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut var_hash: php_unserialize_data_t = ::core::ptr::null_mut::<
        php_unserialize_data,
    >();
    let mut current: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    php_session_unserialize_init(&raw mut var_hash);
    p = val;
    while p < endptr {
        let mut namelen: size_t = (*p as ::core::ffi::c_uchar as ::core::ffi::c_int
            & !PS_BIN_UNDEF) as size_t;
        if namelen > PS_BIN_MAX as size_t || p.offset(namelen as isize) >= endptr {
            php_var_unserialize_destroy(var_hash);
            return FAILURE;
        }
        name = zend_string_init(
            p.offset(1 as ::core::ffi::c_int as isize),
            namelen,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        p = p.offset(namelen.wrapping_add(1 as size_t) as isize);
        current = var_tmp_var(&raw mut var_hash);
        if php_var_unserialize(
            current,
            &raw mut p as *mut *const ::core::ffi::c_uchar,
            endptr as *const ::core::ffi::c_uchar,
            &raw mut var_hash,
        ) != 0
        {
            rv.value.ptr = current as *mut ::core::ffi::c_void;
            rv.u1.type_info = IS_PTR as uint32_t;
            php_set_session_var(name, &raw mut rv, &raw mut var_hash);
        } else {
            zend_string_release_ex(
                name as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            php_session_normalize_vars();
            php_var_unserialize_destroy(var_hash);
            return FAILURE;
        }
        zend_string_release_ex(name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
    php_session_normalize_vars();
    php_var_unserialize_destroy(var_hash);
    return SUCCESS;
}
pub const PS_DELIMITER: ::core::ffi::c_int = '|' as i32;
#[no_mangle]
pub unsafe extern "C" fn ps_srlzr_encode_php() -> *mut zend_string {
    let mut buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut var_hash: php_serialize_data_t = ::core::ptr::null_mut::<
        php_serialize_data,
    >();
    let mut fail: bool = false_0 != 0;
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut num_key: zend_ulong = 0;
    let mut struc: *mut zval = ::core::ptr::null_mut::<zval>();
    php_session_serialize_init(&raw mut var_hash);
    let mut _zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _z1: *mut zval = &raw mut _zv;
    let mut _z2: *const zval = &raw mut (*ps_globals.http_session_vars.value.ref_0).val;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info as uint32_t;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t as uint32_t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    let mut _ht: *mut HashTable = _zv.value.arr as *mut HashTable;
    let mut __ht: *const HashTable = _ht;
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
    let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
        as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
    let mut _count: uint32_t = ((*__ht).nNumUsed as uint32_t).wrapping_sub(_idx);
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
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            num_key = __h;
            key = __key;
            if php_zend_type_core::ptr_is_absent(key.is_null()) {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Skipping numeric key %ld\0" as *const u8
                        as *const ::core::ffi::c_char,
                    num_key,
                );
            } else {
                struc = php_get_session_var(key);
                if php_zend_type_core::ptr_is_present(struc.is_null()) {
                    smart_str_append(&raw mut buf, key);
                    if !memchr(
                            &raw mut (*key).val as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            '|' as i32,
                            (*key).len,
                        )
                        .is_null()
                    {
                        php_var_serialize_destroy(var_hash);
                        smart_str_free(&raw mut buf);
                        fail = 1 as ::core::ffi::c_int != 0;
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long,
                            b"Failed to write session data. Data contains invalid key \"%s\"\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut (*key).val as *mut ::core::ffi::c_char,
                        );
                        break;
                    } else {
                        smart_str_appendc(
                            &raw mut buf,
                            '|' as i32 as ::core::ffi::c_char,
                        );
                        php_var_serialize(&raw mut buf, struc, &raw mut var_hash);
                    }
                }
            }
        }
        _count = _count.wrapping_sub(1);
    }
    zval_ptr_dtor(&raw mut _zv);
    if fail {
        return ::core::ptr::null_mut::<zend_string>();
    }
    smart_str_0(&raw mut buf);
    php_var_serialize_destroy(var_hash);
    return buf.s;
}
#[no_mangle]
pub unsafe extern "C" fn ps_srlzr_decode_php(
    mut val: *const ::core::ffi::c_char,
    mut vallen: size_t,
) -> zend_result {
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut q: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut endptr: *const ::core::ffi::c_char = val.offset(vallen as isize);
    let mut namelen: ptrdiff_t = 0;
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut retval: zend_result = SUCCESS;
    let mut var_hash: php_unserialize_data_t = ::core::ptr::null_mut::<
        php_unserialize_data,
    >();
    let mut current: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    php_session_unserialize_init(&raw mut var_hash);
    p = val;
    's_21: while p < endptr {
        q = p;
        while *q as ::core::ffi::c_int != PS_DELIMITER {
            q = q.offset(1);
            if !(q >= endptr) {
                continue;
            }
            retval = FAILURE;
            break 's_21;
        }
        namelen = q.offset_from(p) as ::core::ffi::c_long as ptrdiff_t;
        name = zend_string_init(p, namelen as size_t, 0 as ::core::ffi::c_int != 0)
            as *mut zend_string;
        q = q.offset(1);
        current = var_tmp_var(&raw mut var_hash);
        if php_var_unserialize(
            current,
            &raw mut q as *mut *const ::core::ffi::c_uchar,
            endptr as *const ::core::ffi::c_uchar,
            &raw mut var_hash,
        ) != 0
        {
            rv.value.ptr = current as *mut ::core::ffi::c_void;
            rv.u1.type_info = IS_PTR as uint32_t;
            php_set_session_var(name, &raw mut rv, &raw mut var_hash);
            zend_string_release_ex(
                name as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            p = q;
        } else {
            zend_string_release_ex(
                name as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            retval = FAILURE;
            break;
        }
    }
    php_session_normalize_vars();
    php_var_unserialize_destroy(var_hash);
    return retval;
}
pub const MAX_SERIALIZERS: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const PREDEFINED_SERIALIZERS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
static mut ps_serializers: [ps_serializer; 33] = unsafe {
    [
        ps_serializer_struct {
            name: b"php_serialize\0" as *const u8 as *const ::core::ffi::c_char,
            encode: Some(
                ps_srlzr_encode_php_serialize
                    as unsafe extern "C" fn() -> *mut zend_string,
            ),
            decode: Some(
                ps_srlzr_decode_php_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        size_t,
                    ) -> zend_result,
            ),
        },
        ps_serializer_struct {
            name: b"php\0" as *const u8 as *const ::core::ffi::c_char,
            encode: Some(
                ps_srlzr_encode_php as unsafe extern "C" fn() -> *mut zend_string,
            ),
            decode: Some(
                ps_srlzr_decode_php
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        size_t,
                    ) -> zend_result,
            ),
        },
        ps_serializer_struct {
            name: b"php_binary\0" as *const u8 as *const ::core::ffi::c_char,
            encode: Some(
                ps_srlzr_encode_php_binary as unsafe extern "C" fn() -> *mut zend_string,
            ),
            decode: Some(
                ps_srlzr_decode_php_binary
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        size_t,
                    ) -> zend_result,
            ),
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
        ps_serializer_struct {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            encode: None,
            decode: None,
        },
    ]
};
#[no_mangle]
pub unsafe extern "C" fn php_session_register_serializer(
    mut name: *const ::core::ffi::c_char,
    mut encode: Option<unsafe extern "C" fn() -> *mut zend_string>,
    mut decode: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> zend_result,
    >,
) -> zend_result {
    let mut ret: zend_result = FAILURE;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < MAX_SERIALIZERS {
        if ps_serializers[i as usize].name.is_null() {
            ps_serializers[i as usize].name = name;
            ps_serializers[i as usize].encode = encode;
            ps_serializers[i as usize].decode = decode;
            ps_serializers[(i + 1 as ::core::ffi::c_int) as usize].name = ::core::ptr::null::<
                ::core::ffi::c_char,
            >();
            ret = SUCCESS;
            break;
        } else {
            i += 1;
        }
    }
    return ret;
}
pub const MAX_MODULES: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const PREDEFINED_MODULES: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
static mut ps_modules: [*const ps_module; 33] = unsafe {
    [
        &raw const ps_mod_files,
        &raw const ps_mod_user,
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
        ::core::ptr::null::<ps_module>(),
    ]
};
#[no_mangle]
pub unsafe extern "C" fn php_session_register_module(
    mut ptr: *const ps_module,
) -> zend_result {
    let mut ret: zend_result = FAILURE;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < MAX_MODULES {
        if ps_modules[i as usize].is_null() {
            ps_modules[i as usize] = ptr;
            ret = SUCCESS;
            break;
        } else {
            i += 1;
        }
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn php_session_validate_sid(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut key: *mut zend_string,
) -> zend_result {
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_session_update_timestamp(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut key: *mut zend_string,
    mut val: *mut zend_string,
    mut maxlifetime: zend_long,
) -> zend_result {
    return SUCCESS;
}
static mut month_names: [*const ::core::ffi::c_char; 12] = [
    b"Jan\0" as *const u8 as *const ::core::ffi::c_char,
    b"Feb\0" as *const u8 as *const ::core::ffi::c_char,
    b"Mar\0" as *const u8 as *const ::core::ffi::c_char,
    b"Apr\0" as *const u8 as *const ::core::ffi::c_char,
    b"May\0" as *const u8 as *const ::core::ffi::c_char,
    b"Jun\0" as *const u8 as *const ::core::ffi::c_char,
    b"Jul\0" as *const u8 as *const ::core::ffi::c_char,
    b"Aug\0" as *const u8 as *const ::core::ffi::c_char,
    b"Sep\0" as *const u8 as *const ::core::ffi::c_char,
    b"Oct\0" as *const u8 as *const ::core::ffi::c_char,
    b"Nov\0" as *const u8 as *const ::core::ffi::c_char,
    b"Dec\0" as *const u8 as *const ::core::ffi::c_char,
];
static mut week_days: [*const ::core::ffi::c_char; 8] = [
    b"Sun\0" as *const u8 as *const ::core::ffi::c_char,
    b"Mon\0" as *const u8 as *const ::core::ffi::c_char,
    b"Tue\0" as *const u8 as *const ::core::ffi::c_char,
    b"Wed\0" as *const u8 as *const ::core::ffi::c_char,
    b"Thu\0" as *const u8 as *const ::core::ffi::c_char,
    b"Fri\0" as *const u8 as *const ::core::ffi::c_char,
    b"Sat\0" as *const u8 as *const ::core::ffi::c_char,
    b"Sun\0" as *const u8 as *const ::core::ffi::c_char,
];
#[inline]
unsafe extern "C" fn strcpy_gmt(
    mut ubuf: *mut ::core::ffi::c_char,
    mut when: *const time_t,
) {
    let mut buf: [::core::ffi::c_char; 512] = [0; 512];
    let mut tm: tm = tm {
        tm_sec: 0,
        tm_min: 0,
        tm_hour: 0,
        tm_mday: 0,
        tm_mon: 0,
        tm_year: 0,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: 0,
        tm_gmtoff: 0,
        tm_zone: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    let mut res: *mut tm = ::core::ptr::null_mut::<tm>();
    let mut n: ::core::ffi::c_int = 0;
    res = gmtime_r(when, &raw mut tm);
    if php_zend_type_core::ptr_is_absent(res.is_null()) {
        *ubuf.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
            as ::core::ffi::c_char;
        return;
    }
    n = ap_php_slprintf(
        &raw mut buf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
        b"%s, %02d %s %d %02d:%02d:%02d GMT\0" as *const u8
            as *const ::core::ffi::c_char,
        week_days[tm.tm_wday as usize],
        tm.tm_mday,
        month_names[tm.tm_mon as usize],
        tm.tm_year + 1900 as ::core::ffi::c_int,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec,
    );
    memcpy(
        ubuf as *mut ::core::ffi::c_void,
        &raw mut buf as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        n as size_t,
    );
    *ubuf.offset(n as isize) = '\0' as i32 as ::core::ffi::c_char;
}
#[inline]
unsafe extern "C" fn last_modified() {
    let mut path: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut sb: zend_stat_t = stat {
        st_dev: 0 as __dev_t,
        st_ino: 0,
        st_nlink: 0,
        st_mode: 0,
        st_uid: 0,
        st_gid: 0,
        __pad0: 0,
        st_rdev: 0,
        st_size: 0,
        st_blksize: 0,
        st_blocks: 0,
        st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
        st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
        st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
        __glibc_reserved: [0; 3],
    };
    let mut buf: [::core::ffi::c_char; 513] = [0; 513];
    path = sapi_globals.request_info.path_translated;
    if php_zend_type_core::ptr_is_present(path.is_null()) {
        if stat(path, &raw mut sb) == -(1 as ::core::ffi::c_int) {
            return;
        }
        memcpy(
            &raw mut buf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            LAST_MODIFIED.as_ptr() as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        strcpy_gmt(
            (&raw mut buf as *mut ::core::ffi::c_char)
                .offset(
                    ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize as isize,
                )
                .offset(-(1 as ::core::ffi::c_int as isize)),
            &raw mut sb.st_mtim.tv_sec,
        );
        sapi_add_header_ex(
            &raw mut buf as *mut ::core::ffi::c_char,
            strlen(&raw mut buf as *mut ::core::ffi::c_char),
            1 as ::core::ffi::c_int != 0,
            1 as ::core::ffi::c_int != 0,
        );
    }
}
pub const LAST_MODIFIED: [::core::ffi::c_char; 16] = unsafe {
    ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(*b"Last-Modified: \0")
};
pub const EXPIRES: [::core::ffi::c_char; 10] = unsafe {
    ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"Expires: \0")
};
unsafe extern "C" fn _php_cache_limiter_public() {
    let mut buf: [::core::ffi::c_char; 513] = [0; 513];
    let mut tv: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    let mut now: time_t = 0;
    gettimeofday(&raw mut tv, NULL_1);
    now = (tv.tv_sec as zend_long + ps_globals.cache_expire * 60 as zend_long) as time_t;
    memcpy(
        &raw mut buf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        EXPIRES.as_ptr() as *const ::core::ffi::c_void,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    strcpy_gmt(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize)),
        &raw mut now,
    );
    sapi_add_header_ex(
        &raw mut buf as *mut ::core::ffi::c_char,
        strlen(&raw mut buf as *mut ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int != 0,
    );
    ap_php_snprintf(
        &raw mut buf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 513]>() as size_t,
        b"Cache-Control: public, max-age=%ld\0" as *const u8
            as *const ::core::ffi::c_char,
        ps_globals.cache_expire * 60 as zend_long,
    );
    sapi_add_header_ex(
        &raw mut buf as *mut ::core::ffi::c_char,
        strlen(&raw mut buf as *mut ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int != 0,
    );
    last_modified();
}
unsafe extern "C" fn _php_cache_limiter_private_no_expire() {
    let mut buf: [::core::ffi::c_char; 513] = [0; 513];
    ap_php_snprintf(
        &raw mut buf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 513]>() as size_t,
        b"Cache-Control: private, max-age=%ld\0" as *const u8
            as *const ::core::ffi::c_char,
        ps_globals.cache_expire * 60 as zend_long,
    );
    sapi_add_header_ex(
        &raw mut buf as *mut ::core::ffi::c_char,
        strlen(&raw mut buf as *mut ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int != 0,
    );
    last_modified();
}
unsafe extern "C" fn _php_cache_limiter_private() {
    sapi_add_header_ex(
        b"Expires: Thu, 19 Nov 1981 08:52:00 GMT\0" as *const u8
            as *const ::core::ffi::c_char,
        strlen(
            b"Expires: Thu, 19 Nov 1981 08:52:00 GMT\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
        1 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int != 0,
    );
    _php_cache_limiter_private_no_expire();
}
unsafe extern "C" fn _php_cache_limiter_nocache() {
    sapi_add_header_ex(
        b"Expires: Thu, 19 Nov 1981 08:52:00 GMT\0" as *const u8
            as *const ::core::ffi::c_char,
        strlen(
            b"Expires: Thu, 19 Nov 1981 08:52:00 GMT\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
        1 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int != 0,
    );
    sapi_add_header_ex(
        b"Cache-Control: no-store, no-cache, must-revalidate\0" as *const u8
            as *const ::core::ffi::c_char,
        strlen(
            b"Cache-Control: no-store, no-cache, must-revalidate\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
        1 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int != 0,
    );
    sapi_add_header_ex(
        b"Pragma: no-cache\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"Pragma: no-cache\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int != 0,
    );
}
static mut php_session_cache_limiters: [php_session_cache_limiter_t; 5] = unsafe {
    [
        php_session_cache_limiter_t {
            name: b"public\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            func: Some(_php_cache_limiter_public as unsafe extern "C" fn() -> ()),
        },
        php_session_cache_limiter_t {
            name: b"private\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            func: Some(_php_cache_limiter_private as unsafe extern "C" fn() -> ()),
        },
        php_session_cache_limiter_t {
            name: b"private_no_expire\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            func: Some(
                _php_cache_limiter_private_no_expire as unsafe extern "C" fn() -> (),
            ),
        },
        php_session_cache_limiter_t {
            name: b"nocache\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            func: Some(_php_cache_limiter_nocache as unsafe extern "C" fn() -> ()),
        },
        php_session_cache_limiter_t {
            name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
            func: None,
        },
    ]
};
unsafe extern "C" fn php_session_cache_limiter() -> ::core::ffi::c_int {
    let mut lim: *const php_session_cache_limiter_t = ::core::ptr::null::<
        php_session_cache_limiter_t,
    >();
    if php_zend_type_core::value_is_zero((*ps_globals.cache_limiter).len) {
        return 0 as ::core::ffi::c_int;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        != php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent) {
        php_session_abort();
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session cache limiter cannot be sent after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return -(2 as ::core::ffi::c_int);
    }
    lim = &raw const php_session_cache_limiters as *const php_session_cache_limiter_t;
    while php_zend_type_core::ptr_is_present((*lim).name.is_null()) {
        if strcasecmp(
            (*lim).name,
            &raw mut (*ps_globals.cache_limiter).val as *mut ::core::ffi::c_char,
        ) == 0
        {
            (*lim).func.expect("non-null function pointer")();
            return 0 as ::core::ffi::c_int;
        }
        lim = lim.offset(1);
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn php_session_remove_cookie() {
    let mut session_cookie: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut session_cookie_len: size_t = 0;
    let mut header_line: sapi_header_line = sapi_header_line {
        line: ::core::ptr::null::<::core::ffi::c_char>(),
        line_len: 0,
        c2rust_unnamed: C2RustUnnamed_16 {
            response_code: 0,
        },
    };
    session_cookie_len = zend_spprintf(
        &raw mut session_cookie,
        0 as size_t,
        b"Set-Cookie: %s=\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*ps_globals.session_name).val as *mut ::core::ffi::c_char,
    );
    header_line.line = session_cookie;
    header_line.line_len = session_cookie_len;
    header_line.c2rust_unnamed.header_len = (::core::mem::size_of::<
        [::core::ffi::c_char; 11],
    >() as usize)
        .wrapping_sub(1 as usize) as size_t;
    sapi_header_op(
        SAPI_HEADER_DELETE_PREFIX,
        &raw mut header_line as *mut ::core::ffi::c_void,
    );
    _efree(session_cookie as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn php_session_send_cookie() -> zend_result {
    let mut ncookie: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut date_fmt: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut e_id: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent) {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session cookie cannot be sent after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    if (php_zend_type_core::value_is_nonzero(ps_globals.cookie_partitioned as ::core::ffi::c_int)
        && !ps_globals.cookie_secure) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Partitioned session cookie cannot be used without also configuring it as secure\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    e_id = php_url_encode(
        &raw mut (*ps_globals.id).val as *mut ::core::ffi::c_char,
        (*ps_globals.id).len,
    );
    smart_str_appends(
        &raw mut ncookie,
        b"Set-Cookie: \0" as *const u8 as *const ::core::ffi::c_char,
    );
    smart_str_append(&raw mut ncookie, ps_globals.session_name);
    smart_str_appendc(&raw mut ncookie, '=' as i32 as ::core::ffi::c_char);
    smart_str_append(&raw mut ncookie, e_id);
    zend_string_release_ex(e_id as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    if php_zend_type_core::value_is_positive(ps_globals.cookie_lifetime) {
        let mut tv: timeval = timeval { tv_sec: 0, tv_usec: 0 };
        let mut t: time_t = 0;
        gettimeofday(&raw mut tv, NULL_1);
        t = (tv.tv_sec as zend_long + ps_globals.cookie_lifetime) as time_t;
        if php_zend_type_core::value_is_positive(t) {
            date_fmt = php_format_date(
                b"D, d M Y H:i:s \\G\\M\\T\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
                    .wrapping_sub(1 as size_t),
                t,
                false_0 != 0,
            );
            smart_str_appends(&raw mut ncookie, COOKIE_EXPIRES.as_ptr());
            smart_str_append(&raw mut ncookie, date_fmt);
            zend_string_release_ex(
                date_fmt as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            smart_str_appends(&raw mut ncookie, COOKIE_MAX_AGE.as_ptr());
            smart_str_append_long(&raw mut ncookie, ps_globals.cookie_lifetime);
        }
    }
    if php_zend_type_core::value_is_nonzero((*ps_globals.cookie_path).len) {
        smart_str_appends(&raw mut ncookie, COOKIE_PATH.as_ptr());
        smart_str_append(&raw mut ncookie, ps_globals.cookie_path);
    }
    if php_zend_type_core::value_is_nonzero((*ps_globals.cookie_domain).len) {
        smart_str_appends(&raw mut ncookie, COOKIE_DOMAIN.as_ptr());
        smart_str_append(&raw mut ncookie, ps_globals.cookie_domain);
    }
    if ps_globals.cookie_secure {
        smart_str_appends(&raw mut ncookie, COOKIE_SECURE.as_ptr());
    }
    if ps_globals.cookie_partitioned {
        smart_str_appends(&raw mut ncookie, COOKIE_PARTITIONED.as_ptr());
    }
    if ps_globals.cookie_httponly {
        smart_str_appends(&raw mut ncookie, COOKIE_HTTPONLY.as_ptr());
    }
    if php_zend_type_core::value_is_nonzero((*ps_globals.cookie_samesite).len) {
        smart_str_appends(&raw mut ncookie, COOKIE_SAMESITE.as_ptr());
        smart_str_append(&raw mut ncookie, ps_globals.cookie_samesite);
    }
    smart_str_0(&raw mut ncookie);
    php_session_remove_cookie();
    let mut result: zend_result = sapi_add_header_ex(
        _estrndup(
            &raw mut (*ncookie.s).val as *mut ::core::ffi::c_char,
            (*ncookie.s).len,
        ),
        (*ncookie.s).len,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int != 0,
    ) as zend_result;
    smart_str_free(&raw mut ncookie);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn _php_find_ps_module(
    mut name: *const ::core::ffi::c_char,
) -> *const ps_module {
    let mut found_module: *const ps_module = ::core::ptr::null::<ps_module>();
    let mut current_module: *mut *const ps_module = ::core::ptr::null_mut::<
        *const ps_module,
    >();
    let mut module_index: ::core::ffi::c_int = 0;
    module_index = 0 as ::core::ffi::c_int;
    current_module = &raw mut ps_modules as *mut *const ps_module;
    while module_index < MAX_MODULES {
        if php_zend_type_core::ptr_is_present((*current_module).is_null())
            && strcasecmp(name, (**current_module).s_name) == 0
        {
            found_module = *current_module;
            break;
        } else {
            module_index += 1;
            current_module = current_module.offset(1);
        }
    }
    return found_module;
}
#[no_mangle]
pub unsafe extern "C" fn _php_find_ps_serializer(
    mut name: *const ::core::ffi::c_char,
) -> *const ps_serializer {
    let mut found_serializer: *const ps_serializer = ::core::ptr::null::<
        ps_serializer,
    >();
    let mut current_serializer: *const ps_serializer = ::core::ptr::null::<
        ps_serializer,
    >();
    current_serializer = &raw mut ps_serializers as *mut ps_serializer;
    while php_zend_type_core::ptr_is_present((*current_serializer).name.is_null()) {
        if strcasecmp(name, (*current_serializer).name) == 0 {
            found_serializer = current_serializer;
            break;
        } else {
            current_serializer = current_serializer.offset(1);
        }
    }
    return found_serializer;
}
unsafe extern "C" fn should_invalidate_session_for_external_referer() -> bool {
    let mut referer_data: *mut zval = ::core::ptr::null_mut::<zval>();
    if php_zend_type_core::ptr_is_absent(ps_globals.id.is_null())
        || *ps_globals.extern_referer_chk.offset(0 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int == '\0' as i32
    {
        return false_0 != 0;
    }
    if zval_get_type(
        (&raw mut core_globals.http_globals as *mut zval)
            .offset(3 as ::core::ffi::c_int as isize) as *mut zval,
    ) as ::core::ffi::c_int == IS_UNDEF
    {
        return false_0 != 0;
    }
    referer_data = zend_hash_str_find(
        core_globals.http_globals[3 as ::core::ffi::c_int as usize].value.arr,
        b"HTTP_REFERER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_absent(referer_data.is_null())
        || zval_get_type(referer_data) as ::core::ffi::c_int != IS_STRING
        || (*(*referer_data).value.str_0).len == 0 as size_t
    {
        return false_0 != 0;
    }
    return strstr(
            &raw mut (*(*referer_data).value.str_0).val as *mut ::core::ffi::c_char,
            ps_globals.extern_referer_chk,
        )
        .is_null();
}
unsafe extern "C" fn try_find_session_id_in_global(
    mut global_name: *const ::core::ffi::c_char,
    mut global_name_len: size_t,
) {
    let mut global_data: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut potential_session_id: *mut zval = ::core::ptr::null_mut::<zval>();
    if php_zend_type_core::ptr_is_present(ps_globals.id.is_null()) {
        return;
    }
    global_data = zend_hash_str_find(
        &raw mut executor_globals.symbol_table,
        global_name,
        global_name_len,
    ) as *mut zval;
    if php_zend_type_core::ptr_is_absent(global_data.is_null()) {
        return;
    }
    if (zval_get_type(global_data) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        global_data = &raw mut (*(*global_data).value.ref_0).val as *mut zval;
    }
    if zval_get_type(global_data) as ::core::ffi::c_int != IS_ARRAY {
        return;
    }
    potential_session_id = zend_hash_find(
        (*global_data).value.arr,
        ps_globals.session_name as *mut zend_string,
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(potential_session_id.is_null()) {
        proposed_session_id_to_session_id(potential_session_id);
    }
}
unsafe extern "C" fn php_can_change_session_setting(
    mut setting_name: *const ::core::ffi::c_char,
    mut check_cookies: bool,
) -> bool {
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut error_msg: [::core::ffi::c_char; 256] = [0; 256];
        ap_php_snprintf(
            &raw mut error_msg as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
            b"Session %s cannot be changed when a session is active\0" as *const u8
                as *const ::core::ffi::c_char,
            setting_name,
        );
        php_session_session_already_started_error(
            E_WARNING,
            &raw mut error_msg as *mut ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    if php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent as ::core::ffi::c_int)
        && (!check_cookies || php_zend_type_core::value_is_nonzero(ps_globals.use_cookies as ::core::ffi::c_int))
    {
        let mut error_msg_0: [::core::ffi::c_char; 256] = [0; 256];
        ap_php_snprintf(
            &raw mut error_msg_0 as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
            b"Session %s cannot be changed after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
            setting_name,
        );
        php_session_headers_already_sent_error(
            E_WARNING,
            &raw mut error_msg_0 as *mut ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn try_find_session_id_in_cookies() {
    let mut cookie_data: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut potential_session_id: *mut zval = ::core::ptr::null_mut::<zval>();
    if !ps_globals.use_cookies || php_zend_type_core::ptr_is_present(ps_globals.id.is_null()) {
        return;
    }
    cookie_data = zend_hash_str_find(
        &raw mut executor_globals.symbol_table,
        b"_COOKIE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_absent(cookie_data.is_null()) {
        return;
    }
    if (zval_get_type(cookie_data) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        cookie_data = &raw mut (*(*cookie_data).value.ref_0).val as *mut zval;
    }
    if zval_get_type(cookie_data) as ::core::ffi::c_int != IS_ARRAY {
        return;
    }
    potential_session_id = zend_hash_find(
        (*cookie_data).value.arr,
        ps_globals.session_name as *mut zend_string,
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(potential_session_id.is_null()) {
        proposed_session_id_to_session_id(potential_session_id);
        ps_globals.send_cookie = 0 as ::core::ffi::c_int != 0;
        ps_globals.define_sid = 0 as ::core::ffi::c_int != 0;
    }
}
unsafe extern "C" fn proposed_session_id_to_session_id(
    mut proposed_session_id: *mut zval,
) {
    if (zval_get_type(proposed_session_id) as ::core::ffi::c_int
        == 10 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        proposed_session_id = &raw mut (*(*proposed_session_id).value.ref_0).val
            as *mut zval;
    }
    if zval_get_type(proposed_session_id) as ::core::ffi::c_int == IS_STRING {
        ps_globals.id = zend_string_copy(
            (*proposed_session_id).value.str_0 as *mut zend_string,
        ) as *mut zend_string;
        ps_globals.send_cookie = 0 as ::core::ffi::c_int != 0;
    } else {
        ps_globals.id = ::core::ptr::null_mut::<zend_string>();
        ps_globals.send_cookie = 1 as ::core::ffi::c_int != 0;
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_session_reset_id() -> zend_result {
    let mut module_number: ::core::ffi::c_int = ps_globals.module_number;
    let mut sid: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut potential_session_id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut apply_trans_sid: bool = false;
    if php_zend_type_core::ptr_is_absent(ps_globals.id.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Cannot set session ID - session ID is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    if php_zend_type_core::value_is_nonzero(ps_globals.use_cookies as ::core::ffi::c_int)
        && php_zend_type_core::value_is_nonzero(ps_globals.send_cookie as ::core::ffi::c_int)
    {
        let mut cookies_sent: zend_result = php_session_send_cookie();
        if (cookies_sent as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
        ps_globals.send_cookie = 0 as ::core::ffi::c_int != 0;
    }
    sid = zend_get_constant_str(
        b"SID\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    let mut new_sid_constant: *mut zend_constant = ::core::ptr::null_mut::<
        zend_constant,
    >();
    if ps_globals.define_sid {
        let mut var: smart_str = smart_str {
            s: ::core::ptr::null_mut::<zend_string>(),
            a: 0,
        };
        smart_str_append(&raw mut var, ps_globals.session_name);
        smart_str_appendc(&raw mut var, '=' as i32 as ::core::ffi::c_char);
        smart_str_append(&raw mut var, ps_globals.id);
        smart_str_0(&raw mut var);
        if php_zend_type_core::ptr_is_present(sid.is_null()) {
            zval_ptr_dtor(sid as *mut zval);
            let mut __z: *mut zval = sid;
            let mut __s: *mut zend_string = smart_str_extract(&raw mut var);
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
            {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        } else {
            new_sid_constant = zend_register_stringl_constant(
                b"SID\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
                &raw mut (*var.s).val as *mut ::core::ffi::c_char,
                (*var.s).len,
                (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int,
                module_number,
            );
            smart_str_free(&raw mut var);
        }
    } else if php_zend_type_core::ptr_is_present(sid.is_null()) {
        zval_ptr_dtor(sid as *mut zval);
        let mut __z_0: *mut zval = sid;
        let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        new_sid_constant = zend_register_stringl_constant(
            b"SID\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            0 as size_t,
            (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int,
            module_number,
        );
    }
    if php_zend_type_core::ptr_is_present(new_sid_constant.is_null()) {
        let mut deprecation_reason: *mut zend_string = zend_string_init(
            b"as GET/POST sessions were deprecated\0" as *const u8
                as *const ::core::ffi::c_char,
            strlen(
                b"as GET/POST sessions were deprecated\0" as *const u8
                    as *const ::core::ffi::c_char,
            ),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        let mut deprecation_attrib: *mut zend_attribute = zend_add_attribute(
            &raw mut (*new_sid_constant).attributes,
            *zend_known_strings
                .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
                as *mut zend_string,
            2 as uint32_t,
            0 as uint32_t,
            0 as uint32_t,
            0 as uint32_t,
        );
        let mut __z_1: *mut zval = &raw mut (*(&raw mut (*deprecation_attrib).args
            as *mut zend_attribute_arg)
            .offset(0 as ::core::ffi::c_int as isize))
            .value;
        let mut __s_1: *mut zend_string = *zend_known_strings
            .offset(ZEND_STR_8_DOT_4 as ::core::ffi::c_int as isize) as *mut zend_string;
        (*__z_1).value.str_0 = __s_1 as *mut zend_string;
        (*__z_1).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_1).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
        let ref mut fresh0 = (*(&raw mut (*deprecation_attrib).args
            as *mut zend_attribute_arg)
            .offset(0 as ::core::ffi::c_int as isize))
            .name;
        *fresh0 = *zend_known_strings
            .offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize) as *mut zend_string;
        let mut __z_2: *mut zval = &raw mut (*(&raw mut (*deprecation_attrib).args
            as *mut zend_attribute_arg)
            .offset(1 as ::core::ffi::c_int as isize))
            .value;
        let mut __s_2: *mut zend_string = deprecation_reason;
        (*__z_2).value.str_0 = __s_2 as *mut zend_string;
        (*__z_2).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_2).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
        let ref mut fresh1 = (*(&raw mut (*deprecation_attrib).args
            as *mut zend_attribute_arg)
            .offset(1 as ::core::ffi::c_int as isize))
            .name;
        *fresh1 = *zend_known_strings
            .offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize) as *mut zend_string;
    }
    apply_trans_sid = 0 as ::core::ffi::c_int != 0;
    if php_zend_type_core::value_is_nonzero(ps_globals.use_trans_sid as ::core::ffi::c_int)
        && !ps_globals.use_only_cookies
    {
        apply_trans_sid = 1 as ::core::ffi::c_int != 0;
        if php_zend_type_core::value_is_nonzero(ps_globals.use_cookies as ::core::ffi::c_int)
            && {
                data = zend_hash_str_find(
                    &raw mut executor_globals.symbol_table,
                    b"_COOKIE\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as *mut zval;
                php_zend_type_core::ptr_is_present(data.is_null())
            }
        {
            if (zval_get_type(data) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                data = &raw mut (*(*data).value.ref_0).val as *mut zval;
            }
            if zval_get_type(data) as ::core::ffi::c_int == IS_ARRAY
                && {
                    potential_session_id = zend_hash_find(
                        (*data).value.arr,
                        ps_globals.session_name as *mut zend_string,
                    ) as *mut zval;
                    php_zend_type_core::ptr_is_present(potential_session_id.is_null())
                }
            {
                if (zval_get_type(potential_session_id) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    potential_session_id = &raw mut (*(*potential_session_id)
                        .value
                        .ref_0)
                        .val as *mut zval;
                }
                apply_trans_sid = 0 as ::core::ffi::c_int != 0;
            }
        }
    }
    if apply_trans_sid {
        php_url_scanner_reset_session_var(ps_globals.session_name, true_0);
        php_url_scanner_add_session_var(
            &raw mut (*ps_globals.session_name).val as *mut ::core::ffi::c_char,
            (*ps_globals.session_name).len,
            &raw mut (*ps_globals.id).val as *mut ::core::ffi::c_char,
            (*ps_globals.id).len,
            true_0 != 0,
        );
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_session_start() -> zend_result {
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    match ps_globals.session_status as ::core::ffi::c_uint {
        2 => {
            php_session_session_already_started_error(
                E_NOTICE,
                b"Ignoring session_start() because a session has already been started\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return FAILURE;
        }
        0 => {
            value = zend_ini_string(
                b"session.save_handler\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                    .wrapping_sub(1 as size_t),
                false_0,
            );
            if php_zend_type_core::ptr_is_absent(ps_globals.mod_0.is_null()) && php_zend_type_core::ptr_is_present(value.is_null()) {
                ps_globals.mod_0 = _php_find_ps_module(value);
                if php_zend_type_core::ptr_is_absent(ps_globals.mod_0.is_null()) {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Cannot find session save handler \"%s\" - session startup failed\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        value,
                    );
                    return FAILURE;
                }
            }
            value = zend_ini_string(
                b"session.serialize_handler\0" as *const u8
                    as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                    .wrapping_sub(1 as size_t),
                false_0,
            );
            if php_zend_type_core::ptr_is_absent(ps_globals.serializer.is_null()) && php_zend_type_core::ptr_is_present(value.is_null()) {
                ps_globals.serializer = _php_find_ps_serializer(value)
                    as *const ps_serializer_struct;
                if php_zend_type_core::ptr_is_absent(ps_globals.serializer.is_null()) {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Cannot find session serialization handler \"%s\" - session startup failed\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        value,
                    );
                    return FAILURE;
                }
            }
            ps_globals.session_status = php_session_none;
        }
        1 | _ => {}
    }
    ps_globals.define_sid = !ps_globals.use_only_cookies;
    ps_globals.send_cookie = php_zend_type_core::value_is_nonzero(ps_globals.use_cookies as ::core::ffi::c_int)
        || php_zend_type_core::value_is_nonzero(ps_globals.use_only_cookies as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent(ps_globals.id.is_null()) {
        try_find_session_id_in_cookies();
        if !ps_globals.use_only_cookies {
            try_find_session_id_in_global(
                b"_GET\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            try_find_session_id_in_global(
                b"_POST\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            if should_invalidate_session_for_external_referer() {
                zend_string_release_ex(
                    ps_globals.id as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                ps_globals.id = ::core::ptr::null_mut::<zend_string>();
            }
        }
    }
    if php_zend_type_core::ptr_is_present(ps_globals.id.is_null())
        && !strpbrk(
                &raw mut (*ps_globals.id).val as *mut ::core::ffi::c_char,
                b"\r\n\t <>'\"\\\0" as *const u8 as *const ::core::ffi::c_char,
            )
            .is_null()
    {
        zend_string_release_ex(
            ps_globals.id as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
        ps_globals.id = ::core::ptr::null_mut::<zend_string>();
    }
    if php_session_initialize() as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        || php_session_cache_limiter() == -(2 as ::core::ffi::c_int)
    {
        ps_globals.session_status = php_session_none;
        if php_zend_type_core::ptr_is_present(ps_globals.id.is_null()) {
            zend_string_release_ex(
                ps_globals.id as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            ps_globals.id = ::core::ptr::null_mut::<zend_string>();
        }
        return FAILURE;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_session_flush(
    mut write: ::core::ffi::c_int,
) -> zend_result {
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_save_current_state(write);
        ps_globals.session_status = php_session_none;
        return SUCCESS;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn php_get_session_status() -> php_session_status {
    return ps_globals.session_status;
}
unsafe extern "C" fn php_session_abort() -> zend_result {
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_present(ps_globals.mod_data.is_null())
            || php_zend_type_core::value_is_nonzero(ps_globals.mod_user_implemented as ::core::ffi::c_int)
        {
            (*ps_globals.mod_0)
                .s_close
                .expect("non-null function pointer")(&raw mut ps_globals.mod_data);
        }
        ps_globals.session_status = php_session_none;
        return SUCCESS;
    }
    return FAILURE;
}
unsafe extern "C" fn php_session_reset() -> zend_result {
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_session_initialize() as ::core::ffi::c_int
            == SUCCESS as ::core::ffi::c_int
    {
        return SUCCESS;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn session_adapt_url(
    mut url: *const ::core::ffi::c_char,
    mut url_len: size_t,
    mut new_url: *mut *mut ::core::ffi::c_char,
    mut new_len: *mut size_t,
) {
    if php_zend_type_core::value_is_nonzero(ps_globals.use_trans_sid as ::core::ffi::c_int)
        && !ps_globals.use_only_cookies
        && ps_globals.session_status as ::core::ffi::c_uint
            == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        *new_url = php_url_scanner_adapt_single_url(
            url,
            url_len,
            &raw mut (*ps_globals.session_name).val as *mut ::core::ffi::c_char,
            &raw mut (*ps_globals.id).val as *mut ::core::ffi::c_char,
            new_len,
            true_0 != 0,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_set_cookie_params(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut current_block: u64;
    let mut options_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut lifetime_long: zend_long = 0;
    let mut lifetime: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut path: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut domain: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut samesite: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut secure: bool = 0 as ::core::ffi::c_int != 0;
    let mut secure_null: bool = 1 as ::core::ffi::c_int != 0;
    let mut httponly: bool = 0 as ::core::ffi::c_int != 0;
    let mut httponly_null: bool = 1 as ::core::ffi::c_int != 0;
    let mut partitioned: bool = false_0 != 0;
    let mut partitioned_null: bool = true_0 != 0;
    let mut ini_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut result: zend_result = SUCCESS;
    let mut found: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 5 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args as uint32_t;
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
    let mut current_block_158: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(
                _min_num_args as uint32_t,
                _max_num_args as uint32_t,
            );
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_158 = 12969817083969514432;
            } else {
                current_block_158 = 1109700713171191020;
            }
        } else {
            current_block_158 = 1109700713171191020;
        }
        match current_block_158 {
            12969817083969514432 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_array_ht_or_long(
                    _arg,
                    &raw mut options_ht,
                    &raw mut lifetime_long,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i as uint32_t,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_ARRAY_OR_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_ARRAY_OR_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_158 = 12969817083969514432;
                        } else {
                            current_block_158 = 12556861819962772176;
                        }
                    } else {
                        current_block_158 = 12556861819962772176;
                    }
                    match current_block_158 {
                        12969817083969514432 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut path,
                                1 as ::core::ffi::c_int != 0,
                                _i as uint32_t,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_158 = 12969817083969514432;
                                    } else {
                                        current_block_158 = 993425571616822999;
                                    }
                                } else {
                                    current_block_158 = 993425571616822999;
                                }
                                match current_block_158 {
                                    12969817083969514432 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_str(
                                            _arg,
                                            &raw mut domain,
                                            1 as ::core::ffi::c_int != 0,
                                            _i as uint32_t,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_STRING as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long != 0
                                                {
                                                    current_block_158 = 12969817083969514432;
                                                } else {
                                                    current_block_158 = 3575278370434307847;
                                                }
                                            } else {
                                                current_block_158 = 3575278370434307847;
                                            }
                                            match current_block_158 {
                                                12969817083969514432 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_bool(
                                                        _arg,
                                                        &raw mut secure,
                                                        &raw mut secure_null,
                                                        1 as ::core::ffi::c_int != 0,
                                                        _i as uint32_t,
                                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                    {
                                                        _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                                            Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                                                        } else {
                                                            Z_EXPECTED_BOOL as ::core::ffi::c_int
                                                        }) as zend_expected_type;
                                                        _error_code = ZPP_ERROR_WRONG_ARG;
                                                    } else {
                                                        _i = _i.wrapping_add(1);
                                                        if _optional {
                                                            if (_i > _num_args) as ::core::ffi::c_int
                                                                as ::core::ffi::c_long != 0
                                                            {
                                                                current_block_158 = 12969817083969514432;
                                                            } else {
                                                                current_block_158 = 12693738997172594219;
                                                            }
                                                        } else {
                                                            current_block_158 = 12693738997172594219;
                                                        }
                                                        match current_block_158 {
                                                            12969817083969514432 => {}
                                                            _ => {
                                                                _real_arg = _real_arg.offset(1);
                                                                _arg = _real_arg;
                                                                if !zend_parse_arg_bool(
                                                                    _arg,
                                                                    &raw mut httponly,
                                                                    &raw mut httponly_null,
                                                                    1 as ::core::ffi::c_int != 0,
                                                                    _i as uint32_t,
                                                                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                                {
                                                                    _expected_type = (if 1 as ::core::ffi::c_int != 0 {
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
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(
                _error_code,
                _i as uint32_t,
                _error,
                _expected_type,
                _arg,
            );
        }
        return;
    }
    if !ps_globals.use_cookies {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Session cookies cannot be used when session.use_cookies is disabled\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_session_already_started_error(
            E_WARNING,
            b"Session cookie parameters cannot be changed when a session is active\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent) {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session cookie parameters cannot be changed after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(options_ht.is_null()) {
        let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
        if php_zend_type_core::ptr_is_present(path.is_null()) {
            zend_argument_value_error(
                2 as uint32_t,
                b"must be null when argument #1 ($lifetime_or_options) is an array\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        if php_zend_type_core::ptr_is_present(domain.is_null()) {
            zend_argument_value_error(
                3 as uint32_t,
                b"must be null when argument #1 ($lifetime_or_options) is an array\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        if !secure_null {
            zend_argument_value_error(
                4 as uint32_t,
                b"must be null when argument #1 ($lifetime_or_options) is an array\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        if !httponly_null {
            zend_argument_value_error(
                5 as uint32_t,
                b"must be null when argument #1 ($lifetime_or_options) is an array\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        let mut __ht: *const HashTable = options_ht;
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
        let mut __z_4: *mut zval = ((*__ht).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        let mut _count: uint32_t = ((*__ht).nNumUsed as uint32_t).wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z_4;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z_4 = __z_4.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z_4 as *mut Bucket;
                __z_4 = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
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
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key = __key;
                value = _z;
                if php_zend_type_core::ptr_is_present(key.is_null()) {
                    if (zval_get_type(value) as ::core::ffi::c_int
                        == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        value = &raw mut (*(*value).value.ref_0).val as *mut zval;
                    }
                    if (*key).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*key).val as *mut ::core::ffi::c_char,
                            (*key).len,
                            b"lifetime\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 9]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                    {
                        lifetime = zval_get_string(value as *mut zval);
                        found += 1;
                    } else if (*key).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*key).val as *mut ::core::ffi::c_char,
                            (*key).len,
                            b"path\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                    {
                        path = zval_get_string(value as *mut zval);
                        found += 1;
                    } else if (*key).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*key).val as *mut ::core::ffi::c_char,
                            (*key).len,
                            b"domain\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 7]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                    {
                        domain = zval_get_string(value as *mut zval);
                        found += 1;
                    } else if (*key).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*key).val as *mut ::core::ffi::c_char,
                            (*key).len,
                            b"secure\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 7]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                    {
                        secure = zend_is_true(value);
                        secure_null = 0 as ::core::ffi::c_int != 0;
                        found += 1;
                    } else if (*key).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*key).val as *mut ::core::ffi::c_char,
                            (*key).len,
                            b"partitioned\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                    {
                        partitioned = zend_is_true(value);
                        partitioned_null = 0 as ::core::ffi::c_int != 0;
                        found += 1;
                    } else if (*key).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*key).val as *mut ::core::ffi::c_char,
                            (*key).len,
                            b"httponly\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 9]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                    {
                        httponly = zend_is_true(value);
                        httponly_null = 0 as ::core::ffi::c_int != 0;
                        found += 1;
                    } else if (*key).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*key).val as *mut ::core::ffi::c_char,
                            (*key).len,
                            b"samesite\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 9]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                    {
                        samesite = zval_get_string(value as *mut zval);
                        found += 1;
                    } else {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Argument #1 ($lifetime_or_options) contains an unrecognized key \"%s\"\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut (*key).val as *mut ::core::ffi::c_char,
                        );
                    }
                } else {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Argument #1 ($lifetime_or_options) cannot contain numeric keys\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            _count = _count.wrapping_sub(1);
        }
        if found == 0 as ::core::ffi::c_int {
            zend_argument_value_error(
                1 as uint32_t,
                b"must contain at least 1 valid key\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    } else {
        lifetime = zend_long_to_str(lifetime_long);
    }
    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
        if php_zend_type_core::ptr_is_present(lifetime.is_null()) {
            ini_name = zend_string_init(
                b"session.cookie_lifetime\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(
                    b"session.cookie_lifetime\0" as *const u8
                        as *const ::core::ffi::c_char,
                ),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            result = zend_alter_ini_entry(
                ini_name,
                lifetime,
                PHP_INI_USER,
                PHP_INI_STAGE_RUNTIME,
            );
            zend_string_release_ex(
                ini_name as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            if result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                current_block = 8020537724485208635;
            } else {
                current_block = 8483315232868171348;
            }
        } else {
            current_block = 8483315232868171348;
        }
        match current_block {
            8020537724485208635 => {}
            _ => {
                if php_zend_type_core::ptr_is_present(path.is_null()) {
                    ini_name = zend_string_init(
                        b"session.cookie_path\0" as *const u8
                            as *const ::core::ffi::c_char,
                        strlen(
                            b"session.cookie_path\0" as *const u8
                                as *const ::core::ffi::c_char,
                        ),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    result = zend_alter_ini_entry(
                        ini_name,
                        path,
                        PHP_INI_USER,
                        PHP_INI_STAGE_RUNTIME,
                    );
                    zend_string_release_ex(
                        ini_name as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    if result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        current_block = 8020537724485208635;
                    } else {
                        current_block = 13543149951580262689;
                    }
                } else {
                    current_block = 13543149951580262689;
                }
                match current_block {
                    8020537724485208635 => {}
                    _ => {
                        if php_zend_type_core::ptr_is_present(domain.is_null()) {
                            ini_name = zend_string_init(
                                b"session.cookie_domain\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                strlen(
                                    b"session.cookie_domain\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                ),
                                0 as ::core::ffi::c_int != 0,
                            ) as *mut zend_string;
                            result = zend_alter_ini_entry(
                                ini_name,
                                domain,
                                PHP_INI_USER,
                                PHP_INI_STAGE_RUNTIME,
                            );
                            zend_string_release_ex(
                                ini_name as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                            if result as ::core::ffi::c_int
                                == FAILURE as ::core::ffi::c_int
                            {
                                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                                current_block = 8020537724485208635;
                            } else {
                                current_block = 15434657057478145664;
                            }
                        } else {
                            current_block = 15434657057478145664;
                        }
                        match current_block {
                            8020537724485208635 => {}
                            _ => {
                                if !secure_null {
                                    ini_name = zend_string_init(
                                        b"session.cookie_secure\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        strlen(
                                            b"session.cookie_secure\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        ),
                                        0 as ::core::ffi::c_int != 0,
                                    ) as *mut zend_string;
                                    result = zend_alter_ini_entry_chars(
                                        ini_name,
                                        if php_zend_type_core::value_is_nonzero(secure as ::core::ffi::c_int) {
                                            b"1\0" as *const u8 as *const ::core::ffi::c_char
                                        } else {
                                            b"0\0" as *const u8 as *const ::core::ffi::c_char
                                        },
                                        1 as size_t,
                                        PHP_INI_USER,
                                        PHP_INI_STAGE_RUNTIME,
                                    );
                                    zend_string_release_ex(
                                        ini_name as *mut zend_string,
                                        0 as ::core::ffi::c_int != 0,
                                    );
                                    if result as ::core::ffi::c_int
                                        == FAILURE as ::core::ffi::c_int
                                    {
                                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                                        current_block = 8020537724485208635;
                                    } else {
                                        current_block = 8825331184208681547;
                                    }
                                } else {
                                    current_block = 8825331184208681547;
                                }
                                match current_block {
                                    8020537724485208635 => {}
                                    _ => {
                                        if !partitioned_null {
                                            ini_name = zend_string_init(
                                                b"session.cookie_partitioned\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                strlen(
                                                    b"session.cookie_partitioned\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                ),
                                                0 as ::core::ffi::c_int != 0,
                                            ) as *mut zend_string;
                                            result = zend_alter_ini_entry_chars(
                                                ini_name,
                                                if php_zend_type_core::value_is_nonzero(partitioned as ::core::ffi::c_int) {
                                                    b"1\0" as *const u8 as *const ::core::ffi::c_char
                                                } else {
                                                    b"0\0" as *const u8 as *const ::core::ffi::c_char
                                                },
                                                1 as size_t,
                                                PHP_INI_USER,
                                                PHP_INI_STAGE_RUNTIME,
                                            );
                                            zend_string_release_ex(
                                                ini_name as *mut zend_string,
                                                0 as ::core::ffi::c_int != 0,
                                            );
                                            if result as ::core::ffi::c_int
                                                == FAILURE as ::core::ffi::c_int
                                            {
                                                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                                                current_block = 8020537724485208635;
                                            } else {
                                                current_block = 6341332686669895749;
                                            }
                                        } else {
                                            current_block = 6341332686669895749;
                                        }
                                        match current_block {
                                            8020537724485208635 => {}
                                            _ => {
                                                if !httponly_null {
                                                    ini_name = zend_string_init(
                                                        b"session.cookie_httponly\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        strlen(
                                                            b"session.cookie_httponly\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        ),
                                                        0 as ::core::ffi::c_int != 0,
                                                    ) as *mut zend_string;
                                                    result = zend_alter_ini_entry_chars(
                                                        ini_name,
                                                        if php_zend_type_core::value_is_nonzero(httponly as ::core::ffi::c_int) {
                                                            b"1\0" as *const u8 as *const ::core::ffi::c_char
                                                        } else {
                                                            b"0\0" as *const u8 as *const ::core::ffi::c_char
                                                        },
                                                        1 as size_t,
                                                        PHP_INI_USER,
                                                        PHP_INI_STAGE_RUNTIME,
                                                    );
                                                    zend_string_release_ex(
                                                        ini_name as *mut zend_string,
                                                        0 as ::core::ffi::c_int != 0,
                                                    );
                                                    if result as ::core::ffi::c_int
                                                        == FAILURE as ::core::ffi::c_int
                                                    {
                                                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                                                        current_block = 8020537724485208635;
                                                    } else {
                                                        current_block = 708625309824426085;
                                                    }
                                                } else {
                                                    current_block = 708625309824426085;
                                                }
                                                match current_block {
                                                    8020537724485208635 => {}
                                                    _ => {
                                                        if php_zend_type_core::ptr_is_present(samesite.is_null()) {
                                                            ini_name = zend_string_init(
                                                                b"session.cookie_samesite\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                strlen(
                                                                    b"session.cookie_samesite\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                ),
                                                                0 as ::core::ffi::c_int != 0,
                                                            ) as *mut zend_string;
                                                            result = zend_alter_ini_entry(
                                                                ini_name,
                                                                samesite,
                                                                PHP_INI_USER,
                                                                PHP_INI_STAGE_RUNTIME,
                                                            );
                                                            zend_string_release_ex(
                                                                ini_name as *mut zend_string,
                                                                0 as ::core::ffi::c_int != 0,
                                                            );
                                                            if result as ::core::ffi::c_int
                                                                == FAILURE as ::core::ffi::c_int
                                                            {
                                                                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                                                                current_block = 8020537724485208635;
                                                            } else {
                                                                current_block = 4581448260500745185;
                                                            }
                                                        } else {
                                                            current_block = 4581448260500745185;
                                                        }
                                                        match current_block {
                                                            8020537724485208635 => {}
                                                            _ => {
                                                                (*return_value).u1.type_info = IS_TRUE as uint32_t;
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
    if php_zend_type_core::ptr_is_present(lifetime.is_null()) {
        zend_string_release(lifetime as *mut zend_string);
    }
    if found > 0 as ::core::ffi::c_int {
        if php_zend_type_core::ptr_is_present(path.is_null()) {
            zend_string_release(path as *mut zend_string);
        }
        if php_zend_type_core::ptr_is_present(domain.is_null()) {
            zend_string_release(domain as *mut zend_string);
        }
        if php_zend_type_core::ptr_is_present(samesite.is_null()) {
            zend_string_release(samesite as *mut zend_string);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_get_cookie_params(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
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
    add_assoc_long(
        return_value,
        b"lifetime\0" as *const u8 as *const ::core::ffi::c_char,
        ps_globals.cookie_lifetime,
    );
    add_assoc_str(
        return_value,
        b"path\0" as *const u8 as *const ::core::ffi::c_char,
        zend_string_dup(ps_globals.cookie_path as *mut zend_string, false_0 != 0)
            as *mut zend_string,
    );
    add_assoc_str(
        return_value,
        b"domain\0" as *const u8 as *const ::core::ffi::c_char,
        zend_string_dup(ps_globals.cookie_domain as *mut zend_string, false_0 != 0)
            as *mut zend_string,
    );
    add_assoc_bool(
        return_value,
        b"secure\0" as *const u8 as *const ::core::ffi::c_char,
        ps_globals.cookie_secure,
    );
    add_assoc_bool(
        return_value,
        b"partitioned\0" as *const u8 as *const ::core::ffi::c_char,
        ps_globals.cookie_partitioned,
    );
    add_assoc_bool(
        return_value,
        b"httponly\0" as *const u8 as *const ::core::ffi::c_char,
        ps_globals.cookie_httponly,
    );
    add_assoc_str(
        return_value,
        b"samesite\0" as *const u8 as *const ::core::ffi::c_char,
        zend_string_dup(ps_globals.cookie_samesite as *mut zend_string, false_0 != 0)
            as *mut zend_string,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_name(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|P!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(name.is_null())
        && !php_can_change_session_setting(
            b"name\0" as *const u8 as *const ::core::ffi::c_char,
            false_0 != 0,
        )
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        &raw mut (*ps_globals.session_name).val as *mut ::core::ffi::c_char,
        (*ps_globals.session_name).len,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    if php_zend_type_core::ptr_is_present(name.is_null()) {
        let mut ini_name: *mut zend_string = zend_string_init(
            b"session.name\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"session.name\0" as *const u8 as *const ::core::ffi::c_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        zend_alter_ini_entry(ini_name, name, PHP_INI_USER, PHP_INI_STAGE_RUNTIME);
        zend_string_release_ex(
            ini_name as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_module_name(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ini_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|S!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(name.is_null())
        && !php_can_change_session_setting(
            b"save handler module\0" as *const u8 as *const ::core::ffi::c_char,
            false_0 != 0,
        )
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(ps_globals.mod_0.is_null()) && php_zend_type_core::ptr_is_present((*ps_globals.mod_0).s_name.is_null()) {
        let mut _s: *const ::core::ffi::c_char = (*ps_globals.mod_0).s_name;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        let mut __z_0: *mut zval = return_value;
        let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    }
    if php_zend_type_core::ptr_is_present(name.is_null()) {
        if (*name).len
            == (**zend_known_strings
                .offset(ZEND_STR_USER as ::core::ffi::c_int as isize))
                .len
            && zend_binary_strcasecmp(
                &raw mut (*name).val as *mut ::core::ffi::c_char,
                (*name).len,
                &raw mut (**zend_known_strings
                    .offset(ZEND_STR_USER as ::core::ffi::c_int as isize))
                    .val as *mut ::core::ffi::c_char,
                (**zend_known_strings
                    .offset(ZEND_STR_USER as ::core::ffi::c_int as isize))
                    .len,
            ) == 0
        {
            zend_argument_value_error(
                1 as uint32_t,
                b"cannot be \"user\"\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        if _php_find_ps_module(&raw mut (*name).val as *mut ::core::ffi::c_char)
            .is_null()
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Session handler module \"%s\" cannot be found\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*name).val as *mut ::core::ffi::c_char,
            );
            zval_ptr_dtor_str(return_value as *mut zval);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        if php_zend_type_core::ptr_is_present(ps_globals.mod_data.is_null())
            || php_zend_type_core::value_is_nonzero(ps_globals.mod_user_implemented as ::core::ffi::c_int)
        {
            (*ps_globals.mod_0)
                .s_close
                .expect("non-null function pointer")(&raw mut ps_globals.mod_data);
        }
        ps_globals.mod_data = NULL_1;
        ini_name = zend_string_init(
            b"session.save_handler\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"session.save_handler\0" as *const u8 as *const ::core::ffi::c_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        zend_alter_ini_entry(ini_name, name, PHP_INI_USER, PHP_INI_STAGE_RUNTIME);
        zend_string_release_ex(
            ini_name as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
}
unsafe extern "C" fn can_session_handler_be_changed() -> bool {
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_session_already_started_error(
            E_WARNING,
            b"Session save handler cannot be changed when a session is active\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    if php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent) {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session save handler cannot be changed after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn set_user_save_handler_ini() {
    let mut ini_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ini_val: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    ini_name = zend_string_init(
        b"session.save_handler\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"session.save_handler\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ini_val = *zend_known_strings.offset(ZEND_STR_USER as ::core::ffi::c_int as isize)
        as *mut zend_string;
    ps_globals.set_handler = 1 as ::core::ffi::c_int != 0;
    zend_alter_ini_entry(ini_name, ini_val, PHP_INI_USER, PHP_INI_STAGE_RUNTIME);
    ps_globals.set_handler = 0 as ::core::ffi::c_int != 0;
    zend_string_release_ex(ini_val as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    zend_string_release_ex(ini_name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_set_save_handler(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (*execute_data).This.u2.num_args <= 2 as uint32_t {
        let mut obj: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut register_shutdown: bool = 1 as ::core::ffi::c_int != 0;
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"O|b\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut obj,
            php_session_iface_entry,
            &raw mut register_shutdown,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        if !can_session_handler_be_changed() {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        if php_zend_type_core::ptr_is_present(ps_globals.mod_user_class_name.is_null()) {
            zend_string_release(ps_globals.mod_user_class_name as *mut zend_string);
        }
        ps_globals.mod_user_class_name = zend_string_copy(
            (*(*(*obj).value.obj).ce).name as *mut zend_string,
        ) as *mut zend_string;
        if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_open)
            as ::core::ffi::c_int == IS_UNDEF)
        {
            zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_open);
        }
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 2 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(2 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(2 as uint32_t) as *mut zend_array
        };
        let mut __z: *mut zval = &raw mut ps_globals.mod_user_names.ps_open;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        zval_addref_p(obj as *mut zval);
        add_next_index_zval(&raw mut ps_globals.mod_user_names.ps_open, obj);
        add_next_index_str(
            &raw mut ps_globals.mod_user_names.ps_open,
            zend_string_init(
                b"open\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"open\0" as *const u8 as *const ::core::ffi::c_char),
                false_0 != 0,
            ) as *mut zend_string,
        );
        if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_close)
            as ::core::ffi::c_int == IS_UNDEF)
        {
            zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_close);
        }
        let mut __arr_0: *mut zend_array = if 0 != 0 {
            if 2 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(2 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(2 as uint32_t) as *mut zend_array
        };
        let mut __z_0: *mut zval = &raw mut ps_globals.mod_user_names.ps_close;
        (*__z_0).value.arr = __arr_0 as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
        zval_addref_p(obj as *mut zval);
        add_next_index_zval(&raw mut ps_globals.mod_user_names.ps_close, obj);
        add_next_index_str(
            &raw mut ps_globals.mod_user_names.ps_close,
            zend_string_init(
                b"close\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"close\0" as *const u8 as *const ::core::ffi::c_char),
                false_0 != 0,
            ) as *mut zend_string,
        );
        if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_read)
            as ::core::ffi::c_int == IS_UNDEF)
        {
            zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_read);
        }
        let mut __arr_1: *mut zend_array = if 0 != 0 {
            if 2 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(2 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(2 as uint32_t) as *mut zend_array
        };
        let mut __z_1: *mut zval = &raw mut ps_globals.mod_user_names.ps_read;
        (*__z_1).value.arr = __arr_1 as *mut zend_array;
        (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
        zval_addref_p(obj as *mut zval);
        add_next_index_zval(&raw mut ps_globals.mod_user_names.ps_read, obj);
        add_next_index_str(
            &raw mut ps_globals.mod_user_names.ps_read,
            zend_string_init(
                b"read\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"read\0" as *const u8 as *const ::core::ffi::c_char),
                false_0 != 0,
            ) as *mut zend_string,
        );
        if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_write)
            as ::core::ffi::c_int == IS_UNDEF)
        {
            zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_write);
        }
        let mut __arr_2: *mut zend_array = if 0 != 0 {
            if 2 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(2 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(2 as uint32_t) as *mut zend_array
        };
        let mut __z_2: *mut zval = &raw mut ps_globals.mod_user_names.ps_write;
        (*__z_2).value.arr = __arr_2 as *mut zend_array;
        (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
        zval_addref_p(obj as *mut zval);
        add_next_index_zval(&raw mut ps_globals.mod_user_names.ps_write, obj);
        add_next_index_str(
            &raw mut ps_globals.mod_user_names.ps_write,
            zend_string_init(
                b"write\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"write\0" as *const u8 as *const ::core::ffi::c_char),
                false_0 != 0,
            ) as *mut zend_string,
        );
        if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_destroy)
            as ::core::ffi::c_int == IS_UNDEF)
        {
            zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_destroy);
        }
        let mut __arr_3: *mut zend_array = if 0 != 0 {
            if 2 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(2 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(2 as uint32_t) as *mut zend_array
        };
        let mut __z_3: *mut zval = &raw mut ps_globals.mod_user_names.ps_destroy;
        (*__z_3).value.arr = __arr_3 as *mut zend_array;
        (*__z_3).u1.type_info = IS_ARRAY_EX as uint32_t;
        zval_addref_p(obj as *mut zval);
        add_next_index_zval(&raw mut ps_globals.mod_user_names.ps_destroy, obj);
        add_next_index_str(
            &raw mut ps_globals.mod_user_names.ps_destroy,
            zend_string_init(
                b"destroy\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"destroy\0" as *const u8 as *const ::core::ffi::c_char),
                false_0 != 0,
            ) as *mut zend_string,
        );
        if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_gc)
            as ::core::ffi::c_int == IS_UNDEF)
        {
            zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_gc);
        }
        let mut __arr_4: *mut zend_array = if 0 != 0 {
            if 2 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(2 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(2 as uint32_t) as *mut zend_array
        };
        let mut __z_4: *mut zval = &raw mut ps_globals.mod_user_names.ps_gc;
        (*__z_4).value.arr = __arr_4 as *mut zend_array;
        (*__z_4).u1.type_info = IS_ARRAY_EX as uint32_t;
        zval_addref_p(obj as *mut zval);
        add_next_index_zval(&raw mut ps_globals.mod_user_names.ps_gc, obj);
        add_next_index_str(
            &raw mut ps_globals.mod_user_names.ps_gc,
            zend_string_init(
                b"gc\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"gc\0" as *const u8 as *const ::core::ffi::c_char),
                false_0 != 0,
            ) as *mut zend_string,
        );
        let mut object_methods: *mut HashTable = &raw mut (*(*(*obj).value.obj).ce)
            .function_table;
        if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_create_sid)
            as ::core::ffi::c_int == IS_UNDEF)
        {
            zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_create_sid);
            ps_globals.mod_user_names.ps_create_sid.u1.type_info = IS_UNDEF as uint32_t;
        }
        let mut create_sid_name: *mut zend_string = zend_string_init(
            b"create_sid\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"create_sid\0" as *const u8 as *const ::core::ffi::c_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        if instanceof_function((*(*obj).value.obj).ce, php_session_id_iface_entry) {
            let mut __arr_5: *mut zend_array = if 0 != 0 {
                if 2 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(2 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(2 as uint32_t) as *mut zend_array
            };
            let mut __z_5: *mut zval = &raw mut ps_globals.mod_user_names.ps_create_sid;
            (*__z_5).value.arr = __arr_5 as *mut zend_array;
            (*__z_5).u1.type_info = IS_ARRAY_EX as uint32_t;
            zval_addref_p(obj as *mut zval);
            add_next_index_zval(&raw mut ps_globals.mod_user_names.ps_create_sid, obj);
            add_next_index_str(
                &raw mut ps_globals.mod_user_names.ps_create_sid,
                zend_string_copy(create_sid_name as *mut zend_string) as *mut zend_string,
            );
        } else if !zend_hash_find_ptr(
                object_methods,
                create_sid_name as *mut zend_string,
            )
            .is_null()
        {
            let mut __arr_6: *mut zend_array = if 0 != 0 {
                if 2 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(2 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(2 as uint32_t) as *mut zend_array
            };
            let mut __z_6: *mut zval = &raw mut ps_globals.mod_user_names.ps_create_sid;
            (*__z_6).value.arr = __arr_6 as *mut zend_array;
            (*__z_6).u1.type_info = IS_ARRAY_EX as uint32_t;
            zval_addref_p(obj as *mut zval);
            add_next_index_zval(&raw mut ps_globals.mod_user_names.ps_create_sid, obj);
            add_next_index_str(
                &raw mut ps_globals.mod_user_names.ps_create_sid,
                zend_string_copy(create_sid_name as *mut zend_string) as *mut zend_string,
            );
        }
        zend_string_release_ex(create_sid_name as *mut zend_string, false_0 != 0);
        if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_validate_sid)
            as ::core::ffi::c_int == IS_UNDEF)
        {
            zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_validate_sid);
            ps_globals.mod_user_names.ps_validate_sid.u1.type_info = IS_UNDEF
                as uint32_t;
        }
        if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_update_timestamp)
            as ::core::ffi::c_int == IS_UNDEF)
        {
            zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_update_timestamp);
            ps_globals.mod_user_names.ps_update_timestamp.u1.type_info = IS_UNDEF
                as uint32_t;
        }
        let mut validate_sid_name: *mut zend_string = zend_string_init(
            b"validateid\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"validateid\0" as *const u8 as *const ::core::ffi::c_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        let mut update_timestamp_name: *mut zend_string = zend_string_init(
            b"updatetimestamp\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"updatetimestamp\0" as *const u8 as *const ::core::ffi::c_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        if instanceof_function(
            (*(*obj).value.obj).ce,
            php_session_update_timestamp_iface_entry,
        ) {
            let mut __arr_7: *mut zend_array = if 0 != 0 {
                if 2 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(2 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(2 as uint32_t) as *mut zend_array
            };
            let mut __z_7: *mut zval = &raw mut ps_globals
                .mod_user_names
                .ps_validate_sid;
            (*__z_7).value.arr = __arr_7 as *mut zend_array;
            (*__z_7).u1.type_info = IS_ARRAY_EX as uint32_t;
            zval_addref_p(obj as *mut zval);
            add_next_index_zval(&raw mut ps_globals.mod_user_names.ps_validate_sid, obj);
            add_next_index_str(
                &raw mut ps_globals.mod_user_names.ps_validate_sid,
                zend_string_copy(validate_sid_name as *mut zend_string)
                    as *mut zend_string,
            );
            let mut __arr_8: *mut zend_array = if 0 != 0 {
                if 2 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(2 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(2 as uint32_t) as *mut zend_array
            };
            let mut __z_8: *mut zval = &raw mut ps_globals
                .mod_user_names
                .ps_update_timestamp;
            (*__z_8).value.arr = __arr_8 as *mut zend_array;
            (*__z_8).u1.type_info = IS_ARRAY_EX as uint32_t;
            zval_addref_p(obj as *mut zval);
            add_next_index_zval(
                &raw mut ps_globals.mod_user_names.ps_update_timestamp,
                obj,
            );
            add_next_index_str(
                &raw mut ps_globals.mod_user_names.ps_update_timestamp,
                zend_string_copy(update_timestamp_name as *mut zend_string)
                    as *mut zend_string,
            );
        } else {
            if !zend_hash_find_ptr(object_methods, validate_sid_name as *mut zend_string)
                .is_null()
            {
                let mut __arr_9: *mut zend_array = if 0 != 0 {
                    if 2 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(2 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(2 as uint32_t) as *mut zend_array
                };
                let mut __z_9: *mut zval = &raw mut ps_globals
                    .mod_user_names
                    .ps_validate_sid;
                (*__z_9).value.arr = __arr_9 as *mut zend_array;
                (*__z_9).u1.type_info = IS_ARRAY_EX as uint32_t;
                zval_addref_p(obj as *mut zval);
                add_next_index_zval(
                    &raw mut ps_globals.mod_user_names.ps_validate_sid,
                    obj,
                );
                add_next_index_str(
                    &raw mut ps_globals.mod_user_names.ps_validate_sid,
                    zend_string_copy(validate_sid_name as *mut zend_string)
                        as *mut zend_string,
                );
            }
            if !zend_hash_find_ptr(
                    object_methods,
                    update_timestamp_name as *mut zend_string,
                )
                .is_null()
            {
                let mut __arr_10: *mut zend_array = if 0 != 0 {
                    if 2 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(2 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(2 as uint32_t) as *mut zend_array
                };
                let mut __z_10: *mut zval = &raw mut ps_globals
                    .mod_user_names
                    .ps_update_timestamp;
                (*__z_10).value.arr = __arr_10 as *mut zend_array;
                (*__z_10).u1.type_info = IS_ARRAY_EX as uint32_t;
                zval_addref_p(obj as *mut zval);
                add_next_index_zval(
                    &raw mut ps_globals.mod_user_names.ps_update_timestamp,
                    obj,
                );
                add_next_index_str(
                    &raw mut ps_globals.mod_user_names.ps_update_timestamp,
                    zend_string_copy(update_timestamp_name as *mut zend_string)
                        as *mut zend_string,
                );
            }
        }
        zend_string_release_ex(validate_sid_name as *mut zend_string, false_0 != 0);
        zend_string_release_ex(update_timestamp_name as *mut zend_string, false_0 != 0);
        if register_shutdown {
            let mut shutdown_function_entry: php_shutdown_function_entry = _php_shutdown_function_entry {
                fci_cache: empty_fcall_info_cache,
                params: ::core::ptr::null_mut::<zval>(),
                param_count: 0 as uint32_t,
            };
            let mut fn_entry: *mut zend_function = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"session_register_shutdown\0" as *const u8
                    as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            shutdown_function_entry.fci_cache.function_handler = fn_entry;
            if !register_user_shutdown_function(
                b"session_shutdown\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                    .wrapping_sub(1 as size_t),
                &raw mut shutdown_function_entry,
            ) {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Unable to register session shutdown function\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        } else {
            remove_user_shutdown_function(
                b"session_shutdown\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"session_shutdown\0" as *const u8 as *const ::core::ffi::c_char),
            );
        }
        if ps_globals.session_status as ::core::ffi::c_uint
            != php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
            && (php_zend_type_core::ptr_is_absent(ps_globals.mod_0.is_null()) || ps_globals.mod_0 != &raw const ps_mod_user)
        {
            set_user_save_handler_ini();
        }
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_DEPRECATED,
        b"Providing individual callbacks instead of an object implementing SessionHandlerInterface is deprecated\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return;
    }
    let mut open_fci: zend_fcall_info = _zend_fcall_info {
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
    let mut open_fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null::<zend_function>() as *mut zend_function,
        calling_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        called_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        object: ::core::ptr::null::<zend_object>() as *mut zend_object,
        closure: ::core::ptr::null::<zend_object>() as *mut zend_object,
    };
    let mut close_fci: zend_fcall_info = _zend_fcall_info {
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
    let mut close_fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null::<zend_function>() as *mut zend_function,
        calling_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        called_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        object: ::core::ptr::null::<zend_object>() as *mut zend_object,
        closure: ::core::ptr::null::<zend_object>() as *mut zend_object,
    };
    let mut read_fci: zend_fcall_info = _zend_fcall_info {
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
    let mut read_fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null::<zend_function>() as *mut zend_function,
        calling_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        called_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        object: ::core::ptr::null::<zend_object>() as *mut zend_object,
        closure: ::core::ptr::null::<zend_object>() as *mut zend_object,
    };
    let mut write_fci: zend_fcall_info = _zend_fcall_info {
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
    let mut write_fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null::<zend_function>() as *mut zend_function,
        calling_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        called_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        object: ::core::ptr::null::<zend_object>() as *mut zend_object,
        closure: ::core::ptr::null::<zend_object>() as *mut zend_object,
    };
    let mut destroy_fci: zend_fcall_info = _zend_fcall_info {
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
    let mut destroy_fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null::<zend_function>() as *mut zend_function,
        calling_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        called_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        object: ::core::ptr::null::<zend_object>() as *mut zend_object,
        closure: ::core::ptr::null::<zend_object>() as *mut zend_object,
    };
    let mut gc_fci: zend_fcall_info = _zend_fcall_info {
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
    let mut gc_fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null::<zend_function>() as *mut zend_function,
        calling_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        called_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        object: ::core::ptr::null::<zend_object>() as *mut zend_object,
        closure: ::core::ptr::null::<zend_object>() as *mut zend_object,
    };
    let mut create_id_fci: zend_fcall_info = _zend_fcall_info {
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
    let mut create_id_fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null::<zend_function>() as *mut zend_function,
        calling_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        called_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        object: ::core::ptr::null::<zend_object>() as *mut zend_object,
        closure: ::core::ptr::null::<zend_object>() as *mut zend_object,
    };
    let mut validate_id_fci: zend_fcall_info = _zend_fcall_info {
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
    let mut validate_id_fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null::<zend_function>() as *mut zend_function,
        calling_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        called_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        object: ::core::ptr::null::<zend_object>() as *mut zend_object,
        closure: ::core::ptr::null::<zend_object>() as *mut zend_object,
    };
    let mut update_timestamp_fci: zend_fcall_info = _zend_fcall_info {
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
    let mut update_timestamp_fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null::<zend_function>() as *mut zend_function,
        calling_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        called_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        object: ::core::ptr::null::<zend_object>() as *mut zend_object,
        closure: ::core::ptr::null::<zend_object>() as *mut zend_object,
    };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ffffff|f!f!f!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut open_fci,
        &raw mut open_fcc,
        &raw mut close_fci,
        &raw mut close_fcc,
        &raw mut read_fci,
        &raw mut read_fcc,
        &raw mut write_fci,
        &raw mut write_fcc,
        &raw mut destroy_fci,
        &raw mut destroy_fcc,
        &raw mut gc_fci,
        &raw mut gc_fcc,
        &raw mut create_id_fci,
        &raw mut create_id_fcc,
        &raw mut validate_id_fci,
        &raw mut validate_id_fcc,
        &raw mut update_timestamp_fci,
        &raw mut update_timestamp_fcc,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if !can_session_handler_be_changed() {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(ps_globals.mod_user_class_name.is_null()) {
        zend_string_release(ps_globals.mod_user_class_name as *mut zend_string);
        ps_globals.mod_user_class_name = ::core::ptr::null_mut::<zend_string>();
    }
    remove_user_shutdown_function(
        b"session_shutdown\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"session_shutdown\0" as *const u8 as *const ::core::ffi::c_char),
    );
    if php_zend_type_core::ptr_is_absent(ps_globals.mod_0.is_null()) || ps_globals.mod_0 != &raw const ps_mod_user {
        set_user_save_handler_ini();
    }
    if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_open) as ::core::ffi::c_int
        == IS_UNDEF)
    {
        zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_open);
    }
    let mut _z1: *mut zval = &raw mut ps_globals.mod_user_names.ps_open;
    let mut _z2: *const zval = &raw mut open_fci.function_name;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info as uint32_t;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t as uint32_t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_close) as ::core::ffi::c_int
        == IS_UNDEF)
    {
        zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_close);
    }
    let mut _z1_0: *mut zval = &raw mut ps_globals.mod_user_names.ps_close;
    let mut _z2_0: *const zval = &raw mut close_fci.function_name;
    let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
    let mut _t_0: uint32_t = (*_z2_0).u1.type_info as uint32_t;
    (*_z1_0).value.counted = _gc_0;
    (*_z1_0).u1.type_info = _t_0 as uint32_t;
    if php_zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc_0).gc);
    }
    if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_read) as ::core::ffi::c_int
        == IS_UNDEF)
    {
        zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_read);
    }
    let mut _z1_1: *mut zval = &raw mut ps_globals.mod_user_names.ps_read;
    let mut _z2_1: *const zval = &raw mut read_fci.function_name;
    let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
    let mut _t_1: uint32_t = (*_z2_1).u1.type_info as uint32_t;
    (*_z1_1).value.counted = _gc_1;
    (*_z1_1).u1.type_info = _t_1 as uint32_t;
    if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc_1).gc);
    }
    if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_write) as ::core::ffi::c_int
        == IS_UNDEF)
    {
        zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_write);
    }
    let mut _z1_2: *mut zval = &raw mut ps_globals.mod_user_names.ps_write;
    let mut _z2_2: *const zval = &raw mut write_fci.function_name;
    let mut _gc_2: *mut zend_refcounted = (*_z2_2).value.counted;
    let mut _t_2: uint32_t = (*_z2_2).u1.type_info as uint32_t;
    (*_z1_2).value.counted = _gc_2;
    (*_z1_2).u1.type_info = _t_2 as uint32_t;
    if php_zend_type_core::flags_any_set(_t_2, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc_2).gc);
    }
    if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_destroy)
        as ::core::ffi::c_int == IS_UNDEF)
    {
        zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_destroy);
    }
    let mut _z1_3: *mut zval = &raw mut ps_globals.mod_user_names.ps_destroy;
    let mut _z2_3: *const zval = &raw mut destroy_fci.function_name;
    let mut _gc_3: *mut zend_refcounted = (*_z2_3).value.counted;
    let mut _t_3: uint32_t = (*_z2_3).u1.type_info as uint32_t;
    (*_z1_3).value.counted = _gc_3;
    (*_z1_3).u1.type_info = _t_3 as uint32_t;
    if php_zend_type_core::flags_any_set(_t_3, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc_3).gc);
    }
    if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_gc) as ::core::ffi::c_int
        == IS_UNDEF)
    {
        zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_gc);
    }
    let mut _z1_4: *mut zval = &raw mut ps_globals.mod_user_names.ps_gc;
    let mut _z2_4: *const zval = &raw mut gc_fci.function_name;
    let mut _gc_4: *mut zend_refcounted = (*_z2_4).value.counted;
    let mut _t_4: uint32_t = (*_z2_4).u1.type_info as uint32_t;
    (*_z1_4).value.counted = _gc_4;
    (*_z1_4).u1.type_info = _t_4 as uint32_t;
    if php_zend_type_core::flags_any_set(_t_4, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc_4).gc);
    }
    if php_zend_type_core::value_is_nonzero(create_id_fci.size) {
        if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_create_sid)
            as ::core::ffi::c_int == IS_UNDEF)
        {
            zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_create_sid);
        }
        let mut _z1_5: *mut zval = &raw mut ps_globals.mod_user_names.ps_create_sid;
        let mut _z2_5: *const zval = &raw mut create_id_fci.function_name;
        let mut _gc_5: *mut zend_refcounted = (*_z2_5).value.counted;
        let mut _t_5: uint32_t = (*_z2_5).u1.type_info as uint32_t;
        (*_z1_5).value.counted = _gc_5;
        (*_z1_5).u1.type_info = _t_5 as uint32_t;
        if php_zend_type_core::flags_any_set(_t_5, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_5).gc);
        }
    }
    if php_zend_type_core::value_is_nonzero(validate_id_fci.size) {
        if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_validate_sid)
            as ::core::ffi::c_int == IS_UNDEF)
        {
            zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_validate_sid);
        }
        let mut _z1_6: *mut zval = &raw mut ps_globals.mod_user_names.ps_validate_sid;
        let mut _z2_6: *const zval = &raw mut validate_id_fci.function_name;
        let mut _gc_6: *mut zend_refcounted = (*_z2_6).value.counted;
        let mut _t_6: uint32_t = (*_z2_6).u1.type_info as uint32_t;
        (*_z1_6).value.counted = _gc_6;
        (*_z1_6).u1.type_info = _t_6 as uint32_t;
        if php_zend_type_core::flags_any_set(_t_6, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_6).gc);
        }
    }
    if php_zend_type_core::value_is_nonzero(update_timestamp_fci.size) {
        if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_update_timestamp)
            as ::core::ffi::c_int == IS_UNDEF)
        {
            zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_update_timestamp);
        }
        let mut _z1_7: *mut zval = &raw mut ps_globals
            .mod_user_names
            .ps_update_timestamp;
        let mut _z2_7: *const zval = &raw mut update_timestamp_fci.function_name;
        let mut _gc_7: *mut zend_refcounted = (*_z2_7).value.counted;
        let mut _t_7: uint32_t = (*_z2_7).u1.type_info as uint32_t;
        (*_z1_7).value.counted = _gc_7;
        (*_z1_7).u1.type_info = _t_7 as uint32_t;
        if php_zend_type_core::flags_any_set(_t_7, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_7).gc);
        }
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_save_path(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|P!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(name.is_null())
        && !php_can_change_session_setting(
            b"save path\0" as *const u8 as *const ::core::ffi::c_char,
            false_0 != 0,
        )
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        &raw mut (*ps_globals.save_path).val as *mut ::core::ffi::c_char,
        (*ps_globals.save_path).len,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    if php_zend_type_core::ptr_is_present(name.is_null()) {
        let mut ini_name: *mut zend_string = zend_string_init(
            b"session.save_path\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"session.save_path\0" as *const u8 as *const ::core::ffi::c_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        zend_alter_ini_entry(ini_name, name, PHP_INI_USER, PHP_INI_STAGE_RUNTIME);
        zend_string_release_ex(ini_name as *mut zend_string, false_0 != 0);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_id(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|S!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(name.is_null())
        && !php_can_change_session_setting(
            b"ID\0" as *const u8 as *const ::core::ffi::c_char,
            true_0 != 0,
        )
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(ps_globals.id.is_null()) {
        let mut len: size_t = strlen(
            &raw mut (*ps_globals.id).val as *mut ::core::ffi::c_char,
        );
        if (len != (*ps_globals.id).len) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            let mut __z: *mut zval = return_value;
            let mut __s: *mut zend_string = zend_string_init(
                &raw mut (*ps_globals.id).val as *mut ::core::ffi::c_char,
                len,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        } else {
            let mut __z_0: *mut zval = return_value;
            let mut __s_0: *mut zend_string = ps_globals.id;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
            {
                (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            } else {
                zend_gc_addref(&raw mut (*__s_0).gc);
                (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
            }
        }
    } else {
        let mut __z_1: *mut zval = return_value;
        let mut __s_1: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_1).value.str_0 = __s_1 as *mut zend_string;
        (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    }
    if php_zend_type_core::ptr_is_present(name.is_null()) {
        if php_zend_type_core::ptr_is_present(ps_globals.id.is_null()) {
            zend_string_release_ex(
                ps_globals.id as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
        ps_globals.id = zend_string_copy(name as *mut zend_string) as *mut zend_string;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_regenerate_id(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut del_ses: bool = 0 as ::core::ffi::c_int != 0;
    let mut data: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut del_ses,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        != php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_session_already_started_error(
            E_WARNING,
            b"Session ID cannot be regenerated when there is no active session\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent) {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session ID cannot be regenerated after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if del_ses {
        if (*ps_globals.mod_0)
            .s_destroy
            .expect(
                "non-null function pointer",
            )(&raw mut ps_globals.mod_data, ps_globals.id) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            (*ps_globals.mod_0)
                .s_close
                .expect("non-null function pointer")(&raw mut ps_globals.mod_data);
            ps_globals.session_status = php_session_none;
            if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Session object destruction failed. ID: %s (path: %s)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*ps_globals.mod_0).s_name,
                    &raw mut (*ps_globals.save_path).val as *mut ::core::ffi::c_char,
                );
            }
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    } else {
        let mut ret: zend_result = SUCCESS;
        data = php_session_encode();
        if php_zend_type_core::ptr_is_present(data.is_null()) {
            ret = (*ps_globals.mod_0)
                .s_write
                .expect(
                    "non-null function pointer",
                )(
                &raw mut ps_globals.mod_data,
                ps_globals.id,
                data,
                ps_globals.gc_maxlifetime,
            );
            zend_string_release_ex(
                data as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        } else {
            ret = (*ps_globals.mod_0)
                .s_write
                .expect(
                    "non-null function pointer",
                )(
                &raw mut ps_globals.mod_data,
                ps_globals.id,
                zend_empty_string as *mut zend_string,
                ps_globals.gc_maxlifetime,
            );
        }
        if ret as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
            (*ps_globals.mod_0)
                .s_close
                .expect("non-null function pointer")(&raw mut ps_globals.mod_data);
            ps_globals.session_status = php_session_none;
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Session write failed. ID: %s (path: %s)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*ps_globals.mod_0).s_name,
                &raw mut (*ps_globals.save_path).val as *mut ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    }
    (*ps_globals.mod_0)
        .s_close
        .expect("non-null function pointer")(&raw mut ps_globals.mod_data);
    if ps_globals.session_status as ::core::ffi::c_uint
        != php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Session ID cannot be regenerated because the save handler closed the session\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(ps_globals.session_vars.is_null()) {
        zend_string_release_ex(
            ps_globals.session_vars as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
        ps_globals.session_vars = ::core::ptr::null_mut::<zend_string>();
    }
    zend_string_release_ex(
        ps_globals.id as *mut zend_string,
        0 as ::core::ffi::c_int != 0,
    );
    ps_globals.id = ::core::ptr::null_mut::<zend_string>();
    if (*ps_globals.mod_0)
        .s_open
        .expect(
            "non-null function pointer",
        )(
        &raw mut ps_globals.mod_data,
        &raw mut (*ps_globals.save_path).val as *mut ::core::ffi::c_char,
        &raw mut (*ps_globals.session_name).val as *mut ::core::ffi::c_char,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        ps_globals.session_status = php_session_none;
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Failed to open session: %s (path: %s)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*ps_globals.mod_0).s_name,
                &raw mut (*ps_globals.save_path).val as *mut ::core::ffi::c_char,
            );
        }
        return;
    }
    ps_globals.id = (*ps_globals.mod_0)
        .s_create_sid
        .expect("non-null function pointer")(&raw mut ps_globals.mod_data);
    if php_zend_type_core::ptr_is_absent(ps_globals.id.is_null()) {
        ps_globals.session_status = php_session_none;
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Failed to create new session ID: %s (path: %s)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*ps_globals.mod_0).s_name,
                &raw mut (*ps_globals.save_path).val as *mut ::core::ffi::c_char,
            );
        }
        return;
    }
    if ps_globals.use_strict_mode {
        if !ps_globals.mod_user_implemented
            && (*ps_globals.mod_0).s_validate_sid.is_some()
            || !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_validate_sid)
                as ::core::ffi::c_int == IS_UNDEF)
        {
            let mut limit: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
            loop {
                let fresh2 = limit;
                limit = limit - 1;
                if !(php_zend_type_core::value_is_nonzero(fresh2)
                    && (*ps_globals.mod_0)
                        .s_validate_sid
                        .expect(
                            "non-null function pointer",
                        )(&raw mut ps_globals.mod_data, ps_globals.id)
                        as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int)
                {
                    break;
                }
                zend_string_release_ex(
                    ps_globals.id as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                ps_globals.id = ::core::ptr::null_mut::<zend_string>();
                ps_globals.id = (*ps_globals.mod_0)
                    .s_create_sid
                    .expect("non-null function pointer")(&raw mut ps_globals.mod_data);
                if php_zend_type_core::ptr_is_absent(ps_globals.id.is_null()) {
                    (*ps_globals.mod_0)
                        .s_close
                        .expect(
                            "non-null function pointer",
                        )(&raw mut ps_globals.mod_data);
                    ps_globals.session_status = php_session_none;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_throw_error(
                            ::core::ptr::null_mut::<zend_class_entry>(),
                            b"Failed to create session ID by collision: %s (path: %s)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*ps_globals.mod_0).s_name,
                            &raw mut (*ps_globals.save_path).val
                                as *mut ::core::ffi::c_char,
                        );
                    }
                    return;
                }
            }
        }
    }
    if (*ps_globals.mod_0)
        .s_read
        .expect(
            "non-null function pointer",
        )(
        &raw mut ps_globals.mod_data,
        ps_globals.id,
        &raw mut data,
        ps_globals.gc_maxlifetime,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        (*ps_globals.mod_0)
            .s_close
            .expect("non-null function pointer")(&raw mut ps_globals.mod_data);
        ps_globals.session_status = php_session_none;
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Failed to create(read) session ID: %s (path: %s)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*ps_globals.mod_0).s_name,
                &raw mut (*ps_globals.save_path).val as *mut ::core::ffi::c_char,
            );
        }
        return;
    }
    if php_zend_type_core::ptr_is_present(data.is_null()) {
        zend_string_release_ex(data as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
    if ps_globals.use_cookies {
        ps_globals.send_cookie = 1 as ::core::ffi::c_int != 0;
    }
    if php_session_reset_id() as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_create_id(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut prefix: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut new_id: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut id: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|P\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut prefix,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(prefix.is_null()) && php_zend_type_core::value_is_nonzero((*prefix).len) {
        if (*prefix).len > PS_MAX_SID_LENGTH as size_t {
            zend_argument_value_error(
                1 as uint32_t,
                b"cannot be longer than %d characters\0" as *const u8
                    as *const ::core::ffi::c_char,
                PS_MAX_SID_LENGTH,
            );
            return;
        }
        if php_session_valid_key_ex(prefix) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Prefix cannot contain special characters. Only the A-Z, a-z, 0-9, \"-\", and \",\" characters are allowed\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            smart_str_append(&raw mut id, prefix);
        }
    }
    if !ps_globals.in_save_handler
        && ps_globals.session_status as ::core::ffi::c_uint
            == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut limit: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
        loop {
            let fresh3 = limit;
            limit = limit - 1;
            if !(php_zend_type_core::value_is_nonzero(fresh3)) {
                break;
            }
            new_id = (*ps_globals.mod_0)
                .s_create_sid
                .expect("non-null function pointer")(&raw mut ps_globals.mod_data);
            if php_zend_type_core::ptr_is_absent(new_id.is_null()) {
                break;
            }
            if (*ps_globals.mod_0).s_validate_sid.is_none()
                || php_zend_type_core::value_is_nonzero(ps_globals.mod_user_implemented as ::core::ffi::c_int)
                    && zval_get_type(&raw mut ps_globals.mod_user_names.ps_validate_sid)
                        as ::core::ffi::c_int == IS_UNDEF
            {
                break;
            }
            if !((*ps_globals.mod_0)
                .s_validate_sid
                .expect(
                    "non-null function pointer",
                )(&raw mut ps_globals.mod_data, new_id) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int)
            {
                break;
            }
            zend_string_release_ex(
                new_id as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            new_id = ::core::ptr::null_mut::<zend_string>();
        }
    } else {
        new_id = php_session_create_id(
            ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
        );
    }
    if php_zend_type_core::ptr_is_present(new_id.is_null()) {
        smart_str_append(&raw mut id, new_id);
        zend_string_release_ex(new_id as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    } else {
        smart_str_free(&raw mut id);
        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
            return;
        }
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed to create new ID\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = smart_str_extract(&raw mut id);
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_cache_limiter(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut limiter: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ini_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|S!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut limiter,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(limiter.is_null())
        && ps_globals.session_status as ::core::ffi::c_uint
            == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_session_already_started_error(
            E_WARNING,
            b"Session cache limiter cannot be changed when a session is active\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(limiter.is_null()) && php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent as ::core::ffi::c_int) {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session cache limiter cannot be changed after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        &raw mut (*ps_globals.cache_limiter).val as *mut ::core::ffi::c_char,
        (*ps_globals.cache_limiter).len,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    if php_zend_type_core::ptr_is_present(limiter.is_null()) {
        ini_name = zend_string_init(
            b"session.cache_limiter\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(
                b"session.cache_limiter\0" as *const u8 as *const ::core::ffi::c_char,
            ),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        zend_alter_ini_entry(ini_name, limiter, PHP_INI_USER, PHP_INI_STAGE_RUNTIME);
        zend_string_release_ex(
            ini_name as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_cache_expire(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut expires: zend_long = 0;
    let mut expires_is_null: bool = 1 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut expires,
        &raw mut expires_is_null,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if !expires_is_null
        && ps_globals.session_status as ::core::ffi::c_uint
            == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_session_already_started_error(
            E_WARNING,
            b"Session cache expiration cannot be changed when a session is active\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = ps_globals.cache_expire;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return;
    }
    if !expires_is_null && php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent as ::core::ffi::c_int) {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session cache expiration cannot be changed after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval = ps_globals.cache_expire;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    if !expires_is_null {
        let mut ini_name: *mut zend_string = zend_string_init(
            b"session.cache_expire\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"session.cache_expire\0" as *const u8 as *const ::core::ffi::c_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        let mut ini_value: *mut zend_string = zend_long_to_str(expires);
        zend_alter_ini_entry(ini_name, ini_value, ZEND_INI_USER, ZEND_INI_STAGE_RUNTIME);
        zend_string_release_ex(
            ini_name as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
        zend_string_release_ex(
            ini_value as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_encode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut enc: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    enc = php_session_encode();
    if php_zend_type_core::ptr_is_absent(enc.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = enc;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_decode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut str,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        != php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Session data cannot be decoded when there is no active session\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_session_decode(str) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn php_session_start_set_ini(
    mut varname: *mut zend_string,
    mut new_value: *mut zend_string,
) -> zend_result {
    let mut ret: zend_result = SUCCESS;
    let mut buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    smart_str_appends(
        &raw mut buf,
        b"session\0" as *const u8 as *const ::core::ffi::c_char,
    );
    smart_str_appendc(&raw mut buf, '.' as i32 as ::core::ffi::c_char);
    smart_str_append(&raw mut buf, varname);
    smart_str_0(&raw mut buf);
    ret = zend_alter_ini_entry_ex(
        buf.s,
        new_value,
        PHP_INI_USER,
        PHP_INI_STAGE_RUNTIME,
        0 as ::core::ffi::c_int != 0,
    );
    smart_str_free(&raw mut buf);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_start(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut options: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut str_idx: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut read_and_close: bool = false_0 != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|a\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut options,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_session_session_already_started_error(
            E_NOTICE,
            b"Ignoring session_start() because a session is already active\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    if php_zend_type_core::value_is_nonzero(ps_globals.use_cookies as ::core::ffi::c_int)
        && php_zend_type_core::value_is_nonzero(sapi_globals.headers_sent as ::core::ffi::c_int)
    {
        php_session_headers_already_sent_error(
            E_WARNING,
            b"Session cannot be started after headers have already been sent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(options.is_null()) {
        let mut __ht: *const HashTable = (*options).value.arr;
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
        let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        let mut _count: uint32_t = ((*__ht).nNumUsed as uint32_t).wrapping_sub(_idx);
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
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                str_idx = __key;
                value = _z;
                if php_zend_type_core::ptr_is_absent(str_idx.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    zend_argument_value_error(
                        1 as uint32_t,
                        b"must be of type array with keys as string\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    return;
                }
                match zval_get_type(value) as ::core::ffi::c_int {
                    IS_STRING | IS_TRUE | IS_FALSE | IS_LONG => {
                        if zend_string_equals_cstr(
                            str_idx,
                            b"read_and_close\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 15]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) {
                            let mut tmp: zend_long = 0;
                            if zval_get_type(value) as ::core::ffi::c_int != IS_STRING {
                                tmp = zval_get_long(value);
                            } else if is_numeric_str_function(
                                (*value).value.str_0,
                                &raw mut tmp,
                                ::core::ptr::null_mut::<::core::ffi::c_double>(),
                            ) as ::core::ffi::c_int != IS_LONG
                            {
                                zend_type_error(
                                    b"%s(): Option \"%s\" value must be of type compatible with int, \"%s\" given\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    get_active_function_name(),
                                    &raw mut (*str_idx).val as *mut ::core::ffi::c_char,
                                    &raw mut (*(*value).value.str_0).val
                                        as *mut ::core::ffi::c_char,
                                );
                                return;
                            }
                            read_and_close = php_zend_type_core::value_is_positive(tmp);
                        } else {
                            let mut tmp_val: *mut zend_string = ::core::ptr::null_mut::<
                                zend_string,
                            >();
                            let mut val: *mut zend_string = zval_get_tmp_string(
                                value as *mut zval,
                                &raw mut tmp_val,
                            );
                            if php_session_start_set_ini(str_idx, val)
                                as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
                            {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"Setting option \"%s\" failed\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut (*str_idx).val as *mut ::core::ffi::c_char,
                                );
                            }
                            zend_tmp_string_release(tmp_val);
                        }
                    }
                    _ => {
                        zend_type_error(
                            b"%s(): Option \"%s\" must be of type string|int|bool, %s given\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            get_active_function_name(),
                            &raw mut (*str_idx).val as *mut ::core::ffi::c_char,
                            zend_zval_value_name(value),
                        );
                        return;
                    }
                }
            }
            _count = _count.wrapping_sub(1);
        }
    }
    php_session_start();
    if ps_globals.session_status as ::core::ffi::c_uint
        != php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if zval_get_type(&raw mut ps_globals.http_session_vars) as ::core::ffi::c_int
            == IS_REFERENCE
            && zval_get_type(&raw mut (*ps_globals.http_session_vars.value.ref_0).val)
                as ::core::ffi::c_int == IS_ARRAY
        {
            let mut sess_var: *mut zval = &raw mut (*ps_globals
                .http_session_vars
                .value
                .ref_0)
                .val;
            let mut __zv: *mut zval = sess_var;
            let mut _arr: *mut zend_array = (*__zv).value.arr as *mut zend_array;
            if (zend_gc_refcount(&raw mut (*_arr).gc) > 1 as uint32_t)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                let mut __arr: *mut zend_array = zend_array_dup(_arr) as *mut zend_array;
                let mut __z_0: *mut zval = __zv;
                (*__z_0).value.arr = __arr as *mut zend_array;
                (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                zend_gc_try_delref(&raw mut (*_arr).gc);
            }
            zend_hash_clean((*sess_var).value.arr as *mut HashTable);
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if read_and_close {
        php_session_flush(0 as ::core::ffi::c_int);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_destroy(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    (*return_value).u1.type_info = (if php_session_destroy() as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_unset(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        != php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if zval_get_type(&raw mut ps_globals.http_session_vars) as ::core::ffi::c_int
        == IS_REFERENCE
        && zval_get_type(&raw mut (*ps_globals.http_session_vars.value.ref_0).val)
            as ::core::ffi::c_int == IS_ARRAY
    {
        let mut sess_var: *mut zval = &raw mut (*ps_globals
            .http_session_vars
            .value
            .ref_0)
            .val;
        let mut __zv: *mut zval = sess_var;
        let mut _arr: *mut zend_array = (*__zv).value.arr as *mut zend_array;
        if (zend_gc_refcount(&raw mut (*_arr).gc) > 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            let mut __arr: *mut zend_array = zend_array_dup(_arr) as *mut zend_array;
            let mut __z: *mut zval = __zv;
            (*__z).value.arr = __arr as *mut zend_array;
            (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
            zend_gc_try_delref(&raw mut (*_arr).gc);
        }
        zend_hash_clean((*sess_var).value.arr as *mut HashTable);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_gc(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut num: zend_long = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        != php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Session cannot be garbage collected when there is no active session\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    num = php_session_gc(1 as ::core::ffi::c_int != 0);
    if php_zend_type_core::value_is_negative(num) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = num;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_write_close(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        != php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    php_session_flush(1 as ::core::ffi::c_int);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_abort(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        != php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    php_session_abort();
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_reset(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if ps_globals.session_status as ::core::ffi::c_uint
        != php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    php_session_reset();
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_status(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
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
    (*__z).value.lval = ps_globals.session_status as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_session_register_shutdown(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut shutdown_function_entry: php_shutdown_function_entry = _php_shutdown_function_entry {
        fci_cache: empty_fcall_info_cache,
        params: ::core::ptr::null_mut::<zval>(),
        param_count: 0 as uint32_t,
    };
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut fn_entry: *mut zend_function = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"session_write_close\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    shutdown_function_entry.fci_cache.function_handler = fn_entry;
    if !append_user_shutdown_function(&raw mut shutdown_function_entry) {
        php_session_flush(1 as ::core::ffi::c_int);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Session shutdown function cannot be registered\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
}
unsafe extern "C" fn php_rinit_session(mut auto_start: bool) -> zend_result {
    php_rinit_session_globals();
    ps_globals.mod_0 = ::core::ptr::null::<ps_module>();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    value = zend_ini_string(
        b"session.save_handler\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        false_0,
    );
    if php_zend_type_core::ptr_is_present(value.is_null()) {
        ps_globals.mod_0 = _php_find_ps_module(value);
    }
    if php_zend_type_core::ptr_is_absent(ps_globals.serializer.is_null()) {
        let mut value_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        value_0 = zend_ini_string(
            b"session.serialize_handler\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
            false_0,
        );
        if php_zend_type_core::ptr_is_present(value_0.is_null()) {
            ps_globals.serializer = _php_find_ps_serializer(value_0)
                as *const ps_serializer_struct;
        }
    }
    if php_zend_type_core::ptr_is_absent(ps_globals.mod_0.is_null()) || php_zend_type_core::ptr_is_absent(ps_globals.serializer.is_null()) {
        ps_globals.session_status = php_session_disabled;
        return SUCCESS;
    }
    if auto_start {
        php_session_start();
    }
    return SUCCESS;
}
pub unsafe extern "C" fn zm_activate_session(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    return php_rinit_session(ps_globals.auto_start);
}
pub unsafe extern "C" fn zm_deactivate_session(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    if ps_globals.session_status as ::core::ffi::c_uint
        == php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
        let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
            __jmpbuf: [0; 8],
            __mask_was_saved: 0,
            __saved_mask: __sigset_t { __val: [0; 16] },
        }; 1];
        executor_globals.bailout = &raw mut __bailout;
        if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
            == 0 as ::core::ffi::c_int
        {
            php_session_flush(1 as ::core::ffi::c_int);
        }
        executor_globals.bailout = __orig_bailout;
    }
    php_rshutdown_session_globals();
    if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_open) as ::core::ffi::c_int
        == IS_UNDEF)
    {
        zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_open);
        ps_globals.mod_user_names.ps_open.u1.type_info = IS_UNDEF as uint32_t;
    }
    if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_close) as ::core::ffi::c_int
        == IS_UNDEF)
    {
        zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_close);
        ps_globals.mod_user_names.ps_close.u1.type_info = IS_UNDEF as uint32_t;
    }
    if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_read) as ::core::ffi::c_int
        == IS_UNDEF)
    {
        zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_read);
        ps_globals.mod_user_names.ps_read.u1.type_info = IS_UNDEF as uint32_t;
    }
    if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_write) as ::core::ffi::c_int
        == IS_UNDEF)
    {
        zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_write);
        ps_globals.mod_user_names.ps_write.u1.type_info = IS_UNDEF as uint32_t;
    }
    if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_destroy)
        as ::core::ffi::c_int == IS_UNDEF)
    {
        zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_destroy);
        ps_globals.mod_user_names.ps_destroy.u1.type_info = IS_UNDEF as uint32_t;
    }
    if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_gc) as ::core::ffi::c_int
        == IS_UNDEF)
    {
        zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_gc);
        ps_globals.mod_user_names.ps_gc.u1.type_info = IS_UNDEF as uint32_t;
    }
    if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_create_sid)
        as ::core::ffi::c_int == IS_UNDEF)
    {
        zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_create_sid);
        ps_globals.mod_user_names.ps_create_sid.u1.type_info = IS_UNDEF as uint32_t;
    }
    if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_validate_sid)
        as ::core::ffi::c_int == IS_UNDEF)
    {
        zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_validate_sid);
        ps_globals.mod_user_names.ps_validate_sid.u1.type_info = IS_UNDEF as uint32_t;
    }
    if !(zval_get_type(&raw mut ps_globals.mod_user_names.ps_update_timestamp)
        as ::core::ffi::c_int == IS_UNDEF)
    {
        zval_ptr_dtor(&raw mut ps_globals.mod_user_names.ps_update_timestamp);
        ps_globals.mod_user_names.ps_update_timestamp.u1.type_info = IS_UNDEF
            as uint32_t;
    }
    return SUCCESS;
}
pub unsafe extern "C" fn zm_globals_ctor_ps(mut ps_globals_0: *mut zend_ps_globals) {
    (*ps_globals_0).save_path = ::core::ptr::null_mut::<zend_string>();
    (*ps_globals_0).session_name = ::core::ptr::null_mut::<zend_string>();
    (*ps_globals_0).id = ::core::ptr::null_mut::<zend_string>();
    (*ps_globals_0).mod_0 = ::core::ptr::null::<ps_module>();
    (*ps_globals_0).serializer = ::core::ptr::null::<ps_serializer_struct>();
    (*ps_globals_0).mod_data = NULL_1;
    (*ps_globals_0).in_rfc1867_update = false_0 != 0;
    (*ps_globals_0).rfc1867_enabled = false_0 != 0;
    (*ps_globals_0).session_status = php_session_none;
    (*ps_globals_0).default_mod = ::core::ptr::null::<ps_module>();
    (*ps_globals_0).mod_user_implemented = 0 as ::core::ffi::c_int != 0;
    (*ps_globals_0).mod_user_class_name = ::core::ptr::null_mut::<zend_string>();
    (*ps_globals_0).mod_user_is_open = 0 as ::core::ffi::c_int != 0;
    (*ps_globals_0).session_vars = ::core::ptr::null_mut::<zend_string>();
    (*ps_globals_0).set_handler = 0 as ::core::ffi::c_int != 0;
    (*ps_globals_0).session_started_filename = ::core::ptr::null_mut::<zend_string>();
    (*ps_globals_0).session_started_lineno = 0 as uint32_t;
    (*ps_globals_0).mod_user_names.ps_open.u1.type_info = IS_UNDEF as uint32_t;
    (*ps_globals_0).mod_user_names.ps_close.u1.type_info = IS_UNDEF as uint32_t;
    (*ps_globals_0).mod_user_names.ps_read.u1.type_info = IS_UNDEF as uint32_t;
    (*ps_globals_0).mod_user_names.ps_write.u1.type_info = IS_UNDEF as uint32_t;
    (*ps_globals_0).mod_user_names.ps_destroy.u1.type_info = IS_UNDEF as uint32_t;
    (*ps_globals_0).mod_user_names.ps_gc.u1.type_info = IS_UNDEF as uint32_t;
    (*ps_globals_0).mod_user_names.ps_create_sid.u1.type_info = IS_UNDEF as uint32_t;
    (*ps_globals_0).mod_user_names.ps_validate_sid.u1.type_info = IS_UNDEF as uint32_t;
    (*ps_globals_0).mod_user_names.ps_update_timestamp.u1.type_info = IS_UNDEF
        as uint32_t;
    (*ps_globals_0).http_session_vars.u1.type_info = IS_UNDEF as uint32_t;
    (*ps_globals_0).random = _php_random_algo_with_state {
        algo: &raw const php_random_algo_pcgoneseq128xslrr64,
        state: &raw mut (*ps_globals_0).random_state as *mut ::core::ffi::c_void,
    };
    (*ps_globals_0).random_seeded = false_0 != 0;
}
pub unsafe extern "C" fn zm_startup_session(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    // Round 551: real startup (php-fpm/phpdbg) restores the
    // GINIT + REGISTER_INI_ENTRIES stripped for the harness
    // (harness INI_INIT registers this table Once instead);
    // without it the ini surface was 174 vs oracle 292.
    extern "C" {
        static PHP_C2RUST_REAL_STARTUP: bool;
    }
    if PHP_C2RUST_REAL_STARTUP {
        zm_globals_ctor_ps(&raw mut ps_globals);
        zend_register_ini_entries_ex(
            &raw const ini_entries as *const zend_ini_entry_def,
            module_number,
            type_0,
        );
    }
    zend_register_auto_global(
        zend_string_init_interned
            .expect(
                "non-null function pointer",
            )(
            b"_SESSION\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
            true_0 != 0,
        ) as *mut zend_string,
        false_0 != 0,
        None,
    );
    my_module_number = module_number;
    ps_globals.module_number = module_number;
    ps_globals.session_status = php_session_none;
    // Round 489: REGISTER_INI_ENTRIES stripped; harness registers
    // the ini table Once (round-20 pattern).
    php_session_rfc1867_orig_callback = php_rfc1867_callback;
    php_rfc1867_callback = Some(
        php_session_rfc1867_callback
            as unsafe extern "C" fn(
                ::core::ffi::c_uint,
                *mut ::core::ffi::c_void,
                *mut *mut ::core::ffi::c_void,
            ) -> zend_result,
    )
        as Option<
            unsafe extern "C" fn(
                ::core::ffi::c_uint,
                *mut ::core::ffi::c_void,
                *mut *mut ::core::ffi::c_void,
            ) -> zend_result,
        >;
    php_session_iface_entry = register_class_SessionHandlerInterface();
    php_session_id_iface_entry = register_class_SessionIdInterface();
    php_session_update_timestamp_iface_entry = register_class_SessionUpdateTimestampHandlerInterface();
    php_session_class_entry = register_class_SessionHandler(
        php_session_iface_entry,
        php_session_id_iface_entry,
    );
    register_session_symbols(module_number);
    return SUCCESS;
}
pub unsafe extern "C" fn zm_shutdown_session(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    zend_unregister_ini_entries_ex(module_number, type_0);
    php_session_rfc1867_orig_callback = None;
    if php_rfc1867_callback
        == Some(
            php_session_rfc1867_callback
                as unsafe extern "C" fn(
                    ::core::ffi::c_uint,
                    *mut ::core::ffi::c_void,
                    *mut *mut ::core::ffi::c_void,
                ) -> zend_result,
        )
    {
        php_rfc1867_callback = None;
    }
    ps_serializers[PREDEFINED_SERIALIZERS as usize].name = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    memset(
        (&raw mut ps_modules as *mut *const ps_module)
            .offset(2 as ::core::ffi::c_int as isize) as *mut *const ps_module
            as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ((MAX_MODULES - PREDEFINED_MODULES) as size_t)
            .wrapping_mul(::core::mem::size_of::<*mut ps_module>() as size_t),
    );
    return SUCCESS;
}
pub unsafe extern "C" fn zm_info_session(mut zend_module: *mut zend_module_entry) {
    let mut current_save_handler: *mut *const ps_module = ::core::ptr::null_mut::<
        *const ps_module,
    >();
    let mut current_serializer: *mut ps_serializer = ::core::ptr::null_mut::<
        ps_serializer,
    >();
    let mut save_handlers: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut ser_handlers: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut handler_index: ::core::ffi::c_int = 0;
    handler_index = 0 as ::core::ffi::c_int;
    current_save_handler = &raw mut ps_modules as *mut *const ps_module;
    while handler_index < MAX_MODULES {
        if php_zend_type_core::ptr_is_present((*current_save_handler).is_null())
            && !(**current_save_handler).s_name.is_null()
        {
            smart_str_appends(&raw mut save_handlers, (**current_save_handler).s_name);
            smart_str_appendc(&raw mut save_handlers, ' ' as i32 as ::core::ffi::c_char);
        }
        handler_index += 1;
        current_save_handler = current_save_handler.offset(1);
    }
    handler_index = 0 as ::core::ffi::c_int;
    current_serializer = &raw mut ps_serializers as *mut ps_serializer;
    while handler_index < MAX_SERIALIZERS {
        if php_zend_type_core::ptr_is_present((*current_serializer).name.is_null()) {
            smart_str_appends(&raw mut ser_handlers, (*current_serializer).name);
            smart_str_appendc(&raw mut ser_handlers, ' ' as i32 as ::core::ffi::c_char);
        }
        handler_index += 1;
        current_serializer = current_serializer.offset(1);
    }
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Session Support\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_present(save_handlers.s.is_null()) {
        smart_str_0(&raw mut save_handlers);
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Registered save handlers\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*save_handlers.s).val as *mut ::core::ffi::c_char,
        );
        smart_str_free(&raw mut save_handlers);
    } else {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Registered save handlers\0" as *const u8 as *const ::core::ffi::c_char,
            b"none\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present(ser_handlers.s.is_null()) {
        smart_str_0(&raw mut ser_handlers);
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Registered serializer handlers\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*ser_handlers.s).val as *mut ::core::ffi::c_char,
        );
        smart_str_free(&raw mut ser_handlers);
    } else {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Registered serializer handlers\0" as *const u8
                as *const ::core::ffi::c_char,
            b"none\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    php_info_print_table_end();
    display_ini_entries(zend_module);
}
static mut session_deps: [zend_module_dep; 2] = [
    _zend_module_dep {
        name: b"spl\0" as *const u8 as *const ::core::ffi::c_char,
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: MODULE_DEP_OPTIONAL as ::core::ffi::c_uchar,
    },
    _zend_module_dep {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: 0 as ::core::ffi::c_uchar,
    },
];
unsafe extern "C" fn early_find_sid_in(
    mut dest: *mut zval,
    mut where_0: ::core::ffi::c_int,
    mut progress: *mut php_session_rfc1867_progress,
) -> bool {
    let mut potential_session_id: *mut zval = ::core::ptr::null_mut::<zval>();
    if zval_get_type(
        (&raw mut core_globals.http_globals as *mut zval).offset(where_0 as isize)
            as *mut zval,
    ) as ::core::ffi::c_int == IS_UNDEF
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    potential_session_id = zend_hash_find(
        core_globals.http_globals[where_0 as usize].value.arr,
        ps_globals.session_name as *mut zend_string,
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(potential_session_id.is_null())
        && zval_get_type(potential_session_id) as ::core::ffi::c_int == IS_STRING
    {
        zval_ptr_dtor(dest as *mut zval);
        let mut _z3: *mut zval = potential_session_id;
        if php_zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
            if ((*_z3).u1.type_info & 0xff as uint32_t == 10 as uint32_t)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                _z3 = &raw mut (*(*_z3).value.ref_0).val as *mut zval;
                if php_zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zval_addref_p(_z3 as *mut zval);
                }
            } else {
                zval_addref_p(_z3 as *mut zval);
            }
        }
        let mut _z1: *mut zval = dest;
        let mut _z2: *const zval = _z3;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info as uint32_t;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t as uint32_t;
        return 1 as ::core::ffi::c_int != 0;
    }
    return 0 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn php_session_rfc1867_early_find_sid(
    mut progress: *mut php_session_rfc1867_progress,
) {
    if ps_globals.use_cookies {
        sapi_module
            .treat_data
            .expect(
                "non-null function pointer",
            )(
            PARSE_COOKIE,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            ::core::ptr::null_mut::<zval>(),
        );
        if early_find_sid_in(&raw mut (*progress).sid, TRACK_VARS_COOKIE, progress) {
            (*progress).apply_trans_sid = 0 as ::core::ffi::c_int != 0;
            return;
        }
    }
    if ps_globals.use_only_cookies {
        return;
    }
    sapi_module
        .treat_data
        .expect(
            "non-null function pointer",
        )(
        PARSE_GET,
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        ::core::ptr::null_mut::<zval>(),
    );
    early_find_sid_in(&raw mut (*progress).sid, TRACK_VARS_GET, progress);
}
unsafe extern "C" fn php_check_cancel_upload(
    mut progress: *mut php_session_rfc1867_progress,
) -> bool {
    let mut progress_ary: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut cancel_upload: *mut zval = ::core::ptr::null_mut::<zval>();
    progress_ary = zend_symtable_find(
        (*ps_globals.http_session_vars.value.ref_0).val.value.arr,
        (*progress).key.s as *mut zend_string,
    ) as *mut zval;
    if php_zend_type_core::ptr_is_absent(progress_ary.is_null()) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if zval_get_type(progress_ary) as ::core::ffi::c_int != IS_ARRAY {
        return 0 as ::core::ffi::c_int != 0;
    }
    cancel_upload = zend_hash_str_find(
        (*progress_ary).value.arr,
        b"cancel_upload\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_absent(cancel_upload.is_null()) {
        return 0 as ::core::ffi::c_int != 0;
    }
    return zval_get_type(cancel_upload) as ::core::ffi::c_int == IS_TRUE;
}
unsafe extern "C" fn php_session_rfc1867_update(
    mut progress: *mut php_session_rfc1867_progress,
    mut force_update: bool,
) {
    if !force_update {
        if (*(*progress).post_bytes_processed).value.lval < (*progress).next_update {
            return;
        }
        if ps_globals.rfc1867_min_freq > 0.0f64 {
            let mut tv: timeval = timeval {
                tv_sec: 0 as __time_t,
                tv_usec: 0,
            };
            let mut dtv: ::core::ffi::c_double = 0.;
            gettimeofday(&raw mut tv, NULL_1);
            dtv = tv.tv_sec as ::core::ffi::c_double
                + tv.tv_usec as ::core::ffi::c_double / 1000000.0f64;
            if dtv < (*progress).next_update_time {
                return;
            }
            (*progress).next_update_time = dtv + ps_globals.rfc1867_min_freq;
        }
        (*progress).next_update = (*(*progress).post_bytes_processed).value.lval
            + (*progress).update_step;
    }
    ps_globals.in_rfc1867_update = true_0 != 0;
    if php_session_initialize() as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        || ps_globals.session_status as ::core::ffi::c_uint
            != php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        ps_globals.in_rfc1867_update = false_0 != 0;
        return;
    }
    if zval_get_type(&raw mut ps_globals.http_session_vars) as ::core::ffi::c_int
        == IS_REFERENCE
        && zval_get_type(&raw mut (*ps_globals.http_session_vars.value.ref_0).val)
            as ::core::ffi::c_int == IS_ARRAY
    {
        let mut sess_var: *mut zval = &raw mut (*ps_globals
            .http_session_vars
            .value
            .ref_0)
            .val;
        let mut __zv: *mut zval = sess_var;
        let mut _arr: *mut zend_array = (*__zv).value.arr as *mut zend_array;
        if (zend_gc_refcount(&raw mut (*_arr).gc) > 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            let mut __arr: *mut zend_array = zend_array_dup(_arr) as *mut zend_array;
            let mut __z: *mut zval = __zv;
            (*__z).value.arr = __arr as *mut zend_array;
            (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
            zend_gc_try_delref(&raw mut (*_arr).gc);
        }
        (*progress).cancel_upload = ((*progress).cancel_upload as ::core::ffi::c_int
            | php_check_cancel_upload(progress) as ::core::ffi::c_int) != 0;
        let mut _pz: *mut zval = &raw mut (*progress).data;
        if php_zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
            zval_addref_p(_pz as *mut zval);
        }
        zend_hash_update(
            (*sess_var).value.arr as *mut HashTable,
            (*progress).key.s as *mut zend_string,
            &raw mut (*progress).data,
        );
    }
    php_session_flush(1 as ::core::ffi::c_int);
    ps_globals.in_rfc1867_update = false_0 != 0;
}
unsafe extern "C" fn php_session_rfc1867_cleanup(
    mut progress: *mut php_session_rfc1867_progress,
) {
    ps_globals.in_rfc1867_update = true_0 != 0;
    if php_session_initialize() as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        || ps_globals.session_status as ::core::ffi::c_uint
            != php_session_active as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        ps_globals.in_rfc1867_update = false_0 != 0;
        return;
    }
    if zval_get_type(&raw mut ps_globals.http_session_vars) as ::core::ffi::c_int
        == IS_REFERENCE
        && zval_get_type(&raw mut (*ps_globals.http_session_vars.value.ref_0).val)
            as ::core::ffi::c_int == IS_ARRAY
    {
        let mut sess_var: *mut zval = &raw mut (*ps_globals
            .http_session_vars
            .value
            .ref_0)
            .val;
        let mut __zv: *mut zval = sess_var;
        let mut _arr: *mut zend_array = (*__zv).value.arr as *mut zend_array;
        if (zend_gc_refcount(&raw mut (*_arr).gc) > 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            let mut __arr: *mut zend_array = zend_array_dup(_arr) as *mut zend_array;
            let mut __z: *mut zval = __zv;
            (*__z).value.arr = __arr as *mut zend_array;
            (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
            zend_gc_try_delref(&raw mut (*_arr).gc);
        }
        zend_hash_del(
            (*sess_var).value.arr as *mut HashTable,
            (*progress).key.s as *mut zend_string,
        );
    }
    php_session_flush(1 as ::core::ffi::c_int);
    ps_globals.in_rfc1867_update = false_0 != 0;
}
unsafe extern "C" fn php_session_rfc1867_callback(
    mut event: ::core::ffi::c_uint,
    mut event_data: *mut ::core::ffi::c_void,
    mut extra: *mut *mut ::core::ffi::c_void,
) -> zend_result {
    let mut progress: *mut php_session_rfc1867_progress = ::core::ptr::null_mut::<
        php_session_rfc1867_progress,
    >();
    let mut retval: zend_result = SUCCESS;
    if php_session_rfc1867_orig_callback.is_some() {
        retval = php_session_rfc1867_orig_callback
            .expect("non-null function pointer")(event, event_data, extra);
    }
    if !ps_globals.rfc1867_enabled {
        return retval;
    }
    if core_globals.modules_activated {
        return retval;
    }
    progress = ps_globals.rfc1867_progress;
    match event {
        0 => {
            let mut data: *mut multipart_event_start = event_data
                as *mut multipart_event_start;
            php_rinit_session_globals();
            progress = _ecalloc(
                1 as size_t,
                ::core::mem::size_of::<php_session_rfc1867_progress>() as size_t,
            ) as *mut php_session_rfc1867_progress;
            (*progress).content_length = (*data).content_length;
            ps_globals.rfc1867_progress = progress;
        }
        1 => {
            let mut data_0: *mut multipart_event_formdata = event_data
                as *mut multipart_event_formdata;
            let mut value_len: size_t = 0;
            if !(php_zend_type_core::value_is_nonzero(zval_get_type(&raw mut (*progress).sid) as ::core::ffi::c_int)
                && php_zend_type_core::ptr_is_present((*progress).key.s.is_null()))
            {
                if php_zend_type_core::ptr_is_present((*data_0).newlength.is_null()) {
                    value_len = *(*data_0).newlength;
                } else {
                    value_len = (*data_0).length;
                }
                if php_zend_type_core::ptr_is_present((*data_0).name.is_null()) && php_zend_type_core::ptr_is_present((*data_0).value.is_null())
                    && php_zend_type_core::value_is_nonzero(value_len)
                {
                    let mut name_len: size_t = strlen((*data_0).name);
                    if !ps_globals.use_only_cookies
                        && zend_string_equals_cstr(
                            ps_globals.session_name,
                            (*data_0).name,
                            name_len,
                        ) as ::core::ffi::c_int != 0
                    {
                        zval_ptr_dtor(&raw mut (*progress).sid);
                        let mut __z: *mut zval = &raw mut (*progress).sid;
                        let mut __s: *mut zend_string = zend_string_init(
                            *(*data_0).value,
                            value_len,
                            0 as ::core::ffi::c_int != 0,
                        ) as *mut zend_string;
                        (*__z).value.str_0 = __s as *mut zend_string;
                        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                    } else if zend_string_equals_cstr(
                        ps_globals.rfc1867_name,
                        (*data_0).name,
                        name_len,
                    ) {
                        smart_str_free(&raw mut (*progress).key);
                        smart_str_append(
                            &raw mut (*progress).key,
                            ps_globals.rfc1867_prefix,
                        );
                        smart_str_appendl(
                            &raw mut (*progress).key,
                            *(*data_0).value,
                            value_len,
                        );
                        smart_str_0(&raw mut (*progress).key);
                        (*progress).apply_trans_sid = ps_globals.use_trans_sid
                            as ::core::ffi::c_int != 0 && !ps_globals.use_only_cookies;
                        php_session_rfc1867_early_find_sid(progress);
                    }
                }
            }
        }
        2 => {
            let mut data_1: *mut multipart_event_file_start = event_data
                as *mut multipart_event_file_start;
            if !(zval_get_type(&raw mut (*progress).sid) == 0
                || php_zend_type_core::ptr_is_absent((*progress).key.s.is_null()))
            {
                if zval_get_type(&raw mut (*progress).data) as ::core::ffi::c_int
                    == IS_UNDEF
                {
                    if php_zend_type_core::value_is_nonnegative(ps_globals.rfc1867_freq) {
                        (*progress).update_step = ps_globals.rfc1867_freq;
                    } else if php_zend_type_core::value_is_negative(ps_globals.rfc1867_freq) {
                        (*progress).update_step = (*progress)
                            .content_length
                            .wrapping_mul(-ps_globals.rfc1867_freq as size_t)
                            .wrapping_div(100 as size_t) as zend_long;
                    }
                    (*progress).next_update = 0 as zend_long;
                    (*progress).next_update_time = 0.0f64;
                    let mut __arr: *mut zend_array = if 0 != 0 {
                        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                            _zend_new_array_0() as *mut zend_array
                        } else {
                            _zend_new_array(0 as uint32_t) as *mut zend_array
                        }
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    };
                    let mut __z_0: *mut zval = &raw mut (*progress).data;
                    (*__z_0).value.arr = __arr as *mut zend_array;
                    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                    let mut __arr_0: *mut zend_array = if 0 != 0 {
                        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                            _zend_new_array_0() as *mut zend_array
                        } else {
                            _zend_new_array(0 as uint32_t) as *mut zend_array
                        }
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    };
                    let mut __z_1: *mut zval = &raw mut (*progress).files;
                    (*__z_1).value.arr = __arr_0 as *mut zend_array;
                    (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
                    add_assoc_long_ex(
                        &raw mut (*progress).data,
                        b"start_time\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        sapi_get_request_time() as zend_long,
                    );
                    add_assoc_long_ex(
                        &raw mut (*progress).data,
                        b"content_length\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        (*progress).content_length as zend_long,
                    );
                    add_assoc_long_ex(
                        &raw mut (*progress).data,
                        b"bytes_processed\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        (*data_1).post_bytes_processed as zend_long,
                    );
                    add_assoc_bool_ex(
                        &raw mut (*progress).data,
                        b"done\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        false_0 != 0,
                    );
                    add_assoc_zval_ex(
                        &raw mut (*progress).data,
                        b"files\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        &raw mut (*progress).files,
                    );
                    (*progress).post_bytes_processed = zend_hash_str_find(
                        (*progress).data.value.arr,
                        b"bytes_processed\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    php_rinit_session(0 as ::core::ffi::c_int != 0);
                    ps_globals.id = zend_string_copy(
                        (*progress).sid.value.str_0 as *mut zend_string,
                    ) as *mut zend_string;
                    if (*progress).apply_trans_sid {
                        ps_globals.use_trans_sid = 1 as ::core::ffi::c_int != 0;
                        ps_globals.use_only_cookies = 0 as ::core::ffi::c_int != 0;
                    }
                    ps_globals.send_cookie = 0 as ::core::ffi::c_int != 0;
                }
                let mut __arr_1: *mut zend_array = if 0 != 0 {
                    if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                };
                let mut __z_2: *mut zval = &raw mut (*progress).current_file;
                (*__z_2).value.arr = __arr_1 as *mut zend_array;
                (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
                add_assoc_string_ex(
                    &raw mut (*progress).current_file,
                    b"field_name\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                        .wrapping_sub(1 as size_t),
                    (*data_1).name,
                );
                add_assoc_string_ex(
                    &raw mut (*progress).current_file,
                    b"name\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                        .wrapping_sub(1 as size_t),
                    *(*data_1).filename,
                );
                add_assoc_null_ex(
                    &raw mut (*progress).current_file,
                    b"tmp_name\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
                add_assoc_long_ex(
                    &raw mut (*progress).current_file,
                    b"error\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                        .wrapping_sub(1 as size_t),
                    0 as zend_long,
                );
                add_assoc_bool_ex(
                    &raw mut (*progress).current_file,
                    b"done\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                        .wrapping_sub(1 as size_t),
                    0 as ::core::ffi::c_int != 0,
                );
                add_assoc_long_ex(
                    &raw mut (*progress).current_file,
                    b"start_time\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                        .wrapping_sub(1 as size_t),
                    time(::core::ptr::null_mut::<time_t>()) as zend_long,
                );
                add_assoc_long_ex(
                    &raw mut (*progress).current_file,
                    b"bytes_processed\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                        .wrapping_sub(1 as size_t),
                    0 as zend_long,
                );
                add_next_index_zval(
                    &raw mut (*progress).files,
                    &raw mut (*progress).current_file,
                );
                (*progress).current_file_bytes_processed = zend_hash_str_find(
                    (*progress).current_file.value.arr,
                    b"bytes_processed\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as *mut zval;
                (*(*progress).current_file_bytes_processed).value.lval = (*data_1)
                    .post_bytes_processed as zend_long;
                php_session_rfc1867_update(progress, 0 as ::core::ffi::c_int != 0);
            }
        }
        3 => {
            let mut data_2: *mut multipart_event_file_data = event_data
                as *mut multipart_event_file_data;
            if !(zval_get_type(&raw mut (*progress).sid) == 0
                || php_zend_type_core::ptr_is_absent((*progress).key.s.is_null()))
            {
                (*(*progress).current_file_bytes_processed).value.lval = ((*data_2)
                    .offset as size_t)
                    .wrapping_add((*data_2).length) as zend_long;
                (*(*progress).post_bytes_processed).value.lval = (*data_2)
                    .post_bytes_processed as zend_long;
                php_session_rfc1867_update(progress, 0 as ::core::ffi::c_int != 0);
            }
        }
        4 => {
            let mut data_3: *mut multipart_event_file_end = event_data
                as *mut multipart_event_file_end;
            if !(zval_get_type(&raw mut (*progress).sid) == 0
                || php_zend_type_core::ptr_is_absent((*progress).key.s.is_null()))
            {
                if php_zend_type_core::ptr_is_present((*data_3).temp_filename.is_null()) {
                    add_assoc_string_ex(
                        &raw mut (*progress).current_file,
                        b"tmp_name\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        (*data_3).temp_filename,
                    );
                }
                add_assoc_long_ex(
                    &raw mut (*progress).current_file,
                    b"error\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                        .wrapping_sub(1 as size_t),
                    (*data_3).cancel_upload as zend_long,
                );
                add_assoc_bool_ex(
                    &raw mut (*progress).current_file,
                    b"done\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                        .wrapping_sub(1 as size_t),
                    1 as ::core::ffi::c_int != 0,
                );
                (*(*progress).post_bytes_processed).value.lval = (*data_3)
                    .post_bytes_processed as zend_long;
                php_session_rfc1867_update(progress, 0 as ::core::ffi::c_int != 0);
            }
        }
        5 => {
            let mut data_4: *mut multipart_event_end = event_data
                as *mut multipart_event_end;
            if php_zend_type_core::value_is_nonzero(zval_get_type(&raw mut (*progress).sid) as ::core::ffi::c_int)
                && php_zend_type_core::ptr_is_present((*progress).key.s.is_null())
                && !(zval_get_type(&raw mut (*progress).data) as ::core::ffi::c_int
                    == IS_UNDEF)
            {
                if ps_globals.rfc1867_cleanup {
                    php_session_rfc1867_cleanup(progress);
                } else {
                    let mut __zv: *mut zval = &raw mut (*progress).data;
                    let mut _arr: *mut zend_array = (*__zv).value.arr as *mut zend_array;
                    if (zend_gc_refcount(&raw mut (*_arr).gc) > 1 as uint32_t)
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        let mut __arr_2: *mut zend_array = zend_array_dup(_arr)
                            as *mut zend_array;
                        let mut __z_3: *mut zval = __zv;
                        (*__z_3).value.arr = __arr_2 as *mut zend_array;
                        (*__z_3).u1.type_info = IS_ARRAY_EX as uint32_t;
                        zend_gc_try_delref(&raw mut (*_arr).gc);
                    }
                    add_assoc_bool_ex(
                        &raw mut (*progress).data,
                        b"done\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        1 as ::core::ffi::c_int != 0,
                    );
                    (*(*progress).post_bytes_processed).value.lval = (*data_4)
                        .post_bytes_processed as zend_long;
                    php_session_rfc1867_update(progress, 1 as ::core::ffi::c_int != 0);
                }
                php_rshutdown_session_globals();
            }
            if !(zval_get_type(&raw mut (*progress).data) as ::core::ffi::c_int
                == IS_UNDEF)
            {
                zval_ptr_dtor(&raw mut (*progress).data);
            }
            zval_ptr_dtor(&raw mut (*progress).sid);
            smart_str_free(&raw mut (*progress).key);
            _efree(progress as *mut ::core::ffi::c_void);
            progress = ::core::ptr::null_mut::<php_session_rfc1867_progress>();
            ps_globals.rfc1867_progress = ::core::ptr::null_mut::<
                php_session_rfc1867_progress,
            >();
            let mut session_var_name: *mut zend_string = zend_string_init(
                b"_SESSION\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"_SESSION\0" as *const u8 as *const ::core::ffi::c_char),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            zend_delete_global_variable(session_var_name);
            zend_string_release_ex(
                session_var_name as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present(progress.is_null()) && php_zend_type_core::value_is_nonzero((*progress).cancel_upload as ::core::ffi::c_int) {
        return FAILURE;
    }
    return retval;
}
#[no_mangle]
pub static mut session_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: &raw const session_deps as *const _zend_module_dep,
        name: b"session\0" as *const u8 as *const ::core::ffi::c_char,
        functions: &raw const ext_functions as *const _zend_function_entry,
        module_startup_func: Some(
            zm_startup_session
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        module_shutdown_func: Some(
            zm_shutdown_session
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        request_startup_func: Some(
            zm_activate_session
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        request_shutdown_func: Some(
            zm_deactivate_session
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        info_func: Some(
            zm_info_session as unsafe extern "C" fn(*mut zend_module_entry) -> (),
        ),
        version: PHP_SESSION_VERSION.as_ptr(),
        globals_size: ::core::mem::size_of::<zend_ps_globals>() as size_t,
        globals_ptr: &raw const ps_globals as *mut zend_ps_globals
            as *mut ::core::ffi::c_void,
        globals_ctor: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_ps_globals) -> ()>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        >(Some(zm_globals_ctor_ps as unsafe extern "C" fn(*mut zend_ps_globals) -> ())),
        globals_dtor: None,
        post_deactivate_func: None,
        module_started: 0 as ::core::ffi::c_int,
        type_0: 0 as ::core::ffi::c_uchar,
        handle: NULL_1,
        module_number: 0 as ::core::ffi::c_int,
        build_id: b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
static mut arginfo_session_name: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_session_module_name: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_session_save_path: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_session_id: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_session_create_id: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_session_regenerate_id: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_session_decode: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_session_encode: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_session_destroy: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_session_gc: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_session_get_cookie_params: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_session_status: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_session_register_shutdown: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_session_set_save_handler: [zend_internal_arg_info; 10] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 10];
static mut arginfo_session_cache_limiter: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_session_cache_expire: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_session_set_cookie_params: [zend_internal_arg_info; 6] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut arginfo_session_start: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_SessionHandlerInterface_open: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_SessionHandlerInterface_close: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_SessionHandlerInterface_read: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_SessionHandlerInterface_write: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_SessionHandlerInterface_destroy: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_SessionHandlerInterface_gc: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_SessionIdInterface_create_sid: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
pub static mut ext_functions: [zend_function_entry; 24] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 24];
static mut class_SessionHandlerInterface_methods: [zend_function_entry; 7] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 7];
static mut class_SessionIdInterface_methods: [zend_function_entry; 2] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut class_SessionUpdateTimestampHandlerInterface_methods: [zend_function_entry; 3] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut class_SessionHandler_methods: [zend_function_entry; 8] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 8];
unsafe extern "C" fn register_session_symbols(mut module_number: ::core::ffi::c_int) {
    zend_register_long_constant(
        b"PHP_SESSION_DISABLED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        php_session_disabled as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_SESSION_NONE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        php_session_none as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_SESSION_ACTIVE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        php_session_active as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
}
unsafe extern "C" fn register_class_SessionHandlerInterface() -> *mut zend_class_entry {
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
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"SessionHandlerInterface\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"SessionHandlerInterface\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_SessionHandlerInterface_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_interface(&raw mut ce);
    return class_entry;
}
unsafe extern "C" fn register_class_SessionIdInterface() -> *mut zend_class_entry {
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
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"SessionIdInterface\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"SessionIdInterface\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_SessionIdInterface_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_interface(&raw mut ce);
    return class_entry;
}
unsafe extern "C" fn register_class_SessionUpdateTimestampHandlerInterface() -> *mut zend_class_entry {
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
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"SessionUpdateTimestampHandlerInterface\0" as *const u8
            as *const ::core::ffi::c_char,
        strlen(
            b"SessionUpdateTimestampHandlerInterface\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_SessionUpdateTimestampHandlerInterface_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_interface(&raw mut ce);
    return class_entry;
}
unsafe extern "C" fn register_class_SessionHandler(
    mut class_entry_SessionHandlerInterface: *mut zend_class_entry,
    mut class_entry_SessionIdInterface: *mut zend_class_entry,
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
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"SessionHandler\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"SessionHandler\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_SessionHandler_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        0 as uint32_t,
    );
    zend_class_implements(
        class_entry,
        2 as ::core::ffi::c_int,
        class_entry_SessionHandlerInterface,
        class_entry_SessionIdInterface,
    );
    return class_entry;
}
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 3242938442248953542;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 3242938442248953542;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        3242938442248953542 => {
            if persistent {
                let mut success: bool = smart_str_frealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut success_0: bool = smart_str_ferealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success_0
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
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char)
            .offset((*(*str).s).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_trim_to_size_ex(
    mut str: *mut smart_str,
    mut persistent: bool,
) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) && (*str).a > (*(*str).s).len {
        (*str).s = zend_string_realloc(
            (*str).s as *mut zend_string,
            (*(*str).s).len,
            persistent,
        ) as *mut zend_string;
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
        return zend_empty_string as *mut zend_string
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
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return false_0 != 0;
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
            .offset((*(*dest).s).len as isize) as *mut ::core::ffi::c_void,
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
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize)),
        num,
    );
    smart_str_appendl_ex(
        dest,
        result,
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize))
            .offset_from(result) as ::core::ffi::c_long as size_t,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_long(
    mut dest: *mut smart_str,
    mut num: zend_long,
) {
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
unsafe extern "C" fn smart_str_append(
    mut dest: *mut smart_str,
    mut src: *const zend_string,
) {
    smart_str_append_ex(dest, src, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
pub const COOKIE_EXPIRES: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"; expires=\0")
};
pub const COOKIE_MAX_AGE: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"; Max-Age=\0")
};
pub const COOKIE_DOMAIN: [::core::ffi::c_char; 10] = unsafe {
    ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"; domain=\0")
};
pub const COOKIE_PATH: [::core::ffi::c_char; 8] = unsafe {
    ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"; path=\0")
};
pub const COOKIE_SECURE: [::core::ffi::c_char; 9] = unsafe {
    ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"; secure\0")
};
pub const COOKIE_HTTPONLY: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"; HttpOnly\0")
};
pub const COOKIE_SAMESITE: [::core::ffi::c_char; 12] = unsafe {
    ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"; SameSite=\0")
};
pub const COOKIE_PARTITIONED: [::core::ffi::c_char; 14] = unsafe {
    ::core::mem::transmute::<[u8; 14], [::core::ffi::c_char; 14]>(*b"; Partitioned\0")
};
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_1: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const PHP_VERSION: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"8.5.15-dev\0")
};
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn run_static_initializers() {
    class_SessionHandler_methods = [
        _zend_function_entry {
            fname: b"open\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SessionHandler_open
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SessionHandlerInterface_open
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"close\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SessionHandler_close
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SessionHandlerInterface_close
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"read\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SessionHandler_read
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SessionHandlerInterface_read
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"write\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SessionHandler_write
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SessionHandlerInterface_write
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"destroy\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SessionHandler_destroy
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SessionHandlerInterface_destroy
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"gc\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SessionHandler_gc
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SessionHandlerInterface_gc
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"create_sid\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SessionHandler_create_sid
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SessionIdInterface_create_sid
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_SessionIdInterface_create_sid = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_SessionHandlerInterface_gc = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"max_lifetime\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
    arginfo_class_SessionHandlerInterface_destroy = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            name: b"id\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
    arginfo_class_SessionHandlerInterface_write = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            name: b"id\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            name: b"data\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
    arginfo_class_SessionHandlerInterface_read = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"id\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
    arginfo_class_SessionHandlerInterface_close = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_SessionHandlerInterface_open = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            name: b"path\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
    class_SessionUpdateTimestampHandlerInterface_methods = [
        _zend_function_entry {
            fname: b"validateId\0" as *const u8 as *const ::core::ffi::c_char,
            handler: None,
            arg_info: &raw const arginfo_class_SessionHandlerInterface_destroy
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"updateTimestamp\0" as *const u8 as *const ::core::ffi::c_char,
            handler: None,
            arg_info: &raw const arginfo_class_SessionHandlerInterface_write
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    class_SessionIdInterface_methods = [
        _zend_function_entry {
            fname: b"create_sid\0" as *const u8 as *const ::core::ffi::c_char,
            handler: None,
            arg_info: &raw const arginfo_class_SessionIdInterface_create_sid
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    class_SessionHandlerInterface_methods = [
        _zend_function_entry {
            fname: b"open\0" as *const u8 as *const ::core::ffi::c_char,
            handler: None,
            arg_info: &raw const arginfo_class_SessionHandlerInterface_open
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"close\0" as *const u8 as *const ::core::ffi::c_char,
            handler: None,
            arg_info: &raw const arginfo_class_SessionHandlerInterface_close
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"read\0" as *const u8 as *const ::core::ffi::c_char,
            handler: None,
            arg_info: &raw const arginfo_class_SessionHandlerInterface_read
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"write\0" as *const u8 as *const ::core::ffi::c_char,
            handler: None,
            arg_info: &raw const arginfo_class_SessionHandlerInterface_write
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"destroy\0" as *const u8 as *const ::core::ffi::c_char,
            handler: None,
            arg_info: &raw const arginfo_class_SessionHandlerInterface_destroy
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"gc\0" as *const u8 as *const ::core::ffi::c_char,
            handler: None,
            arg_info: &raw const arginfo_class_SessionHandlerInterface_gc
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    ini_entries = [
        _zend_ini_entry_def {
            name: b"session.save_path\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateSaveDir
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.name\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateName
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 8 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"PHPSESSID\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.save_handler\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateSaveHandler
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"files\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.auto_start\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 346 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.gc_probability\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateSessionGcProbability
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 160 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.gc_divisor\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateSessionDivisor
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 168 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"100\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.gc_maxlifetime\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateSessionLong
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 176 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1440\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.serialize_handler\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateSerializer
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"php\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.cookie_lifetime\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateCookieLifetime
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 40 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.cookie_path\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateSessionStr
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 48 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"/\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.cookie_domain\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateSessionStr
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
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.cookie_secure\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateSessionBool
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
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.cookie_partitioned\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateSessionBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 74 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.cookie_httponly\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateSessionBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 73 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.cookie_samesite\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateSessionStr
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
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.use_cookies\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateSessionBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 347 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.use_only_cookies\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateUseOnlyCookies
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 348 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.use_strict_mode\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateSessionBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 434 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.referer_check\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateRefererCheck
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 24 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.cache_limiter\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateSessionStr
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 32 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"nocache\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.cache_expire\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateSessionLong
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 184 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"180\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.use_trans_sid\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateUseTransSid
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 349 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.sid_length\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateSidLength
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"32\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.sid_bits_per_character\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateSidBits
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"4\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.lazy_write\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateSessionBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 435 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.upload_progress.enabled\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 432 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.upload_progress.cleanup\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 433 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.upload_progress.prefix\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateStr
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 400 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"upload_progress_\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.upload_progress.name\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateStr
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 408 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"PHP_SESSION_UPLOAD_PROGRESS\0" as *const u8
                as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.upload_progress.freq\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateRfc1867Freq
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 416 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1%\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.upload_progress.min_freq\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateReal
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 424 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut ps_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            on_modify: None,
            mh_arg1: NULL_1,
            mh_arg2: NULL_1,
            mh_arg3: NULL_1,
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: 0 as uint32_t,
            name_length: 0 as uint16_t,
            modifiable: 0 as uint8_t,
        },
    ];
    ext_functions = [
        _zend_function_entry {
            fname: b"session_name\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_name
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_name as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_module_name\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_module_name
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_module_name
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_save_path\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_save_path
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_save_path
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_id\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_id
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_id as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_create_id\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_create_id
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_create_id
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_regenerate_id\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_regenerate_id
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_regenerate_id
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_decode\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_decode
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_decode
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_encode\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_encode
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_encode
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_destroy\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_destroy
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_destroy
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_unset\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_unset
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_destroy
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_gc\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_gc
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_gc as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_get_cookie_params\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_get_cookie_params
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_get_cookie_params
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_write_close\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_write_close
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_destroy
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_abort\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_abort
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_destroy
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_reset\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_reset
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_destroy
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_status\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_status
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_status
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_register_shutdown\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_register_shutdown
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_register_shutdown
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_commit\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_write_close
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_destroy
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_set_save_handler\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_set_save_handler
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_set_save_handler
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 10]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_cache_limiter\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_cache_limiter
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_cache_limiter
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_cache_expire\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_cache_expire
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_cache_expire
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_set_cookie_params\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_set_cookie_params
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_set_cookie_params
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"session_start\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_session_start
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_session_start as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_session_start = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            name: b"options\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"[]\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_session_set_cookie_params = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            name: b"lifetime_or_options\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            name: b"path\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"domain\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"secure\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"httponly\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_session_cache_expire = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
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
            name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_session_cache_limiter = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_session_set_save_handler = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            name: b"open\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            name: b"close\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            name: b"read\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            name: b"write\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            name: b"destroy\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            name: b"gc\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            name: b"create_sid\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"validate_sid\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"update_timestamp\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_session_destroy = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
    arginfo_session_register_shutdown = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
    arginfo_session_status = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
    arginfo_session_get_cookie_params = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
    arginfo_session_gc = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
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
    ];
    arginfo_session_encode = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
    ];
    arginfo_session_decode = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            name: b"data\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
    arginfo_session_regenerate_id = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            name: b"delete_old_session\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"false\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_session_create_id = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"prefix\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"\"\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_session_id = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"id\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_session_save_path = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"path\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_session_module_name = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"module\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_session_name = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
