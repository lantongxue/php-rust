// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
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
pub struct _zend_fiber {
    _private: [u8; 0],
}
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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    static std_object_handlers: zend_object_handlers;
    fn zend_std_cast_object_tostring(
        object: *mut zend_object,
        writeobj: *mut zval,
        type_0: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_objects_not_comparable(o1: *mut zval, o2: *mut zval) -> ::core::ffi::c_int;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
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
    fn OnUpdateString(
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
    fn zend_parse_parameters_ex(
        flags: ::core::ffi::c_int,
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_register_internal_class_with_flags(
        class_entry: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        flags: uint32_t,
    ) -> *mut zend_class_entry;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn object_properties_init(
        object: *mut zend_object,
        class_type: *mut zend_class_entry,
    );
    fn add_assoc_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
    fn add_index_str(arg: *mut zval, index: zend_ulong, str: *mut zend_string);
    fn add_next_index_string(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn add_next_index_stringl(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
        length: size_t,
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
    fn zend_argument_error(
        error_ce: *mut zend_class_entry,
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_must_not_be_empty_error(arg_num: uint32_t);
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
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_calloc(nmemb: size_t, len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_add_new(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_apply_with_argument(
        ht: *mut HashTable,
        apply_func: apply_func_arg_t,
        _: *mut ::core::ffi::c_void,
    );
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_index_del(ht: *mut HashTable, h: zend_ulong) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_move_forward_ex(
        ht: *const HashTable,
        pos: *mut HashPosition,
    ) -> zend_result;
    fn zend_hash_get_current_data_ex(
        ht: *const HashTable,
        pos: *const HashPosition,
    ) -> *mut zval;
    fn zend_hash_internal_pointer_reset_ex(ht: *const HashTable, pos: *mut HashPosition);
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    static mut executor_globals: zend_executor_globals;
    fn zend_object_std_init(object: *mut zend_object, ce: *mut zend_class_entry);
    fn zend_object_std_dtor(object: *mut zend_object);
    fn zend_register_list_destructors_ex(
        ld: rsrc_dtor_func_t,
        pld: rsrc_dtor_func_t,
        type_name: *const ::core::ffi::c_char,
        module_number: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_register_persistent_resource_ex(
        key: *mut zend_string,
        rsrc_pointer: *mut ::core::ffi::c_void,
        rsrc_type: ::core::ffi::c_int,
    ) -> *mut zend_resource;
    fn zend_register_long_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        lval: zend_long,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_set_option(
        stream: *mut php_stream,
        option: ::core::ffi::c_int,
        value: ::core::ffi::c_int,
        ptrparam: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn _php_stream_cast(
        stream: *mut php_stream,
        castas: ::core::ffi::c_int,
        ret: *mut *mut ::core::ffi::c_void,
        show_err: ::core::ffi::c_int,
    ) -> zend_result;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn fcntl(
        __fd: ::core::ffi::c_int,
        __cmd: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    fn dba_nextkey_gdbm(info: *mut dba_info) -> *mut zend_string;
    fn dba_open_gdbm(
        info: *mut dba_info,
        error: *mut *const ::core::ffi::c_char,
    ) -> zend_result;
    fn dba_exists_gdbm(info: *mut dba_info, key: *mut zend_string) -> zend_result;
    fn dba_firstkey_gdbm(info: *mut dba_info) -> *mut zend_string;
    fn dba_optimize_gdbm(info: *mut dba_info) -> zend_result;
    fn dba_info_gdbm(
        hnd: *const dba_handler,
        info: *mut dba_info,
    ) -> *mut ::core::ffi::c_char;
    fn dba_sync_gdbm(info: *mut dba_info) -> zend_result;
    fn dba_delete_gdbm(info: *mut dba_info, key: *mut zend_string) -> zend_result;
    fn dba_update_gdbm(
        info: *mut dba_info,
        key: *mut zend_string,
        val: *mut zend_string,
        mode: ::core::ffi::c_int,
    ) -> zend_result;
    fn dba_fetch_gdbm(
        info: *mut dba_info,
        key: *mut zend_string,
        skip: ::core::ffi::c_int,
    ) -> *mut zend_string;
    fn dba_close_gdbm(info: *mut dba_info);
    fn dba_info_ndbm(
        hnd: *const dba_handler,
        info: *mut dba_info,
    ) -> *mut ::core::ffi::c_char;
    fn dba_sync_ndbm(info: *mut dba_info) -> zend_result;
    fn dba_optimize_ndbm(info: *mut dba_info) -> zend_result;
    fn dba_nextkey_ndbm(info: *mut dba_info) -> *mut zend_string;
    fn dba_firstkey_ndbm(info: *mut dba_info) -> *mut zend_string;
    fn dba_delete_ndbm(info: *mut dba_info, key: *mut zend_string) -> zend_result;
    fn dba_exists_ndbm(info: *mut dba_info, key: *mut zend_string) -> zend_result;
    fn dba_update_ndbm(
        info: *mut dba_info,
        key: *mut zend_string,
        val: *mut zend_string,
        mode: ::core::ffi::c_int,
    ) -> zend_result;
    fn dba_fetch_ndbm(
        info: *mut dba_info,
        key: *mut zend_string,
        skip: ::core::ffi::c_int,
    ) -> *mut zend_string;
    fn dba_close_ndbm(info: *mut dba_info);
    fn dba_open_ndbm(
        info: *mut dba_info,
        error: *mut *const ::core::ffi::c_char,
    ) -> zend_result;
    fn dba_info_dbm(
        hnd: *const dba_handler,
        info: *mut dba_info,
    ) -> *mut ::core::ffi::c_char;
    fn dba_sync_dbm(info: *mut dba_info) -> zend_result;
    fn dba_optimize_dbm(info: *mut dba_info) -> zend_result;
    fn dba_nextkey_dbm(info: *mut dba_info) -> *mut zend_string;
    fn dba_fetch_dbm(
        info: *mut dba_info,
        key: *mut zend_string,
        skip: ::core::ffi::c_int,
    ) -> *mut zend_string;
    fn dba_update_dbm(
        info: *mut dba_info,
        key: *mut zend_string,
        val: *mut zend_string,
        mode: ::core::ffi::c_int,
    ) -> zend_result;
    fn dba_open_dbm(
        info: *mut dba_info,
        error: *mut *const ::core::ffi::c_char,
    ) -> zend_result;
    fn dba_exists_dbm(info: *mut dba_info, key: *mut zend_string) -> zend_result;
    fn dba_delete_dbm(info: *mut dba_info, key: *mut zend_string) -> zend_result;
    fn dba_close_dbm(info: *mut dba_info);
    fn dba_firstkey_dbm(info: *mut dba_info) -> *mut zend_string;
    fn dba_nextkey_cdb(info: *mut dba_info) -> *mut zend_string;
    fn dba_close_cdb(info: *mut dba_info);
    fn dba_open_cdb(
        info: *mut dba_info,
        error: *mut *const ::core::ffi::c_char,
    ) -> zend_result;
    fn dba_delete_cdb(info: *mut dba_info, key: *mut zend_string) -> zend_result;
    fn dba_optimize_cdb(info: *mut dba_info) -> zend_result;
    fn dba_sync_cdb(info: *mut dba_info) -> zend_result;
    fn dba_info_cdb(
        hnd: *const dba_handler,
        info: *mut dba_info,
    ) -> *mut ::core::ffi::c_char;
    fn dba_firstkey_cdb(info: *mut dba_info) -> *mut zend_string;
    fn dba_exists_cdb(info: *mut dba_info, key: *mut zend_string) -> zend_result;
    fn dba_update_cdb(
        info: *mut dba_info,
        key: *mut zend_string,
        val: *mut zend_string,
        mode: ::core::ffi::c_int,
    ) -> zend_result;
    fn dba_fetch_cdb(
        info: *mut dba_info,
        key: *mut zend_string,
        skip: ::core::ffi::c_int,
    ) -> *mut zend_string;
    fn dba_info_db1(
        hnd: *const dba_handler,
        info: *mut dba_info,
    ) -> *mut ::core::ffi::c_char;
    fn dba_sync_db1(info: *mut dba_info) -> zend_result;
    fn dba_optimize_db1(info: *mut dba_info) -> zend_result;
    fn dba_update_db1(
        info: *mut dba_info,
        key: *mut zend_string,
        val: *mut zend_string,
        mode: ::core::ffi::c_int,
    ) -> zend_result;
    fn dba_exists_db1(info: *mut dba_info, key: *mut zend_string) -> zend_result;
    fn dba_open_db1(
        info: *mut dba_info,
        error: *mut *const ::core::ffi::c_char,
    ) -> zend_result;
    fn dba_close_db1(info: *mut dba_info);
    fn dba_delete_db1(info: *mut dba_info, key: *mut zend_string) -> zend_result;
    fn dba_firstkey_db1(info: *mut dba_info) -> *mut zend_string;
    fn dba_fetch_db1(
        info: *mut dba_info,
        key: *mut zend_string,
        skip: ::core::ffi::c_int,
    ) -> *mut zend_string;
    fn dba_nextkey_db1(info: *mut dba_info) -> *mut zend_string;
    fn dba_sync_flatfile(info: *mut dba_info) -> zend_result;
    fn dba_info_flatfile(
        hnd: *const dba_handler,
        info: *mut dba_info,
    ) -> *mut ::core::ffi::c_char;
    fn dba_nextkey_flatfile(info: *mut dba_info) -> *mut zend_string;
    fn dba_firstkey_flatfile(info: *mut dba_info) -> *mut zend_string;
    fn dba_delete_flatfile(info: *mut dba_info, key: *mut zend_string) -> zend_result;
    fn dba_exists_flatfile(info: *mut dba_info, key: *mut zend_string) -> zend_result;
    fn dba_optimize_flatfile(info: *mut dba_info) -> zend_result;
    fn dba_fetch_flatfile(
        info: *mut dba_info,
        key: *mut zend_string,
        skip: ::core::ffi::c_int,
    ) -> *mut zend_string;
    fn dba_close_flatfile(info: *mut dba_info);
    fn dba_update_flatfile(
        info: *mut dba_info,
        key: *mut zend_string,
        val: *mut zend_string,
        mode: ::core::ffi::c_int,
    ) -> zend_result;
    fn dba_open_flatfile(
        info: *mut dba_info,
        error: *mut *const ::core::ffi::c_char,
    ) -> zend_result;
    fn dba_open_db4(
        info: *mut dba_info,
        error: *mut *const ::core::ffi::c_char,
    ) -> zend_result;
    fn dba_fetch_db4(
        info: *mut dba_info,
        key: *mut zend_string,
        skip: ::core::ffi::c_int,
    ) -> *mut zend_string;
    fn dba_close_db4(info: *mut dba_info);
    fn dba_info_db4(
        hnd: *const dba_handler,
        info: *mut dba_info,
    ) -> *mut ::core::ffi::c_char;
    fn dba_sync_db4(info: *mut dba_info) -> zend_result;
    fn dba_optimize_db4(info: *mut dba_info) -> zend_result;
    fn dba_delete_db4(info: *mut dba_info, key: *mut zend_string) -> zend_result;
    fn dba_nextkey_db4(info: *mut dba_info) -> *mut zend_string;
    fn dba_firstkey_db4(info: *mut dba_info) -> *mut zend_string;
    fn dba_exists_db4(info: *mut dba_info, key: *mut zend_string) -> zend_result;
    fn dba_update_db4(
        info: *mut dba_info,
        key: *mut zend_string,
        val: *mut zend_string,
        mode: ::core::ffi::c_int,
    ) -> zend_result;
    fn dba_update_inifile(
        info: *mut dba_info,
        key: *mut zend_string,
        val: *mut zend_string,
        mode: ::core::ffi::c_int,
    ) -> zend_result;
    fn dba_optimize_inifile(info: *mut dba_info) -> zend_result;
    fn dba_exists_inifile(info: *mut dba_info, key: *mut zend_string) -> zend_result;
    fn dba_info_inifile(
        hnd: *const dba_handler,
        info: *mut dba_info,
    ) -> *mut ::core::ffi::c_char;
    fn dba_sync_inifile(info: *mut dba_info) -> zend_result;
    fn dba_firstkey_inifile(info: *mut dba_info) -> *mut zend_string;
    fn dba_nextkey_inifile(info: *mut dba_info) -> *mut zend_string;
    fn dba_delete_inifile(info: *mut dba_info, key: *mut zend_string) -> zend_result;
    fn dba_fetch_inifile(
        info: *mut dba_info,
        key: *mut zend_string,
        skip: ::core::ffi::c_int,
    ) -> *mut zend_string;
    fn dba_close_inifile(info: *mut dba_info);
    fn dba_open_inifile(
        info: *mut dba_info,
        error: *mut *const ::core::ffi::c_char,
    ) -> zend_result;
    fn dba_open_tcadb(
        info: *mut dba_info,
        error: *mut *const ::core::ffi::c_char,
    ) -> zend_result;
    fn dba_close_tcadb(info: *mut dba_info);
    fn dba_update_tcadb(
        info: *mut dba_info,
        key: *mut zend_string,
        val: *mut zend_string,
        mode: ::core::ffi::c_int,
    ) -> zend_result;
    fn dba_fetch_tcadb(
        info: *mut dba_info,
        key: *mut zend_string,
        skip: ::core::ffi::c_int,
    ) -> *mut zend_string;
    fn dba_exists_tcadb(info: *mut dba_info, key: *mut zend_string) -> zend_result;
    fn dba_info_tcadb(
        hnd: *const dba_handler,
        info: *mut dba_info,
    ) -> *mut ::core::ffi::c_char;
    fn dba_sync_tcadb(info: *mut dba_info) -> zend_result;
    fn dba_optimize_tcadb(info: *mut dba_info) -> zend_result;
    fn dba_nextkey_tcadb(info: *mut dba_info) -> *mut zend_string;
    fn dba_firstkey_tcadb(info: *mut dba_info) -> *mut zend_string;
    fn dba_delete_tcadb(info: *mut dba_info, key: *mut zend_string) -> zend_result;
    fn dba_update_lmdb(
        info: *mut dba_info,
        key: *mut zend_string,
        val: *mut zend_string,
        mode: ::core::ffi::c_int,
    ) -> zend_result;
    fn dba_info_lmdb(
        hnd: *const dba_handler,
        info: *mut dba_info,
    ) -> *mut ::core::ffi::c_char;
    fn dba_sync_lmdb(info: *mut dba_info) -> zend_result;
    fn dba_optimize_lmdb(info: *mut dba_info) -> zend_result;
    fn dba_nextkey_lmdb(info: *mut dba_info) -> *mut zend_string;
    fn dba_firstkey_lmdb(info: *mut dba_info) -> *mut zend_string;
    fn dba_delete_lmdb(info: *mut dba_info, key: *mut zend_string) -> zend_result;
    fn dba_exists_lmdb(info: *mut dba_info, key: *mut zend_string) -> zend_result;
    fn dba_fetch_lmdb(
        info: *mut dba_info,
        key: *mut zend_string,
        skip: ::core::ffi::c_int,
    ) -> *mut zend_string;
    fn dba_close_lmdb(info: *mut dba_info);
    fn dba_open_lmdb(
        info: *mut dba_info,
        error: *mut *const ::core::ffi::c_char,
    ) -> zend_result;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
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
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type ssize_t = isize;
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
pub type zend_string_init_interned_func_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
>;
pub type apply_func_arg_t = Option<
    unsafe extern "C" fn(*mut zval, *mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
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
pub type rsrc_dtor_func_t = Option<unsafe extern "C" fn(*mut zend_resource) -> ()>;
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
// Hand-written bitfield accessors (round 534, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_stream {
    pub fn is_persistent(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1) as u16
    }
    pub fn set_is_persistent(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn in_free(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 1) & 3) as u16
    }
    pub fn set_in_free(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 1)) | ((value & 3) << 1);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn eof(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 3) & 1) as u16
    }
    pub fn set_eof(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn __exposed(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 4) & 1) as u16
    }
    pub fn set___exposed(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 5) & 3) as u16
    }
    pub fn set_fclose_stdiocast(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 5)) | ((value & 3) << 5);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn has_buffered_data(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 7) & 1) as u16
    }
    pub fn set_has_buffered_data(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast_flush_in_progress(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 8) & 1) as u16
    }
    pub fn set_fclose_stdiocast_flush_in_progress(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fatal_error(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 9) & 1) as u16
    }
    pub fn set_fatal_error(&mut self, value: u16) {
        let value = value as u16;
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
pub type dba_mode_t = ::core::ffi::c_uint;
pub const DBA_CREAT: dba_mode_t = 4;
pub const DBA_TRUNC: dba_mode_t = 3;
pub const DBA_WRITER: dba_mode_t = 2;
pub const DBA_READER: dba_mode_t = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dba_lock {
    pub fp: *mut php_stream,
    pub mode: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dba_info {
    pub dbf: *mut ::core::ffi::c_void,
    pub path: *mut zend_string,
    pub mode: dba_mode_t,
    pub fp: *mut php_stream,
    pub fd: ::core::ffi::c_int,
    pub file_permission: ::core::ffi::c_int,
    pub map_size: zend_long,
    pub driver_flags: zend_long,
    pub flags: ::core::ffi::c_int,
    pub hnd: *const dba_handler,
    pub lock: dba_lock,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dba_handler {
    pub name: *const ::core::ffi::c_char,
    pub flags: ::core::ffi::c_int,
    pub open: Option<
        unsafe extern "C" fn(
            *mut dba_info,
            *mut *const ::core::ffi::c_char,
        ) -> zend_result,
    >,
    pub close: Option<unsafe extern "C" fn(*mut dba_info) -> ()>,
    pub fetch: Option<
        unsafe extern "C" fn(
            *mut dba_info,
            *mut zend_string,
            ::core::ffi::c_int,
        ) -> *mut zend_string,
    >,
    pub update: Option<
        unsafe extern "C" fn(
            *mut dba_info,
            *mut zend_string,
            *mut zend_string,
            ::core::ffi::c_int,
        ) -> zend_result,
    >,
    pub exists: Option<
        unsafe extern "C" fn(*mut dba_info, *mut zend_string) -> zend_result,
    >,
    pub delete: Option<
        unsafe extern "C" fn(*mut dba_info, *mut zend_string) -> zend_result,
    >,
    pub firstkey: Option<unsafe extern "C" fn(*mut dba_info) -> *mut zend_string>,
    pub nextkey: Option<unsafe extern "C" fn(*mut dba_info) -> *mut zend_string>,
    pub optimize: Option<unsafe extern "C" fn(*mut dba_info) -> zend_result>,
    pub sync: Option<unsafe extern "C" fn(*mut dba_info) -> zend_result>,
    pub info: Option<
        unsafe extern "C" fn(
            *const dba_handler,
            *mut dba_info,
        ) -> *mut ::core::ffi::c_char,
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dba_connection {
    pub info: *mut dba_info,
    pub hash: *mut zend_string,
    pub std: zend_object,
}
pub type zend_dba_globals = _zend_dba_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_dba_globals {
    pub default_handler: *const ::core::ffi::c_char,
    pub default_hptr: *const dba_handler,
    pub connections: HashTable,
    pub connection_counter: ::core::ffi::c_uint,
}
pub const _ZEND_TYPE_NULLABLE_BIT: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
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
    if php_zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_ACC_FINAL: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 5 as ::core::ffi::c_int;
pub const ZEND_ACC_USE_GUARDS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 30 as ::core::ffi::c_int;
pub const ZEND_ACC_NO_DYNAMIC_PROPERTIES: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_int;
pub const ZEND_ACC_NOT_SERIALIZABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 29 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn add_assoc_string(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
) {
    add_assoc_string_ex(arg, key, strlen(key), str);
}
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CLASS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CLASS_OR_NULL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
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
    if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = (*arg).value.lval;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = 1 as ::core::ffi::c_int != 0;
        *dest = 0 as zend_long;
    } else if frameless {
        return zend_flf_parse_arg_long_slow(arg, dest, arg_num)
    } else {
        return zend_parse_arg_long_slow(arg, dest, arg_num)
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
unsafe extern "C" fn zend_parse_arg_object(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut ce: *mut zend_class_entry,
    mut check_null: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && (php_zend_type_core::ptr_is_absent(ce.is_null())
            || (instanceof_function((*(*arg).value.obj).ce, ce) as ::core::ffi::c_int
                != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
    {
        *dest = arg;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<zval>();
    } else {
        return 0 as ::core::ffi::c_int != 0
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_array_ht_or_str(
    mut arg: *mut zval,
    mut dest_ht: *mut *mut HashTable,
    mut dest_str: *mut *mut zend_string,
    mut allow_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        *dest_str = (*arg).value.str_0 as *mut zend_string;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest_ht = (*arg).value.arr as *mut HashTable;
        *dest_str = ::core::ptr::null_mut::<zend_string>();
    } else if php_zend_type_core::value_is_nonzero(allow_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        *dest_str = ::core::ptr::null_mut::<zend_string>();
    } else {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        return zend_parse_arg_str_slow(arg, dest_str, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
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
pub const ZEND_HASH_APPLY_KEEP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_REMOVE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_exists(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> bool {
    return !zend_hash_find(ht, key).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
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
unsafe extern "C" fn zval_try_get_string(mut op: *mut zval) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut ret: *mut zend_string = zend_string_copy(
            (*op).value.str_0 as *mut zend_string,
        ) as *mut zend_string;
        return ret;
    } else {
        return zval_try_get_string_func(op)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_object_properties_size(
    mut ce: *mut zend_class_entry,
) -> size_t {
    return (::core::mem::size_of::<zval>() as size_t)
        .wrapping_mul(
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
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 16 as size_t
        {
            _emalloc_16()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 24 as size_t
        {
            _emalloc_24()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 32 as size_t
        {
            _emalloc_32()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 40 as size_t
        {
            _emalloc_40()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 48 as size_t
        {
            _emalloc_48()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 56 as size_t
        {
            _emalloc_56()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 64 as size_t
        {
            _emalloc_64()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 80 as size_t
        {
            _emalloc_80()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 96 as size_t
        {
            _emalloc_96()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 112 as size_t
        {
            _emalloc_112()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 128 as size_t
        {
            _emalloc_128()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 160 as size_t
        {
            _emalloc_160()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 192 as size_t
        {
            _emalloc_192()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 224 as size_t
        {
            _emalloc_224()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 256 as size_t
        {
            _emalloc_256()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 320 as size_t
        {
            _emalloc_320()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 384 as size_t
        {
            _emalloc_384()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 448 as size_t
        {
            _emalloc_448()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 512 as size_t
        {
            _emalloc_512()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 640 as size_t
        {
            _emalloc_640()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 768 as size_t
        {
            _emalloc_768()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 896 as size_t
        {
            _emalloc_896()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= ZEND_MM_MAX_LARGE_SIZE
        {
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
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_PERSISTENT: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int = PHP_STREAM_FREE_CALL_DTOR
    | PHP_STREAM_FREE_RELEASE_STREAM;
pub const PHP_STREAM_FREE_CLOSE_PERSISTENT: ::core::ffi::c_int = PHP_STREAM_FREE_CLOSE
    | PHP_STREAM_FREE_PERSISTENT;
pub const PHP_STREAM_OPTION_LOCKING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const PHP_STREAM_LOCK_SUPPORTED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const STREAM_OPEN_PERSISTENT: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
pub const O_APPEND: ::core::ffi::c_int = 0o2000 as ::core::ffi::c_int;
pub const F_GETFL: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const F_SETFL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const LOCK_SH: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const LOCK_EX: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const LOCK_NB: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const PHP_DBA_VERSION: [::core::ffi::c_char; 11] = PHP_VERSION;
pub const DBA_DEFAULT_DRIVER_FLAGS: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const DBA_LOCK_READER: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const DBA_LOCK_WRITER: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const DBA_LOCK_CREAT: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const DBA_LOCK_TRUNC: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const DBA_LOCK_ALL: ::core::ffi::c_int = DBA_LOCK_READER | DBA_LOCK_WRITER
    | DBA_LOCK_CREAT | DBA_LOCK_TRUNC;
pub const DBA_STREAM_OPEN: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const DBA_PERSISTENT: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const DBA_CAST_AS_FD: ::core::ffi::c_int = 0x50 as ::core::ffi::c_int;
pub const DBA_NO_APPEND: ::core::ffi::c_int = 0xd0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut dba_globals: zend_dba_globals = _zend_dba_globals {
    default_handler: ::core::ptr::null::<::core::ffi::c_char>(),
    default_hptr: ::core::ptr::null::<dba_handler>(),
    connections: _zend_array {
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
    connection_counter: 0,
};
#[no_mangle]
pub static mut dba_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: ::core::ptr::null::<_zend_module_dep>(),
        name: b"dba\0" as *const u8 as *const ::core::ffi::c_char,
        functions: &raw const ext_functions as *const _zend_function_entry,
        module_startup_func: Some(
            zm_startup_dba
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        module_shutdown_func: Some(
            zm_shutdown_dba
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        request_startup_func: None,
        request_shutdown_func: None,
        info_func: Some(
            zm_info_dba as unsafe extern "C" fn(*mut zend_module_entry) -> (),
        ),
        version: PHP_DBA_VERSION.as_ptr(),
        globals_size: ::core::mem::size_of::<zend_dba_globals>() as size_t,
        globals_ptr: &raw const dba_globals as *mut zend_dba_globals
            as *mut ::core::ffi::c_void,
        globals_ctor: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_dba_globals) -> ()>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        >(
            Some(
                zm_globals_ctor_dba as unsafe extern "C" fn(*mut zend_dba_globals) -> (),
            ),
        ),
        globals_dtor: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_dba_globals) -> ()>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        >(
            Some(
                zm_globals_dtor_dba as unsafe extern "C" fn(*mut zend_dba_globals) -> (),
            ),
        ),
        post_deactivate_func: None,
        module_started: 0 as ::core::ffi::c_int,
        type_0: 0 as ::core::ffi::c_uchar,
        handle: NULL_0,
        module_number: 0 as ::core::ffi::c_int,
        build_id: b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
unsafe extern "C" fn php_dba_make_key(mut key: *const HashTable) -> *mut zend_string {
    let mut group: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut name: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut group_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut name_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut pos: HashPosition = 0;
    if zend_hash_num_elements(key) != 2 as uint32_t {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"must have exactly two elements: \"key\" and \"name\"\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    zend_hash_internal_pointer_reset_ex(key, &raw mut pos);
    group = zend_hash_get_current_data_ex(key, &raw mut pos) as *mut zval;
    group_str = zval_try_get_string(group as *mut zval);
    if php_zend_type_core::ptr_is_absent(group_str.is_null()) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    zend_hash_move_forward_ex(key, &raw mut pos);
    name = zend_hash_get_current_data_ex(key, &raw mut pos) as *mut zval;
    name_str = zval_try_get_string(name as *mut zval);
    if php_zend_type_core::ptr_is_absent(name_str.is_null()) {
        zend_string_release_ex(group_str as *mut zend_string, false_0 != 0);
        return ::core::ptr::null_mut::<zend_string>();
    }
    if php_zend_type_core::value_is_zero((*group_str).len) {
        zend_string_release_ex(group_str as *mut zend_string, false_0 != 0);
        return name_str;
    }
    let mut key_str: *mut zend_string = zend_strpprintf(
        0 as size_t,
        b"[%s]%s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*group_str).val as *mut ::core::ffi::c_char,
        &raw mut (*name_str).val as *mut ::core::ffi::c_char,
    );
    zend_string_release_ex(group_str as *mut zend_string, false_0 != 0);
    zend_string_release_ex(name_str as *mut zend_string, false_0 != 0);
    return key_str;
}
static mut handler: [dba_handler; 12] = unsafe {
    [
        dba_handler {
            name: b"gdbm\0" as *const u8 as *const ::core::ffi::c_char,
            flags: 0 as ::core::ffi::c_int,
            open: Some(
                dba_open_gdbm
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut *const ::core::ffi::c_char,
                    ) -> zend_result,
            ),
            close: Some(dba_close_gdbm as unsafe extern "C" fn(*mut dba_info) -> ()),
            fetch: Some(
                dba_fetch_gdbm
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> *mut zend_string,
            ),
            update: Some(
                dba_update_gdbm
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> zend_result,
            ),
            exists: Some(
                dba_exists_gdbm
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            delete: Some(
                dba_delete_gdbm
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            firstkey: Some(
                dba_firstkey_gdbm
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            nextkey: Some(
                dba_nextkey_gdbm
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            optimize: Some(
                dba_optimize_gdbm as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            sync: Some(
                dba_sync_gdbm as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            info: Some(
                dba_info_gdbm
                    as unsafe extern "C" fn(
                        *const dba_handler,
                        *mut dba_info,
                    ) -> *mut ::core::ffi::c_char,
            ),
        },
        dba_handler {
            name: b"dbm\0" as *const u8 as *const ::core::ffi::c_char,
            flags: 0x1 as ::core::ffi::c_int | 0x2 as ::core::ffi::c_int
                | 0x4 as ::core::ffi::c_int | 0x8 as ::core::ffi::c_int,
            open: Some(
                dba_open_dbm
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut *const ::core::ffi::c_char,
                    ) -> zend_result,
            ),
            close: Some(dba_close_dbm as unsafe extern "C" fn(*mut dba_info) -> ()),
            fetch: Some(
                dba_fetch_dbm
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> *mut zend_string,
            ),
            update: Some(
                dba_update_dbm
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> zend_result,
            ),
            exists: Some(
                dba_exists_dbm
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            delete: Some(
                dba_delete_dbm
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            firstkey: Some(
                dba_firstkey_dbm
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            nextkey: Some(
                dba_nextkey_dbm
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            optimize: Some(
                dba_optimize_dbm as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            sync: Some(
                dba_sync_dbm as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            info: Some(
                dba_info_dbm
                    as unsafe extern "C" fn(
                        *const dba_handler,
                        *mut dba_info,
                    ) -> *mut ::core::ffi::c_char,
            ),
        },
        dba_handler {
            name: b"ndbm\0" as *const u8 as *const ::core::ffi::c_char,
            flags: 0x1 as ::core::ffi::c_int | 0x2 as ::core::ffi::c_int
                | 0x4 as ::core::ffi::c_int | 0x8 as ::core::ffi::c_int,
            open: Some(
                dba_open_ndbm
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut *const ::core::ffi::c_char,
                    ) -> zend_result,
            ),
            close: Some(dba_close_ndbm as unsafe extern "C" fn(*mut dba_info) -> ()),
            fetch: Some(
                dba_fetch_ndbm
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> *mut zend_string,
            ),
            update: Some(
                dba_update_ndbm
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> zend_result,
            ),
            exists: Some(
                dba_exists_ndbm
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            delete: Some(
                dba_delete_ndbm
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            firstkey: Some(
                dba_firstkey_ndbm
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            nextkey: Some(
                dba_nextkey_ndbm
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            optimize: Some(
                dba_optimize_ndbm as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            sync: Some(
                dba_sync_ndbm as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            info: Some(
                dba_info_ndbm
                    as unsafe extern "C" fn(
                        *const dba_handler,
                        *mut dba_info,
                    ) -> *mut ::core::ffi::c_char,
            ),
        },
        dba_handler {
            name: b"cdb\0" as *const u8 as *const ::core::ffi::c_char,
            flags: 0x10 as ::core::ffi::c_int
                | (0x1 as ::core::ffi::c_int | 0x2 as ::core::ffi::c_int
                    | 0x4 as ::core::ffi::c_int | 0x8 as ::core::ffi::c_int),
            open: Some(
                dba_open_cdb
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut *const ::core::ffi::c_char,
                    ) -> zend_result,
            ),
            close: Some(dba_close_cdb as unsafe extern "C" fn(*mut dba_info) -> ()),
            fetch: Some(
                dba_fetch_cdb
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> *mut zend_string,
            ),
            update: Some(
                dba_update_cdb
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> zend_result,
            ),
            exists: Some(
                dba_exists_cdb
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            delete: Some(
                dba_delete_cdb
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            firstkey: Some(
                dba_firstkey_cdb
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            nextkey: Some(
                dba_nextkey_cdb
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            optimize: Some(
                dba_optimize_cdb as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            sync: Some(
                dba_sync_cdb as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            info: Some(
                dba_info_cdb
                    as unsafe extern "C" fn(
                        *const dba_handler,
                        *mut dba_info,
                    ) -> *mut ::core::ffi::c_char,
            ),
        },
        dba_handler {
            name: b"cdb_make\0" as *const u8 as *const ::core::ffi::c_char,
            flags: 0x10 as ::core::ffi::c_int
                | (0x1 as ::core::ffi::c_int | 0x2 as ::core::ffi::c_int
                    | 0x4 as ::core::ffi::c_int | 0x8 as ::core::ffi::c_int),
            open: Some(
                dba_open_cdb
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut *const ::core::ffi::c_char,
                    ) -> zend_result,
            ),
            close: Some(dba_close_cdb as unsafe extern "C" fn(*mut dba_info) -> ()),
            fetch: Some(
                dba_fetch_cdb
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> *mut zend_string,
            ),
            update: Some(
                dba_update_cdb
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> zend_result,
            ),
            exists: Some(
                dba_exists_cdb
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            delete: Some(
                dba_delete_cdb
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            firstkey: Some(
                dba_firstkey_cdb
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            nextkey: Some(
                dba_nextkey_cdb
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            optimize: Some(
                dba_optimize_cdb as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            sync: Some(
                dba_sync_cdb as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            info: Some(
                dba_info_cdb
                    as unsafe extern "C" fn(
                        *const dba_handler,
                        *mut dba_info,
                    ) -> *mut ::core::ffi::c_char,
            ),
        },
        dba_handler {
            name: b"db1\0" as *const u8 as *const ::core::ffi::c_char,
            flags: 0x1 as ::core::ffi::c_int | 0x2 as ::core::ffi::c_int
                | 0x4 as ::core::ffi::c_int | 0x8 as ::core::ffi::c_int,
            open: Some(
                dba_open_db1
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut *const ::core::ffi::c_char,
                    ) -> zend_result,
            ),
            close: Some(dba_close_db1 as unsafe extern "C" fn(*mut dba_info) -> ()),
            fetch: Some(
                dba_fetch_db1
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> *mut zend_string,
            ),
            update: Some(
                dba_update_db1
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> zend_result,
            ),
            exists: Some(
                dba_exists_db1
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            delete: Some(
                dba_delete_db1
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            firstkey: Some(
                dba_firstkey_db1
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            nextkey: Some(
                dba_nextkey_db1
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            optimize: Some(
                dba_optimize_db1 as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            sync: Some(
                dba_sync_db1 as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            info: Some(
                dba_info_db1
                    as unsafe extern "C" fn(
                        *const dba_handler,
                        *mut dba_info,
                    ) -> *mut ::core::ffi::c_char,
            ),
        },
        dba_handler {
            name: b"db4\0" as *const u8 as *const ::core::ffi::c_char,
            flags: 0x1 as ::core::ffi::c_int | 0x2 as ::core::ffi::c_int
                | 0x4 as ::core::ffi::c_int | 0x8 as ::core::ffi::c_int,
            open: Some(
                dba_open_db4
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut *const ::core::ffi::c_char,
                    ) -> zend_result,
            ),
            close: Some(dba_close_db4 as unsafe extern "C" fn(*mut dba_info) -> ()),
            fetch: Some(
                dba_fetch_db4
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> *mut zend_string,
            ),
            update: Some(
                dba_update_db4
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> zend_result,
            ),
            exists: Some(
                dba_exists_db4
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            delete: Some(
                dba_delete_db4
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            firstkey: Some(
                dba_firstkey_db4
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            nextkey: Some(
                dba_nextkey_db4
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            optimize: Some(
                dba_optimize_db4 as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            sync: Some(
                dba_sync_db4 as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            info: Some(
                dba_info_db4
                    as unsafe extern "C" fn(
                        *const dba_handler,
                        *mut dba_info,
                    ) -> *mut ::core::ffi::c_char,
            ),
        },
        dba_handler {
            name: b"inifile\0" as *const u8 as *const ::core::ffi::c_char,
            flags: 0x10 as ::core::ffi::c_int
                | (0x1 as ::core::ffi::c_int | 0x2 as ::core::ffi::c_int
                    | 0x4 as ::core::ffi::c_int | 0x8 as ::core::ffi::c_int)
                | 0x50 as ::core::ffi::c_int,
            open: Some(
                dba_open_inifile
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut *const ::core::ffi::c_char,
                    ) -> zend_result,
            ),
            close: Some(dba_close_inifile as unsafe extern "C" fn(*mut dba_info) -> ()),
            fetch: Some(
                dba_fetch_inifile
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> *mut zend_string,
            ),
            update: Some(
                dba_update_inifile
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> zend_result,
            ),
            exists: Some(
                dba_exists_inifile
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            delete: Some(
                dba_delete_inifile
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            firstkey: Some(
                dba_firstkey_inifile
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            nextkey: Some(
                dba_nextkey_inifile
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            optimize: Some(
                dba_optimize_inifile
                    as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            sync: Some(
                dba_sync_inifile as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            info: Some(
                dba_info_inifile
                    as unsafe extern "C" fn(
                        *const dba_handler,
                        *mut dba_info,
                    ) -> *mut ::core::ffi::c_char,
            ),
        },
        dba_handler {
            name: b"flatfile\0" as *const u8 as *const ::core::ffi::c_char,
            flags: 0x10 as ::core::ffi::c_int
                | (0x1 as ::core::ffi::c_int | 0x2 as ::core::ffi::c_int
                    | 0x4 as ::core::ffi::c_int | 0x8 as ::core::ffi::c_int)
                | 0xd0 as ::core::ffi::c_int,
            open: Some(
                dba_open_flatfile
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut *const ::core::ffi::c_char,
                    ) -> zend_result,
            ),
            close: Some(dba_close_flatfile as unsafe extern "C" fn(*mut dba_info) -> ()),
            fetch: Some(
                dba_fetch_flatfile
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> *mut zend_string,
            ),
            update: Some(
                dba_update_flatfile
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> zend_result,
            ),
            exists: Some(
                dba_exists_flatfile
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            delete: Some(
                dba_delete_flatfile
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            firstkey: Some(
                dba_firstkey_flatfile
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            nextkey: Some(
                dba_nextkey_flatfile
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            optimize: Some(
                dba_optimize_flatfile
                    as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            sync: Some(
                dba_sync_flatfile as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            info: Some(
                dba_info_flatfile
                    as unsafe extern "C" fn(
                        *const dba_handler,
                        *mut dba_info,
                    ) -> *mut ::core::ffi::c_char,
            ),
        },
        dba_handler {
            name: b"tcadb\0" as *const u8 as *const ::core::ffi::c_char,
            flags: 0x1 as ::core::ffi::c_int | 0x2 as ::core::ffi::c_int
                | 0x4 as ::core::ffi::c_int | 0x8 as ::core::ffi::c_int,
            open: Some(
                dba_open_tcadb
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut *const ::core::ffi::c_char,
                    ) -> zend_result,
            ),
            close: Some(dba_close_tcadb as unsafe extern "C" fn(*mut dba_info) -> ()),
            fetch: Some(
                dba_fetch_tcadb
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> *mut zend_string,
            ),
            update: Some(
                dba_update_tcadb
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> zend_result,
            ),
            exists: Some(
                dba_exists_tcadb
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            delete: Some(
                dba_delete_tcadb
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            firstkey: Some(
                dba_firstkey_tcadb
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            nextkey: Some(
                dba_nextkey_tcadb
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            optimize: Some(
                dba_optimize_tcadb as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            sync: Some(
                dba_sync_tcadb as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            info: Some(
                dba_info_tcadb
                    as unsafe extern "C" fn(
                        *const dba_handler,
                        *mut dba_info,
                    ) -> *mut ::core::ffi::c_char,
            ),
        },
        dba_handler {
            name: b"lmdb\0" as *const u8 as *const ::core::ffi::c_char,
            flags: 0 as ::core::ffi::c_int,
            open: Some(
                dba_open_lmdb
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut *const ::core::ffi::c_char,
                    ) -> zend_result,
            ),
            close: Some(dba_close_lmdb as unsafe extern "C" fn(*mut dba_info) -> ()),
            fetch: Some(
                dba_fetch_lmdb
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> *mut zend_string,
            ),
            update: Some(
                dba_update_lmdb
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                        *mut zend_string,
                        ::core::ffi::c_int,
                    ) -> zend_result,
            ),
            exists: Some(
                dba_exists_lmdb
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            delete: Some(
                dba_delete_lmdb
                    as unsafe extern "C" fn(
                        *mut dba_info,
                        *mut zend_string,
                    ) -> zend_result,
            ),
            firstkey: Some(
                dba_firstkey_lmdb
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            nextkey: Some(
                dba_nextkey_lmdb
                    as unsafe extern "C" fn(*mut dba_info) -> *mut zend_string,
            ),
            optimize: Some(
                dba_optimize_lmdb as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            sync: Some(
                dba_sync_lmdb as unsafe extern "C" fn(*mut dba_info) -> zend_result,
            ),
            info: Some(
                dba_info_lmdb
                    as unsafe extern "C" fn(
                        *const dba_handler,
                        *mut dba_info,
                    ) -> *mut ::core::ffi::c_char,
            ),
        },
        dba_handler {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            flags: 0 as ::core::ffi::c_int,
            open: None,
            close: None,
            fetch: None,
            update: None,
            exists: None,
            delete: None,
            firstkey: None,
            nextkey: None,
            optimize: None,
            sync: None,
            info: None,
        },
    ]
};
static mut le_pdb: ::core::ffi::c_int = 0;
static mut dba_connection_ce: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut dba_connection_object_handlers: zend_object_handlers = _zend_object_handlers {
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
unsafe extern "C" fn dba_close_info(mut info: *mut dba_info) {
    if php_zend_type_core::ptr_is_present((*info).hnd.is_null()) {
        (*(*info).hnd).close.expect("non-null function pointer")(info);
        (*info).hnd = ::core::ptr::null::<dba_handler>();
    }
    zend_string_release_ex(
        (*info).path as *mut zend_string,
        php_zend_type_core::flags_any_set((*info).flags, DBA_PERSISTENT),
    );
    (*info).path = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_present((*info).fp.is_null()) && (*info).fp != (*info).lock.fp {
        if php_zend_type_core::flags_any_set((*info).flags, DBA_PERSISTENT) {
            _php_stream_free((*info).fp, PHP_STREAM_FREE_CLOSE_PERSISTENT);
        } else {
            _php_stream_free(
                (*info).fp,
                1 as ::core::ffi::c_int | 2 as ::core::ffi::c_int
                    | 8 as ::core::ffi::c_int,
            );
        }
    }
    if php_zend_type_core::ptr_is_present((*info).lock.fp.is_null()) {
        if php_zend_type_core::flags_any_set((*info).flags, DBA_PERSISTENT) {
            _php_stream_free((*info).lock.fp, PHP_STREAM_FREE_CLOSE_PERSISTENT);
        } else {
            _php_stream_free(
                (*info).lock.fp,
                1 as ::core::ffi::c_int | 2 as ::core::ffi::c_int
                    | 8 as ::core::ffi::c_int,
            );
        }
    }
    if (*info).flags & 0x20 as ::core::ffi::c_int != 0 {
        free(info as *mut ::core::ffi::c_void);
    } else {
        _efree(info as *mut ::core::ffi::c_void);
    };
    info = ::core::ptr::null_mut::<dba_info>();
}
unsafe extern "C" fn dba_info_shares_stream(mut info: *const dba_info) -> bool {
    let mut __ht: *const HashTable = &raw mut executor_globals.persistent_list;
    let mut _count: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
    while php_zend_type_core::value_is_positive(_count) {
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            let mut le: *mut zend_resource = (*_z).value.ptr as *mut zend_resource;
            if !((*le).type_0 != le_pdb || php_zend_type_core::ptr_is_absent((*le).ptr.is_null())
                || (*le).ptr == info as *mut ::core::ffi::c_void)
            {
                let mut other: *const dba_info = (*le).ptr as *const dba_info;
                if php_zend_type_core::ptr_is_present((*info).fp.is_null())
                    && ((*info).fp == (*other).fp || (*info).fp == (*other).lock.fp)
                    || php_zend_type_core::ptr_is_present((*info).lock.fp.is_null())
                        && ((*info).lock.fp == (*other).fp
                            || (*info).lock.fp == (*other).lock.fp)
                {
                    return true_0 != 0;
                }
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    return false_0 != 0;
}
unsafe extern "C" fn remove_pconnection_from_list(
    mut zv: *mut zval,
    mut p: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut le: *mut zend_resource = (*zv).value.res;
    if (*le).ptr == p {
        return ZEND_HASH_APPLY_REMOVE;
    }
    return ZEND_HASH_APPLY_KEEP;
}
unsafe extern "C" fn close_pconnection(mut rsrc: *mut zend_resource) {
    let mut info: *mut dba_info = (*rsrc).ptr as *mut dba_info;
    dba_close_info(info);
    (*rsrc).ptr = NULL_0;
}
unsafe extern "C" fn dba_close_connection(mut connection: *mut dba_connection) {
    let mut persistent: bool = php_zend_type_core::flags_any_set((*(*connection).info).flags, DBA_PERSISTENT);
    if !persistent {
        dba_close_info((*connection).info);
    } else if php_zend_type_core::ptr_is_present((*connection).hash.is_null()) {
        let mut le: *mut zend_resource = zend_hash_find_ptr(
            &raw mut executor_globals.persistent_list,
            (*connection).hash as *mut zend_string,
        ) as *mut zend_resource;
        if php_zend_type_core::ptr_is_present(le.is_null()) {
            zend_gc_delref(&raw mut (*le).gc);
        }
    }
    (*connection).info = ::core::ptr::null_mut::<dba_info>();
    if php_zend_type_core::ptr_is_present((*connection).hash.is_null()) {
        zend_hash_del(
            &raw mut dba_globals.connections,
            (*connection).hash as *mut zend_string,
        );
        zend_string_release_ex((*connection).hash as *mut zend_string, persistent);
        (*connection).hash = ::core::ptr::null_mut::<zend_string>();
    }
}
unsafe extern "C" fn dba_connection_create_object(
    mut class_type: *mut zend_class_entry,
) -> *mut zend_object {
    let mut intern: *mut dba_connection = zend_object_alloc(
        ::core::mem::size_of::<dba_connection>() as size_t,
        class_type,
    ) as *mut dba_connection;
    zend_object_std_init(&raw mut (*intern).std, class_type);
    object_properties_init(&raw mut (*intern).std, class_type);
    return &raw mut (*intern).std;
}
unsafe extern "C" fn dba_connection_get_constructor(
    mut object: *mut zend_object,
) -> *mut zend_function {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Cannot directly construct Dba\\Connection, use dba_open() or dba_popen() instead\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    return ::core::ptr::null_mut::<zend_function>();
}
unsafe extern "C" fn dba_connection_cast_object(
    mut obj: *mut zend_object,
    mut result: *mut zval,
    mut type_0: ::core::ffi::c_int,
) -> zend_result {
    if type_0 == IS_LONG {
        let mut __z: *mut zval = result;
        (*__z).value.lval = (*obj).handle as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return SUCCESS;
    }
    return zend_std_cast_object_tostring(obj, result as *mut zval, type_0);
}
#[inline]
unsafe extern "C" fn dba_connection_from_obj(
    mut obj: *mut zend_object,
) -> *mut dba_connection {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(16 as ::core::ffi::c_ulong as isize)) as *mut dba_connection;
}
unsafe extern "C" fn dba_connection_free_obj(mut obj: *mut zend_object) {
    let mut connection: *mut dba_connection = dba_connection_from_obj(obj);
    if php_zend_type_core::ptr_is_present((*connection).info.is_null()) {
        dba_close_connection(connection);
    }
    zend_object_std_dtor(&raw mut (*connection).std);
}
unsafe extern "C" fn OnUpdateDefaultHandler(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut hptr: *const dba_handler = ::core::ptr::null::<dba_handler>();
    if php_zend_type_core::value_is_zero((*new_value).len) {
        dba_globals.default_hptr = ::core::ptr::null::<dba_handler>();
        return OnUpdateString(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
    }
    hptr = &raw const handler as *const dba_handler;
    while php_zend_type_core::ptr_is_present((*hptr).name.is_null())
        && strcasecmp(
            (*hptr).name,
            &raw mut (*new_value).val as *mut ::core::ffi::c_char,
        ) != 0
    {
        hptr = hptr.offset(1);
    }
    if php_zend_type_core::ptr_is_absent((*hptr).name.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"No such handler: %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*new_value).val as *mut ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    dba_globals.default_hptr = hptr;
    return OnUpdateString(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
}
pub static mut ini_entries: [zend_ini_entry_def; 2] = [_zend_ini_entry_def {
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
pub unsafe extern "C" fn zm_globals_ctor_dba(mut dba_globals_0: *mut zend_dba_globals) {
    (*dba_globals_0).default_handler = b"\0" as *const u8 as *const ::core::ffi::c_char;
    (*dba_globals_0).default_hptr = ::core::ptr::null::<dba_handler>();
    _zend_hash_init(
        &raw mut (*dba_globals_0).connections,
        0 as uint32_t,
        None,
        1 as ::core::ffi::c_int != 0,
    );
}
unsafe extern "C" fn zm_globals_dtor_dba(mut dba_globals_0: *mut zend_dba_globals) {
    zend_hash_destroy(&raw mut (*dba_globals_0).connections);
}
#[no_mangle]
pub unsafe extern "C" fn zm_startup_dba(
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
        zm_globals_ctor_dba(&raw mut dba_globals);
        zend_register_ini_entries_ex(
            &raw const ini_entries as *const zend_ini_entry_def,
            module_number,
            type_0,
        );
    }
    // Round 534: REGISTER_INI_ENTRIES stripped from the
    // per-request MINIT; the dba ini table (1 entry:
    // dba.default_handler) registers Once in the harness
    // INI_INIT, like the other extensions.
    le_pdb = zend_register_list_destructors_ex(
        None,
        Some(close_pconnection as unsafe extern "C" fn(*mut zend_resource) -> ()),
        b"dba persistent\0" as *const u8 as *const ::core::ffi::c_char,
        module_number,
    );
    register_dba_symbols(module_number);
    dba_connection_ce = register_class_Dba_Connection();
    (*dba_connection_ce).c2rust_unnamed_0.create_object = Some(
        dba_connection_create_object
            as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    ) as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*dba_connection_ce).default_object_handlers = &raw mut dba_connection_object_handlers;
    memcpy(
        &raw mut dba_connection_object_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    dba_connection_object_handlers.offset = 16 as ::core::ffi::c_ulong
        as ::core::ffi::c_int;
    dba_connection_object_handlers.free_obj = Some(
        dba_connection_free_obj as unsafe extern "C" fn(*mut zend_object) -> (),
    ) as zend_object_free_obj_t;
    dba_connection_object_handlers.get_constructor = Some(
        dba_connection_get_constructor
            as unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
    ) as zend_object_get_constructor_t;
    dba_connection_object_handlers.clone_obj = None;
    dba_connection_object_handlers.cast_object = Some(
        dba_connection_cast_object
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zval,
                ::core::ffi::c_int,
            ) -> zend_result,
    ) as zend_object_cast_t;
    dba_connection_object_handlers.compare = Some(
        zend_objects_not_comparable
            as unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
    ) as zend_object_compare_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_shutdown_dba(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    zend_unregister_ini_entries_ex(module_number, type_0);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_info_dba(mut zend_module: *mut zend_module_entry) {
    let mut handlers: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut hptr: *const dba_handler = &raw const handler as *const dba_handler;
    while php_zend_type_core::ptr_is_present((*hptr).name.is_null()) {
        smart_str_appends(&raw mut handlers, (*hptr).name);
        smart_str_appendc(&raw mut handlers, ' ' as i32 as ::core::ffi::c_char);
        hptr = hptr.offset(1);
    }
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"DBA support\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_present(handlers.s.is_null()) {
        smart_str_0(&raw mut handlers);
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Supported handlers\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*handlers.s).val as *mut ::core::ffi::c_char,
        );
        smart_str_free(&raw mut handlers);
    } else {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Supported handlers\0" as *const u8 as *const ::core::ffi::c_char,
            b"none\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    php_info_print_table_end();
    display_ini_entries(zend_module);
}
unsafe extern "C" fn php_dba_update(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut mode: ::core::ffi::c_int,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut info: *mut dba_info = ::core::ptr::null_mut::<dba_info>();
    let mut key_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut key_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut value: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 3 as uint32_t;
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
    let mut current_block_103: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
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
                current_block_103 = 16593409533420678784;
            } else {
                current_block_103 = 5601891728916014340;
            }
        } else {
            current_block_103 = 5601891728916014340;
        }
        match current_block_103 {
            16593409533420678784 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_array_ht_or_str(
                    _arg,
                    &raw mut key_ht,
                    &raw mut key_str,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_103 = 16593409533420678784;
                        } else {
                            current_block_103 = 14945149239039849694;
                        }
                    } else {
                        current_block_103 = 14945149239039849694;
                    }
                    match current_block_103 {
                        16593409533420678784 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut value,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_103 = 16593409533420678784;
                                    } else {
                                        current_block_103 = 6033931424626438518;
                                    }
                                } else {
                                    current_block_103 = 6033931424626438518;
                                }
                                match current_block_103 {
                                    16593409533420678784 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_object(
                                            _arg,
                                            &raw mut id,
                                            dba_connection_ce,
                                            0 as ::core::ffi::c_int != 0,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            if php_zend_type_core::ptr_is_present(dba_connection_ce.is_null()) {
                                                _error = &raw mut (*(*dba_connection_ce).name).val
                                                    as *mut ::core::ffi::c_char;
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
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    info = (*dba_connection_from_obj((*id).value.obj as *mut zend_object)).info;
    if php_zend_type_core::ptr_is_absent(info.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"DBA connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*info).mode as ::core::ffi::c_uint
        != DBA_WRITER as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*info).mode as ::core::ffi::c_uint
            != DBA_TRUNC as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*info).mode as ::core::ffi::c_uint
            != DBA_CREAT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Cannot perform a modification on a readonly database\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(key_ht.is_null()) {
        key_str = php_dba_make_key(key_ht);
        if php_zend_type_core::ptr_is_absent(key_str.is_null()) {
            return;
        }
    }
    (*return_value).u1.type_info = (if (*(*info).hnd)
        .update
        .expect("non-null function pointer")(info, key_str, value, mode)
        as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    if php_zend_type_core::ptr_is_present(key_ht.is_null()) {
        zend_string_release_ex(key_str as *mut zend_string, false_0 != 0);
    }
}
unsafe extern "C" fn php_dba_find(mut path: *const zend_string) -> *mut dba_info {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut __ht: *const HashTable = &raw mut dba_globals.connections;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            zv = _z;
            let mut info: *mut dba_info = (*dba_connection_from_obj(
                (*zv).value.obj as *mut zend_object,
            ))
                .info;
            if php_zend_type_core::ptr_is_present(info.is_null())
                && zend_string_equals(path as *const zend_string, (*info).path)
                    as ::core::ffi::c_int != 0
            {
                return info;
            }
        }
        _p = _p.offset(1);
    }
    let mut __ht_0: *const HashTable = &raw mut executor_globals.persistent_list;
    let mut _count: uint32_t = (*__ht_0).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut _z_0: *mut zval = (*__ht_0).c2rust_unnamed.arPacked as *mut zval;
    while php_zend_type_core::value_is_positive(_count) {
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            let mut le: *mut zend_resource = (*_z_0).value.ptr as *mut zend_resource;
            if (*le).type_0 == le_pdb
                && zend_gc_refcount(&raw mut (*le).gc) > 1 as uint32_t
            {
                let mut info_0: *mut dba_info = (*le).ptr as *mut dba_info;
                if php_zend_type_core::ptr_is_present(info_0.is_null())
                    && zend_string_equals(path as *const zend_string, (*info_0).path)
                        as ::core::ffi::c_int != 0
                {
                    return info_0;
                }
            }
        }
        _z_0 = (_z_0 as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    return ::core::ptr::null_mut::<dba_info>();
}
#[inline(always)]
unsafe extern "C" fn php_dba_zend_string_dup_safe(
    mut s: *mut zend_string,
    mut persistent: bool,
) -> *mut zend_string {
    if php_zend_type_core::flags_any_set(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        && !persistent
    {
        return s
    } else {
        let mut duplicated_str: *mut zend_string = zend_string_init(
            &raw mut (*s).val as *mut ::core::ffi::c_char,
            (*s).len,
            persistent,
        ) as *mut zend_string;
        persistent;
        return duplicated_str;
    };
}
unsafe extern "C" fn php_dba_fixup_regular_list(mut stream: *mut php_stream) {
    let mut origin_dtor: dtor_func_t = executor_globals.regular_list.pDestructor;
    executor_globals.regular_list.pDestructor = None;
    zend_hash_index_del(
        &raw mut executor_globals.regular_list,
        (*(*stream).res).handle as zend_ulong,
    );
    executor_globals.regular_list.pDestructor = origin_dtor;
    _efree((*stream).res as *mut ::core::ffi::c_void);
    (*stream).res = ::core::ptr::null_mut::<zend_resource>();
}
unsafe extern "C" fn php_dba_open(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut persistent: bool,
) {
    let mut current_block: u64;
    let mut modenr: dba_mode_t = 0 as dba_mode_t;
    let mut hptr: *const dba_handler = ::core::ptr::null::<dba_handler>();
    let mut error: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut lock_mode: ::core::ffi::c_int = 0;
    let mut lock_flag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut file_mode: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut lock_file_mode: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut persistent_flag: ::core::ffi::c_int = if persistent as ::core::ffi::c_int
        != 0
    {
        STREAM_OPEN_PERSISTENT
    } else {
        0 as ::core::ffi::c_int
    };
    let mut lock_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut path: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut mode: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut handler_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut permission: zend_long = 0o644 as zend_long;
    let mut map_size: zend_long = 0 as zend_long;
    let mut driver_flags: zend_long = DBA_DEFAULT_DRIVER_FLAGS as zend_long;
    let mut is_flags_null: bool = true_0 != 0;
    if FAILURE as ::core::ffi::c_int
        == zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"PS|S!lll!\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut path,
            &raw mut mode,
            &raw mut handler_str,
            &raw mut permission,
            &raw mut map_size,
            &raw mut driver_flags,
            &raw mut is_flags_null,
        ) as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero((*path).len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    if php_zend_type_core::value_is_zero((*mode).len) {
        zend_argument_must_not_be_empty_error(2 as uint32_t);
        return;
    }
    if php_zend_type_core::ptr_is_present(handler_str.is_null()) && php_zend_type_core::value_is_zero((*handler_str).len) {
        zend_argument_must_not_be_empty_error(3 as uint32_t);
        return;
    }
    if php_zend_type_core::value_is_negative(map_size) {
        zend_argument_value_error(
            5 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if !is_flags_null && php_zend_type_core::value_is_negative(driver_flags) {
        zend_argument_value_error(
            6 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut resource_key: *mut zend_string = zend_strpprintf(
        0 as size_t,
        b"dba_%d_%u_%s_%s_%s\0" as *const u8 as *const ::core::ffi::c_char,
        persistent as ::core::ffi::c_int,
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            0 as ::core::ffi::c_uint
        } else {
            let fresh0 = dba_globals.connection_counter;
            dba_globals.connection_counter = dba_globals
                .connection_counter
                .wrapping_add(1);
            fresh0
        },
        &raw mut (*path).val as *mut ::core::ffi::c_char,
        &raw mut (*mode).val as *mut ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present(handler_str.is_null()) {
            &raw mut (*handler_str).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    if persistent {
        let mut le: *mut zend_resource = ::core::ptr::null_mut::<zend_resource>();
        le = zend_hash_find_ptr(
            &raw mut executor_globals.persistent_list,
            resource_key as *mut zend_string,
        ) as *mut zend_resource;
        if php_zend_type_core::ptr_is_present(le.is_null()) {
            if (*le).type_0 != le_pdb {
                zend_string_release_ex(resource_key as *mut zend_string, false_0 != 0);
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            zend_gc_addref(&raw mut (*le).gc);
            object_init_ex(return_value, dba_connection_ce);
            let mut connection: *mut dba_connection = dba_connection_from_obj(
                (*return_value).value.obj as *mut zend_object,
            );
            (*connection).info = (*le).ptr as *mut dba_info;
            (*connection).hash = zend_string_dup(
                resource_key as *mut zend_string,
                true_0 != 0,
            ) as *mut zend_string;
            if zend_hash_exists(
                &raw mut dba_globals.connections,
                (*connection).hash as *mut zend_string,
            ) {
                zend_hash_del(
                    &raw mut dba_globals.connections,
                    (*connection).hash as *mut zend_string,
                );
            }
            zend_hash_add_new(
                &raw mut dba_globals.connections,
                (*connection).hash as *mut zend_string,
                return_value as *mut zval,
            );
            zend_string_release_ex(resource_key as *mut zend_string, false_0 != 0);
            return;
        }
    }
    if php_zend_type_core::ptr_is_absent(handler_str.is_null()) {
        hptr = dba_globals.default_hptr;
        if php_zend_type_core::ptr_is_absent(hptr.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"No default handler selected\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            zend_string_release_ex(resource_key as *mut zend_string, false_0 != 0);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    } else {
        hptr = &raw const handler as *const dba_handler;
        while php_zend_type_core::ptr_is_present((*hptr).name.is_null())
            && strcasecmp(
                (*hptr).name,
                &raw mut (*handler_str).val as *mut ::core::ffi::c_char,
            ) != 0
        {
            hptr = hptr.offset(1);
        }
        if php_zend_type_core::ptr_is_absent((*hptr).name.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Handler \"%s\" is not available\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*handler_str).val as *mut ::core::ffi::c_char,
            );
            zend_string_release_ex(resource_key as *mut zend_string, false_0 != 0);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    }
    let mut is_test_lock: bool = false_0 != 0;
    let mut is_db_lock: bool = false_0 != 0;
    let mut is_lock_ignored: bool = false_0 != 0;
    if (*mode).len > 3 as size_t {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be at most 3 characters\0" as *const u8 as *const ::core::ffi::c_char,
        );
        zend_string_release_ex(resource_key as *mut zend_string, false_0 != 0);
        return;
    }
    if (*mode).len == 3 as size_t {
        if *(&raw mut (*mode).val as *mut ::core::ffi::c_char)
            .offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 't' as i32
        {
            zend_argument_value_error(
                2 as uint32_t,
                b"third character must be \"t\"\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            zend_string_release_ex(resource_key as *mut zend_string, false_0 != 0);
            return;
        }
        is_test_lock = true_0 != 0;
    }
    if (*mode).len >= 2 as size_t {
        let mut current_block_147: u64;
        match *(&raw mut (*mode).val as *mut ::core::ffi::c_char)
            .offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        {
            116 => {
                is_test_lock = true_0 != 0;
                current_block_147 = 17808209642927821499;
            }
            45 => {
                if php_zend_type_core::flags_are_clear((*hptr).flags, DBA_LOCK_ALL) {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Locking cannot be disabled for handler %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*hptr).name,
                    );
                    zend_string_release_ex(
                        resource_key as *mut zend_string,
                        false_0 != 0,
                    );
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
                is_lock_ignored = true_0 != 0;
                lock_flag = 0 as ::core::ffi::c_int;
                current_block_147 = 17808209642927821499;
            }
            100 => {
                is_db_lock = true_0 != 0;
                if php_zend_type_core::flags_are_clear((*hptr).flags, DBA_LOCK_ALL) {
                    lock_flag = (*hptr).flags & DBA_LOCK_ALL;
                    current_block_147 = 17808209642927821499;
                } else {
                    current_block_147 = 16652436926519901759;
                }
            }
            108 => {
                current_block_147 = 16652436926519901759;
            }
            _ => {
                zend_argument_value_error(
                    2 as uint32_t,
                    b"second character must be one of \"d\", \"l\", \"-\", or \"t\"\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                zend_string_release_ex(resource_key as *mut zend_string, false_0 != 0);
                return;
            }
        }
        match current_block_147 {
            16652436926519901759 => {
                lock_flag = DBA_LOCK_ALL;
                if php_zend_type_core::flags_are_clear((*hptr).flags, DBA_LOCK_ALL) {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_NOTICE,
                        b"Handler %s does locking internally\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*hptr).name,
                    );
                }
            }
            _ => {}
        }
    } else {
        lock_flag = (*hptr).flags & DBA_LOCK_ALL;
        is_db_lock = true_0 != 0;
    }
    match *(&raw mut (*mode).val as *mut ::core::ffi::c_char)
        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
    {
        114 => {
            modenr = DBA_READER;
            lock_mode = if php_zend_type_core::flags_any_set(lock_flag, DBA_LOCK_READER) {
                LOCK_SH
            } else {
                0 as ::core::ffi::c_int
            };
            file_mode = b"r\0" as *const u8 as *const ::core::ffi::c_char;
        }
        119 => {
            modenr = DBA_WRITER;
            lock_mode = if php_zend_type_core::flags_any_set(lock_flag, DBA_LOCK_WRITER) {
                LOCK_EX
            } else {
                0 as ::core::ffi::c_int
            };
            file_mode = b"r+b\0" as *const u8 as *const ::core::ffi::c_char;
        }
        99 => {
            modenr = DBA_CREAT;
            lock_mode = if php_zend_type_core::flags_any_set(lock_flag, DBA_LOCK_CREAT) {
                LOCK_EX
            } else {
                0 as ::core::ffi::c_int
            };
            if php_zend_type_core::value_is_nonzero(lock_mode) {
                if is_db_lock {
                    file_mode = b"r+b\0" as *const u8 as *const ::core::ffi::c_char;
                    lock_file_mode = b"a+b\0" as *const u8 as *const ::core::ffi::c_char;
                } else {
                    file_mode = b"a+b\0" as *const u8 as *const ::core::ffi::c_char;
                    lock_file_mode = b"w+b\0" as *const u8 as *const ::core::ffi::c_char;
                }
            } else {
                file_mode = b"a+b\0" as *const u8 as *const ::core::ffi::c_char;
            }
        }
        110 => {
            modenr = DBA_TRUNC;
            lock_mode = if php_zend_type_core::flags_any_set(lock_flag, DBA_LOCK_TRUNC) {
                LOCK_EX
            } else {
                0 as ::core::ffi::c_int
            };
            file_mode = b"w+b\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ => {
            zend_argument_value_error(
                2 as uint32_t,
                b"first character must be one of \"r\", \"w\", \"c\", or \"n\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            zend_string_release_ex(resource_key as *mut zend_string, false_0 != 0);
            return;
        }
    }
    if php_zend_type_core::ptr_is_absent(lock_file_mode.is_null()) {
        lock_file_mode = file_mode;
    }
    if is_test_lock {
        if is_lock_ignored {
            zend_argument_value_error(
                2 as uint32_t,
                b"cannot combine mode \"-\" (no lock) and \"t\" (test lock)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            zend_string_release_ex(resource_key as *mut zend_string, false_0 != 0);
            return;
        }
        if php_zend_type_core::value_is_zero(lock_mode) {
            if php_zend_type_core::flags_are_clear((*hptr).flags, DBA_LOCK_ALL) {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Handler %s uses its own locking which doesn't support mode modifier t (test lock)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*hptr).name,
                );
                zend_string_release_ex(resource_key as *mut zend_string, false_0 != 0);
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            } else {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Handler %s doesn't uses locking for this mode which makes modifier t (test lock) obsolete\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*hptr).name,
                );
                zend_string_release_ex(resource_key as *mut zend_string, false_0 != 0);
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        } else {
            lock_mode |= LOCK_NB;
        }
    }
    let mut connection_zval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut connection_0: *mut dba_connection = ::core::ptr::null_mut::<
        dba_connection,
    >();
    connection_zval = zend_hash_find(
        &raw mut dba_globals.connections,
        resource_key as *mut zend_string,
    ) as *mut zval;
    if php_zend_type_core::ptr_is_absent(connection_zval.is_null()) {
        object_init_ex(return_value, dba_connection_ce);
        connection_0 = dba_connection_from_obj(
            (*return_value).value.obj as *mut zend_object,
        );
        (*connection_0).info = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            __zend_calloc(1 as size_t, ::core::mem::size_of::<dba_info>() as size_t)
        } else {
            _ecalloc(1 as size_t, ::core::mem::size_of::<dba_info>() as size_t)
        }) as *mut dba_info;
        (*(*connection_0).info).path = php_dba_zend_string_dup_safe(path, persistent);
        (*(*connection_0).info).mode = modenr;
        (*(*connection_0).info).file_permission = permission as ::core::ffi::c_int;
        (*(*connection_0).info).map_size = map_size;
        (*(*connection_0).info).driver_flags = driver_flags;
        (*(*connection_0).info).flags = (*hptr).flags & !DBA_LOCK_ALL
            | lock_flag & DBA_LOCK_ALL
            | (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
                DBA_PERSISTENT
            } else {
                0 as ::core::ffi::c_int
            });
        (*(*connection_0).info).lock.mode = lock_mode;
        if persistent {
            (*connection_0).hash = zend_string_dup(
                resource_key as *mut zend_string,
                true_0 != 0,
            ) as *mut zend_string;
        } else {
            (*connection_0).hash = zend_string_copy(resource_key as *mut zend_string)
                as *mut zend_string;
        }
    } else {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = connection_zval;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        connection_0 = dba_connection_from_obj(
            (*return_value).value.obj as *mut zend_object,
        );
    }
    if php_zend_type_core::flags_any_set((*hptr).flags, DBA_LOCK_ALL) {
        let mut other: *mut dba_info = ::core::ptr::null_mut::<dba_info>();
        other = php_dba_find((*(*connection_0).info).path);
        if php_zend_type_core::ptr_is_present(other.is_null()) {
            if php_zend_type_core::flags_any_set(lock_mode, LOCK_EX) && (*other).lock.mode & (LOCK_EX | LOCK_SH) != 0
                || php_zend_type_core::flags_any_set((*other).lock.mode, LOCK_EX)
                    && lock_mode & (LOCK_EX | LOCK_SH) != 0
            {
                error = b"Unable to establish lock (database file already open)\0"
                    as *const u8 as *const ::core::ffi::c_char;
            }
        }
    }
    if php_zend_type_core::ptr_is_absent(error.is_null()) && php_zend_type_core::value_is_nonzero(lock_mode) {
        if is_db_lock {
            lock_name = &raw mut (*path).val as *mut ::core::ffi::c_char;
        } else {
            zend_spprintf(
                &raw mut lock_name,
                0 as size_t,
                b"%s.lck\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*connection_0).info).path).val as *mut ::core::ffi::c_char,
            );
            if strcmp(file_mode, b"r\0" as *const u8 as *const ::core::ffi::c_char) == 0
            {
                lock_file_mode = b"rb\0" as *const u8 as *const ::core::ffi::c_char;
                (*(*connection_0).info).lock.fp = _php_stream_open_wrapper_ex(
                    lock_name,
                    lock_file_mode,
                    0x10 as ::core::ffi::c_int | 0 as ::core::ffi::c_int
                        | persistent_flag,
                    ::core::ptr::null_mut::<*mut zend_string>(),
                    ::core::ptr::null_mut::<php_stream_context>(),
                );
                if !(*(*connection_0).info).lock.fp.is_null() && php_zend_type_core::value_is_zero(persistent_flag) {
                    php_dba_fixup_regular_list((*(*connection_0).info).lock.fp);
                }
            }
            if (*(*connection_0).info).lock.fp.is_null() {
                lock_file_mode = b"a+b\0" as *const u8 as *const ::core::ffi::c_char;
            }
        }
        if (*(*connection_0).info).lock.fp.is_null() {
            let mut opened_path: *mut zend_string = ::core::ptr::null_mut::<
                zend_string,
            >();
            (*(*connection_0).info).lock.fp = _php_stream_open_wrapper_ex(
                lock_name,
                lock_file_mode,
                0x10 as ::core::ffi::c_int | 0x8 as ::core::ffi::c_int
                    | 0 as ::core::ffi::c_int | persistent_flag,
                &raw mut opened_path,
                ::core::ptr::null_mut::<php_stream_context>(),
            );
            if !(*(*connection_0).info).lock.fp.is_null() {
                if php_zend_type_core::value_is_zero(persistent_flag) {
                    php_dba_fixup_regular_list((*(*connection_0).info).lock.fp);
                }
                if is_db_lock {
                    if php_zend_type_core::ptr_is_present(opened_path.is_null()) {
                        zend_string_release_ex(
                            (*(*connection_0).info).path as *mut zend_string,
                            persistent,
                        );
                        (*(*connection_0).info).path = php_dba_zend_string_dup_safe(
                            opened_path,
                            persistent,
                        );
                    } else {
                        error = b"Unable to determine path for locking\0" as *const u8
                            as *const ::core::ffi::c_char;
                    }
                }
            }
            if php_zend_type_core::ptr_is_present(opened_path.is_null()) {
                zend_string_release_ex(
                    opened_path as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                opened_path = ::core::ptr::null_mut::<zend_string>();
            }
        }
        if !is_db_lock {
            _efree(lock_name as *mut ::core::ffi::c_void);
        }
        if (*(*connection_0).info).lock.fp.is_null() {
            current_block = 15408232921423629912;
        } else {
            if php_zend_type_core::ptr_is_absent(error.is_null())
                && (if _php_stream_set_option(
                    (*(*connection_0).info).lock.fp,
                    PHP_STREAM_OPTION_LOCKING,
                    0 as ::core::ffi::c_int,
                    PHP_STREAM_LOCK_SUPPORTED as *mut ::core::ffi::c_void,
                ) == 0 as ::core::ffi::c_int
                {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                }) == 0
            {
                error = b"Stream does not support locking\0" as *const u8
                    as *const ::core::ffi::c_char;
            }
            if php_zend_type_core::ptr_is_absent(error.is_null())
                && _php_stream_set_option(
                    (*(*connection_0).info).lock.fp,
                    PHP_STREAM_OPTION_LOCKING,
                    lock_mode,
                    NULL_0,
                ) != 0
            {
                error = b"Unable to establish lock\0" as *const u8
                    as *const ::core::ffi::c_char;
            }
            current_block = 6055351187523413397;
        }
    } else {
        current_block = 6055351187523413397;
    }
    match current_block {
        6055351187523413397 => {
            if php_zend_type_core::ptr_is_absent(error.is_null()) && (*hptr).flags & DBA_STREAM_OPEN == DBA_STREAM_OPEN {
                if !(*(*connection_0).info).lock.fp.is_null()
                    && php_zend_type_core::value_is_nonzero(is_db_lock as ::core::ffi::c_int)
                {
                    (*(*connection_0).info).fp = (*(*connection_0).info).lock.fp;
                } else {
                    (*(*connection_0).info).fp = _php_stream_open_wrapper_ex(
                        &raw mut (*(*(*connection_0).info).path).val
                            as *mut ::core::ffi::c_char,
                        file_mode,
                        0x10 as ::core::ffi::c_int | 0x8 as ::core::ffi::c_int
                            | 0 as ::core::ffi::c_int | persistent_flag,
                        ::core::ptr::null_mut::<*mut zend_string>(),
                        ::core::ptr::null_mut::<php_stream_context>(),
                    );
                    if !(*(*connection_0).info).fp.is_null() && php_zend_type_core::value_is_zero(persistent_flag) {
                        php_dba_fixup_regular_list((*(*connection_0).info).fp);
                    }
                }
                if (*(*connection_0).info).fp.is_null() {
                    current_block = 15408232921423629912;
                } else if (*hptr).flags & (DBA_NO_APPEND | DBA_CAST_AS_FD) != 0 {
                    if SUCCESS as ::core::ffi::c_int
                        != _php_stream_cast(
                            (*(*connection_0).info).fp,
                            1 as ::core::ffi::c_int,
                            &raw mut (*(*connection_0).info).fd
                                as *mut ::core::ffi::c_void
                                as *mut *mut ::core::ffi::c_void,
                            1 as ::core::ffi::c_int,
                        ) as ::core::ffi::c_int
                    {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Could not cast stream\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        current_block = 15408232921423629912;
                    } else {
                        if modenr as ::core::ffi::c_uint
                            == DBA_CREAT as ::core::ffi::c_int as ::core::ffi::c_uint
                        {
                            let mut flags: ::core::ffi::c_int = fcntl(
                                (*(*connection_0).info).fd,
                                F_GETFL,
                            );
                            fcntl(
                                (*(*connection_0).info).fd,
                                F_SETFL,
                                flags & !O_APPEND,
                            );
                        }
                        current_block = 15055213890147597004;
                    }
                } else {
                    current_block = 15055213890147597004;
                }
            } else {
                current_block = 15055213890147597004;
            }
            match current_block {
                15408232921423629912 => {}
                _ => {
                    if php_zend_type_core::ptr_is_present(error.is_null())
                        || (*hptr)
                            .open
                            .expect(
                                "non-null function pointer",
                            )((*connection_0).info, &raw mut error) as ::core::ffi::c_int
                            == FAILURE as ::core::ffi::c_int
                    {
                        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            if php_zend_type_core::ptr_is_present(error.is_null()) {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"Driver initialization failed for handler: %s: %s\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    (*hptr).name,
                                    error,
                                );
                            } else {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"Driver initialization failed for handler: %s\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    (*hptr).name,
                                );
                            }
                        }
                    } else {
                        (*(*connection_0).info).hnd = hptr as *const dba_handler;
                        if persistent {
                            let mut le_0: *mut zend_resource = zend_register_persistent_resource_ex(
                                (*connection_0).hash,
                                (*connection_0).info as *mut ::core::ffi::c_void,
                                le_pdb,
                            );
                            if php_zend_type_core::ptr_is_absent(le_0.is_null()) {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"Could not register persistent resource\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                zend_string_release_ex(
                                    resource_key as *mut zend_string,
                                    false_0 != 0,
                                );
                                dba_close_connection(connection_0);
                                zval_ptr_dtor(return_value as *mut zval);
                                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                                return;
                            }
                            zend_gc_addref(&raw mut (*le_0).gc);
                        }
                        zend_hash_add_new(
                            &raw mut dba_globals.connections,
                            (*connection_0).hash as *mut zend_string,
                            return_value as *mut zval,
                        );
                        zend_string_release_ex(
                            resource_key as *mut zend_string,
                            false_0 != 0,
                        );
                        return;
                    }
                }
            }
        }
        _ => {}
    }
    zend_string_release_ex(resource_key as *mut zend_string, false_0 != 0);
    zend_string_release_ex((*connection_0).hash as *mut zend_string, persistent);
    dba_close_info((*connection_0).info);
    (*connection_0).info = ::core::ptr::null_mut::<dba_info>();
    zval_ptr_dtor(return_value as *mut zval);
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_dba_popen(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_dba_open(execute_data, return_value, 1 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_dba_open(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_dba_open(execute_data, return_value, 0 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_dba_close(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut connection: *mut dba_connection = ::core::ptr::null_mut::<dba_connection>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut id,
        dba_connection_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    connection = dba_connection_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*connection).info.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"DBA connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut info: *mut dba_info = (*connection).info;
    let mut le: *mut zend_resource = ::core::ptr::null_mut::<zend_resource>();
    if php_zend_type_core::flags_any_set((*info).flags, DBA_PERSISTENT) && php_zend_type_core::ptr_is_present((*connection).hash.is_null()) {
        le = zend_hash_find_ptr(
            &raw mut executor_globals.persistent_list,
            (*connection).hash as *mut zend_string,
        ) as *mut zend_resource;
    }
    dba_close_connection(connection);
    if php_zend_type_core::ptr_is_present(le.is_null()) && zend_gc_refcount(&raw mut (*le).gc) == 1 as uint32_t
        && !dba_info_shares_stream(info)
    {
        zend_hash_apply_with_argument(
            &raw mut executor_globals.persistent_list,
            Some(
                remove_pconnection_from_list
                    as unsafe extern "C" fn(
                        *mut zval,
                        *mut ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
            info as *mut ::core::ffi::c_void,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_dba_exists(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut info: *mut dba_info = ::core::ptr::null_mut::<dba_info>();
    let mut key_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut key_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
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
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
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
                current_block_74 = 16108440464692313034;
            } else {
                current_block_74 = 12147880666119273379;
            }
        } else {
            current_block_74 = 12147880666119273379;
        }
        match current_block_74 {
            16108440464692313034 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_array_ht_or_str(
                    _arg,
                    &raw mut key_ht,
                    &raw mut key_str,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_74 = 16108440464692313034;
                        } else {
                            current_block_74 = 13678349939556791712;
                        }
                    } else {
                        current_block_74 = 13678349939556791712;
                    }
                    match current_block_74 {
                        16108440464692313034 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_object(
                                _arg,
                                &raw mut id,
                                dba_connection_ce,
                                0 as ::core::ffi::c_int != 0,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                if php_zend_type_core::ptr_is_present(dba_connection_ce.is_null()) {
                                    _error = &raw mut (*(*dba_connection_ce).name).val
                                        as *mut ::core::ffi::c_char;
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
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    info = (*dba_connection_from_obj((*id).value.obj as *mut zend_object)).info;
    if php_zend_type_core::ptr_is_absent(info.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"DBA connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present(key_ht.is_null()) {
        key_str = php_dba_make_key(key_ht);
        if php_zend_type_core::ptr_is_absent(key_str.is_null()) {
            return;
        }
    }
    (*return_value).u1.type_info = (if (*(*info).hnd)
        .exists
        .expect("non-null function pointer")(info, key_str) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    if php_zend_type_core::ptr_is_present(key_ht.is_null()) {
        zend_string_release_ex(key_str as *mut zend_string, false_0 != 0);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_dba_fetch(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut info: *mut dba_info = ::core::ptr::null_mut::<dba_info>();
    let mut key_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut key_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut skip: zend_long = 0 as zend_long;
    let mut current_block_230: u64;
    if (*execute_data).This.u2.num_args == 3 as uint32_t {
        let _flags: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
            << 1 as ::core::ffi::c_int;
        let mut _min_num_args: uint32_t = 3 as uint32_t;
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
        let mut current_block_103: u64;
        if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
                zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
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
                    current_block_103 = 12065775993741208975;
                } else {
                    current_block_103 = 2668756484064249700;
                }
            } else {
                current_block_103 = 2668756484064249700;
            }
            match current_block_103 {
                12065775993741208975 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    if !zend_parse_arg_array_ht_or_str(
                        _arg,
                        &raw mut key_ht,
                        &raw mut key_str,
                        0 as ::core::ffi::c_int != 0,
                        _i,
                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                            if (_i > _num_args) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                current_block_103 = 12065775993741208975;
                            } else {
                                current_block_103 = 9627623479216730126;
                            }
                        } else {
                            current_block_103 = 9627623479216730126;
                        }
                        match current_block_103 {
                            12065775993741208975 => {}
                            _ => {
                                _real_arg = _real_arg.offset(1);
                                _arg = _real_arg;
                                if !zend_parse_arg_long(
                                    _arg,
                                    &raw mut skip,
                                    &raw mut _dummy,
                                    0 as ::core::ffi::c_int != 0,
                                    _i,
                                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                {
                                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                    } else {
                                        Z_EXPECTED_LONG as ::core::ffi::c_int
                                    }) as zend_expected_type;
                                    _error_code = ZPP_ERROR_WRONG_ARG;
                                } else {
                                    _i = _i.wrapping_add(1);
                                    if _optional {
                                        if (_i > _num_args) as ::core::ffi::c_int
                                            as ::core::ffi::c_long != 0
                                        {
                                            current_block_103 = 12065775993741208975;
                                        } else {
                                            current_block_103 = 10007731352114176167;
                                        }
                                    } else {
                                        current_block_103 = 10007731352114176167;
                                    }
                                    match current_block_103 {
                                        12065775993741208975 => {}
                                        _ => {
                                            _real_arg = _real_arg.offset(1);
                                            _arg = _real_arg;
                                            if !zend_parse_arg_object(
                                                _arg,
                                                &raw mut id,
                                                dba_connection_ce,
                                                0 as ::core::ffi::c_int != 0,
                                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                            {
                                                if php_zend_type_core::ptr_is_present(dba_connection_ce.is_null()) {
                                                    _error = &raw mut (*(*dba_connection_ce).name).val
                                                        as *mut ::core::ffi::c_char;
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
                    _i,
                    _error,
                    _expected_type,
                    _arg,
                );
            }
            current_block_230 = 13932186225627946202;
        } else {
            zend_error(
                E_DEPRECATED,
                b"Calling dba_fetch() with $dba at the 3rd parameter is deprecated\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                return;
            }
            current_block_230 = 1030684006266329021;
        }
    } else {
        current_block_230 = 13932186225627946202;
    }
    match current_block_230 {
        13932186225627946202 => {
            let _flags_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut _min_num_args_0: uint32_t = 2 as uint32_t;
            let mut _max_num_args_0: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
            let mut _num_args_0: uint32_t = (*execute_data).This.u2.num_args;
            let mut _i_0: uint32_t = 0 as uint32_t;
            let mut _real_arg_0: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut _arg_0: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut _expected_type_0: zend_expected_type = Z_EXPECTED_LONG;
            let mut _error_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut _dummy_0: bool = 0 as ::core::ffi::c_int != 0;
            let mut _optional_0: bool = 0 as ::core::ffi::c_int != 0;
            let mut _error_code_0: ::core::ffi::c_int = ZPP_ERROR_OK;
            let mut current_block_221: u64;
            if (_num_args_0 < _min_num_args_0) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
                || (_num_args_0 > _max_num_args_0) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                if php_zend_type_core::flags_are_clear(_flags_0, ZEND_PARSE_PARAMS_QUIET) {
                    zend_wrong_parameters_count_error(_min_num_args_0, _max_num_args_0);
                }
                _error_code_0 = ZPP_ERROR_FAILURE;
            } else {
                _real_arg_0 = (execute_data as *mut zval)
                    .offset(
                        (ZEND_CALL_FRAME_SLOT
                            + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                            as isize,
                    );
                _i_0 = _i_0.wrapping_add(1);
                if _optional_0 {
                    if (_i_0 > _num_args_0) as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        current_block_221 = 14877673131977174631;
                    } else {
                        current_block_221 = 1180384664817104288;
                    }
                } else {
                    current_block_221 = 1180384664817104288;
                }
                match current_block_221 {
                    14877673131977174631 => {}
                    _ => {
                        _real_arg_0 = _real_arg_0.offset(1);
                        _arg_0 = _real_arg_0;
                        if !zend_parse_arg_array_ht_or_str(
                            _arg_0,
                            &raw mut key_ht,
                            &raw mut key_str,
                            0 as ::core::ffi::c_int != 0,
                            _i_0,
                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                        {
                            _expected_type_0 = (if 0 as ::core::ffi::c_int != 0 {
                                Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                            } else {
                                Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                            }) as zend_expected_type;
                            _error_code_0 = ZPP_ERROR_WRONG_ARG;
                        } else {
                            _i_0 = _i_0.wrapping_add(1);
                            if _optional_0 {
                                if (_i_0 > _num_args_0) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                                {
                                    current_block_221 = 14877673131977174631;
                                } else {
                                    current_block_221 = 13876735945283890807;
                                }
                            } else {
                                current_block_221 = 13876735945283890807;
                            }
                            match current_block_221 {
                                14877673131977174631 => {}
                                _ => {
                                    _real_arg_0 = _real_arg_0.offset(1);
                                    _arg_0 = _real_arg_0;
                                    if !zend_parse_arg_object(
                                        _arg_0,
                                        &raw mut id,
                                        dba_connection_ce,
                                        0 as ::core::ffi::c_int != 0,
                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                    {
                                        if php_zend_type_core::ptr_is_present(dba_connection_ce.is_null()) {
                                            _error_0 = &raw mut (*(*dba_connection_ce).name).val
                                                as *mut ::core::ffi::c_char;
                                            _error_code_0 = if 0 as ::core::ffi::c_int != 0 {
                                                ZPP_ERROR_WRONG_CLASS_OR_NULL
                                            } else {
                                                ZPP_ERROR_WRONG_CLASS
                                            };
                                        } else {
                                            _expected_type_0 = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_OBJECT as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code_0 = ZPP_ERROR_WRONG_ARG;
                                        }
                                    } else {
                                        _optional_0 = 1 as ::core::ffi::c_int != 0;
                                        _i_0 = _i_0.wrapping_add(1);
                                        if _optional_0 {
                                            if (_i_0 > _num_args_0) as ::core::ffi::c_int
                                                as ::core::ffi::c_long != 0
                                            {
                                                current_block_221 = 14877673131977174631;
                                            } else {
                                                current_block_221 = 16477797002856340645;
                                            }
                                        } else {
                                            current_block_221 = 16477797002856340645;
                                        }
                                        match current_block_221 {
                                            14877673131977174631 => {}
                                            _ => {
                                                _real_arg_0 = _real_arg_0.offset(1);
                                                _arg_0 = _real_arg_0;
                                                if !zend_parse_arg_long(
                                                    _arg_0,
                                                    &raw mut skip,
                                                    &raw mut _dummy_0,
                                                    0 as ::core::ffi::c_int != 0,
                                                    _i_0,
                                                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                {
                                                    _expected_type_0 = (if 0 as ::core::ffi::c_int != 0 {
                                                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                                    } else {
                                                        Z_EXPECTED_LONG as ::core::ffi::c_int
                                                    }) as zend_expected_type;
                                                    _error_code_0 = ZPP_ERROR_WRONG_ARG;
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
            if (_error_code_0 != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                if php_zend_type_core::flags_are_clear(_flags_0, ZEND_PARSE_PARAMS_QUIET) {
                    zend_wrong_parameter_error(
                        _error_code_0,
                        _i_0,
                        _error_0,
                        _expected_type_0,
                        _arg_0,
                    );
                }
                return;
            }
        }
        _ => {}
    }
    if ((skip > 2147483647 as ::core::ffi::c_int as zend_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
        || (skip
            < (-(2147483647 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int)
                as zend_long) as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_argument_value_error(
            3 as uint32_t,
            b"must be between %d and %d\0" as *const u8 as *const ::core::ffi::c_char,
            INT_MIN,
            INT_MAX,
        );
        return;
    }
    info = (*dba_connection_from_obj((*id).value.obj as *mut zend_object)).info;
    if php_zend_type_core::ptr_is_absent(info.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"DBA connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present(key_ht.is_null()) {
        key_str = php_dba_make_key(key_ht);
        if php_zend_type_core::ptr_is_absent(key_str.is_null()) {
            return;
        }
    }
    if php_zend_type_core::value_is_nonzero(skip) {
        if strcmp(
            (*(*info).hnd).name,
            b"cdb\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
        {
            if php_zend_type_core::value_is_negative(skip) {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_NOTICE,
                    b"Handler %s accepts only skip values greater than or equal to zero, using skip=0\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*info).hnd).name,
                );
                skip = 0 as zend_long;
            }
        } else if strcmp(
            (*(*info).hnd).name,
            b"inifile\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
        {
            if skip < -(1 as ::core::ffi::c_int) as zend_long {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_NOTICE,
                    b"Handler %s accepts only skip value -1 and greater, using skip=0\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*info).hnd).name,
                );
                skip = 0 as zend_long;
            }
        } else {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_NOTICE,
                b"Handler %s does not support optional skip parameter, the value will be ignored\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*info).hnd).name,
            );
            skip = 0 as zend_long;
        }
    }
    let mut val: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    val = (*(*info).hnd)
        .fetch
        .expect("non-null function pointer")(info, key_str, skip as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent(val.is_null()) {
        if php_zend_type_core::ptr_is_present(key_ht.is_null()) {
            zend_string_release_ex(key_str as *mut zend_string, false_0 != 0);
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(key_ht.is_null()) {
        zend_string_release_ex(key_str as *mut zend_string, false_0 != 0);
    }
    let mut __z_5: *mut zval = return_value;
    let mut __s: *mut zend_string = val;
    (*__z_5).value.str_0 = __s as *mut zend_string;
    (*__z_5).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_dba_key_split(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zkey: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut key_len: size_t = 0;
    if zend_parse_parameters_ex(
        ZEND_PARSE_PARAMS_QUIET,
        (*execute_data).This.u2.num_args,
        b"z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zkey,
    ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        if zval_get_type(zkey) as ::core::ffi::c_int == IS_NULL
            || zval_get_type(zkey) as ::core::ffi::c_int == IS_FALSE
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_DEPRECATED,
                b"Passing false or null is deprecated since 8.4\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    }
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut key,
        &raw mut key_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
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
    if *key.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '[' as i32
        && {
            name = strchr(key, ']' as i32);
            php_zend_type_core::ptr_is_present(name.is_null())
        }
    {
        add_next_index_stringl(
            return_value,
            key.offset(1 as ::core::ffi::c_int as isize),
            name.offset_from(key.offset(1 as ::core::ffi::c_int as isize))
                as ::core::ffi::c_long as size_t,
        );
        add_next_index_stringl(
            return_value,
            name.offset(1 as ::core::ffi::c_int as isize),
            key_len
                .wrapping_sub(
                    (name.offset_from(key) as ::core::ffi::c_long
                        + 1 as ::core::ffi::c_long) as size_t,
                ),
        );
    } else {
        add_next_index_stringl(
            return_value,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            0 as size_t,
        );
        add_next_index_stringl(return_value, key, key_len);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_dba_firstkey(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut info: *mut dba_info = ::core::ptr::null_mut::<dba_info>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut id,
        dba_connection_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    info = (*dba_connection_from_obj((*id).value.obj as *mut zend_object)).info;
    if php_zend_type_core::ptr_is_absent(info.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"DBA connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut fkey: *mut zend_string = (*(*info).hnd)
        .firstkey
        .expect("non-null function pointer")(info);
    if php_zend_type_core::ptr_is_present(fkey.is_null()) {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = fkey;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_dba_nextkey(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut info: *mut dba_info = ::core::ptr::null_mut::<dba_info>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut id,
        dba_connection_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    info = (*dba_connection_from_obj((*id).value.obj as *mut zend_object)).info;
    if php_zend_type_core::ptr_is_absent(info.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"DBA connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut nkey: *mut zend_string = (*(*info).hnd)
        .nextkey
        .expect("non-null function pointer")(info);
    if php_zend_type_core::ptr_is_present(nkey.is_null()) {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = nkey;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_dba_delete(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut info: *mut dba_info = ::core::ptr::null_mut::<dba_info>();
    let mut key_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut key_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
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
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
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
                current_block_74 = 16108440464692313034;
            } else {
                current_block_74 = 12147880666119273379;
            }
        } else {
            current_block_74 = 12147880666119273379;
        }
        match current_block_74 {
            16108440464692313034 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_array_ht_or_str(
                    _arg,
                    &raw mut key_ht,
                    &raw mut key_str,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_74 = 16108440464692313034;
                        } else {
                            current_block_74 = 13678349939556791712;
                        }
                    } else {
                        current_block_74 = 13678349939556791712;
                    }
                    match current_block_74 {
                        16108440464692313034 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_object(
                                _arg,
                                &raw mut id,
                                dba_connection_ce,
                                0 as ::core::ffi::c_int != 0,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                if php_zend_type_core::ptr_is_present(dba_connection_ce.is_null()) {
                                    _error = &raw mut (*(*dba_connection_ce).name).val
                                        as *mut ::core::ffi::c_char;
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
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    info = (*dba_connection_from_obj((*id).value.obj as *mut zend_object)).info;
    if php_zend_type_core::ptr_is_absent(info.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"DBA connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*info).mode as ::core::ffi::c_uint
        != DBA_WRITER as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*info).mode as ::core::ffi::c_uint
            != DBA_TRUNC as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*info).mode as ::core::ffi::c_uint
            != DBA_CREAT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Cannot perform a modification on a readonly database\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(key_ht.is_null()) {
        key_str = php_dba_make_key(key_ht);
        if php_zend_type_core::ptr_is_absent(key_str.is_null()) {
            return;
        }
    }
    (*return_value).u1.type_info = (if (*(*info).hnd)
        .delete
        .expect("non-null function pointer")(info, key_str) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    if php_zend_type_core::ptr_is_present(key_ht.is_null()) {
        zend_string_release_ex(key_str as *mut zend_string, false_0 != 0);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_dba_insert(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_dba_update(execute_data, return_value, 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_dba_replace(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_dba_update(execute_data, return_value, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_dba_optimize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut info: *mut dba_info = ::core::ptr::null_mut::<dba_info>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut id,
        dba_connection_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    info = (*dba_connection_from_obj((*id).value.obj as *mut zend_object)).info;
    if php_zend_type_core::ptr_is_absent(info.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"DBA connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*info).mode as ::core::ffi::c_uint
        != DBA_WRITER as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*info).mode as ::core::ffi::c_uint
            != DBA_TRUNC as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*info).mode as ::core::ffi::c_uint
            != DBA_CREAT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Cannot perform a modification on a readonly database\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if (*(*info).hnd).optimize.expect("non-null function pointer")(info)
        as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_dba_sync(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut info: *mut dba_info = ::core::ptr::null_mut::<dba_info>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut id,
        dba_connection_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    info = (*dba_connection_from_obj((*id).value.obj as *mut zend_object)).info;
    if php_zend_type_core::ptr_is_absent(info.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"DBA connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*info).hnd).sync.expect("non-null function pointer")(info)
        as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_dba_handlers(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut full_info: bool = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut full_info,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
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
    let mut hptr: *const dba_handler = &raw const handler as *const dba_handler;
    while php_zend_type_core::ptr_is_present((*hptr).name.is_null()) {
        if full_info {
            let mut str: *mut ::core::ffi::c_char = (*hptr)
                .info
                .expect(
                    "non-null function pointer",
                )(hptr as *const dba_handler, ::core::ptr::null_mut::<dba_info>());
            add_assoc_string(return_value, (*hptr).name, str);
            _efree(str as *mut ::core::ffi::c_void);
        } else {
            add_next_index_string(return_value, (*hptr).name);
        }
        hptr = hptr.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_dba_list(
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
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut __ht: *const HashTable = &raw mut dba_globals.connections;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            zv = _z;
            let mut connection: *mut dba_connection = dba_connection_from_obj(
                (*zv).value.obj as *mut zend_object,
            );
            if php_zend_type_core::ptr_is_present((*connection).info.is_null()) {
                add_index_str(
                    return_value,
                    (*connection).std.handle as zend_ulong,
                    zend_string_copy((*(*connection).info).path as *mut zend_string)
                        as *mut zend_string,
                );
            }
        }
        _p = _p.offset(1);
    }
}
static mut arginfo_dba_popen: [zend_internal_arg_info; 7] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 7];
static mut arginfo_dba_close: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_dba_exists: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_dba_fetch: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_dba_key_split: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_dba_firstkey: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_dba_insert: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_dba_optimize: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_dba_handlers: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_dba_list: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
pub static mut ext_functions: [zend_function_entry; 16] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 16];
unsafe extern "C" fn register_dba_symbols(mut module_number: ::core::ffi::c_int) {
    zend_register_long_constant(
        b"DBA_LMDB_USE_SUB_DIR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"DBA_LMDB_NO_SUB_DIR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x4000 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
}
unsafe extern "C" fn register_class_Dba_Connection() -> *mut zend_class_entry {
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
        b"Dba\\Connection\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"Dba\\Connection\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        (ZEND_ACC_FINAL | ZEND_ACC_NO_DYNAMIC_PROPERTIES | ZEND_ACC_NOT_SERIALIZABLE)
            as uint32_t,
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
        current_block_11 = 1378388292117409146;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 1378388292117409146;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        1378388292117409146 => {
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
unsafe extern "C" fn smart_str_appends(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
) {
    smart_str_appendl_ex(dest, src, strlen(src), false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const INT_MIN: ::core::ffi::c_int = -__INT_MAX__ - 1 as ::core::ffi::c_int;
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
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn run_static_initializers() {
    ini_entries = [
        _zend_ini_entry_def {
            name: b"dba.default_handler\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateDefaultHandler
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
            mh_arg2: &raw mut dba_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"flatfile\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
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
            fname: b"dba_popen\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_dba_popen
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_dba_popen as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"dba_open\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_dba_open
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_dba_popen as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"dba_close\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_dba_close
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_dba_close as *const _zend_internal_arg_info,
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
            fname: b"dba_exists\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_dba_exists
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_dba_exists as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"dba_fetch\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_dba_fetch
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_dba_fetch as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"dba_key_split\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_dba_key_split
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_dba_key_split as *const _zend_internal_arg_info,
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
            fname: b"dba_firstkey\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_dba_firstkey
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_dba_firstkey as *const _zend_internal_arg_info,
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
            fname: b"dba_nextkey\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_dba_nextkey
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_dba_firstkey as *const _zend_internal_arg_info,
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
            fname: b"dba_delete\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_dba_delete
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_dba_exists as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"dba_insert\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_dba_insert
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_dba_insert as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"dba_replace\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_dba_replace
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_dba_insert as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"dba_optimize\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_dba_optimize
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_dba_optimize as *const _zend_internal_arg_info,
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
            fname: b"dba_sync\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_dba_sync
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_dba_optimize as *const _zend_internal_arg_info,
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
            fname: b"dba_handlers\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_dba_handlers
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_dba_handlers as *const _zend_internal_arg_info,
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
            fname: b"dba_list\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_dba_list
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_dba_list as *const _zend_internal_arg_info,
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
    arginfo_dba_list = [
        _zend_internal_arg_info {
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
    arginfo_dba_handlers = [
        _zend_internal_arg_info {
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
            name: b"full_info\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_dba_optimize = [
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
            name: b"dba\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Dba\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
    arginfo_dba_insert = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"key\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"dba\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Dba\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
    arginfo_dba_exists = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"key\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"dba\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Dba\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
    arginfo_dba_firstkey = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
            name: b"dba\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Dba\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
    arginfo_dba_key_split = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"key\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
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
    ];
    arginfo_dba_fetch = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
            name: b"key\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"dba\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"skip\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_dba_close = [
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
            name: b"dba\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Dba\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
    arginfo_dba_popen = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Dba\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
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
            name: b"mode\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"handler\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"permission\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"0644\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"map_size\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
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
