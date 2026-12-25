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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static std_object_handlers: zend_object_handlers;
    fn zend_std_get_properties(object: *mut zend_object) -> *mut HashTable;
    fn zend_std_get_gc(
        object: *mut zend_object,
        table: *mut *mut zval,
        n: *mut ::core::ffi::c_int,
    ) -> *mut HashTable;
    fn _zend_bailout(filename: *const ::core::ffi::c_char, lineno: uint32_t) -> !;
    fn zend_vspprintf(
        pbuf: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ap: ::core::ffi::VaList,
    ) -> size_t;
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
    fn zend_register_internal_class_with_flags(
        class_entry: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        flags: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_release_fcall_info_cache(fcc: *mut zend_fcall_info_cache);
    fn zend_declare_typed_class_constant(
        ce: *mut zend_class_entry,
        name: *mut zend_string,
        value: *mut zval,
        access_type: ::core::ffi::c_int,
        doc_comment: *mut zend_string,
        type_0: zend_type,
    ) -> *mut zend_class_constant;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn object_properties_init(object: *mut zend_object, class_type: *mut zend_class_entry);
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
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
    fn zend_fcall_info_init(
        callable: *mut zval,
        check_flags: uint32_t,
        fci: *mut zend_fcall_info,
        fcc: *mut zend_fcall_info_cache,
        callable_name: *mut *mut zend_string,
        error: *mut *mut ::core::ffi::c_char,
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
    fn zend_argument_value_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
    fn zend_argument_must_not_be_empty_error(arg_num: uint32_t);
    fn zend_parse_arg_bool_slow(arg: *const zval, dest: *mut bool, arg_num: uint32_t) -> bool;
    fn zend_parse_arg_long_slow(arg: *const zval, dest: *mut zend_long, arg_num: uint32_t) -> bool;
    fn zend_parse_arg_str_or_long_slow(
        arg: *mut zval,
        dest_str: *mut *mut zend_string,
        dest_long: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_bool_slow(arg: *const zval, dest: *mut bool, arg_num: uint32_t) -> bool;
    fn zend_flf_parse_arg_long_slow(
        arg: *const zval,
        dest: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_llist_init(
        l: *mut zend_llist,
        size: size_t,
        dtor: llist_dtor_func_t,
        persistent: ::core::ffi::c_uchar,
    );
    fn zend_llist_add_element(l: *mut zend_llist, element: *const ::core::ffi::c_void);
    fn zend_llist_del_element(
        l: *mut zend_llist,
        element: *mut ::core::ffi::c_void,
        compare: Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *mut ::core::ffi::c_void,
            ) -> ::core::ffi::c_int,
        >,
    );
    fn zend_llist_clean(l: *mut zend_llist);
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    static mut zend_empty_string: *mut zend_string;
    static zend_empty_array: HashTable;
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
    fn zend_hash_index_del(ht: *mut HashTable, h: zend_ulong) -> zend_result;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_get_gc_buffer_create() -> *mut zend_get_gc_buffer;
    fn zend_get_gc_buffer_grow(gc_buffer: *mut zend_get_gc_buffer);
    fn convert_to_long(op: *mut zval);
    fn convert_to_double(op: *mut zval);
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    fn __sigsetjmp(__env: *mut __jmp_buf_tag, __savemask: ::core::ffi::c_int)
        -> ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_object_std_init(object: *mut zend_object, ce: *mut zend_class_entry);
    fn zend_object_std_dtor(object: *mut zend_object);
    fn zend_fetch_resource2_ex(
        res: *mut zval,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
        resource_type2: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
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
    fn php_file_le_stream() -> ::core::ffi::c_int;
    fn php_file_le_pstream() -> ::core::ffi::c_int;
    fn _php_stream_alloc(
        ops: *const php_stream_ops,
        abstract_0: *mut ::core::ffi::c_void,
        persistent_id: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> *mut php_stream;
    fn _php_stream_copy_to_mem(
        src: *mut php_stream,
        maxlen: size_t,
        persistent: bool,
    ) -> *mut zend_string;
    static mut core_globals: _php_core_globals;
    fn expand_filepath(
        filepath: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn php_check_open_basedir(path: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn tsrm_realpath(
        path: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    fn sqlite3_libversion() -> *const ::core::ffi::c_char;
    fn sqlite3_libversion_number() -> ::core::ffi::c_int;
    fn sqlite3_close(_: *mut sqlite3) -> ::core::ffi::c_int;
    fn sqlite3_close_v2(_: *mut sqlite3) -> ::core::ffi::c_int;
    fn sqlite3_exec(
        _: *mut sqlite3,
        sql: *const ::core::ffi::c_char,
        callback: Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                ::core::ffi::c_int,
                *mut *mut ::core::ffi::c_char,
                *mut *mut ::core::ffi::c_char,
            ) -> ::core::ffi::c_int,
        >,
        _: *mut ::core::ffi::c_void,
        errmsg: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn sqlite3_db_config(_: *mut sqlite3, op: ::core::ffi::c_int, ...) -> ::core::ffi::c_int;
    fn sqlite3_extended_result_codes(
        _: *mut sqlite3,
        onoff: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn sqlite3_last_insert_rowid(_: *mut sqlite3) -> sqlite3_int64;
    fn sqlite3_changes(_: *mut sqlite3) -> ::core::ffi::c_int;
    fn sqlite3_busy_timeout(_: *mut sqlite3, ms: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn sqlite3_mprintf(_: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn sqlite3_free(_: *mut ::core::ffi::c_void);
    fn sqlite3_set_authorizer(
        _: *mut sqlite3,
        xAuth: Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                ::core::ffi::c_int,
                *const ::core::ffi::c_char,
                *const ::core::ffi::c_char,
                *const ::core::ffi::c_char,
                *const ::core::ffi::c_char,
            ) -> ::core::ffi::c_int,
        >,
        pUserData: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn sqlite3_open_v2(
        filename: *const ::core::ffi::c_char,
        ppDb: *mut *mut sqlite3,
        flags: ::core::ffi::c_int,
        zVfs: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn sqlite3_errcode(db: *mut sqlite3) -> ::core::ffi::c_int;
    fn sqlite3_extended_errcode(db: *mut sqlite3) -> ::core::ffi::c_int;
    fn sqlite3_errmsg(_: *mut sqlite3) -> *const ::core::ffi::c_char;
    fn sqlite3_errstr(_: ::core::ffi::c_int) -> *const ::core::ffi::c_char;
    fn sqlite3_prepare_v2(
        db: *mut sqlite3,
        zSql: *const ::core::ffi::c_char,
        nByte: ::core::ffi::c_int,
        ppStmt: *mut *mut sqlite3_stmt,
        pzTail: *mut *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn sqlite3_sql(pStmt: *mut sqlite3_stmt) -> *const ::core::ffi::c_char;
    fn sqlite3_expanded_sql(pStmt: *mut sqlite3_stmt) -> *mut ::core::ffi::c_char;
    fn sqlite3_stmt_readonly(pStmt: *mut sqlite3_stmt) -> ::core::ffi::c_int;
    fn sqlite3_stmt_isexplain(pStmt: *mut sqlite3_stmt) -> ::core::ffi::c_int;
    fn sqlite3_stmt_explain(
        pStmt: *mut sqlite3_stmt,
        eMode: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn sqlite3_stmt_busy(_: *mut sqlite3_stmt) -> ::core::ffi::c_int;
    fn sqlite3_bind_blob(
        _: *mut sqlite3_stmt,
        _: ::core::ffi::c_int,
        _: *const ::core::ffi::c_void,
        n: ::core::ffi::c_int,
        _: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    ) -> ::core::ffi::c_int;
    fn sqlite3_bind_double(
        _: *mut sqlite3_stmt,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_double,
    ) -> ::core::ffi::c_int;
    fn sqlite3_bind_int64(
        _: *mut sqlite3_stmt,
        _: ::core::ffi::c_int,
        _: sqlite3_int64,
    ) -> ::core::ffi::c_int;
    fn sqlite3_bind_null(_: *mut sqlite3_stmt, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn sqlite3_bind_text(
        _: *mut sqlite3_stmt,
        _: ::core::ffi::c_int,
        _: *const ::core::ffi::c_char,
        _: ::core::ffi::c_int,
        _: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    ) -> ::core::ffi::c_int;
    fn sqlite3_bind_parameter_count(_: *mut sqlite3_stmt) -> ::core::ffi::c_int;
    fn sqlite3_bind_parameter_index(
        _: *mut sqlite3_stmt,
        zName: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn sqlite3_clear_bindings(_: *mut sqlite3_stmt) -> ::core::ffi::c_int;
    fn sqlite3_column_count(pStmt: *mut sqlite3_stmt) -> ::core::ffi::c_int;
    fn sqlite3_column_name(
        _: *mut sqlite3_stmt,
        N: ::core::ffi::c_int,
    ) -> *const ::core::ffi::c_char;
    fn sqlite3_step(_: *mut sqlite3_stmt) -> ::core::ffi::c_int;
    fn sqlite3_data_count(pStmt: *mut sqlite3_stmt) -> ::core::ffi::c_int;
    fn sqlite3_column_blob(
        _: *mut sqlite3_stmt,
        iCol: ::core::ffi::c_int,
    ) -> *const ::core::ffi::c_void;
    fn sqlite3_column_double(
        _: *mut sqlite3_stmt,
        iCol: ::core::ffi::c_int,
    ) -> ::core::ffi::c_double;
    fn sqlite3_column_int64(_: *mut sqlite3_stmt, iCol: ::core::ffi::c_int) -> sqlite3_int64;
    fn sqlite3_column_text(
        _: *mut sqlite3_stmt,
        iCol: ::core::ffi::c_int,
    ) -> *const ::core::ffi::c_uchar;
    fn sqlite3_column_bytes(_: *mut sqlite3_stmt, iCol: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn sqlite3_column_type(_: *mut sqlite3_stmt, iCol: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn sqlite3_finalize(pStmt: *mut sqlite3_stmt) -> ::core::ffi::c_int;
    fn sqlite3_reset(pStmt: *mut sqlite3_stmt) -> ::core::ffi::c_int;
    fn sqlite3_create_function(
        db: *mut sqlite3,
        zFunctionName: *const ::core::ffi::c_char,
        nArg: ::core::ffi::c_int,
        eTextRep: ::core::ffi::c_int,
        pApp: *mut ::core::ffi::c_void,
        xFunc: Option<
            unsafe extern "C" fn(
                *mut sqlite3_context,
                ::core::ffi::c_int,
                *mut *mut sqlite3_value,
            ) -> (),
        >,
        xStep: Option<
            unsafe extern "C" fn(
                *mut sqlite3_context,
                ::core::ffi::c_int,
                *mut *mut sqlite3_value,
            ) -> (),
        >,
        xFinal: Option<unsafe extern "C" fn(*mut sqlite3_context) -> ()>,
    ) -> ::core::ffi::c_int;
    fn sqlite3_value_double(_: *mut sqlite3_value) -> ::core::ffi::c_double;
    fn sqlite3_value_int64(_: *mut sqlite3_value) -> sqlite3_int64;
    fn sqlite3_value_text(_: *mut sqlite3_value) -> *const ::core::ffi::c_uchar;
    fn sqlite3_value_bytes(_: *mut sqlite3_value) -> ::core::ffi::c_int;
    fn sqlite3_value_type(_: *mut sqlite3_value) -> ::core::ffi::c_int;
    fn sqlite3_aggregate_context(
        _: *mut sqlite3_context,
        nBytes: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn sqlite3_user_data(_: *mut sqlite3_context) -> *mut ::core::ffi::c_void;
    fn sqlite3_result_double(_: *mut sqlite3_context, _: ::core::ffi::c_double);
    fn sqlite3_result_error(
        _: *mut sqlite3_context,
        _: *const ::core::ffi::c_char,
        _: ::core::ffi::c_int,
    );
    fn sqlite3_result_int64(_: *mut sqlite3_context, _: sqlite3_int64);
    fn sqlite3_result_null(_: *mut sqlite3_context);
    fn sqlite3_result_text(
        _: *mut sqlite3_context,
        _: *const ::core::ffi::c_char,
        _: ::core::ffi::c_int,
        _: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    );
    fn sqlite3_create_collation(
        _: *mut sqlite3,
        zName: *const ::core::ffi::c_char,
        eTextRep: ::core::ffi::c_int,
        pArg: *mut ::core::ffi::c_void,
        xCompare: Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                ::core::ffi::c_int,
                *const ::core::ffi::c_void,
                ::core::ffi::c_int,
                *const ::core::ffi::c_void,
            ) -> ::core::ffi::c_int,
        >,
    ) -> ::core::ffi::c_int;
    fn sqlite3_db_handle(_: *mut sqlite3_stmt) -> *mut sqlite3;
    fn sqlite3_load_extension(
        db: *mut sqlite3,
        zFile: *const ::core::ffi::c_char,
        zProc: *const ::core::ffi::c_char,
        pzErrMsg: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn sqlite3_enable_load_extension(
        db: *mut sqlite3,
        onoff: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn sqlite3_blob_open(
        _: *mut sqlite3,
        zDb: *const ::core::ffi::c_char,
        zTable: *const ::core::ffi::c_char,
        zColumn: *const ::core::ffi::c_char,
        iRow: sqlite3_int64,
        flags: ::core::ffi::c_int,
        ppBlob: *mut *mut sqlite3_blob,
    ) -> ::core::ffi::c_int;
    fn sqlite3_blob_close(_: *mut sqlite3_blob) -> ::core::ffi::c_int;
    fn sqlite3_blob_bytes(_: *mut sqlite3_blob) -> ::core::ffi::c_int;
    fn sqlite3_blob_read(
        _: *mut sqlite3_blob,
        Z: *mut ::core::ffi::c_void,
        N: ::core::ffi::c_int,
        iOffset: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn sqlite3_blob_write(
        _: *mut sqlite3_blob,
        z: *const ::core::ffi::c_void,
        n: ::core::ffi::c_int,
        iOffset: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn sqlite3_backup_init(
        pDest: *mut sqlite3,
        zDestName: *const ::core::ffi::c_char,
        pSource: *mut sqlite3,
        zSourceName: *const ::core::ffi::c_char,
    ) -> *mut sqlite3_backup;
    fn sqlite3_backup_step(p: *mut sqlite3_backup, nPage: ::core::ffi::c_int)
        -> ::core::ffi::c_int;
    fn sqlite3_backup_finish(p: *mut sqlite3_backup) -> ::core::ffi::c_int;
    static mut zend_ce_exception: *mut zend_class_entry;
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
pub type __gnuc_va_list = __builtin_va_list;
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
pub type va_list = __gnuc_va_list;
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
pub type zend_string_init_interned_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string>;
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
                                    pub is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error:
        [u8; 2],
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

impl _php_stream {
    pub fn is_persistent(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1) as uint16_t
    }
    pub fn set_is_persistent(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 0)) | ((value as u16 & 1) << 0);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn in_free(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 1) & 3) as uint16_t
    }
    pub fn set_in_free(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 1)) | ((value as u16 & 3) << 1);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn eof(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 3) & 1) as uint16_t
    }
    pub fn set_eof(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value as u16 & 1) << 3);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn __exposed(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 4) & 1) as uint16_t
    }
    pub fn set___exposed(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 4)) | ((value as u16 & 1) << 4);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 5) & 3) as uint16_t
    }
    pub fn set_fclose_stdiocast(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 5)) | ((value as u16 & 3) << 5);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn has_buffered_data(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 7) & 1) as uint16_t
    }
    pub fn set_has_buffered_data(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 7)) | ((value as u16 & 1) << 7);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast_flush_in_progress(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 8) & 1) as uint16_t
    }
    pub fn set_fclose_stdiocast_flush_in_progress(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 8)) | ((value as u16 & 1) << 8);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fatal_error(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 9) & 1) as uint16_t
    }
    pub fn set_fatal_error(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 9)) | ((value as u16 & 1) << 9);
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
        unsafe extern "C" fn(*mut php_stream_wrapper, *mut php_stream) -> ::core::ffi::c_int,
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
        unsafe extern "C" fn(*mut php_stream, *const ::core::ffi::c_char, size_t) -> ssize_t,
    >,
    pub read:
        Option<unsafe extern "C" fn(*mut php_stream, *mut ::core::ffi::c_char, size_t) -> ssize_t>,
    pub close:
        Option<unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int>,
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
        unsafe extern "C" fn(*mut php_stream, *mut php_stream_statbuf) -> ::core::ffi::c_int,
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
pub type zend_sqlite3_globals = _zend_sqlite3_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_sqlite3_globals {
    pub extension_dir: *mut ::core::ffi::c_char,
    pub dbconfig_defensive: ::core::ffi::c_int,
}
pub type php_sqlite3_result = _php_sqlite3_result_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_sqlite3_result_object {
    pub db_obj: *mut php_sqlite3_db_object,
    pub stmt_obj: *mut php_sqlite3_stmt,
    pub is_prepared_statement: bool,
    pub column_count: ::core::ffi::c_int,
    pub column_names: *mut *mut zend_string,
    pub zo: zend_object,
}
pub type php_sqlite3_stmt = _php_sqlite3_stmt_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_sqlite3_stmt_object {
    pub stmt: *mut sqlite3_stmt,
    pub db_obj: *mut php_sqlite3_db_object,
    pub initialised: bool,
    pub bound_params: *mut HashTable,
    pub zo: zend_object,
}
pub type php_sqlite3_db_object = _php_sqlite3_db_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_sqlite3_db_object {
    pub initialised: bool,
    pub exception: bool,
    pub db: *mut sqlite3,
    pub funcs: *mut php_sqlite3_func,
    pub collations: *mut php_sqlite3_collation,
    pub authorizer_fcc: zend_fcall_info_cache,
    pub in_callback: ::core::ffi::c_uint,
    pub free_list: zend_llist,
    pub zo: zend_object,
}
pub type php_sqlite3_collation = _php_sqlite3_collation;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_sqlite3_collation {
    pub next: *mut _php_sqlite3_collation,
    pub collation_name: *mut zend_string,
    pub cmp_func: zend_fcall_info_cache,
    pub in_callback_ptr: *mut ::core::ffi::c_uint,
}
pub type php_sqlite3_func = _php_sqlite3_func;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_sqlite3_func {
    pub next: *mut _php_sqlite3_func,
    pub func_name: *mut zend_string,
    pub argc: ::core::ffi::c_int,
    pub func: zend_fcall_info_cache,
    pub step: zend_fcall_info_cache,
    pub fini: zend_fcall_info_cache,
    pub in_callback_ptr: *mut ::core::ffi::c_uint,
}
pub type sqlite3_int64 = sqlite_int64;
pub type sqlite_int64 = ::core::ffi::c_longlong;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_sqlite3_bound_param {
    pub param_number: zend_long,
    pub name: *mut zend_string,
    pub type_0: zend_long,
    pub parameter: zval,
}
pub type sqlite3_destructor_type = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_stream_sqlite3_data {
    pub blob: *mut sqlite3_blob,
    pub position: size_t,
    pub size: size_t,
    pub flags: ::core::ffi::c_int,
}
pub type php_sqlite3_agg_context = _php_sqlite3_agg_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_sqlite3_agg_context {
    pub zval_context: zval,
    pub row_count: zend_long,
}
pub const SEEK_SET: ::core::ffi::c_int = 0;
pub const SEEK_CUR: ::core::ffi::c_int = 1;
pub const SEEK_END: ::core::ffi::c_int = 2;
pub const _ZEND_TYPE_NULLABLE_BIT: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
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
pub const IS_RESOURCE_EX: ::core::ffi::c_int =
    IS_RESOURCE | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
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
pub const ZEND_ACC_NO_DYNAMIC_PROPERTIES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int;
pub const ZEND_ACC_NOT_SERIALIZABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const IS_UNUSED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn add_assoc_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    add_assoc_long_ex(arg, key, strlen(key), n);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_string(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
) {
    add_assoc_string_ex(arg, key, strlen(key), str);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_zval(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut value: *mut zval,
) {
    add_assoc_zval_ex(arg, key, strlen(key), value);
}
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
unsafe extern "C" fn zend_fcc_addref(mut fcc: *mut zend_fcall_info_cache) {
    if ((*fcc).function_handler == &raw mut executor_globals.trampoline) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut copy: *mut zend_function = (if 0 != 0 {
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
            copy as *mut ::core::ffi::c_void,
            (*fcc).function_handler as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_function>() as size_t,
        );
        (*(*fcc).function_handler).common.function_name = ::core::ptr::null_mut::<zend_string>();
        (*fcc).function_handler = copy;
    }
    if php_zend_type_core::ptr_is_present((*fcc).object.is_null()) {
        zend_gc_addref(&raw mut (*(*fcc).object).gc);
    }
    if php_zend_type_core::ptr_is_present((*fcc).closure.is_null()) {
        zend_gc_addref(&raw mut (*(*fcc).closure).gc);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_fcc_dup(
    mut dest: *mut zend_fcall_info_cache,
    mut src: *const zend_fcall_info_cache,
) {
    memcpy(
        dest as *mut ::core::ffi::c_void,
        src as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_fcall_info_cache>() as size_t,
    );
    zend_fcc_addref(dest);
}
#[inline(always)]
unsafe extern "C" fn zend_fcc_dtor(mut fcc: *mut zend_fcall_info_cache) {
    if php_zend_type_core::ptr_is_present((*fcc).object.is_null()) {
        zend_object_release((*fcc).object);
    }
    zend_release_fcall_info_cache(fcc);
    if php_zend_type_core::ptr_is_present((*fcc).closure.is_null()) {
        zend_object_release((*fcc).closure);
    }
    *fcc = empty_fcall_info_cache;
}
#[inline(always)]
unsafe extern "C" fn zend_get_gc_buffer_add_fcc(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut fcc: *mut zend_fcall_info_cache,
) {
    if php_zend_type_core::ptr_is_present((*fcc).object.is_null()) {
        zend_get_gc_buffer_add_obj(gc_buffer, (*fcc).object as *mut zend_object);
    }
    if php_zend_type_core::ptr_is_present((*fcc).closure.is_null()) {
        zend_get_gc_buffer_add_obj(gc_buffer, (*fcc).closure as *mut zend_object);
    }
}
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
pub const ZPP_ERROR_WRONG_CALLBACK: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CALLBACK_OR_NULL: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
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
unsafe extern "C" fn zval_get_string(mut op: *mut zval) -> *mut zend_string {
    return if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_string_copy((*op).value.str_0 as *mut zend_string) as *mut zend_string
    } else {
        zval_get_string_func(op)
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
pub const DEFAULT_SLASH: ::core::ffi::c_int = '/' as i32;
#[no_mangle]
pub static mut sqlite3_globals: zend_sqlite3_globals = _zend_sqlite3_globals {
    extension_dir: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    dbconfig_defensive: 0,
};
pub static mut ini_entries: [zend_ini_entry_def; 3] = [_zend_ini_entry_def {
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
}; 3];
static mut sqlite3_object_handlers: zend_object_handlers = _zend_object_handlers {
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
static mut sqlite3_stmt_object_handlers: zend_object_handlers = _zend_object_handlers {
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
static mut sqlite3_result_object_handlers: zend_object_handlers = _zend_object_handlers {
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
static mut php_sqlite3_exception_ce: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
static mut php_sqlite3_sc_entry: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
static mut php_sqlite3_stmt_entry: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
#[no_mangle]
pub static mut php_sqlite3_result_entry: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
unsafe extern "C" fn php_sqlite3_error(
    mut db_obj: *mut php_sqlite3_db_object,
    mut errcode: ::core::ffi::c_int,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut arg: ::core::ffi::VaList<'_>;
    let mut message: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    arg = args.clone();
    zend_vspprintf(&raw mut message, 0 as size_t, format, arg.clone());
    if php_zend_type_core::ptr_is_present(db_obj.is_null()) && php_zend_type_core::value_is_nonzero((*db_obj).exception as ::core::ffi::c_int) {
        zend_throw_exception(php_sqlite3_exception_ce, message, errcode as zend_long);
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            message,
        );
    }
    if php_zend_type_core::ptr_is_present(message.is_null()) {
        _efree(message as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_open(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut db_obj: *mut php_sqlite3_db_object = ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut encryption_key: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut fullpath: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut filename_len: size_t = 0;
    let mut encryption_key_len: size_t = 0 as size_t;
    let mut flags: zend_long = (SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE) as zend_long;
    let mut rc: ::core::ffi::c_int = 0;
    db_obj = php_sqlite3_db_from_obj((*object).value.obj as *mut zend_object);
    if FAILURE as ::core::ffi::c_int
        == zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"p|ls\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut filename,
            &raw mut filename_len,
            &raw mut flags,
            &raw mut encryption_key,
            &raw mut encryption_key_len,
        ) as ::core::ffi::c_int
    {
        return;
    }
    if (*db_obj).initialised {
        zend_throw_exception(
            zend_ce_exception,
            b"Already initialised DB Object\0" as *const u8 as *const ::core::ffi::c_char,
            0 as zend_long,
        );
        return;
    }
    if php_zend_type_core::value_is_nonzero(filename_len)
        && (filename_len
            != (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize)
            || memcmp(
                filename as *const ::core::ffi::c_void,
                b":memory:\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) != 0 as ::core::ffi::c_int)
    {
        fullpath = expand_filepath(filename, ::core::ptr::null_mut::<::core::ffi::c_char>());
        if php_zend_type_core::ptr_is_absent(fullpath.is_null()) {
            zend_throw_exception(
                zend_ce_exception,
                b"Unable to expand filepath\0" as *const u8 as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return;
        }
        if php_check_open_basedir(fullpath) != 0 {
            zend_throw_exception_ex(
                zend_ce_exception,
                0 as zend_long,
                b"open_basedir prohibits opening %s\0" as *const u8 as *const ::core::ffi::c_char,
                fullpath,
            );
            _efree(fullpath as *mut ::core::ffi::c_void);
            return;
        }
    } else {
        fullpath = filename;
    }
    rc = sqlite3_open_v2(
        fullpath,
        &raw mut (*db_obj).db,
        flags as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if rc != SQLITE_OK {
        zend_throw_exception_ex(
            zend_ce_exception,
            0 as zend_long,
            b"Unable to open database: %s\0" as *const u8 as *const ::core::ffi::c_char,
            if php_zend_type_core::ptr_is_present((*db_obj).db.is_null()) {
                sqlite3_errmsg((*db_obj).db)
            } else {
                sqlite3_errstr(rc)
            },
        );
        sqlite3_close((*db_obj).db);
        if fullpath != filename {
            _efree(fullpath as *mut ::core::ffi::c_void);
        }
        return;
    }
    (*db_obj).initialised = true_0 != 0;
    (*db_obj).authorizer_fcc = empty_fcall_info_cache;
    sqlite3_set_authorizer(
        (*db_obj).db,
        Some(
            php_sqlite3_authorizer
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    ::core::ffi::c_int,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                ) -> ::core::ffi::c_int,
        ),
        db_obj as *mut ::core::ffi::c_void,
    );
    if php_zend_type_core::value_is_nonzero(sqlite3_globals.dbconfig_defensive) {
        sqlite3_db_config(
            (*db_obj).db,
            SQLITE_DBCONFIG_DEFENSIVE,
            1 as ::core::ffi::c_int,
            NULL_0,
        );
    }
    if fullpath != filename {
        _efree(fullpath as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_close(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut db_obj: *mut php_sqlite3_db_object = ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut errcode: ::core::ffi::c_int = 0;
    db_obj = php_sqlite3_db_from_obj((*object).value.obj as *mut zend_object);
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
    if (*db_obj).initialised {
        if php_zend_type_core::value_is_nonzero((*db_obj).in_callback) {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Cannot close SQLite3 database while inside a callback\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        zend_llist_clean(&raw mut (*db_obj).free_list);
        if php_zend_type_core::ptr_is_present((*db_obj).db.is_null()) {
            errcode = sqlite3_close((*db_obj).db);
            if errcode != SQLITE_OK {
                php_sqlite3_error(
                    db_obj,
                    errcode,
                    b"Unable to close database: %s\0" as *const u8 as *const ::core::ffi::c_char,
                    sqlite3_errmsg((*db_obj).db),
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        }
        (*db_obj).initialised = false_0 != 0;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_exec(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut db_obj: *mut php_sqlite3_db_object = ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut errcode: ::core::ffi::c_int = 0;
    let mut sql: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut errtext: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    db_obj = php_sqlite3_db_from_obj((*object).value.obj as *mut zend_object);
    if FAILURE as ::core::ffi::c_int
        == zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"S\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut sql,
        ) as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(db_obj.is_null()) || !(*db_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    errcode = sqlite3_exec(
        (*db_obj).db,
        &raw mut (*sql).val as *mut ::core::ffi::c_char,
        None,
        NULL_0,
        &raw mut errtext,
    );
    if errcode != SQLITE_OK {
        php_sqlite3_error(
            db_obj,
            errcode,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            errtext,
        );
        sqlite3_free(errtext as *mut ::core::ffi::c_void);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_version(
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
    add_assoc_string(
        return_value,
        b"versionString\0" as *const u8 as *const ::core::ffi::c_char,
        sqlite3_libversion() as *mut ::core::ffi::c_char,
    );
    add_assoc_long(
        return_value,
        b"versionNumber\0" as *const u8 as *const ::core::ffi::c_char,
        sqlite3_libversion_number() as zend_long,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_lastInsertRowID(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut db_obj: *mut php_sqlite3_db_object = ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    db_obj = php_sqlite3_db_from_obj((*object).value.obj as *mut zend_object);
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
    if php_zend_type_core::ptr_is_absent(db_obj.is_null()) || !(*db_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = sqlite3_last_insert_rowid((*db_obj).db) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_lastErrorCode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut db_obj: *mut php_sqlite3_db_object = ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    db_obj = php_sqlite3_db_from_obj((*object).value.obj as *mut zend_object);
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
    if php_zend_type_core::ptr_is_absent(db_obj.is_null()) || php_zend_type_core::ptr_is_absent((*db_obj).db.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*db_obj).initialised {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = sqlite3_errcode((*db_obj).db) as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return;
    } else {
        let mut __z_0: *mut zval = return_value;
        (*__z_0).value.lval = 0 as zend_long;
        (*__z_0).u1.type_info = IS_LONG as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_lastExtendedErrorCode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut db_obj: *mut php_sqlite3_db_object = ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    db_obj = php_sqlite3_db_from_obj((*object).value.obj as *mut zend_object);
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
    if php_zend_type_core::ptr_is_absent(db_obj.is_null()) || php_zend_type_core::ptr_is_absent((*db_obj).db.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*db_obj).initialised {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = sqlite3_extended_errcode((*db_obj).db) as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return;
    } else {
        let mut __z_0: *mut zval = return_value;
        (*__z_0).value.lval = 0 as zend_long;
        (*__z_0).u1.type_info = IS_LONG as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_enableExtendedResultCodes(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut db_obj: *mut php_sqlite3_db_object = ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut enable: bool = 1 as ::core::ffi::c_int != 0;
    db_obj = php_sqlite3_db_from_obj((*object).value.obj as *mut zend_object);
    let mut ret: ::core::ffi::c_int = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut enable,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(db_obj.is_null()) || php_zend_type_core::ptr_is_absent((*db_obj).db.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*db_obj).initialised {
        ret = sqlite3_extended_result_codes(
            (*db_obj).db,
            if php_zend_type_core::value_is_nonzero(enable as ::core::ffi::c_int) {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            },
        );
        if ret == SQLITE_OK {
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_lastErrorMsg(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut db_obj: *mut php_sqlite3_db_object = ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    db_obj = php_sqlite3_db_from_obj((*object).value.obj as *mut zend_object);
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
    if php_zend_type_core::ptr_is_absent(db_obj.is_null()) || php_zend_type_core::ptr_is_absent((*db_obj).db.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*db_obj).initialised {
        let mut _s: *const ::core::ffi::c_char =
            sqlite3_errmsg((*db_obj).db) as *mut ::core::ffi::c_char;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string =
            zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    } else {
        let mut __z_0: *mut zval = return_value;
        let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_busyTimeout(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut db_obj: *mut php_sqlite3_db_object = ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut ms: zend_long = 0;
    db_obj = php_sqlite3_db_from_obj((*object).value.obj as *mut zend_object);
    if FAILURE as ::core::ffi::c_int
        == zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"l\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut ms,
        ) as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(db_obj.is_null()) || !(*db_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    ({
        let mut __x: ::core::ffi::c_int =
            sqlite3_busy_timeout((*db_obj).db, ms as ::core::ffi::c_int) as ::core::ffi::c_int;
    });
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_loadExtension(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut db_obj: *mut php_sqlite3_db_object = ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut extension: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut lib_path: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut extension_dir: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut errtext: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut fullpath: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut extension_len: size_t = 0;
    let mut extension_dir_len: size_t = 0;
    db_obj = php_sqlite3_db_from_obj((*object).value.obj as *mut zend_object);
    if FAILURE as ::core::ffi::c_int
        == zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut extension,
            &raw mut extension_len,
        ) as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(db_obj.is_null()) || !(*db_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent(sqlite3_globals.extension_dir.is_null()) {
        php_sqlite3_error(
            db_obj,
            0 as ::core::ffi::c_int,
            b"SQLite Extensions are disabled\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::value_is_zero(extension_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    extension_dir = sqlite3_globals.extension_dir;
    extension_dir_len = strlen(sqlite3_globals.extension_dir);
    if *extension_dir.offset(extension_dir_len.wrapping_sub(1 as size_t) as isize)
        as ::core::ffi::c_int
        == '/' as i32
    {
        zend_spprintf(
            &raw mut lib_path,
            0 as size_t,
            b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
            extension_dir,
            extension,
        );
    } else {
        zend_spprintf(
            &raw mut lib_path,
            0 as size_t,
            b"%s%c%s\0" as *const u8 as *const ::core::ffi::c_char,
            extension_dir,
            DEFAULT_SLASH,
            extension,
        );
    }
    if tsrm_realpath(lib_path, &raw mut fullpath as *mut ::core::ffi::c_char).is_null() {
        php_sqlite3_error(
            db_obj,
            0 as ::core::ffi::c_int,
            b"Unable to load extension at '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            lib_path,
        );
        _efree(lib_path as *mut ::core::ffi::c_void);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    _efree(lib_path as *mut ::core::ffi::c_void);
    if strncmp(
        &raw mut fullpath as *mut ::core::ffi::c_char,
        extension_dir,
        extension_dir_len,
    ) != 0 as ::core::ffi::c_int
    {
        php_sqlite3_error(
            db_obj,
            0 as ::core::ffi::c_int,
            b"Unable to open extensions outside the defined directory\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    sqlite3_enable_load_extension((*db_obj).db, 1 as ::core::ffi::c_int);
    if sqlite3_load_extension(
        (*db_obj).db,
        &raw mut fullpath as *mut ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
        &raw mut errtext,
    ) != SQLITE_OK
    {
        php_sqlite3_error(
            db_obj,
            0 as ::core::ffi::c_int,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            errtext,
        );
        sqlite3_free(errtext as *mut ::core::ffi::c_void);
        sqlite3_enable_load_extension((*db_obj).db, 0 as ::core::ffi::c_int);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    sqlite3_enable_load_extension((*db_obj).db, 0 as ::core::ffi::c_int);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_changes(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut db_obj: *mut php_sqlite3_db_object = ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    db_obj = php_sqlite3_db_from_obj((*object).value.obj as *mut zend_object);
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
    if php_zend_type_core::ptr_is_absent(db_obj.is_null()) || !(*db_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = sqlite3_changes((*db_obj).db) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_escapeString(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut sql: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ret: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if FAILURE as ::core::ffi::c_int
        == zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"S\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut sql,
        ) as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_nonzero((*sql).len) {
        ret = sqlite3_mprintf(
            b"%q\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*sql).val as *mut ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(ret.is_null()) {
            let mut _s: *const ::core::ffi::c_char = ret;
            let mut __z: *mut zval = return_value;
            let mut __s: *mut zend_string =
                zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            sqlite3_free(ret as *mut ::core::ffi::c_void);
        }
    } else {
        let mut __z_0: *mut zval = return_value;
        let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_prepare(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut db_obj: *mut php_sqlite3_db_object = ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut stmt_obj: *mut php_sqlite3_stmt = ::core::ptr::null_mut::<php_sqlite3_stmt>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut sql: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut errcode: ::core::ffi::c_int = 0;
    db_obj = php_sqlite3_db_from_obj((*object).value.obj as *mut zend_object);
    if FAILURE as ::core::ffi::c_int
        == zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"S\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut sql,
        ) as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(db_obj.is_null()) || !(*db_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero((*sql).len) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    object_init_ex(return_value, php_sqlite3_stmt_entry);
    stmt_obj = php_sqlite3_stmt_from_obj((*return_value).value.obj as *mut zend_object);
    (*stmt_obj).db_obj = db_obj;
    zval_addref_p(object as *mut zval);
    errcode = sqlite3_prepare_v2(
        (*db_obj).db,
        &raw mut (*sql).val as *mut ::core::ffi::c_char,
        (*sql).len as ::core::ffi::c_int,
        &raw mut (*stmt_obj).stmt,
        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
    );
    if errcode != SQLITE_OK {
        php_sqlite3_error(
            db_obj,
            errcode,
            b"Unable to prepare statement: %s\0" as *const u8 as *const ::core::ffi::c_char,
            sqlite3_errmsg((*db_obj).db),
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*stmt_obj).initialised = true_0 != 0;
    zend_llist_add_element(
        &raw mut (*db_obj).free_list,
        &raw mut stmt_obj as *const ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_query(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut db_obj: *mut php_sqlite3_db_object = ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut result: *mut php_sqlite3_result = ::core::ptr::null_mut::<php_sqlite3_result>();
    let mut stmt_obj: *mut php_sqlite3_stmt = ::core::ptr::null_mut::<php_sqlite3_stmt>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut stmt: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut sql: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut errtext: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut return_code: ::core::ffi::c_int = 0;
    db_obj = php_sqlite3_db_from_obj((*object).value.obj as *mut zend_object);
    if FAILURE as ::core::ffi::c_int
        == zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"S\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut sql,
        ) as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(db_obj.is_null()) || !(*db_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero((*sql).len) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if !(php_zend_type_core::ptr_is_absent((*execute_data).prev_execute_data.is_null())
        || !((*(*(*execute_data).prev_execute_data).func).common.type_0 as ::core::ffi::c_int
            != ZEND_INTERNAL_FUNCTION)
        || (*(*(*execute_data).prev_execute_data).opline).result_type as ::core::ffi::c_int
            != IS_UNUSED)
    {
        let mut errcode: ::core::ffi::c_int = 0;
        errcode = sqlite3_exec(
            (*db_obj).db,
            &raw mut (*sql).val as *mut ::core::ffi::c_char,
            None,
            NULL_0,
            &raw mut errtext,
        );
        if errcode != SQLITE_OK {
            php_sqlite3_error(
                db_obj,
                errcode,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                errtext,
            );
            sqlite3_free(errtext as *mut ::core::ffi::c_void);
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    object_init_ex(&raw mut stmt, php_sqlite3_stmt_entry);
    stmt_obj = php_sqlite3_stmt_from_obj(stmt.value.obj as *mut zend_object);
    (*stmt_obj).db_obj = db_obj;
    zval_addref_p(object as *mut zval);
    return_code = sqlite3_prepare_v2(
        (*db_obj).db,
        &raw mut (*sql).val as *mut ::core::ffi::c_char,
        (*sql).len as ::core::ffi::c_int,
        &raw mut (*stmt_obj).stmt,
        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
    );
    if return_code != SQLITE_OK {
        php_sqlite3_error(
            db_obj,
            return_code,
            b"Unable to prepare statement: %s\0" as *const u8 as *const ::core::ffi::c_char,
            sqlite3_errmsg((*db_obj).db),
        );
        zval_ptr_dtor(&raw mut stmt);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*stmt_obj).initialised = true_0 != 0;
    object_init_ex(return_value, php_sqlite3_result_entry);
    result = php_sqlite3_result_from_obj((*return_value).value.obj as *mut zend_object);
    (*result).db_obj = db_obj;
    (*result).stmt_obj = stmt_obj;
    (*result).column_names = ::core::ptr::null_mut::<*mut zend_string>();
    (*result).column_count = -(1 as ::core::ffi::c_int);
    return_code = sqlite3_step((*(*result).stmt_obj).stmt);
    match return_code {
        SQLITE_ROW | SQLITE_DONE => {
            zend_llist_add_element(
                &raw mut (*db_obj).free_list,
                &raw mut stmt_obj as *const ::core::ffi::c_void,
            );
            sqlite3_reset((*(*result).stmt_obj).stmt);
        }
        _ => {
            if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                php_sqlite3_error(
                    db_obj,
                    sqlite3_errcode((*db_obj).db),
                    b"Unable to execute statement: %s\0" as *const u8 as *const ::core::ffi::c_char,
                    sqlite3_errmsg((*db_obj).db),
                );
            }
            sqlite3_finalize((*stmt_obj).stmt);
            (*stmt_obj).initialised = false_0 != 0;
            zval_ptr_dtor(return_value as *mut zval);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    };
}
unsafe extern "C" fn sqlite_value_to_zval(
    mut db_obj: *mut php_sqlite3_db_object,
    mut stmt: *mut sqlite3_stmt,
    mut column: ::core::ffi::c_int,
    mut data: *mut zval,
) {
    let mut val: sqlite3_int64 = 0;
    match sqlite3_column_type(stmt, column) {
        SQLITE_INTEGER => {
            val = sqlite3_column_int64(stmt, column);
            let mut __z: *mut zval = data;
            (*__z).value.lval = val as zend_long;
            (*__z).u1.type_info = IS_LONG as uint32_t;
        }
        SQLITE_FLOAT => {
            let mut __z_0: *mut zval = data;
            (*__z_0).value.dval = sqlite3_column_double(stmt, column);
            (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
        }
        SQLITE_NULL => {
            (*data).u1.type_info = IS_NULL as uint32_t;
        }
        SQLITE3_TEXT => {
            let mut text: *const ::core::ffi::c_char =
                sqlite3_column_text(stmt, column) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_absent(text.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                php_sqlite3_error(
                    db_obj,
                    SQLITE_NOMEM,
                    b"Failed to retrieve column value due to out of memory\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                (*data).u1.type_info = IS_NULL as uint32_t;
            } else {
                let mut _s: *const ::core::ffi::c_char = text;
                let mut __z_1: *mut zval = data;
                let mut __s: *mut zend_string =
                    zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0)
                        as *mut zend_string;
                (*__z_1).value.str_0 = __s as *mut zend_string;
                (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
            }
        }
        SQLITE_BLOB | _ => {
            let mut blob: *const ::core::ffi::c_char =
                sqlite3_column_blob(stmt, column) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_absent(blob.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                if sqlite3_errcode(sqlite3_db_handle(stmt)) == SQLITE_NOMEM {
                    php_sqlite3_error(
                        db_obj,
                        SQLITE_NOMEM,
                        b"Failed to retrieve column value due to out of memory\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    (*data).u1.type_info = IS_NULL as uint32_t;
                } else {
                    let mut __z_2: *mut zval = data;
                    let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
                    (*__z_2).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_2).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                }
            } else {
                let mut __z_3: *mut zval = data;
                let mut __s_1: *mut zend_string = zend_string_init(
                    blob,
                    sqlite3_column_bytes(stmt, column) as size_t,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_3).value.str_0 = __s_1 as *mut zend_string;
                (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_querySingle(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut db_obj: *mut php_sqlite3_db_object = ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut sql: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut errtext: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut return_code: ::core::ffi::c_int = 0;
    let mut entire_row: bool = 0 as ::core::ffi::c_int != 0;
    let mut stmt: *mut sqlite3_stmt = ::core::ptr::null_mut::<sqlite3_stmt>();
    db_obj = php_sqlite3_db_from_obj((*object).value.obj as *mut zend_object);
    if FAILURE as ::core::ffi::c_int
        == zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"S|b\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut sql,
            &raw mut entire_row,
        ) as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(db_obj.is_null()) || !(*db_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero((*sql).len) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if !(php_zend_type_core::ptr_is_absent((*execute_data).prev_execute_data.is_null())
        || !((*(*(*execute_data).prev_execute_data).func).common.type_0 as ::core::ffi::c_int
            != ZEND_INTERNAL_FUNCTION)
        || (*(*(*execute_data).prev_execute_data).opline).result_type as ::core::ffi::c_int
            != IS_UNUSED)
    {
        let mut errcode: ::core::ffi::c_int = 0;
        errcode = sqlite3_exec(
            (*db_obj).db,
            &raw mut (*sql).val as *mut ::core::ffi::c_char,
            None,
            NULL_0,
            &raw mut errtext,
        );
        if errcode != SQLITE_OK {
            php_sqlite3_error(
                db_obj,
                errcode,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                errtext,
            );
            sqlite3_free(errtext as *mut ::core::ffi::c_void);
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    return_code = sqlite3_prepare_v2(
        (*db_obj).db,
        &raw mut (*sql).val as *mut ::core::ffi::c_char,
        (*sql).len as ::core::ffi::c_int,
        &raw mut stmt,
        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
    );
    if return_code != SQLITE_OK {
        php_sqlite3_error(
            db_obj,
            return_code,
            b"Unable to prepare statement: %s\0" as *const u8 as *const ::core::ffi::c_char,
            sqlite3_errmsg((*db_obj).db),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    return_code = sqlite3_step(stmt);
    match return_code {
        SQLITE_ROW => {
            if !entire_row {
                sqlite_value_to_zval(db_obj, stmt, 0 as ::core::ffi::c_int, return_value);
            } else {
                let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                let mut count: ::core::ffi::c_int = sqlite3_data_count(stmt);
                let mut __arr: *mut zend_array = if 0 != 0 {
                    if count as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(count as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(count as uint32_t) as *mut zend_array
                };
                let mut __z: *mut zval = return_value;
                (*__z).value.arr = __arr as *mut zend_array;
                (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                i = 0 as ::core::ffi::c_int;
                while i < count {
                    let mut data: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    sqlite_value_to_zval(db_obj, stmt, i, &raw mut data);
                    add_assoc_zval(
                        return_value,
                        sqlite3_column_name(stmt, i) as *mut ::core::ffi::c_char,
                        &raw mut data,
                    );
                    i += 1;
                }
            }
        }
        SQLITE_DONE => {
            if !entire_row {
                (*return_value).u1.type_info = IS_NULL as uint32_t;
            } else {
                let mut __z_0: *mut zval = return_value;
                (*__z_0).value.arr =
                    &raw const zend_empty_array as *mut zend_array as *mut zend_array;
                (*__z_0).u1.type_info = IS_ARRAY as uint32_t;
            }
        }
        _ => {
            if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                php_sqlite3_error(
                    db_obj,
                    sqlite3_errcode((*db_obj).db),
                    b"Unable to execute statement: %s\0" as *const u8 as *const ::core::ffi::c_char,
                    sqlite3_errmsg((*db_obj).db),
                );
            }
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        }
    }
    sqlite3_finalize(stmt);
}
unsafe extern "C" fn sqlite3_do_callback(
    mut fcc: *mut zend_fcall_info_cache,
    mut argc: uint32_t,
    mut argv: *mut *mut sqlite3_value,
    mut context: *mut sqlite3_context,
    mut is_agg: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut zargs: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut i: uint32_t = 0;
    let mut fake_argc: uint32_t = 0;
    let mut ret: zend_result = SUCCESS;
    let mut agg_context: *mut php_sqlite3_agg_context =
        ::core::ptr::null_mut::<php_sqlite3_agg_context>();
    let mut bailout: bool = false_0 != 0;
    let mut cb_func: *mut php_sqlite3_func = sqlite3_user_data(context) as *mut php_sqlite3_func;
    let mut in_callback: *mut ::core::ffi::c_uint = if php_zend_type_core::ptr_is_present(cb_func.is_null()) {
        (*cb_func).in_callback_ptr
    } else {
        ::core::ptr::null_mut::<::core::ffi::c_uint>()
    };
    if php_zend_type_core::value_is_nonzero(is_agg) {
        is_agg = 2 as ::core::ffi::c_int;
    }
    fake_argc = argc.wrapping_add(is_agg as uint32_t);
    if php_zend_type_core::ptr_is_present(in_callback.is_null()) {
        *in_callback = (*in_callback).wrapping_add(1);
    }
    if php_zend_type_core::value_is_nonzero(fake_argc) {
        zargs = _safe_emalloc(
            fake_argc as size_t,
            ::core::mem::size_of::<zval>() as size_t,
            0 as size_t,
        ) as *mut zval;
    }
    if php_zend_type_core::value_is_nonzero(is_agg) {
        agg_context = sqlite3_aggregate_context(
            context,
            ::core::mem::size_of::<php_sqlite3_agg_context>() as ::core::ffi::c_int,
        ) as *mut php_sqlite3_agg_context;
        if zval_get_type(&raw mut (*agg_context).zval_context) as ::core::ffi::c_int == IS_UNDEF {
            (*agg_context).zval_context.u1.type_info = IS_NULL as uint32_t;
        }
        let mut _z1: *mut zval = zargs.offset(0 as ::core::ffi::c_int as isize) as *mut zval;
        let mut _z2: *const zval = &raw mut (*agg_context).zval_context;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        let mut __z: *mut zval = zargs.offset(1 as ::core::ffi::c_int as isize) as *mut zval;
        (*__z).value.lval = (*agg_context).row_count;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    }
    i = 0 as uint32_t;
    while i < argc {
        match sqlite3_value_type(*argv.offset(i as isize)) {
            SQLITE_INTEGER => {
                let mut __z_0: *mut zval =
                    zargs.offset(i.wrapping_add(is_agg as uint32_t) as isize) as *mut zval;
                (*__z_0).value.lval = sqlite3_value_int64(*argv.offset(i as isize)) as zend_long;
                (*__z_0).u1.type_info = IS_LONG as uint32_t;
            }
            SQLITE_FLOAT => {
                let mut __z_1: *mut zval =
                    zargs.offset(i.wrapping_add(is_agg as uint32_t) as isize) as *mut zval;
                (*__z_1).value.dval = sqlite3_value_double(*argv.offset(i as isize));
                (*__z_1).u1.type_info = IS_DOUBLE as uint32_t;
            }
            SQLITE_NULL => {
                (*zargs.offset(i.wrapping_add(is_agg as uint32_t) as isize))
                    .u1
                    .type_info = IS_NULL as uint32_t;
            }
            SQLITE_BLOB | SQLITE3_TEXT | _ => {
                let mut __z_2: *mut zval =
                    zargs.offset(i.wrapping_add(is_agg as uint32_t) as isize) as *mut zval;
                let mut __s: *mut zend_string = zend_string_init(
                    sqlite3_value_text(*argv.offset(i as isize)) as *mut ::core::ffi::c_char,
                    sqlite3_value_bytes(*argv.offset(i as isize)) as size_t,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_2).value.str_0 = __s as *mut zend_string;
                (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
            }
        }
        i = i.wrapping_add(1);
    }
    let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
    let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: __sigset_t { __val: [0; 16] },
    }; 1];
    executor_globals.bailout = &raw mut __bailout;
    if __sigsetjmp(
        &raw mut __bailout as *mut __jmp_buf_tag,
        0 as ::core::ffi::c_int,
    ) == 0 as ::core::ffi::c_int
    {
        zend_call_known_fcc(
            fcc,
            &raw mut retval,
            fake_argc,
            zargs,
            ::core::ptr::null_mut::<HashTable>(),
        );
    } else {
        executor_globals.bailout = __orig_bailout;
        bailout = true_0 != 0;
    }
    executor_globals.bailout = __orig_bailout;
    if php_zend_type_core::ptr_is_present(in_callback.is_null()) {
        *in_callback = (*in_callback).wrapping_sub(1);
    }
    if php_zend_type_core::value_is_nonzero(is_agg) {
        zval_ptr_dtor(zargs.offset(0 as ::core::ffi::c_int as isize) as *mut zval);
        zval_ptr_dtor(zargs.offset(1 as ::core::ffi::c_int as isize) as *mut zval);
    }
    if php_zend_type_core::value_is_nonzero(fake_argc) {
        i = is_agg as uint32_t;
        while i < argc.wrapping_add(is_agg as uint32_t) {
            zval_ptr_dtor(zargs.offset(i as isize) as *mut zval);
            i = i.wrapping_add(1);
        }
        _efree(zargs as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::value_is_zero(is_agg) || php_zend_type_core::ptr_is_absent(argv.is_null()) {
        if !(zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF) {
            match zval_get_type(&raw mut retval) as ::core::ffi::c_int {
                IS_LONG => {
                    sqlite3_result_int64(context, retval.value.lval as sqlite3_int64);
                }
                IS_NULL => {
                    sqlite3_result_null(context);
                }
                IS_DOUBLE => {
                    sqlite3_result_double(context, retval.value.dval);
                }
                _ => {
                    let mut tmp: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                    let mut str: *mut zend_string =
                        zval_try_get_tmp_string(&raw mut retval, &raw mut tmp);
                    if php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        ret = FAILURE;
                    } else {
                        sqlite3_result_text(
                            context,
                            &raw mut (*str).val as *mut ::core::ffi::c_char,
                            (*str).len as ::core::ffi::c_int,
                            ::core::mem::transmute::<
                                isize,
                                Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
                            >(
                                -(1 as ::core::ffi::c_int) as isize
                            ),
                        );
                        zend_tmp_string_release(tmp);
                    }
                }
            }
        } else {
            sqlite3_result_error(
                context,
                b"failed to invoke callback\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
        }
        if php_zend_type_core::ptr_is_present(agg_context.is_null())
            && !(zval_get_type(&raw mut (*agg_context).zval_context) as ::core::ffi::c_int
                == IS_UNDEF)
        {
            zval_ptr_dtor(&raw mut (*agg_context).zval_context);
        }
    } else {
        if php_zend_type_core::ptr_is_present(agg_context.is_null())
            && !(zval_get_type(&raw mut (*agg_context).zval_context) as ::core::ffi::c_int
                == IS_UNDEF)
        {
            zval_ptr_dtor(&raw mut (*agg_context).zval_context);
        }
        let mut _z1_0: *mut zval = &raw mut (*agg_context).zval_context;
        let mut _z2_0: *const zval = &raw mut retval;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
        retval.u1.type_info = IS_UNDEF as uint32_t;
    }
    if !(zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF) {
        zval_ptr_dtor(&raw mut retval);
    }
    if bailout {
        _zend_bailout(
            b"/home/hatch/workspace/php-src/ext/sqlite3/sqlite3.c\0" as *const u8
                as *const ::core::ffi::c_char,
            908 as uint32_t,
        );
    }
    return ret as ::core::ffi::c_int;
}
unsafe extern "C" fn php_sqlite3_callback_func(
    mut context: *mut sqlite3_context,
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut sqlite3_value,
) {
    let mut func: *mut php_sqlite3_func = sqlite3_user_data(context) as *mut php_sqlite3_func;
    sqlite3_do_callback(
        &raw mut (*func).func,
        argc as uint32_t,
        argv,
        context,
        0 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn php_sqlite3_callback_step(
    mut context: *mut sqlite3_context,
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut sqlite3_value,
) {
    let mut func: *mut php_sqlite3_func = sqlite3_user_data(context) as *mut php_sqlite3_func;
    let mut agg_context: *mut php_sqlite3_agg_context = sqlite3_aggregate_context(
        context,
        ::core::mem::size_of::<php_sqlite3_agg_context>() as ::core::ffi::c_int,
    ) as *mut php_sqlite3_agg_context;
    (*agg_context).row_count += 1;
    sqlite3_do_callback(
        &raw mut (*func).step,
        argc as uint32_t,
        argv,
        context,
        1 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn php_sqlite3_callback_final(mut context: *mut sqlite3_context) {
    let mut func: *mut php_sqlite3_func = sqlite3_user_data(context) as *mut php_sqlite3_func;
    let mut agg_context: *mut php_sqlite3_agg_context = sqlite3_aggregate_context(
        context,
        ::core::mem::size_of::<php_sqlite3_agg_context>() as ::core::ffi::c_int,
    ) as *mut php_sqlite3_agg_context;
    (*agg_context).row_count = 0 as zend_long;
    sqlite3_do_callback(
        &raw mut (*func).fini,
        0 as uint32_t,
        ::core::ptr::null_mut::<*mut sqlite3_value>(),
        context,
        1 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn php_sqlite3_callback_compare(
    mut coll: *mut ::core::ffi::c_void,
    mut a_len: ::core::ffi::c_int,
    mut a: *const ::core::ffi::c_void,
    mut b_len: ::core::ffi::c_int,
    mut b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut collation: *mut php_sqlite3_collation = coll as *mut php_sqlite3_collation;
    let mut zargs: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut bailout: bool = false_0 != 0;
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    let mut __z: *mut zval =
        (&raw mut zargs as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s: *mut zend_string = zend_string_init(
        a as *const ::core::ffi::c_char,
        a_len as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_0: *mut zval =
        (&raw mut zargs as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s_0: *mut zend_string = zend_string_init(
        b as *const ::core::ffi::c_char,
        b_len as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    if php_zend_type_core::ptr_is_present((*collation).in_callback_ptr.is_null()) {
        *(*collation).in_callback_ptr = (*(*collation).in_callback_ptr).wrapping_add(1);
    }
    let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
    let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: __sigset_t { __val: [0; 16] },
    }; 1];
    executor_globals.bailout = &raw mut __bailout;
    if __sigsetjmp(
        &raw mut __bailout as *mut __jmp_buf_tag,
        0 as ::core::ffi::c_int,
    ) == 0 as ::core::ffi::c_int
    {
        zend_call_known_fcc(
            &raw mut (*collation).cmp_func,
            &raw mut retval,
            2 as uint32_t,
            &raw mut zargs as *mut zval,
            ::core::ptr::null_mut::<HashTable>(),
        );
    } else {
        executor_globals.bailout = __orig_bailout;
        bailout = true_0 != 0;
    }
    executor_globals.bailout = __orig_bailout;
    if php_zend_type_core::ptr_is_present((*collation).in_callback_ptr.is_null()) {
        *(*collation).in_callback_ptr = (*(*collation).in_callback_ptr).wrapping_sub(1);
    }
    zval_ptr_dtor(
        (&raw mut zargs as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval,
    );
    zval_ptr_dtor(
        (&raw mut zargs as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval,
    );
    if bailout {
        zval_ptr_dtor(&raw mut retval);
        _zend_bailout(
            b"/home/hatch/workspace/php-src/ext/sqlite3/sqlite3.c\0" as *const u8
                as *const ::core::ffi::c_char,
            978 as uint32_t,
        );
    }
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        ret = 0 as ::core::ffi::c_int;
    } else if zval_get_type(&raw mut retval) as ::core::ffi::c_int != IS_LONG {
        php_sqlite3_error(
            ::core::ptr::null_mut::<php_sqlite3_db_object>(),
            0 as ::core::ffi::c_int,
            b"An error occurred while invoking the compare callback (invalid return type).  Collation behaviour is undefined.\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        ret = retval.value.lval as ::core::ffi::c_int;
    }
    zval_ptr_dtor(&raw mut retval);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_createFunction(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut db_obj: *mut php_sqlite3_db_object = ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut func: *mut php_sqlite3_func = ::core::ptr::null_mut::<php_sqlite3_func>();
    let mut sql_func: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut fci: zend_fcall_info = empty_fcall_info;
    let mut fcc: zend_fcall_info_cache = empty_fcall_info_cache;
    let mut sql_func_num_args: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    let mut flags: zend_long = 0 as zend_long;
    db_obj = php_sqlite3_db_from_obj((*object).value.obj as *mut zend_object);
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"SF|ll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut sql_func,
        &raw mut fci,
        &raw mut fcc,
        &raw mut sql_func_num_args,
        &raw mut flags,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        zend_release_fcall_info_cache(&raw mut fcc);
        return;
    }
    if php_zend_type_core::ptr_is_absent(db_obj.is_null()) || !(*db_obj).initialised {
        zend_release_fcall_info_cache(&raw mut fcc);
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero((*sql_func).len) {
        zend_release_fcall_info_cache(&raw mut fcc);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    func = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<php_sqlite3_func>() as size_t,
    ) as *mut php_sqlite3_func;
    (*func).in_callback_ptr = &raw mut (*db_obj).in_callback;
    if sqlite3_create_function(
        (*db_obj).db,
        &raw mut (*sql_func).val as *mut ::core::ffi::c_char,
        sql_func_num_args as ::core::ffi::c_int,
        (flags | SQLITE_UTF8 as zend_long) as ::core::ffi::c_int,
        func as *mut ::core::ffi::c_void,
        Some(
            php_sqlite3_callback_func
                as unsafe extern "C" fn(
                    *mut sqlite3_context,
                    ::core::ffi::c_int,
                    *mut *mut sqlite3_value,
                ) -> (),
        ),
        None,
        None,
    ) == SQLITE_OK
    {
        (*func).func_name = zend_string_copy(sql_func as *mut zend_string) as *mut zend_string;
        zend_fcc_dup(&raw mut (*func).func, &raw mut fcc);
        (*func).argc = sql_func_num_args as ::core::ffi::c_int;
        (*func).next = (*db_obj).funcs as *mut _php_sqlite3_func;
        (*db_obj).funcs = func;
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    _efree(func as *mut ::core::ffi::c_void);
    zend_release_fcall_info_cache(&raw mut fcc);
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_createAggregate(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut db_obj: *mut php_sqlite3_db_object = ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut func: *mut php_sqlite3_func = ::core::ptr::null_mut::<php_sqlite3_func>();
    let mut sql_func: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut step_fci: zend_fcall_info = empty_fcall_info;
    let mut step_fcc: zend_fcall_info_cache = empty_fcall_info_cache;
    let mut fini_fci: zend_fcall_info = empty_fcall_info;
    let mut fini_fcc: zend_fcall_info_cache = empty_fcall_info_cache;
    let mut sql_func_num_args: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    db_obj = php_sqlite3_db_from_obj((*object).value.obj as *mut zend_object);
    if !(zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"SFF|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut sql_func,
        &raw mut step_fci,
        &raw mut step_fcc,
        &raw mut fini_fci,
        &raw mut fini_fcc,
        &raw mut sql_func_num_args,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int)
    {
        if php_zend_type_core::ptr_is_absent(db_obj.is_null()) || !(*db_obj).initialised {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"The SQLite3 object has not been correctly initialised or is already closed\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        } else if !(php_zend_type_core::value_is_zero((*sql_func).len)) {
            func = _ecalloc(
                1 as size_t,
                ::core::mem::size_of::<php_sqlite3_func>() as size_t,
            ) as *mut php_sqlite3_func;
            (*func).in_callback_ptr = &raw mut (*db_obj).in_callback;
            if sqlite3_create_function(
                (*db_obj).db,
                &raw mut (*sql_func).val as *mut ::core::ffi::c_char,
                sql_func_num_args as ::core::ffi::c_int,
                SQLITE_UTF8,
                func as *mut ::core::ffi::c_void,
                None,
                Some(
                    php_sqlite3_callback_step
                        as unsafe extern "C" fn(
                            *mut sqlite3_context,
                            ::core::ffi::c_int,
                            *mut *mut sqlite3_value,
                        ) -> (),
                ),
                Some(
                    php_sqlite3_callback_final as unsafe extern "C" fn(*mut sqlite3_context) -> (),
                ),
            ) == SQLITE_OK
            {
                (*func).func_name =
                    zend_string_copy(sql_func as *mut zend_string) as *mut zend_string;
                zend_fcc_dup(&raw mut (*func).step, &raw mut step_fcc);
                zend_fcc_dup(&raw mut (*func).fini, &raw mut fini_fcc);
                (*func).argc = sql_func_num_args as ::core::ffi::c_int;
                (*func).next = (*db_obj).funcs as *mut _php_sqlite3_func;
                (*db_obj).funcs = func;
                (*return_value).u1.type_info = IS_TRUE as uint32_t;
                return;
            }
            _efree(func as *mut ::core::ffi::c_void);
        }
    }
    zend_release_fcall_info_cache(&raw mut step_fcc);
    zend_release_fcall_info_cache(&raw mut fini_fcc);
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_createCollation(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut db_obj: *mut php_sqlite3_db_object = ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut collation: *mut php_sqlite3_collation =
        ::core::ptr::null_mut::<php_sqlite3_collation>();
    let mut collation_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut fci: zend_fcall_info = empty_fcall_info;
    let mut fcc: zend_fcall_info_cache = empty_fcall_info_cache;
    db_obj = php_sqlite3_db_from_obj((*object).value.obj as *mut zend_object);
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"SF\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut collation_name,
        &raw mut fci,
        &raw mut fcc,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(db_obj.is_null()) || !(*db_obj).initialised {
        zend_release_fcall_info_cache(&raw mut fcc);
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero((*collation_name).len) {
        zend_release_fcall_info_cache(&raw mut fcc);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    collation = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<php_sqlite3_collation>() as size_t,
    ) as *mut php_sqlite3_collation;
    (*collation).in_callback_ptr = &raw mut (*db_obj).in_callback;
    if sqlite3_create_collation(
        (*db_obj).db,
        &raw mut (*collation_name).val as *mut ::core::ffi::c_char,
        SQLITE_UTF8,
        collation as *mut ::core::ffi::c_void,
        Some(
            php_sqlite3_callback_compare
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    ::core::ffi::c_int,
                    *const ::core::ffi::c_void,
                    ::core::ffi::c_int,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    ) == SQLITE_OK
    {
        (*collation).collation_name =
            zend_string_copy(collation_name as *mut zend_string) as *mut zend_string;
        zend_fcc_dup(&raw mut (*collation).cmp_func, &raw mut fcc);
        (*collation).next = (*db_obj).collations as *mut _php_sqlite3_collation;
        (*db_obj).collations = collation;
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    _efree(collation as *mut ::core::ffi::c_void);
    zend_release_fcall_info_cache(&raw mut fcc);
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
unsafe extern "C" fn php_sqlite3_stream_write(
    mut stream: *mut php_stream,
    mut buf: *const ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut sqlite3_stream: *mut php_stream_sqlite3_data =
        (*stream).abstract_0 as *mut php_stream_sqlite3_data;
    if php_zend_type_core::flags_any_set((*sqlite3_stream).flags, SQLITE_OPEN_READONLY) {
        php_sqlite3_error(
            ::core::ptr::null_mut::<php_sqlite3_db_object>(),
            0 as ::core::ffi::c_int,
            b"Can't write to blob stream: is open as read only\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    if (*sqlite3_stream).position.wrapping_add(count) > (*sqlite3_stream).size {
        php_sqlite3_error(
            ::core::ptr::null_mut::<php_sqlite3_db_object>(),
            0 as ::core::ffi::c_int,
            b"It is not possible to increase the size of a BLOB\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    if sqlite3_blob_write(
        (*sqlite3_stream).blob,
        buf as *const ::core::ffi::c_void,
        count as ::core::ffi::c_int,
        (*sqlite3_stream).position as ::core::ffi::c_int,
    ) != SQLITE_OK
    {
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    if (*sqlite3_stream).position.wrapping_add(count) >= (*sqlite3_stream).size {
        (*stream).set_eof(1 as uint16_t as uint16_t);
        (*sqlite3_stream).position = (*sqlite3_stream).size;
    } else {
        (*sqlite3_stream).position = (*sqlite3_stream).position.wrapping_add(count);
    }
    return count as ssize_t;
}
unsafe extern "C" fn php_sqlite3_stream_read(
    mut stream: *mut php_stream,
    mut buf: *mut ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut sqlite3_stream: *mut php_stream_sqlite3_data =
        (*stream).abstract_0 as *mut php_stream_sqlite3_data;
    if (*sqlite3_stream).position.wrapping_add(count) >= (*sqlite3_stream).size {
        count = (*sqlite3_stream)
            .size
            .wrapping_sub((*sqlite3_stream).position);
        (*stream).set_eof(1 as uint16_t as uint16_t);
    }
    if php_zend_type_core::value_is_nonzero(count) {
        if sqlite3_blob_read(
            (*sqlite3_stream).blob,
            buf as *mut ::core::ffi::c_void,
            count as ::core::ffi::c_int,
            (*sqlite3_stream).position as ::core::ffi::c_int,
        ) != SQLITE_OK
        {
            return -(1 as ::core::ffi::c_int) as ssize_t;
        }
        (*sqlite3_stream).position = (*sqlite3_stream).position.wrapping_add(count);
    }
    return count as ssize_t;
}
unsafe extern "C" fn php_sqlite3_stream_close(
    mut stream: *mut php_stream,
    mut close_handle: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut sqlite3_stream: *mut php_stream_sqlite3_data =
        (*stream).abstract_0 as *mut php_stream_sqlite3_data;
    sqlite3_blob_close((*sqlite3_stream).blob) != SQLITE_OK;
    _efree(sqlite3_stream as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_sqlite3_stream_flush(mut stream: *mut php_stream) -> ::core::ffi::c_int {
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_sqlite3_stream_seek(
    mut stream: *mut php_stream,
    mut offset: zend_off_t,
    mut whence: ::core::ffi::c_int,
    mut newoffs: *mut zend_off_t,
) -> ::core::ffi::c_int {
    let mut sqlite3_stream: *mut php_stream_sqlite3_data =
        (*stream).abstract_0 as *mut php_stream_sqlite3_data;
    match whence {
        SEEK_CUR => {
            if php_zend_type_core::value_is_negative(offset) {
                if (*sqlite3_stream).position < -offset as size_t {
                    (*sqlite3_stream).position = 0 as size_t;
                    *newoffs = -(1 as ::core::ffi::c_int) as zend_off_t;
                    return -(1 as ::core::ffi::c_int);
                } else {
                    (*sqlite3_stream).position =
                        (*sqlite3_stream).position.wrapping_add(offset as size_t);
                    *newoffs = (*sqlite3_stream).position as zend_off_t;
                    (*stream).set_eof(0 as uint16_t as uint16_t);
                    (*stream).set_fatal_error(0 as uint16_t as uint16_t);
                    return 0 as ::core::ffi::c_int;
                }
            } else if (*sqlite3_stream).position.wrapping_add(offset as size_t)
                > (*sqlite3_stream).size
            {
                (*sqlite3_stream).position = (*sqlite3_stream).size;
                *newoffs = -(1 as ::core::ffi::c_int) as zend_off_t;
                return -(1 as ::core::ffi::c_int);
            } else {
                (*sqlite3_stream).position =
                    (*sqlite3_stream).position.wrapping_add(offset as size_t);
                *newoffs = (*sqlite3_stream).position as zend_off_t;
                (*stream).set_eof(0 as uint16_t as uint16_t);
                (*stream).set_fatal_error(0 as uint16_t as uint16_t);
                return 0 as ::core::ffi::c_int;
            }
        }
        SEEK_SET => {
            if (*sqlite3_stream).size < offset as size_t {
                (*sqlite3_stream).position = (*sqlite3_stream).size;
                *newoffs = -(1 as ::core::ffi::c_int) as zend_off_t;
                return -(1 as ::core::ffi::c_int);
            } else {
                (*sqlite3_stream).position = offset as size_t;
                *newoffs = (*sqlite3_stream).position as zend_off_t;
                (*stream).set_eof(0 as uint16_t as uint16_t);
                (*stream).set_fatal_error(0 as uint16_t as uint16_t);
                return 0 as ::core::ffi::c_int;
            }
        }
        SEEK_END => {
            if php_zend_type_core::value_is_positive(offset) {
                (*sqlite3_stream).position = (*sqlite3_stream).size;
                *newoffs = -(1 as ::core::ffi::c_int) as zend_off_t;
                return -(1 as ::core::ffi::c_int);
            } else if (*sqlite3_stream).size < -offset as size_t {
                (*sqlite3_stream).position = 0 as size_t;
                *newoffs = -(1 as ::core::ffi::c_int) as zend_off_t;
                return -(1 as ::core::ffi::c_int);
            } else {
                (*sqlite3_stream).position = (*sqlite3_stream).size.wrapping_add(offset as size_t);
                *newoffs = (*sqlite3_stream).position as zend_off_t;
                (*stream).set_eof(0 as uint16_t as uint16_t);
                (*stream).set_fatal_error(0 as uint16_t as uint16_t);
                return 0 as ::core::ffi::c_int;
            }
        }
        _ => {
            *newoffs = (*sqlite3_stream).position as zend_off_t;
            return -(1 as ::core::ffi::c_int);
        }
    };
}
unsafe extern "C" fn php_sqlite3_stream_cast(
    mut stream: *mut php_stream,
    mut castas: ::core::ffi::c_int,
    mut ret: *mut *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    return FAILURE as ::core::ffi::c_int;
}
unsafe extern "C" fn php_sqlite3_stream_stat(
    mut stream: *mut php_stream,
    mut ssb: *mut php_stream_statbuf,
) -> ::core::ffi::c_int {
    let mut sqlite3_stream: *mut php_stream_sqlite3_data =
        (*stream).abstract_0 as *mut php_stream_sqlite3_data;
    (*ssb).sb.st_size = (*sqlite3_stream).size as __off_t;
    return 0 as ::core::ffi::c_int;
}
static mut php_stream_sqlite3_ops: php_stream_ops = unsafe {
    _php_stream_ops {
        write: Some(
            php_sqlite3_stream_write
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        read: Some(
            php_sqlite3_stream_read
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        close: Some(
            php_sqlite3_stream_close
                as unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
        ),
        flush: Some(
            php_sqlite3_stream_flush as unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int,
        ),
        label: b"SQLite3\0" as *const u8 as *const ::core::ffi::c_char,
        seek: Some(
            php_sqlite3_stream_seek
                as unsafe extern "C" fn(
                    *mut php_stream,
                    zend_off_t,
                    ::core::ffi::c_int,
                    *mut zend_off_t,
                ) -> ::core::ffi::c_int,
        ),
        cast: Some(
            php_sqlite3_stream_cast
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                    *mut *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        stat: Some(
            php_sqlite3_stream_stat
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_statbuf,
                ) -> ::core::ffi::c_int,
        ),
        set_option: None,
    }
};
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_openBlob(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut db_obj: *mut php_sqlite3_db_object = ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut table: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut column: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut dbname: *const ::core::ffi::c_char =
        b"main\0" as *const u8 as *const ::core::ffi::c_char;
    let mut mode: *const ::core::ffi::c_char = b"rb\0" as *const u8 as *const ::core::ffi::c_char;
    let mut table_len: size_t = 0;
    let mut column_len: size_t = 0;
    let mut dbname_len: size_t = 0;
    let mut rowid: zend_long = 0;
    let mut flags: zend_long = SQLITE_OPEN_READONLY as zend_long;
    let mut sqlite_flags: zend_long = 0 as zend_long;
    let mut blob: *mut sqlite3_blob = ::core::ptr::null_mut::<sqlite3_blob>();
    let mut sqlite3_stream: *mut php_stream_sqlite3_data =
        ::core::ptr::null_mut::<php_stream_sqlite3_data>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    db_obj = php_sqlite3_db_from_obj((*object).value.obj as *mut zend_object);
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ssl|pl\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut table,
        &raw mut table_len,
        &raw mut column,
        &raw mut column_len,
        &raw mut rowid,
        &raw mut dbname,
        &raw mut dbname_len,
        &raw mut flags,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(db_obj.is_null()) || !(*db_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    sqlite_flags = (if php_zend_type_core::flags_any_set(flags, SQLITE_OPEN_READWRITE as zend_long) {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) as zend_long;
    if sqlite3_blob_open(
        (*db_obj).db,
        dbname,
        table,
        column,
        rowid as sqlite3_int64,
        sqlite_flags as ::core::ffi::c_int,
        &raw mut blob,
    ) != SQLITE_OK
    {
        php_sqlite3_error(
            db_obj,
            sqlite3_errcode((*db_obj).db),
            b"Unable to open blob: %s\0" as *const u8 as *const ::core::ffi::c_char,
            sqlite3_errmsg((*db_obj).db),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    sqlite3_stream = (if 0 != 0 {
        if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_stream_sqlite3_data>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<php_stream_sqlite3_data>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<php_stream_sqlite3_data>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<php_stream_sqlite3_data>() as size_t)
    }) as *mut php_stream_sqlite3_data;
    (*sqlite3_stream).blob = blob;
    (*sqlite3_stream).flags = flags as ::core::ffi::c_int;
    (*sqlite3_stream).position = 0 as size_t;
    (*sqlite3_stream).size = sqlite3_blob_bytes(blob) as size_t;
    if php_zend_type_core::value_is_nonzero(sqlite_flags) {
        mode = b"r+b\0" as *const u8 as *const ::core::ffi::c_char;
    }
    stream = _php_stream_alloc(
        &raw const php_stream_sqlite3_ops,
        sqlite3_stream as *mut ::core::ffi::c_void,
        ::core::ptr::null::<::core::ffi::c_char>(),
        mode,
    );
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        let mut __z: *mut zval = return_value;
        (*__z).value.res = (*stream).res;
        (*__z).u1.type_info = IS_RESOURCE_EX as uint32_t;
        (*stream).set___exposed(1 as uint16_t as uint16_t);
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_enableExceptions(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut db_obj: *mut php_sqlite3_db_object = ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut enableExceptions: bool = 0 as ::core::ffi::c_int != 0;
    db_obj = php_sqlite3_db_from_obj((*object).value.obj as *mut zend_object);
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut enableExceptions,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    (*return_value).u1.type_info = (if php_zend_type_core::value_is_nonzero((*db_obj).exception as ::core::ffi::c_int) {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    if !enableExceptions {
        php_error_docref(
            b"ref.sqlite3\0" as *const u8 as *const ::core::ffi::c_char,
            E_DEPRECATED,
            b"Use of warnings for SQLite3 is deprecated\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    (*db_obj).exception = enableExceptions;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_setAuthorizer(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fci: zend_fcall_info = empty_fcall_info;
    let mut fcc: zend_fcall_info_cache = empty_fcall_info_cache;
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
    let mut current_block_45: u64;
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
                current_block_45 = 16738040538446813684;
            } else {
                current_block_45 = 13797916685926291137;
            }
        } else {
            current_block_45 = 13797916685926291137;
        }
        match current_block_45 {
            16738040538446813684 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_func(
                    _arg,
                    &raw mut fci,
                    &raw mut fcc,
                    1 as ::core::ffi::c_int != 0,
                    &raw mut _error,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    if php_zend_type_core::ptr_is_absent(_error.is_null()) {
                        _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_FUNC_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_FUNC as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    } else {
                        _error_code = if 1 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CALLBACK_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CALLBACK
                        };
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
    let mut db_obj: *mut php_sqlite3_db_object =
        php_sqlite3_db_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent(db_obj.is_null()) || !(*db_obj).initialised {
        zend_release_fcall_info_cache(&raw mut fcc);
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present((*db_obj).authorizer_fcc.function_handler.is_null()) {
        zend_fcc_dtor(&raw mut (*db_obj).authorizer_fcc);
    }
    if php_zend_type_core::value_is_nonzero(fci.size) {
        zend_fcc_dup(&raw mut (*db_obj).authorizer_fcc, &raw mut fcc);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3_backup(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut source_obj: *mut php_sqlite3_db_object =
        ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut destination_obj: *mut php_sqlite3_db_object =
        ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut source_dbname: *const ::core::ffi::c_char =
        b"main\0" as *const u8 as *const ::core::ffi::c_char;
    let mut destination_dbname: *const ::core::ffi::c_char =
        b"main\0" as *const u8 as *const ::core::ffi::c_char;
    let mut source_dbname_length: size_t = 0;
    let mut destination_dbname_length: size_t = 0;
    let mut source_zval: *mut zval = &raw mut (*execute_data).This;
    let mut destination_zval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut dbBackup: *mut sqlite3_backup = ::core::ptr::null_mut::<sqlite3_backup>();
    let mut rc: ::core::ffi::c_int = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|pp\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut destination_zval,
        php_sqlite3_sc_entry,
        &raw mut source_dbname,
        &raw mut source_dbname_length,
        &raw mut destination_dbname,
        &raw mut destination_dbname_length,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    source_obj = php_sqlite3_db_from_obj((*source_zval).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent(source_obj.is_null()) || !(*source_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    destination_obj = php_sqlite3_db_from_obj((*destination_zval).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent(destination_obj.is_null()) || !(*destination_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    dbBackup = sqlite3_backup_init(
        (*destination_obj).db,
        destination_dbname,
        (*source_obj).db,
        source_dbname,
    );
    if php_zend_type_core::ptr_is_present(dbBackup.is_null()) {
        loop {
            rc = sqlite3_backup_step(dbBackup, -(1 as ::core::ffi::c_int));
            if !(rc == SQLITE_OK) {
                break;
            }
        }
        rc = sqlite3_backup_finish(dbBackup);
    } else {
        rc = sqlite3_errcode((*destination_obj).db);
    }
    if rc != SQLITE_OK {
        if rc == SQLITE_BUSY {
            php_sqlite3_error(
                source_obj,
                rc,
                b"Backup failed: source database is busy\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else if rc == SQLITE_LOCKED {
            php_sqlite3_error(
                source_obj,
                rc,
                b"Backup failed: source database is locked\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            php_sqlite3_error(
                source_obj,
                rc,
                b"Backup failed: %s\0" as *const u8 as *const ::core::ffi::c_char,
                sqlite3_errmsg((*destination_obj).db),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3Stmt_paramCount(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt_obj: *mut php_sqlite3_stmt = ::core::ptr::null_mut::<php_sqlite3_stmt>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    stmt_obj = php_sqlite3_stmt_from_obj((*object).value.obj as *mut zend_object);
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if php_zend_type_core::ptr_is_absent((*stmt_obj).db_obj.is_null()) || !(*stmt_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*stmt_obj).stmt.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3Stmt object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = sqlite3_bind_parameter_count((*stmt_obj).stmt) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3Stmt_close(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt_obj: *mut php_sqlite3_stmt = ::core::ptr::null_mut::<php_sqlite3_stmt>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    stmt_obj = php_sqlite3_stmt_from_obj((*object).value.obj as *mut zend_object);
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if php_zend_type_core::ptr_is_absent((*stmt_obj).db_obj.is_null()) || !(*stmt_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    zend_llist_del_element(
        &raw mut (*(*stmt_obj).db_obj).free_list,
        stmt_obj as *mut ::core::ffi::c_void,
        ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut *mut php_sqlite3_stmt,
                    *mut php_sqlite3_stmt,
                ) -> ::core::ffi::c_int,
            >,
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
            >,
        >(Some(
            php_sqlite3_compare_stmt_free
                as unsafe extern "C" fn(
                    *mut *mut php_sqlite3_stmt,
                    *mut php_sqlite3_stmt,
                ) -> ::core::ffi::c_int,
        )),
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3Stmt_reset(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt_obj: *mut php_sqlite3_stmt = ::core::ptr::null_mut::<php_sqlite3_stmt>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    stmt_obj = php_sqlite3_stmt_from_obj((*object).value.obj as *mut zend_object);
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if php_zend_type_core::ptr_is_absent((*stmt_obj).db_obj.is_null()) || !(*stmt_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*stmt_obj).stmt.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3Stmt object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if sqlite3_reset((*stmt_obj).stmt) != SQLITE_OK {
        php_sqlite3_error(
            (*stmt_obj).db_obj,
            sqlite3_errcode(sqlite3_db_handle((*stmt_obj).stmt)),
            b"Unable to reset statement: %s\0" as *const u8 as *const ::core::ffi::c_char,
            sqlite3_errmsg(sqlite3_db_handle((*stmt_obj).stmt)),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3Stmt_clear(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt_obj: *mut php_sqlite3_stmt = ::core::ptr::null_mut::<php_sqlite3_stmt>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    stmt_obj = php_sqlite3_stmt_from_obj((*object).value.obj as *mut zend_object);
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if php_zend_type_core::ptr_is_absent((*stmt_obj).db_obj.is_null()) || !(*stmt_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*stmt_obj).stmt.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3Stmt object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if sqlite3_clear_bindings((*stmt_obj).stmt) != SQLITE_OK {
        php_sqlite3_error(
            (*stmt_obj).db_obj,
            sqlite3_errcode(sqlite3_db_handle((*stmt_obj).stmt)),
            b"Unable to clear statement: %s\0" as *const u8 as *const ::core::ffi::c_char,
            sqlite3_errmsg(sqlite3_db_handle((*stmt_obj).stmt)),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present((*stmt_obj).bound_params.is_null()) {
        zend_hash_destroy((*stmt_obj).bound_params);
        if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _efree_8((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _efree_16((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _efree_24((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _efree_32((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _efree_40((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _efree_48((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _efree_56((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _efree_64((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _efree_80((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _efree_96((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _efree_112((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _efree_128((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _efree_160((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _efree_192((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _efree_224((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _efree_256((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _efree_320((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _efree_384((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _efree_448((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _efree_512((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _efree_640((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _efree_768((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _efree_896((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _efree_1024((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _efree_1280((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _efree_1536((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _efree_1792((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _efree_2048((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _efree_2560((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _efree_3072((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _efree_large(
                    (*stmt_obj).bound_params as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            } else {
                _efree_huge(
                    (*stmt_obj).bound_params as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            }
        } else {
            _efree((*stmt_obj).bound_params as *mut ::core::ffi::c_void);
        }
        (*stmt_obj).bound_params = ::core::ptr::null_mut::<HashTable>();
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3Stmt_readOnly(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt_obj: *mut php_sqlite3_stmt = ::core::ptr::null_mut::<php_sqlite3_stmt>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    stmt_obj = php_sqlite3_stmt_from_obj((*object).value.obj as *mut zend_object);
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if php_zend_type_core::ptr_is_absent((*stmt_obj).db_obj.is_null()) || !(*stmt_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*stmt_obj).stmt.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3Stmt object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if sqlite3_stmt_readonly((*stmt_obj).stmt) != 0 {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3Stmt_busy(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt_obj: *mut php_sqlite3_stmt = ::core::ptr::null_mut::<php_sqlite3_stmt>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    stmt_obj = php_sqlite3_stmt_from_obj((*object).value.obj as *mut zend_object);
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if php_zend_type_core::ptr_is_absent((*stmt_obj).db_obj.is_null()) || !(*stmt_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*stmt_obj).stmt.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3Stmt object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if sqlite3_stmt_busy((*stmt_obj).stmt) != 0 {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3Stmt_explain(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt_obj: *mut php_sqlite3_stmt = ::core::ptr::null_mut::<php_sqlite3_stmt>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    stmt_obj = php_sqlite3_stmt_from_obj((*object).value.obj as *mut zend_object);
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if php_zend_type_core::ptr_is_absent((*stmt_obj).db_obj.is_null()) || !(*stmt_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*stmt_obj).stmt.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3Stmt object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = sqlite3_stmt_isexplain((*stmt_obj).stmt) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3Stmt_setExplain(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt_obj: *mut php_sqlite3_stmt = ::core::ptr::null_mut::<php_sqlite3_stmt>();
    let mut mode: zend_long = 0;
    let mut object: *mut zval = &raw mut (*execute_data).This;
    stmt_obj = php_sqlite3_stmt_from_obj((*object).value.obj as *mut zend_object);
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
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_42 = 1345366029464561491;
            } else {
                current_block_42 = 224731115979188411;
            }
        } else {
            current_block_42 = 224731115979188411;
        }
        match current_block_42 {
            1345366029464561491 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut mode,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::value_is_negative(mode) || mode > 2 as zend_long {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be one of the SQLite3Stmt::EXPLAIN_MODE_* constants\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*stmt_obj).db_obj.is_null()) || !(*stmt_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*stmt_obj).stmt.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3Stmt object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info =
        (if sqlite3_stmt_explain((*stmt_obj).stmt, mode as ::core::ffi::c_int)
            == 0 as ::core::ffi::c_int
        {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
}
unsafe extern "C" fn php_sqlite3_bind_params(
    mut stmt_obj: *mut php_sqlite3_stmt,
) -> ::core::ffi::c_int {
    let mut param: *mut php_sqlite3_bound_param =
        ::core::ptr::null_mut::<php_sqlite3_bound_param>();
    let mut return_code: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_present((*stmt_obj).bound_params.is_null()) {
        let mut __ht: *const HashTable = (*stmt_obj).bound_params;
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
                param = (*_z).value.ptr as *mut php_sqlite3_bound_param;
                let mut parameter: *mut zval = ::core::ptr::null_mut::<zval>();
                if zval_get_type(&raw mut (*param).parameter) as ::core::ffi::c_int == IS_REFERENCE
                {
                    parameter = &raw mut (*(*param).parameter.value.ref_0).val as *mut zval;
                } else {
                    parameter = &raw mut (*param).parameter;
                }
                if zval_get_type(parameter) as ::core::ffi::c_int == IS_NULL {
                    return_code = sqlite3_bind_null(
                        (*stmt_obj).stmt,
                        (*param).param_number as ::core::ffi::c_int,
                    );
                    if return_code != SQLITE_OK {
                        php_sqlite3_error(
                            (*stmt_obj).db_obj,
                            return_code,
                            b"Unable to bind parameter number %ld\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*param).param_number,
                        );
                    }
                } else {
                    match (*param).type_0 {
                        1 => {
                            convert_to_long(parameter as *mut zval);
                            return_code = sqlite3_bind_int64(
                                (*stmt_obj).stmt,
                                (*param).param_number as ::core::ffi::c_int,
                                (*parameter).value.lval as sqlite3_int64,
                            );
                            if return_code != SQLITE_OK {
                                php_sqlite3_error(
                                    (*stmt_obj).db_obj,
                                    return_code,
                                    b"Unable to bind parameter number %ld\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*param).param_number,
                                );
                            }
                        }
                        2 => {
                            convert_to_double(parameter as *mut zval);
                            return_code = sqlite3_bind_double(
                                (*stmt_obj).stmt,
                                (*param).param_number as ::core::ffi::c_int,
                                (*parameter).value.dval,
                            );
                            if return_code != SQLITE_OK {
                                php_sqlite3_error(
                                    (*stmt_obj).db_obj,
                                    return_code,
                                    b"Unable to bind parameter number %ld\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*param).param_number,
                                );
                            }
                        }
                        4 => {
                            let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
                            let mut buffer: *mut zend_string =
                                ::core::ptr::null_mut::<zend_string>();
                            if zval_get_type(parameter) as ::core::ffi::c_int == IS_RESOURCE {
                                stream = zend_fetch_resource2_ex(
                                    parameter,
                                    b"stream\0" as *const u8 as *const ::core::ffi::c_char,
                                    php_file_le_stream(),
                                    php_file_le_pstream(),
                                ) as *mut php_stream;
                                if php_zend_type_core::ptr_is_absent(stream.is_null()) {
                                    php_sqlite3_error(
                                        (*stmt_obj).db_obj,
                                        0 as ::core::ffi::c_int,
                                        b"Unable to read stream for parameter %ld\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        (*param).param_number,
                                    );
                                    return FAILURE as ::core::ffi::c_int;
                                }
                                buffer = _php_stream_copy_to_mem(
                                    stream,
                                    -(1 as ::core::ffi::c_int) as size_t,
                                    0 as ::core::ffi::c_int != 0,
                                );
                            } else {
                                buffer = zval_get_string(parameter as *mut zval);
                            }
                            if php_zend_type_core::ptr_is_present(buffer.is_null()) {
                                return_code = sqlite3_bind_blob(
                                    (*stmt_obj).stmt,
                                    (*param).param_number as ::core::ffi::c_int,
                                    &raw mut (*buffer).val as *mut ::core::ffi::c_char
                                        as *const ::core::ffi::c_void,
                                    (*buffer).len as ::core::ffi::c_int,
                                    ::core::mem::transmute::<
                                        isize,
                                        Option<
                                            unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
                                        >,
                                    >(
                                        -(1 as ::core::ffi::c_int) as isize
                                    ),
                                );
                                zend_string_release_ex(
                                    buffer as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                if return_code != SQLITE_OK {
                                    php_sqlite3_error(
                                        (*stmt_obj).db_obj,
                                        return_code,
                                        b"Unable to bind parameter number %ld\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        (*param).param_number,
                                    );
                                }
                            } else {
                                return_code = sqlite3_bind_null(
                                    (*stmt_obj).stmt,
                                    (*param).param_number as ::core::ffi::c_int,
                                );
                                if return_code != SQLITE_OK {
                                    php_sqlite3_error(
                                        (*stmt_obj).db_obj,
                                        return_code,
                                        b"Unable to bind parameter number %ld\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        (*param).param_number,
                                    );
                                }
                            }
                        }
                        3 => {
                            let mut tmp: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                            let mut str: *mut zend_string =
                                zval_try_get_tmp_string(parameter as *mut zval, &raw mut tmp);
                            if php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                                return FAILURE as ::core::ffi::c_int;
                            }
                            return_code = sqlite3_bind_text(
                                (*stmt_obj).stmt,
                                (*param).param_number as ::core::ffi::c_int,
                                &raw mut (*str).val as *mut ::core::ffi::c_char,
                                (*str).len as ::core::ffi::c_int,
                                ::core::mem::transmute::<
                                    isize,
                                    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
                                >(
                                    -(1 as ::core::ffi::c_int) as isize
                                ),
                            );
                            if return_code != SQLITE_OK {
                                php_sqlite3_error(
                                    (*stmt_obj).db_obj,
                                    return_code,
                                    b"Unable to bind parameter number %ld\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*param).param_number,
                                );
                            }
                            zend_tmp_string_release(tmp);
                        }
                        5 => {
                            return_code = sqlite3_bind_null(
                                (*stmt_obj).stmt,
                                (*param).param_number as ::core::ffi::c_int,
                            );
                            if return_code != SQLITE_OK {
                                php_sqlite3_error(
                                    (*stmt_obj).db_obj,
                                    return_code,
                                    b"Unable to bind parameter number %ld\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*param).param_number,
                                );
                            }
                        }
                        _ => {
                            php_sqlite3_error(
                                (*stmt_obj).db_obj,
                                0 as ::core::ffi::c_int,
                                b"Unknown parameter type: %pd for parameter %pd\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                (*param).type_0,
                                (*param).param_number,
                            );
                            return FAILURE as ::core::ffi::c_int;
                        }
                    }
                }
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3Stmt_getSQL(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt_obj: *mut php_sqlite3_stmt = ::core::ptr::null_mut::<php_sqlite3_stmt>();
    let mut expanded: bool = 0 as ::core::ffi::c_int != 0;
    let mut object: *mut zval = &raw mut (*execute_data).This;
    stmt_obj = php_sqlite3_stmt_from_obj((*object).value.obj as *mut zend_object);
    let mut bind_rc: ::core::ffi::c_int = 0;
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
    let mut current_block_43: u64;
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
                current_block_43 = 10150597327160359210;
            } else {
                current_block_43 = 2668756484064249700;
            }
        } else {
            current_block_43 = 2668756484064249700;
        }
        match current_block_43 {
            10150597327160359210 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_bool(
                    _arg,
                    &raw mut expanded,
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
    if php_zend_type_core::ptr_is_absent((*stmt_obj).db_obj.is_null()) || !(*stmt_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*stmt_obj).stmt.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3Stmt object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    bind_rc = php_sqlite3_bind_params(stmt_obj);
    if bind_rc == FAILURE as ::core::ffi::c_int || php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if expanded {
        let mut sql: *mut ::core::ffi::c_char = sqlite3_expanded_sql((*stmt_obj).stmt);
        let mut _s: *const ::core::ffi::c_char = sql;
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string =
            zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        sqlite3_free(sql as *mut ::core::ffi::c_void);
    } else {
        let mut sql_0: *const ::core::ffi::c_char = sqlite3_sql((*stmt_obj).stmt);
        let mut _s_0: *const ::core::ffi::c_char = sql_0;
        let mut __z_1: *mut zval = return_value;
        let mut __s_0: *mut zend_string =
            zend_string_init(_s_0, strlen(_s_0), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z_1).value.str_0 = __s_0 as *mut zend_string;
        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
    };
}
unsafe extern "C" fn register_bound_parameter_to_sqlite(
    mut param: *mut php_sqlite3_bound_param,
    mut stmt: *mut php_sqlite3_stmt,
) -> ::core::ffi::c_int {
    let mut hash: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    hash = (*stmt).bound_params;
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        hash = (if 0 != 0 {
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
            hash,
            13 as uint32_t,
            Some(sqlite3_param_dtor as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
        (*stmt).bound_params = hash;
    }
    if php_zend_type_core::ptr_is_present((*param).name.is_null()) {
        if *(&raw mut (*(*param).name).val as *mut ::core::ffi::c_char)
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != ':' as i32
            && *(&raw mut (*(*param).name).val as *mut ::core::ffi::c_char)
                .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != '@' as i32
        {
            let mut temp: *mut zend_string = zend_string_alloc(
                (*(*param).name).len.wrapping_add(1 as size_t),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            *(&raw mut (*temp).val as *mut ::core::ffi::c_char)
                .offset(0 as ::core::ffi::c_int as isize) = ':' as i32 as ::core::ffi::c_char;
            memcpy(
                (&raw mut (*temp).val as *mut ::core::ffi::c_char)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                &raw mut (*(*param).name).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (*(*param).name).len.wrapping_add(1 as size_t),
            );
            (*param).name = temp;
        } else {
            (*param).name = zend_string_copy((*param).name as *mut zend_string) as *mut zend_string;
        }
        (*param).param_number = sqlite3_bind_parameter_index(
            (*stmt).stmt,
            &raw mut (*(*param).name).val as *mut ::core::ffi::c_char,
        ) as zend_long;
    }
    if (*param).param_number < 1 as zend_long {
        if php_zend_type_core::ptr_is_present((*param).name.is_null()) {
            zend_string_release_ex(
                (*param).name as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
        return 0 as ::core::ffi::c_int;
    }
    zend_hash_index_del(hash, (*param).param_number as zend_ulong);
    if php_zend_type_core::ptr_is_present((*param).name.is_null()) {
        zend_hash_update_mem(
            hash,
            (*param).name as *mut zend_string,
            param as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<php_sqlite3_bound_param>() as size_t,
        );
    } else {
        zend_hash_index_update_mem(
            hash,
            (*param).param_number as zend_ulong,
            param as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<php_sqlite3_bound_param>() as size_t,
        );
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn sqlite3stmt_bind(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt_obj: *mut php_sqlite3_stmt = ::core::ptr::null_mut::<php_sqlite3_stmt>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut param: php_sqlite3_bound_param = php_sqlite3_bound_param {
        param_number: 0 as zend_long,
        name: ::core::ptr::null_mut::<zend_string>(),
        type_0: 0,
        parameter: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
    };
    let mut parameter: *mut zval = ::core::ptr::null_mut::<zval>();
    stmt_obj = php_sqlite3_stmt_from_obj((*object).value.obj as *mut zend_object);
    param.param_number = -(1 as ::core::ffi::c_int) as zend_long;
    param.type_0 = SQLITE3_TEXT as zend_long;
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
    let mut current_block_103: u64;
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
                current_block_103 = 6074735043880891984;
            } else {
                current_block_103 = 14576567515993809846;
            }
        } else {
            current_block_103 = 14576567515993809846;
        }
        match current_block_103 {
            6074735043880891984 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str_or_long(
                    _arg,
                    &raw mut param.name,
                    &raw mut param.param_number,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING_OR_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_103 = 6074735043880891984;
                        } else {
                            current_block_103 = 11777552016271000781;
                        }
                    } else {
                        current_block_103 = 11777552016271000781;
                    }
                    match current_block_103 {
                        6074735043880891984 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            zend_parse_arg_zval_deref(
                                _arg,
                                &raw mut parameter,
                                0 as ::core::ffi::c_int != 0,
                            );
                            _optional = 1 as ::core::ffi::c_int != 0;
                            _i = _i.wrapping_add(1);
                            if _optional {
                                if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                    != 0
                                {
                                    current_block_103 = 6074735043880891984;
                                } else {
                                    current_block_103 = 6033931424626438518;
                                }
                            } else {
                                current_block_103 = 6033931424626438518;
                            }
                            match current_block_103 {
                                6074735043880891984 => {}
                                _ => {
                                    _real_arg = _real_arg.offset(1);
                                    _arg = _real_arg;
                                    if !zend_parse_arg_long(
                                        _arg,
                                        &raw mut param.type_0,
                                        &raw mut _dummy,
                                        0 as ::core::ffi::c_int != 0,
                                        _i,
                                    ) as ::core::ffi::c_int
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_absent((*stmt_obj).db_obj.is_null()) || !(*stmt_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*stmt_obj).stmt.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3Stmt object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut _z1: *mut zval = &raw mut param.parameter;
    let mut _z2: *const zval = parameter;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    if (*execute_data).This.u2.num_args < 3 as uint32_t {
        match zval_get_type(parameter) as ::core::ffi::c_int {
            IS_LONG | IS_TRUE | IS_FALSE => {
                param.type_0 = SQLITE_INTEGER as zend_long;
            }
            IS_DOUBLE => {
                param.type_0 = SQLITE_FLOAT as zend_long;
            }
            IS_NULL => {
                param.type_0 = SQLITE_NULL as zend_long;
            }
            _ => {
                param.type_0 = SQLITE_TEXT as zend_long;
            }
        }
    }
    if register_bound_parameter_to_sqlite(&raw mut param, stmt_obj) == 0 {
        if !(zval_get_type(&raw mut param.parameter) as ::core::ffi::c_int == IS_UNDEF) {
            zval_ptr_dtor(&raw mut param.parameter);
            param.parameter.u1.type_info = IS_UNDEF as uint32_t;
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3Stmt_bindParam(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    sqlite3stmt_bind(execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3Stmt_bindValue(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    sqlite3stmt_bind(execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3Stmt_execute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt_obj: *mut php_sqlite3_stmt = ::core::ptr::null_mut::<php_sqlite3_stmt>();
    let mut result: *mut php_sqlite3_result = ::core::ptr::null_mut::<php_sqlite3_result>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut return_code: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut bind_rc: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    stmt_obj = php_sqlite3_stmt_from_obj((*object).value.obj as *mut zend_object);
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if php_zend_type_core::ptr_is_absent((*stmt_obj).db_obj.is_null()) || !(*stmt_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    sqlite3_reset((*stmt_obj).stmt);
    bind_rc = php_sqlite3_bind_params(stmt_obj);
    if bind_rc == FAILURE as ::core::ffi::c_int || php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    return_code = sqlite3_step((*stmt_obj).stmt);
    's_193: {
        match return_code {
            SQLITE_ROW | SQLITE_DONE => {
                sqlite3_reset((*stmt_obj).stmt);
                object_init_ex(return_value, php_sqlite3_result_entry);
                result = php_sqlite3_result_from_obj((*return_value).value.obj as *mut zend_object);
                (*result).is_prepared_statement = true_0 != 0;
                (*result).db_obj = (*stmt_obj).db_obj;
                (*result).stmt_obj = stmt_obj;
                (*result).column_names = ::core::ptr::null_mut::<*mut zend_string>();
                (*result).column_count = -(1 as ::core::ffi::c_int);
                zval_addref_p(object as *mut zval);
                break 's_193;
            }
            SQLITE_ERROR => {
                sqlite3_reset((*stmt_obj).stmt);
            }
            _ => {}
        }
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            php_sqlite3_error(
                (*stmt_obj).db_obj,
                sqlite3_errcode(sqlite3_db_handle((*stmt_obj).stmt)),
                b"Unable to execute statement: %s\0" as *const u8 as *const ::core::ffi::c_char,
                sqlite3_errmsg(sqlite3_db_handle((*stmt_obj).stmt)),
            );
        }
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3Stmt___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt_obj: *mut php_sqlite3_stmt = ::core::ptr::null_mut::<php_sqlite3_stmt>();
    let mut db_obj: *mut php_sqlite3_db_object = ::core::ptr::null_mut::<php_sqlite3_db_object>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut db_zval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut sql: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut errcode: ::core::ffi::c_int = 0;
    stmt_obj = php_sqlite3_stmt_from_obj((*object).value.obj as *mut zend_object);
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"OS\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut db_zval,
        php_sqlite3_sc_entry,
        &raw mut sql,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    db_obj = php_sqlite3_db_from_obj((*db_zval).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent(db_obj.is_null()) || !(*db_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3 object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero((*sql).len) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*stmt_obj).db_obj = db_obj;
    zval_addref_p(db_zval as *mut zval);
    errcode = sqlite3_prepare_v2(
        (*db_obj).db,
        &raw mut (*sql).val as *mut ::core::ffi::c_char,
        (*sql).len as ::core::ffi::c_int,
        &raw mut (*stmt_obj).stmt,
        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
    );
    if errcode != SQLITE_OK {
        php_sqlite3_error(
            db_obj,
            errcode,
            b"Unable to prepare statement: %s\0" as *const u8 as *const ::core::ffi::c_char,
            sqlite3_errmsg((*db_obj).db),
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*stmt_obj).initialised = true_0 != 0;
    zend_llist_add_element(
        &raw mut (*db_obj).free_list,
        &raw mut stmt_obj as *const ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3Result_numColumns(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result_obj: *mut php_sqlite3_result = ::core::ptr::null_mut::<php_sqlite3_result>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    result_obj = php_sqlite3_result_from_obj((*object).value.obj as *mut zend_object);
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if php_zend_type_core::ptr_is_absent((*result_obj).db_obj.is_null()) || !(*(*result_obj).stmt_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3Result object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = sqlite3_column_count((*(*result_obj).stmt_obj).stmt) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3Result_columnName(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result_obj: *mut php_sqlite3_result = ::core::ptr::null_mut::<php_sqlite3_result>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut column: zend_long = 0 as zend_long;
    let mut column_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    result_obj = php_sqlite3_result_from_obj((*object).value.obj as *mut zend_object);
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
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_42 = 6174974146017752131;
            } else {
                current_block_42 = 4495394744059808450;
            }
        } else {
            current_block_42 = 4495394744059808450;
        }
        match current_block_42 {
            6174974146017752131 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut column,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_absent((*result_obj).db_obj.is_null()) || !(*(*result_obj).stmt_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3Result object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    column_name = sqlite3_column_name((*(*result_obj).stmt_obj).stmt, column as ::core::ffi::c_int)
        as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(column_name.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut _s: *const ::core::ffi::c_char = column_name;
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3Result_columnType(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result_obj: *mut php_sqlite3_result = ::core::ptr::null_mut::<php_sqlite3_result>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut column: zend_long = 0 as zend_long;
    result_obj = php_sqlite3_result_from_obj((*object).value.obj as *mut zend_object);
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
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_42 = 1345366029464561491;
            } else {
                current_block_42 = 224731115979188411;
            }
        } else {
            current_block_42 = 224731115979188411;
        }
        match current_block_42 {
            1345366029464561491 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut column,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_absent((*result_obj).db_obj.is_null()) || !(*(*result_obj).stmt_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3Result object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if sqlite3_data_count((*(*result_obj).stmt_obj).stmt) == 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval =
        sqlite3_column_type((*(*result_obj).stmt_obj).stmt, column as ::core::ffi::c_int)
            as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
}
unsafe extern "C" fn sqlite3result_fill_column_names_cache(
    mut result_obj: *mut php_sqlite3_result,
    mut nb_cols: ::core::ffi::c_int,
) {
    (*result_obj).column_names = _safe_emalloc(
        nb_cols as size_t,
        ::core::mem::size_of::<*mut zend_string>() as size_t,
        0 as size_t,
    ) as *mut *mut zend_string;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < nb_cols {
        let mut column: *const ::core::ffi::c_char =
            sqlite3_column_name((*(*result_obj).stmt_obj).stmt, i);
        let ref mut fresh0 = *(*result_obj).column_names.offset(i as isize);
        *fresh0 = zend_string_init(column, strlen(column), 0 as ::core::ffi::c_int != 0)
            as *mut zend_string;
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3Result_fetchArray(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result_obj: *mut php_sqlite3_result = ::core::ptr::null_mut::<php_sqlite3_result>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut ret: ::core::ffi::c_int = 0;
    let mut mode: zend_long = PHP_SQLITE3_BOTH as zend_long;
    result_obj = php_sqlite3_result_from_obj((*object).value.obj as *mut zend_object);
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
    let mut current_block_43: u64;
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
                current_block_43 = 10150597327160359210;
            } else {
                current_block_43 = 2668756484064249700;
            }
        } else {
            current_block_43 = 2668756484064249700;
        }
        match current_block_43 {
            10150597327160359210 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut mode,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_absent((*result_obj).db_obj.is_null()) || !(*(*result_obj).stmt_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3Result object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    ret = sqlite3_step((*(*result_obj).stmt_obj).stmt);
    let mut n_cols: ::core::ffi::c_int = 0;
    match ret {
        SQLITE_ROW => {
            if !(php_zend_type_core::ptr_is_absent((*execute_data).prev_execute_data.is_null())
                || !((*(*(*execute_data).prev_execute_data).func).common.type_0
                    as ::core::ffi::c_int
                    != ZEND_INTERNAL_FUNCTION)
                || (*(*(*execute_data).prev_execute_data).opline).result_type as ::core::ffi::c_int
                    != IS_UNUSED)
            {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            if (*result_obj).column_count == -(1 as ::core::ffi::c_int) {
                (*result_obj).column_count = sqlite3_column_count((*(*result_obj).stmt_obj).stmt);
            }
            n_cols = (*result_obj).column_count;
            if php_zend_type_core::flags_any_set(mode, PHP_SQLITE3_ASSOC as zend_long) && php_zend_type_core::ptr_is_absent((*result_obj).column_names.is_null()) {
                sqlite3result_fill_column_names_cache(result_obj, n_cols);
            }
            let mut __arr_0: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_0: *mut zval = return_value;
            (*__z_0).value.arr = __arr_0 as *mut zend_array;
            (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
            php_sqlite3_fetch_one(n_cols, result_obj, mode, return_value);
        }
        SQLITE_DONE => {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        _ => {
            php_sqlite3_error(
                (*result_obj).db_obj,
                sqlite3_errcode(sqlite3_db_handle((*(*result_obj).stmt_obj).stmt)),
                b"Unable to execute statement: %s\0" as *const u8 as *const ::core::ffi::c_char,
                sqlite3_errmsg(sqlite3_db_handle((*(*result_obj).stmt_obj).stmt)),
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    };
}
unsafe extern "C" fn sqlite3result_clear_column_names_cache(mut result: *mut php_sqlite3_result) {
    if php_zend_type_core::ptr_is_present((*result).column_names.is_null()) {
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while i < (*result).column_count {
            zend_string_release_ex(
                *(*result).column_names.offset(i as isize) as *mut zend_string,
                false_0 != 0,
            );
            i += 1;
        }
        _efree((*result).column_names as *mut ::core::ffi::c_void);
    }
    (*result).column_names = ::core::ptr::null_mut::<*mut zend_string>();
    (*result).column_count = -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3Result_fetchAll(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut nb_cols: ::core::ffi::c_int = 0;
    let mut done: bool = false_0 != 0;
    let mut result_obj: *mut php_sqlite3_result = ::core::ptr::null_mut::<php_sqlite3_result>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut mode: zend_long = PHP_SQLITE3_BOTH as zend_long;
    result_obj = php_sqlite3_result_from_obj((*object).value.obj as *mut zend_object);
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
    let mut current_block_43: u64;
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
                current_block_43 = 12497913735442871383;
            } else {
                current_block_43 = 18317007320854588510;
            }
        } else {
            current_block_43 = 18317007320854588510;
        }
        match current_block_43 {
            12497913735442871383 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut mode,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_absent((*result_obj).db_obj.is_null()) || !(*(*result_obj).stmt_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3Result object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    nb_cols = sqlite3_column_count((*(*result_obj).stmt_obj).stmt);
    if php_zend_type_core::flags_any_set(mode, PHP_SQLITE3_ASSOC as zend_long) && php_zend_type_core::ptr_is_absent((*result_obj).column_names.is_null()) {
        sqlite3result_fill_column_names_cache(result_obj, nb_cols);
    }
    (*result_obj).column_count = nb_cols;
    let mut __arr_0: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.arr = __arr_0 as *mut zend_array;
    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
    while !done {
        let mut step: ::core::ffi::c_int = sqlite3_step((*(*result_obj).stmt_obj).stmt);
        match step {
            SQLITE_ROW => {
                let mut result: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut __arr_1: *mut zend_array = if 0 != 0 {
                    if (*result_obj).column_count as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array((*result_obj).column_count as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array((*result_obj).column_count as uint32_t) as *mut zend_array
                };
                let mut __z_1: *mut zval = &raw mut result;
                (*__z_1).value.arr = __arr_1 as *mut zend_array;
                (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
                php_sqlite3_fetch_one(
                    (*result_obj).column_count,
                    result_obj,
                    mode,
                    &raw mut result,
                );
                add_next_index_zval(return_value, &raw mut result);
            }
            SQLITE_DONE => {
                done = true_0 != 0;
            }
            _ => {
                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                    php_sqlite3_error(
                        (*result_obj).db_obj,
                        sqlite3_errcode(sqlite3_db_handle((*(*result_obj).stmt_obj).stmt)),
                        b"Unable to execute statement: %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        sqlite3_errmsg(sqlite3_db_handle((*(*result_obj).stmt_obj).stmt)),
                    );
                }
                zval_ptr_dtor(return_value as *mut zval);
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3Result_reset(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result_obj: *mut php_sqlite3_result = ::core::ptr::null_mut::<php_sqlite3_result>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    result_obj = php_sqlite3_result_from_obj((*object).value.obj as *mut zend_object);
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if php_zend_type_core::ptr_is_absent((*result_obj).db_obj.is_null()) || !(*(*result_obj).stmt_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3Result object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    sqlite3result_clear_column_names_cache(result_obj);
    if sqlite3_reset((*(*result_obj).stmt_obj).stmt) != SQLITE_OK {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3Result_finalize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result_obj: *mut php_sqlite3_result = ::core::ptr::null_mut::<php_sqlite3_result>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    result_obj = php_sqlite3_result_from_obj((*object).value.obj as *mut zend_object);
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if php_zend_type_core::ptr_is_absent((*result_obj).db_obj.is_null()) || !(*(*result_obj).stmt_obj).initialised {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"The SQLite3Result object has not been correctly initialised or is already closed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    sqlite3result_clear_column_names_cache(result_obj);
    if !(*result_obj).is_prepared_statement {
        zend_llist_del_element(
            &raw mut (*(*result_obj).db_obj).free_list,
            (*result_obj).stmt_obj as *mut ::core::ffi::c_void,
            ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut *mut php_sqlite3_stmt,
                        *mut php_sqlite3_stmt,
                    ) -> ::core::ffi::c_int,
                >,
                Option<
                    unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
                >,
            >(Some(
                php_sqlite3_compare_stmt_free
                    as unsafe extern "C" fn(
                        *mut *mut php_sqlite3_stmt,
                        *mut php_sqlite3_stmt,
                    ) -> ::core::ffi::c_int,
            )),
        );
    } else {
        sqlite3_reset((*(*result_obj).stmt_obj).stmt);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SQLite3Result___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    zend_throw_exception(
        zend_ce_exception,
        b"SQLite3Result cannot be directly instantiated\0" as *const u8
            as *const ::core::ffi::c_char,
        0 as zend_long,
    );
}
unsafe extern "C" fn php_sqlite3_authorizer(
    mut autharg: *mut ::core::ffi::c_void,
    mut action: ::core::ffi::c_int,
    mut arg1: *const ::core::ffi::c_char,
    mut arg2: *const ::core::ffi::c_char,
    mut arg3: *const ::core::ffi::c_char,
    mut arg4: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present(core_globals.open_basedir.is_null()) && php_zend_type_core::value_is_nonzero(*core_globals.open_basedir as ::core::ffi::c_int)
    {
        if action == SQLITE_ATTACH {
            if php_zend_type_core::ptr_is_absent(arg1.is_null()) {
                return SQLITE_DENY;
            }
            if memcmp(
                arg1 as *const ::core::ffi::c_void,
                b":memory:\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
            ) != 0
                && php_zend_type_core::value_is_nonzero(*arg1 as ::core::ffi::c_int)
            {
                if strncmp(
                    arg1,
                    b"file:\0" as *const u8 as *const ::core::ffi::c_char,
                    5 as size_t,
                ) == 0 as ::core::ffi::c_int
                {
                    return SQLITE_DENY;
                } else if php_check_open_basedir(arg1) != 0 {
                    return SQLITE_DENY;
                }
            }
        }
    }
    let mut db_obj: *mut php_sqlite3_db_object = autharg as *mut php_sqlite3_db_object;
    if php_zend_type_core::ptr_is_absent((*db_obj).authorizer_fcc.function_handler.is_null()) {
        return SQLITE_OK;
    }
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut argv: [zval; 5] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 5];
    let mut __z: *mut zval =
        (&raw mut argv as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z).value.lval = action as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    if php_zend_type_core::ptr_is_absent(arg1.is_null()) {
        argv[1 as ::core::ffi::c_int as usize].u1.type_info = IS_NULL as uint32_t;
    } else {
        let mut _s: *const ::core::ffi::c_char = arg1;
        let mut __z_0: *mut zval =
            (&raw mut argv as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval;
        let mut __s: *mut zend_string =
            zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    }
    if php_zend_type_core::ptr_is_absent(arg2.is_null()) {
        argv[2 as ::core::ffi::c_int as usize].u1.type_info = IS_NULL as uint32_t;
    } else {
        let mut _s_0: *const ::core::ffi::c_char = arg2;
        let mut __z_1: *mut zval =
            (&raw mut argv as *mut zval).offset(2 as ::core::ffi::c_int as isize) as *mut zval;
        let mut __s_0: *mut zend_string =
            zend_string_init(_s_0, strlen(_s_0), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z_1).value.str_0 = __s_0 as *mut zend_string;
        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
    }
    if php_zend_type_core::ptr_is_absent(arg3.is_null()) {
        argv[3 as ::core::ffi::c_int as usize].u1.type_info = IS_NULL as uint32_t;
    } else {
        let mut _s_1: *const ::core::ffi::c_char = arg3;
        let mut __z_2: *mut zval =
            (&raw mut argv as *mut zval).offset(3 as ::core::ffi::c_int as isize) as *mut zval;
        let mut __s_1: *mut zend_string =
            zend_string_init(_s_1, strlen(_s_1), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z_2).value.str_0 = __s_1 as *mut zend_string;
        (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
    }
    if php_zend_type_core::ptr_is_absent(arg4.is_null()) {
        argv[4 as ::core::ffi::c_int as usize].u1.type_info = IS_NULL as uint32_t;
    } else {
        let mut _s_2: *const ::core::ffi::c_char = arg4;
        let mut __z_3: *mut zval =
            (&raw mut argv as *mut zval).offset(4 as ::core::ffi::c_int as isize) as *mut zval;
        let mut __s_2: *mut zend_string =
            zend_string_init(_s_2, strlen(_s_2), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z_3).value.str_0 = __s_2 as *mut zend_string;
        (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
    }
    let mut authreturn: ::core::ffi::c_int = SQLITE_DENY;
    let mut bailout: bool = false_0 != 0;
    (*db_obj).in_callback = (*db_obj).in_callback.wrapping_add(1);
    let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
    let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: __sigset_t { __val: [0; 16] },
    }; 1];
    executor_globals.bailout = &raw mut __bailout;
    if __sigsetjmp(
        &raw mut __bailout as *mut __jmp_buf_tag,
        0 as ::core::ffi::c_int,
    ) == 0 as ::core::ffi::c_int
    {
        zend_call_known_fcc(
            &raw mut (*db_obj).authorizer_fcc,
            &raw mut retval,
            5 as uint32_t,
            &raw mut argv as *mut zval,
            ::core::ptr::null_mut::<HashTable>(),
        );
    } else {
        executor_globals.bailout = __orig_bailout;
        bailout = true_0 != 0;
    }
    executor_globals.bailout = __orig_bailout;
    (*db_obj).in_callback = (*db_obj).in_callback.wrapping_sub(1);
    if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF {
        php_sqlite3_error(
            db_obj,
            0 as ::core::ffi::c_int,
            b"An error occurred while invoking the authorizer callback\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    } else if zval_get_type(&raw mut retval) as ::core::ffi::c_int != IS_LONG {
        php_sqlite3_error(
            db_obj,
            0 as ::core::ffi::c_int,
            b"The authorizer callback returned an invalid type: expected int\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    } else {
        authreturn = retval.value.lval as ::core::ffi::c_int;
        if authreturn != SQLITE_OK && authreturn != SQLITE_IGNORE && authreturn != SQLITE_DENY {
            php_sqlite3_error(
                db_obj,
                0 as ::core::ffi::c_int,
                b"The authorizer callback returned an invalid value: %d\0" as *const u8
                    as *const ::core::ffi::c_char,
                authreturn,
            );
            authreturn = SQLITE_DENY;
        }
    }
    zval_ptr_dtor(&raw mut retval);
    zval_ptr_dtor(
        (&raw mut argv as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval,
    );
    zval_ptr_dtor(
        (&raw mut argv as *mut zval).offset(2 as ::core::ffi::c_int as isize) as *mut zval,
    );
    zval_ptr_dtor(
        (&raw mut argv as *mut zval).offset(3 as ::core::ffi::c_int as isize) as *mut zval,
    );
    zval_ptr_dtor(
        (&raw mut argv as *mut zval).offset(4 as ::core::ffi::c_int as isize) as *mut zval,
    );
    if bailout {
        _zend_bailout(
            b"/home/hatch/workspace/php-src/ext/sqlite3/sqlite3.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2323 as uint32_t,
        );
    }
    return authreturn;
}
unsafe extern "C" fn php_sqlite3_free_list_dtor(mut item: *mut *mut ::core::ffi::c_void) {
    let mut stmt_obj: *mut php_sqlite3_stmt = *item as *mut php_sqlite3_stmt;
    if php_zend_type_core::ptr_is_present(stmt_obj.is_null()) && php_zend_type_core::value_is_nonzero((*stmt_obj).initialised as ::core::ffi::c_int) {
        sqlite3_finalize((*stmt_obj).stmt);
        (*stmt_obj).initialised = false_0 != 0;
    }
}
unsafe extern "C" fn php_sqlite3_compare_stmt_free(
    mut stmt_obj_ptr: *mut *mut php_sqlite3_stmt,
    mut statement: *mut php_sqlite3_stmt,
) -> ::core::ffi::c_int {
    return ((**stmt_obj_ptr).initialised as ::core::ffi::c_int != 0 && statement == *stmt_obj_ptr)
        as ::core::ffi::c_int;
}
unsafe extern "C" fn php_sqlite3_object_free_storage(mut object: *mut zend_object) {
    let mut intern: *mut php_sqlite3_db_object = php_sqlite3_db_from_obj(object);
    let mut func: *mut php_sqlite3_func = ::core::ptr::null_mut::<php_sqlite3_func>();
    let mut collation: *mut php_sqlite3_collation =
        ::core::ptr::null_mut::<php_sqlite3_collation>();
    if php_zend_type_core::ptr_is_present((*intern).authorizer_fcc.function_handler.is_null()) {
        zend_fcc_dtor(&raw mut (*intern).authorizer_fcc);
    }
    while php_zend_type_core::ptr_is_present((*intern).funcs.is_null()) {
        func = (*intern).funcs;
        (*intern).funcs = (*func).next as *mut php_sqlite3_func;
        if php_zend_type_core::value_is_nonzero((*intern).initialised as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present((*intern).db.is_null()) {
            sqlite3_create_function(
                (*intern).db,
                &raw mut (*(*func).func_name).val as *mut ::core::ffi::c_char,
                (*func).argc,
                SQLITE_UTF8,
                func as *mut ::core::ffi::c_void,
                None,
                None,
                None,
            );
        }
        zend_string_release((*func).func_name as *mut zend_string);
        if php_zend_type_core::ptr_is_present((*func).func.function_handler.is_null()) {
            zend_fcc_dtor(&raw mut (*func).func);
        }
        if php_zend_type_core::ptr_is_present((*func).step.function_handler.is_null()) {
            zend_fcc_dtor(&raw mut (*func).step);
        }
        if php_zend_type_core::ptr_is_present((*func).fini.function_handler.is_null()) {
            zend_fcc_dtor(&raw mut (*func).fini);
        }
        _efree(func as *mut ::core::ffi::c_void);
    }
    while php_zend_type_core::ptr_is_present((*intern).collations.is_null()) {
        collation = (*intern).collations;
        (*intern).collations = (*collation).next as *mut php_sqlite3_collation;
        if php_zend_type_core::value_is_nonzero((*intern).initialised as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present((*intern).db.is_null()) {
            sqlite3_create_collation(
                (*intern).db,
                &raw mut (*(*collation).collation_name).val as *mut ::core::ffi::c_char,
                SQLITE_UTF8,
                NULL_0,
                None,
            );
        }
        zend_string_release((*collation).collation_name as *mut zend_string);
        if php_zend_type_core::ptr_is_present((*collation).cmp_func.function_handler.is_null()) {
            zend_fcc_dtor(&raw mut (*collation).cmp_func);
        }
        _efree(collation as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::value_is_nonzero((*intern).initialised as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present((*intern).db.is_null()) {
        sqlite3_close_v2((*intern).db);
        (*intern).initialised = false_0 != 0;
    }
    zend_object_std_dtor(&raw mut (*intern).zo);
}
unsafe extern "C" fn php_sqlite3_gc_buffer_add_fcc(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut fcc: *mut zend_fcall_info_cache,
) {
    if php_zend_type_core::ptr_is_present((*fcc).function_handler.is_null()) {
        zend_get_gc_buffer_add_fcc(gc_buffer, fcc);
    }
}
unsafe extern "C" fn php_sqlite3_get_gc(
    mut object: *mut zend_object,
    mut table: *mut *mut zval,
    mut n: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    let mut intern: *mut php_sqlite3_db_object = php_sqlite3_db_from_obj(object);
    if php_zend_type_core::ptr_is_absent((*intern).funcs.is_null())
        && php_zend_type_core::ptr_is_absent((*intern).collations.is_null())
        && php_zend_type_core::ptr_is_absent((*intern).authorizer_fcc.function_handler.is_null())
    {
        *table = ::core::ptr::null_mut::<zval>();
        *n = 0 as ::core::ffi::c_int;
        return zend_std_get_gc(object, table as *mut *mut zval, n);
    } else {
        let mut gc_buffer: *mut zend_get_gc_buffer = zend_get_gc_buffer_create();
        php_sqlite3_gc_buffer_add_fcc(gc_buffer, &raw mut (*intern).authorizer_fcc);
        let mut func: *mut php_sqlite3_func = (*intern).funcs;
        while php_zend_type_core::ptr_is_present(func.is_null()) {
            php_sqlite3_gc_buffer_add_fcc(gc_buffer, &raw mut (*func).func);
            php_sqlite3_gc_buffer_add_fcc(gc_buffer, &raw mut (*func).step);
            php_sqlite3_gc_buffer_add_fcc(gc_buffer, &raw mut (*func).fini);
            func = (*func).next as *mut php_sqlite3_func;
        }
        let mut collation: *mut php_sqlite3_collation = (*intern).collations;
        while php_zend_type_core::ptr_is_present(collation.is_null()) {
            php_sqlite3_gc_buffer_add_fcc(gc_buffer, &raw mut (*collation).cmp_func);
            collation = (*collation).next as *mut php_sqlite3_collation;
        }
        zend_get_gc_buffer_use(gc_buffer, table as *mut *mut zval, n);
        if php_zend_type_core::ptr_is_absent((*object).properties.is_null())
            && (*(*object).ce).default_properties_count == 0 as ::core::ffi::c_int
        {
            return ::core::ptr::null_mut::<HashTable>();
        } else {
            return zend_std_get_properties(object);
        }
    };
}
unsafe extern "C" fn php_sqlite3_stmt_object_free_storage(mut object: *mut zend_object) {
    let mut intern: *mut php_sqlite3_stmt = php_sqlite3_stmt_from_obj(object);
    if php_zend_type_core::ptr_is_present((*intern).bound_params.is_null()) {
        zend_hash_destroy((*intern).bound_params);
        if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _efree_8((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _efree_16((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _efree_24((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _efree_32((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _efree_40((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _efree_48((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _efree_56((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _efree_64((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _efree_80((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _efree_96((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _efree_112((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _efree_128((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _efree_160((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _efree_192((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _efree_224((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _efree_256((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _efree_320((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _efree_384((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _efree_448((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _efree_512((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _efree_640((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _efree_768((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _efree_896((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _efree_1024((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _efree_1280((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _efree_1536((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _efree_1792((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _efree_2048((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _efree_2560((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _efree_3072((*intern).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _efree_large(
                    (*intern).bound_params as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            } else {
                _efree_huge(
                    (*intern).bound_params as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            }
        } else {
            _efree((*intern).bound_params as *mut ::core::ffi::c_void);
        }
        (*intern).bound_params = ::core::ptr::null_mut::<HashTable>();
    }
    if (*intern).initialised {
        zend_llist_del_element(
            &raw mut (*(*intern).db_obj).free_list,
            intern as *mut ::core::ffi::c_void,
            ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut *mut php_sqlite3_stmt,
                        *mut php_sqlite3_stmt,
                    ) -> ::core::ffi::c_int,
                >,
                Option<
                    unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
                >,
            >(Some(
                php_sqlite3_compare_stmt_free
                    as unsafe extern "C" fn(
                        *mut *mut php_sqlite3_stmt,
                        *mut php_sqlite3_stmt,
                    ) -> ::core::ffi::c_int,
            )),
        );
    }
    if php_zend_type_core::ptr_is_present((*intern).db_obj.is_null()) {
        zend_object_release(&raw mut (*(*intern).db_obj).zo);
    }
    zend_object_std_dtor(&raw mut (*intern).zo);
}
unsafe extern "C" fn php_sqlite3_result_object_free_storage(mut object: *mut zend_object) {
    let mut intern: *mut php_sqlite3_result = php_sqlite3_result_from_obj(object);
    sqlite3result_clear_column_names_cache(intern);
    if php_zend_type_core::ptr_is_present((*intern).stmt_obj.is_null()) {
        if (*(*intern).stmt_obj).initialised {
            sqlite3_reset((*(*intern).stmt_obj).stmt);
        }
        zend_object_release(&raw mut (*(*intern).stmt_obj).zo);
    }
    zend_object_std_dtor(&raw mut (*intern).zo);
}
unsafe extern "C" fn php_sqlite3_object_new(
    mut class_type: *mut zend_class_entry,
) -> *mut zend_object {
    let mut intern: *mut php_sqlite3_db_object = ::core::ptr::null_mut::<php_sqlite3_db_object>();
    intern = zend_object_alloc(
        ::core::mem::size_of::<php_sqlite3_db_object>() as size_t,
        class_type,
    ) as *mut php_sqlite3_db_object;
    zend_llist_init(
        &raw mut (*intern).free_list,
        ::core::mem::size_of::<*mut php_sqlite3_stmt>() as size_t,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> ()>,
            llist_dtor_func_t,
        >(Some(
            php_sqlite3_free_list_dtor as unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> (),
        )),
        0 as ::core::ffi::c_uchar,
    );
    zend_object_std_init(&raw mut (*intern).zo, class_type);
    object_properties_init(&raw mut (*intern).zo, class_type);
    return &raw mut (*intern).zo;
}
unsafe extern "C" fn php_sqlite3_stmt_object_new(
    mut class_type: *mut zend_class_entry,
) -> *mut zend_object {
    let mut intern: *mut php_sqlite3_stmt = ::core::ptr::null_mut::<php_sqlite3_stmt>();
    intern = zend_object_alloc(
        ::core::mem::size_of::<php_sqlite3_stmt>() as size_t,
        class_type,
    ) as *mut php_sqlite3_stmt;
    zend_object_std_init(&raw mut (*intern).zo, class_type);
    object_properties_init(&raw mut (*intern).zo, class_type);
    return &raw mut (*intern).zo;
}
unsafe extern "C" fn php_sqlite3_result_object_new(
    mut class_type: *mut zend_class_entry,
) -> *mut zend_object {
    let mut intern: *mut php_sqlite3_result = ::core::ptr::null_mut::<php_sqlite3_result>();
    intern = zend_object_alloc(
        ::core::mem::size_of::<php_sqlite3_result>() as size_t,
        class_type,
    ) as *mut php_sqlite3_result;
    zend_object_std_init(&raw mut (*intern).zo, class_type);
    object_properties_init(&raw mut (*intern).zo, class_type);
    return &raw mut (*intern).zo;
}
unsafe extern "C" fn sqlite3_param_dtor(mut data: *mut zval) {
    let mut param: *mut php_sqlite3_bound_param = (*data).value.ptr as *mut php_sqlite3_bound_param;
    if php_zend_type_core::ptr_is_present((*param).name.is_null()) {
        zend_string_release_ex(
            (*param).name as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
    if !(zval_get_type(&raw mut (*param).parameter) as ::core::ffi::c_int == IS_NULL) {
        zval_ptr_dtor(&raw mut (*param).parameter);
        (*param).parameter.u1.type_info = IS_UNDEF as uint32_t;
    }
    _efree(param as *mut ::core::ffi::c_void);
}
#[inline(always)]
unsafe extern "C" fn php_sqlite3_fetch_one(
    mut n_cols: ::core::ffi::c_int,
    mut result_obj: *mut php_sqlite3_result,
    mut mode: zend_long,
    mut result: *mut zval,
) {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < n_cols {
        let mut data: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        sqlite_value_to_zval(
            (*result_obj).db_obj,
            (*(*result_obj).stmt_obj).stmt,
            i,
            &raw mut data,
        );
        if php_zend_type_core::flags_any_set(mode, PHP_SQLITE3_NUM as zend_long) {
            add_index_zval(result, i as zend_ulong, &raw mut data);
        }
        if php_zend_type_core::flags_any_set(mode, PHP_SQLITE3_ASSOC as zend_long) {
            if php_zend_type_core::flags_any_set(mode, PHP_SQLITE3_NUM as zend_long) {
                let mut _pz: *mut zval = &raw mut data;
                if php_zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                    zval_addref_p(_pz as *mut zval);
                }
            }
            zend_symtable_update(
                (*result).value.arr as *mut HashTable,
                *(*result_obj).column_names.offset(i as isize) as *mut zend_string,
                &raw mut data,
            );
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zm_startup_sqlite3(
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
        zm_globals_ctor_sqlite3(&raw mut sqlite3_globals);
        zend_register_ini_entries_ex(
            &raw const ini_entries as *const zend_ini_entry_def,
            module_number,
            type_0,
        );
    }
    php_sqlite3_exception_ce = register_class_SQLite3Exception(zend_ce_exception);
    memcpy(
        &raw mut sqlite3_object_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    memcpy(
        &raw mut sqlite3_stmt_object_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    memcpy(
        &raw mut sqlite3_result_object_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    sqlite3_object_handlers.offset = 136 as ::core::ffi::c_ulong as ::core::ffi::c_int;
    sqlite3_object_handlers.clone_obj = None;
    sqlite3_object_handlers.free_obj =
        Some(php_sqlite3_object_free_storage as unsafe extern "C" fn(*mut zend_object) -> ())
            as zend_object_free_obj_t;
    sqlite3_object_handlers.get_gc = Some(
        php_sqlite3_get_gc
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut *mut zval,
                *mut ::core::ffi::c_int,
            ) -> *mut HashTable,
    ) as zend_object_get_gc_t;
    php_sqlite3_sc_entry = register_class_SQLite3();
    (*php_sqlite3_sc_entry).c2rust_unnamed_0.create_object = Some(
        php_sqlite3_object_new as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    )
        as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*php_sqlite3_sc_entry).default_object_handlers = &raw mut sqlite3_object_handlers;
    sqlite3_stmt_object_handlers.offset = 32 as ::core::ffi::c_ulong as ::core::ffi::c_int;
    sqlite3_stmt_object_handlers.clone_obj = None;
    sqlite3_stmt_object_handlers.free_obj =
        Some(php_sqlite3_stmt_object_free_storage as unsafe extern "C" fn(*mut zend_object) -> ())
            as zend_object_free_obj_t;
    php_sqlite3_stmt_entry = register_class_SQLite3Stmt();
    (*php_sqlite3_stmt_entry).c2rust_unnamed_0.create_object = Some(
        php_sqlite3_stmt_object_new
            as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    )
        as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*php_sqlite3_stmt_entry).default_object_handlers = &raw mut sqlite3_stmt_object_handlers;
    sqlite3_result_object_handlers.offset = 32 as ::core::ffi::c_ulong as ::core::ffi::c_int;
    sqlite3_result_object_handlers.clone_obj = None;
    sqlite3_result_object_handlers.free_obj = Some(
        php_sqlite3_result_object_free_storage as unsafe extern "C" fn(*mut zend_object) -> (),
    ) as zend_object_free_obj_t;
    php_sqlite3_result_entry = register_class_SQLite3Result();
    (*php_sqlite3_result_entry).c2rust_unnamed_0.create_object = Some(
        php_sqlite3_result_object_new
            as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    )
        as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*php_sqlite3_result_entry).default_object_handlers = &raw mut sqlite3_result_object_handlers;
    register_sqlite3_symbols(module_number);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_shutdown_sqlite3(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    zend_unregister_ini_entries_ex(module_number, type_0);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_info_sqlite3(mut zend_module: *mut zend_module_entry) {
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"SQLite3 support\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"SQLite Library\0" as *const u8 as *const ::core::ffi::c_char,
        sqlite3_libversion(),
    );
    php_info_print_table_end();
    display_ini_entries(zend_module);
}
pub unsafe extern "C" fn zm_globals_ctor_sqlite3(mut sqlite3_globals_0: *mut zend_sqlite3_globals) {
    memset(
        sqlite3_globals_0 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_sqlite3_globals>() as size_t,
    );
}
#[no_mangle]
pub static mut sqlite3_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: ::core::ptr::null::<_zend_module_dep>(),
        name: b"sqlite3\0" as *const u8 as *const ::core::ffi::c_char,
        functions: ::core::ptr::null::<_zend_function_entry>(),
        module_startup_func: Some(
            zm_startup_sqlite3
                as unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
        ),
        module_shutdown_func: Some(
            zm_shutdown_sqlite3
                as unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
        ),
        request_startup_func: None,
        request_shutdown_func: None,
        info_func: Some(zm_info_sqlite3 as unsafe extern "C" fn(*mut zend_module_entry) -> ()),
        version: PHP_SQLITE3_VERSION.as_ptr(),
        globals_size: ::core::mem::size_of::<zend_sqlite3_globals>() as size_t,
        globals_ptr: &raw const sqlite3_globals as *mut zend_sqlite3_globals
            as *mut ::core::ffi::c_void,
        globals_ctor: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_sqlite3_globals) -> ()>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        >(Some(
            zm_globals_ctor_sqlite3 as unsafe extern "C" fn(*mut zend_sqlite3_globals) -> (),
        )),
        globals_dtor: None,
        post_deactivate_func: None,
        module_started: 0 as ::core::ffi::c_int,
        type_0: 0 as ::core::ffi::c_uchar,
        handle: NULL_0,
        module_number: 0 as ::core::ffi::c_int,
        build_id: b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
pub const PHP_SQLITE3_VERSION: [::core::ffi::c_char; 11] = PHP_VERSION;
pub const PHP_SQLITE3_ASSOC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const PHP_SQLITE3_NUM: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const PHP_SQLITE3_BOTH: ::core::ffi::c_int = PHP_SQLITE3_ASSOC | PHP_SQLITE3_NUM;
pub const SQLITE_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SQLITE_ERROR: ::core::ffi::c_int = 1;
pub const SQLITE_BUSY: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const SQLITE_LOCKED: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const SQLITE_NOMEM: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const SQLITE_ROW: ::core::ffi::c_int = 100;
pub const SQLITE_DONE: ::core::ffi::c_int = 101;
pub const SQLITE_OPEN_READONLY: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const SQLITE_OPEN_READWRITE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const SQLITE_OPEN_CREATE: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const SQLITE_DBCONFIG_DEFENSIVE: ::core::ffi::c_int = 1010 as ::core::ffi::c_int;
pub const SQLITE_DENY: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SQLITE_IGNORE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SQLITE_ATTACH: ::core::ffi::c_int = 24 as ::core::ffi::c_int;
pub const SQLITE_INTEGER: ::core::ffi::c_int = 1;
pub const SQLITE_FLOAT: ::core::ffi::c_int = 2;
pub const SQLITE_BLOB: ::core::ffi::c_int = 4;
pub const SQLITE_NULL: ::core::ffi::c_int = 5;
pub const SQLITE_TEXT: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const SQLITE3_TEXT: ::core::ffi::c_int = 3;
pub const SQLITE_UTF8: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn php_sqlite3_db_from_obj(
    mut obj: *mut zend_object,
) -> *mut php_sqlite3_db_object {
    return (obj as *mut ::core::ffi::c_char).offset(-(136 as ::core::ffi::c_ulong as isize))
        as *mut php_sqlite3_db_object;
}
#[inline]
unsafe extern "C" fn php_sqlite3_result_from_obj(
    mut obj: *mut zend_object,
) -> *mut php_sqlite3_result {
    return (obj as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
        as *mut php_sqlite3_result;
}
#[inline]
unsafe extern "C" fn php_sqlite3_stmt_from_obj(mut obj: *mut zend_object) -> *mut php_sqlite3_stmt {
    return (obj as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
        as *mut php_sqlite3_stmt;
}
static mut arginfo_class_SQLite3___construct: [zend_internal_arg_info; 4] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 4];
static mut arginfo_class_SQLite3_open: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_class_SQLite3_close: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_SQLite3_version: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_SQLite3_lastInsertRowID: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_SQLite3_lastErrorMsg: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_SQLite3_busyTimeout: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SQLite3_loadExtension: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SQLite3_backup: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_class_SQLite3_escapeString: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SQLite3_prepare: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_SQLite3_exec: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_SQLite3_query: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_SQLite3_querySingle: [zend_internal_arg_info; 3] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 3];
static mut arginfo_class_SQLite3_createFunction: [zend_internal_arg_info; 5] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 5];
static mut arginfo_class_SQLite3_createAggregate: [zend_internal_arg_info; 5] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 5];
static mut arginfo_class_SQLite3_createCollation: [zend_internal_arg_info; 3] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 3];
static mut arginfo_class_SQLite3_openBlob: [zend_internal_arg_info; 6] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut arginfo_class_SQLite3_enableExceptions: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SQLite3_enableExtendedResultCodes: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SQLite3_setAuthorizer: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SQLite3Stmt___construct: [zend_internal_arg_info; 3] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 3];
static mut arginfo_class_SQLite3Stmt_bindParam: [zend_internal_arg_info; 4] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 4];
static mut arginfo_class_SQLite3Stmt_bindValue: [zend_internal_arg_info; 4] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 4];
static mut arginfo_class_SQLite3Stmt_close: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_SQLite3Stmt_execute: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_SQLite3Stmt_getSQL: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SQLite3Stmt_busy: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_SQLite3Stmt_explain: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_SQLite3Stmt_setExplain: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SQLite3Result___construct: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_SQLite3Result_columnName: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SQLite3Result_columnType: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SQLite3Result_fetchArray: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SQLite3Result_fetchAll: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut class_SQLite3_methods: [zend_function_entry; 25] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 25];
static mut class_SQLite3Stmt_methods: [zend_function_entry; 14] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 14];
static mut class_SQLite3Result_methods: [zend_function_entry; 9] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 9];
unsafe extern "C" fn register_sqlite3_symbols(mut module_number: ::core::ffi::c_int) {
    zend_register_long_constant(
        b"SQLITE3_ASSOC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQLITE3_NUM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQLITE3_BOTH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQLITE3_INTEGER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t).wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQLITE3_FLOAT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t).wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQLITE3_TEXT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        3 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQLITE3_BLOB\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQLITE3_NULL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        5 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQLITE3_OPEN_READONLY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t).wrapping_sub(1 as size_t),
        0x1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQLITE3_OPEN_READWRITE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t).wrapping_sub(1 as size_t),
        0x2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQLITE3_OPEN_CREATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t).wrapping_sub(1 as size_t),
        0x4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQLITE3_DETERMINISTIC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t).wrapping_sub(1 as size_t),
        0x800 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
}
unsafe extern "C" fn register_class_SQLite3Exception(
    mut class_entry_Exception: *mut zend_class_entry,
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
        b"SQLite3Exception\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"SQLite3Exception\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        class_entry_Exception,
        ZEND_ACC_NO_DYNAMIC_PROPERTIES as uint32_t,
    );
    return class_entry;
}
unsafe extern "C" fn register_class_SQLite3() -> *mut zend_class_entry {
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
        b"SQLite3\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"SQLite3\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_SQLite3_methods
        as *const zend_function_entry
        as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        ZEND_ACC_NOT_SERIALIZABLE as uint32_t,
    );
    let mut const_OK_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut const_OK_value;
    (*__z).value.lval = 0 as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    let mut const_OK_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"OK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OK_name,
        &raw mut const_OK_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OK_name as *mut zend_string);
    let mut const_DENY_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_0: *mut zval = &raw mut const_DENY_value;
    (*__z_0).value.lval = 1 as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    let mut const_DENY_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"DENY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_DENY_name,
        &raw mut const_DENY_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_DENY_name as *mut zend_string);
    let mut const_IGNORE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_1: *mut zval = &raw mut const_IGNORE_value;
    (*__z_1).value.lval = 2 as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
    let mut const_IGNORE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"IGNORE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_IGNORE_name,
        &raw mut const_IGNORE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_IGNORE_name as *mut zend_string);
    let mut const_CREATE_INDEX_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_2: *mut zval = &raw mut const_CREATE_INDEX_value;
    (*__z_2).value.lval = 1 as zend_long;
    (*__z_2).u1.type_info = IS_LONG as uint32_t;
    let mut const_CREATE_INDEX_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"CREATE_INDEX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CREATE_INDEX_name,
        &raw mut const_CREATE_INDEX_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CREATE_INDEX_name as *mut zend_string);
    let mut const_CREATE_TABLE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_3: *mut zval = &raw mut const_CREATE_TABLE_value;
    (*__z_3).value.lval = 2 as zend_long;
    (*__z_3).u1.type_info = IS_LONG as uint32_t;
    let mut const_CREATE_TABLE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"CREATE_TABLE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CREATE_TABLE_name,
        &raw mut const_CREATE_TABLE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CREATE_TABLE_name as *mut zend_string);
    let mut const_CREATE_TEMP_INDEX_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_4: *mut zval = &raw mut const_CREATE_TEMP_INDEX_value;
    (*__z_4).value.lval = 3 as zend_long;
    (*__z_4).u1.type_info = IS_LONG as uint32_t;
    let mut const_CREATE_TEMP_INDEX_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"CREATE_TEMP_INDEX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CREATE_TEMP_INDEX_name,
        &raw mut const_CREATE_TEMP_INDEX_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CREATE_TEMP_INDEX_name as *mut zend_string);
    let mut const_CREATE_TEMP_TABLE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_5: *mut zval = &raw mut const_CREATE_TEMP_TABLE_value;
    (*__z_5).value.lval = 4 as zend_long;
    (*__z_5).u1.type_info = IS_LONG as uint32_t;
    let mut const_CREATE_TEMP_TABLE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"CREATE_TEMP_TABLE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CREATE_TEMP_TABLE_name,
        &raw mut const_CREATE_TEMP_TABLE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CREATE_TEMP_TABLE_name as *mut zend_string);
    let mut const_CREATE_TEMP_TRIGGER_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_6: *mut zval = &raw mut const_CREATE_TEMP_TRIGGER_value;
    (*__z_6).value.lval = 5 as zend_long;
    (*__z_6).u1.type_info = IS_LONG as uint32_t;
    let mut const_CREATE_TEMP_TRIGGER_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"CREATE_TEMP_TRIGGER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CREATE_TEMP_TRIGGER_name,
        &raw mut const_CREATE_TEMP_TRIGGER_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CREATE_TEMP_TRIGGER_name as *mut zend_string);
    let mut const_CREATE_TEMP_VIEW_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_7: *mut zval = &raw mut const_CREATE_TEMP_VIEW_value;
    (*__z_7).value.lval = 6 as zend_long;
    (*__z_7).u1.type_info = IS_LONG as uint32_t;
    let mut const_CREATE_TEMP_VIEW_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"CREATE_TEMP_VIEW\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CREATE_TEMP_VIEW_name,
        &raw mut const_CREATE_TEMP_VIEW_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CREATE_TEMP_VIEW_name as *mut zend_string);
    let mut const_CREATE_TRIGGER_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_8: *mut zval = &raw mut const_CREATE_TRIGGER_value;
    (*__z_8).value.lval = 7 as zend_long;
    (*__z_8).u1.type_info = IS_LONG as uint32_t;
    let mut const_CREATE_TRIGGER_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"CREATE_TRIGGER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CREATE_TRIGGER_name,
        &raw mut const_CREATE_TRIGGER_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CREATE_TRIGGER_name as *mut zend_string);
    let mut const_CREATE_VIEW_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_9: *mut zval = &raw mut const_CREATE_VIEW_value;
    (*__z_9).value.lval = 8 as zend_long;
    (*__z_9).u1.type_info = IS_LONG as uint32_t;
    let mut const_CREATE_VIEW_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"CREATE_VIEW\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CREATE_VIEW_name,
        &raw mut const_CREATE_VIEW_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CREATE_VIEW_name as *mut zend_string);
    let mut const_DELETE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_10: *mut zval = &raw mut const_DELETE_value;
    (*__z_10).value.lval = 9 as zend_long;
    (*__z_10).u1.type_info = IS_LONG as uint32_t;
    let mut const_DELETE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"DELETE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_DELETE_name,
        &raw mut const_DELETE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_DELETE_name as *mut zend_string);
    let mut const_DROP_INDEX_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_11: *mut zval = &raw mut const_DROP_INDEX_value;
    (*__z_11).value.lval = 10 as zend_long;
    (*__z_11).u1.type_info = IS_LONG as uint32_t;
    let mut const_DROP_INDEX_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"DROP_INDEX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_DROP_INDEX_name,
        &raw mut const_DROP_INDEX_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_DROP_INDEX_name as *mut zend_string);
    let mut const_DROP_TABLE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_12: *mut zval = &raw mut const_DROP_TABLE_value;
    (*__z_12).value.lval = 11 as zend_long;
    (*__z_12).u1.type_info = IS_LONG as uint32_t;
    let mut const_DROP_TABLE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"DROP_TABLE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_DROP_TABLE_name,
        &raw mut const_DROP_TABLE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_DROP_TABLE_name as *mut zend_string);
    let mut const_DROP_TEMP_INDEX_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_13: *mut zval = &raw mut const_DROP_TEMP_INDEX_value;
    (*__z_13).value.lval = 12 as zend_long;
    (*__z_13).u1.type_info = IS_LONG as uint32_t;
    let mut const_DROP_TEMP_INDEX_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"DROP_TEMP_INDEX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_DROP_TEMP_INDEX_name,
        &raw mut const_DROP_TEMP_INDEX_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_DROP_TEMP_INDEX_name as *mut zend_string);
    let mut const_DROP_TEMP_TABLE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_14: *mut zval = &raw mut const_DROP_TEMP_TABLE_value;
    (*__z_14).value.lval = 13 as zend_long;
    (*__z_14).u1.type_info = IS_LONG as uint32_t;
    let mut const_DROP_TEMP_TABLE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"DROP_TEMP_TABLE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_DROP_TEMP_TABLE_name,
        &raw mut const_DROP_TEMP_TABLE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_DROP_TEMP_TABLE_name as *mut zend_string);
    let mut const_DROP_TEMP_TRIGGER_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_15: *mut zval = &raw mut const_DROP_TEMP_TRIGGER_value;
    (*__z_15).value.lval = 14 as zend_long;
    (*__z_15).u1.type_info = IS_LONG as uint32_t;
    let mut const_DROP_TEMP_TRIGGER_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"DROP_TEMP_TRIGGER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_DROP_TEMP_TRIGGER_name,
        &raw mut const_DROP_TEMP_TRIGGER_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_DROP_TEMP_TRIGGER_name as *mut zend_string);
    let mut const_DROP_TEMP_VIEW_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_16: *mut zval = &raw mut const_DROP_TEMP_VIEW_value;
    (*__z_16).value.lval = 15 as zend_long;
    (*__z_16).u1.type_info = IS_LONG as uint32_t;
    let mut const_DROP_TEMP_VIEW_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"DROP_TEMP_VIEW\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_DROP_TEMP_VIEW_name,
        &raw mut const_DROP_TEMP_VIEW_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_DROP_TEMP_VIEW_name as *mut zend_string);
    let mut const_DROP_TRIGGER_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_17: *mut zval = &raw mut const_DROP_TRIGGER_value;
    (*__z_17).value.lval = 16 as zend_long;
    (*__z_17).u1.type_info = IS_LONG as uint32_t;
    let mut const_DROP_TRIGGER_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"DROP_TRIGGER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_DROP_TRIGGER_name,
        &raw mut const_DROP_TRIGGER_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_DROP_TRIGGER_name as *mut zend_string);
    let mut const_DROP_VIEW_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_18: *mut zval = &raw mut const_DROP_VIEW_value;
    (*__z_18).value.lval = 17 as zend_long;
    (*__z_18).u1.type_info = IS_LONG as uint32_t;
    let mut const_DROP_VIEW_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"DROP_VIEW\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_DROP_VIEW_name,
        &raw mut const_DROP_VIEW_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_DROP_VIEW_name as *mut zend_string);
    let mut const_INSERT_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_19: *mut zval = &raw mut const_INSERT_value;
    (*__z_19).value.lval = 18 as zend_long;
    (*__z_19).u1.type_info = IS_LONG as uint32_t;
    let mut const_INSERT_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"INSERT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_INSERT_name,
        &raw mut const_INSERT_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_INSERT_name as *mut zend_string);
    let mut const_PRAGMA_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_20: *mut zval = &raw mut const_PRAGMA_value;
    (*__z_20).value.lval = 19 as zend_long;
    (*__z_20).u1.type_info = IS_LONG as uint32_t;
    let mut const_PRAGMA_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"PRAGMA\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_PRAGMA_name,
        &raw mut const_PRAGMA_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_PRAGMA_name as *mut zend_string);
    let mut const_READ_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_21: *mut zval = &raw mut const_READ_value;
    (*__z_21).value.lval = 20 as zend_long;
    (*__z_21).u1.type_info = IS_LONG as uint32_t;
    let mut const_READ_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"READ\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_READ_name,
        &raw mut const_READ_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_READ_name as *mut zend_string);
    let mut const_SELECT_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_22: *mut zval = &raw mut const_SELECT_value;
    (*__z_22).value.lval = 21 as zend_long;
    (*__z_22).u1.type_info = IS_LONG as uint32_t;
    let mut const_SELECT_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"SELECT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_SELECT_name,
        &raw mut const_SELECT_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_SELECT_name as *mut zend_string);
    let mut const_TRANSACTION_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_23: *mut zval = &raw mut const_TRANSACTION_value;
    (*__z_23).value.lval = 22 as zend_long;
    (*__z_23).u1.type_info = IS_LONG as uint32_t;
    let mut const_TRANSACTION_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"TRANSACTION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_TRANSACTION_name,
        &raw mut const_TRANSACTION_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_TRANSACTION_name as *mut zend_string);
    let mut const_UPDATE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_24: *mut zval = &raw mut const_UPDATE_value;
    (*__z_24).value.lval = 23 as zend_long;
    (*__z_24).u1.type_info = IS_LONG as uint32_t;
    let mut const_UPDATE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"UPDATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_UPDATE_name,
        &raw mut const_UPDATE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_UPDATE_name as *mut zend_string);
    let mut const_ATTACH_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_25: *mut zval = &raw mut const_ATTACH_value;
    (*__z_25).value.lval = 24 as zend_long;
    (*__z_25).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTACH_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTACH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTACH_name,
        &raw mut const_ATTACH_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTACH_name as *mut zend_string);
    let mut const_DETACH_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_26: *mut zval = &raw mut const_DETACH_value;
    (*__z_26).value.lval = 25 as zend_long;
    (*__z_26).u1.type_info = IS_LONG as uint32_t;
    let mut const_DETACH_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"DETACH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_DETACH_name,
        &raw mut const_DETACH_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_DETACH_name as *mut zend_string);
    let mut const_ALTER_TABLE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_27: *mut zval = &raw mut const_ALTER_TABLE_value;
    (*__z_27).value.lval = 26 as zend_long;
    (*__z_27).u1.type_info = IS_LONG as uint32_t;
    let mut const_ALTER_TABLE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ALTER_TABLE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ALTER_TABLE_name,
        &raw mut const_ALTER_TABLE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ALTER_TABLE_name as *mut zend_string);
    let mut const_REINDEX_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_28: *mut zval = &raw mut const_REINDEX_value;
    (*__z_28).value.lval = 27 as zend_long;
    (*__z_28).u1.type_info = IS_LONG as uint32_t;
    let mut const_REINDEX_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"REINDEX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_REINDEX_name,
        &raw mut const_REINDEX_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_REINDEX_name as *mut zend_string);
    let mut const_ANALYZE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_29: *mut zval = &raw mut const_ANALYZE_value;
    (*__z_29).value.lval = 28 as zend_long;
    (*__z_29).u1.type_info = IS_LONG as uint32_t;
    let mut const_ANALYZE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ANALYZE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ANALYZE_name,
        &raw mut const_ANALYZE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ANALYZE_name as *mut zend_string);
    let mut const_CREATE_VTABLE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_30: *mut zval = &raw mut const_CREATE_VTABLE_value;
    (*__z_30).value.lval = 29 as zend_long;
    (*__z_30).u1.type_info = IS_LONG as uint32_t;
    let mut const_CREATE_VTABLE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"CREATE_VTABLE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CREATE_VTABLE_name,
        &raw mut const_CREATE_VTABLE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CREATE_VTABLE_name as *mut zend_string);
    let mut const_DROP_VTABLE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_31: *mut zval = &raw mut const_DROP_VTABLE_value;
    (*__z_31).value.lval = 30 as zend_long;
    (*__z_31).u1.type_info = IS_LONG as uint32_t;
    let mut const_DROP_VTABLE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"DROP_VTABLE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_DROP_VTABLE_name,
        &raw mut const_DROP_VTABLE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_DROP_VTABLE_name as *mut zend_string);
    let mut const_FUNCTION_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_32: *mut zval = &raw mut const_FUNCTION_value;
    (*__z_32).value.lval = 31 as zend_long;
    (*__z_32).u1.type_info = IS_LONG as uint32_t;
    let mut const_FUNCTION_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FUNCTION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FUNCTION_name,
        &raw mut const_FUNCTION_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FUNCTION_name as *mut zend_string);
    let mut const_SAVEPOINT_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_33: *mut zval = &raw mut const_SAVEPOINT_value;
    (*__z_33).value.lval = 32 as zend_long;
    (*__z_33).u1.type_info = IS_LONG as uint32_t;
    let mut const_SAVEPOINT_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"SAVEPOINT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_SAVEPOINT_name,
        &raw mut const_SAVEPOINT_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_SAVEPOINT_name as *mut zend_string);
    let mut const_COPY_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_34: *mut zval = &raw mut const_COPY_value;
    (*__z_34).value.lval = 0 as zend_long;
    (*__z_34).u1.type_info = IS_LONG as uint32_t;
    let mut const_COPY_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"COPY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_COPY_name,
        &raw mut const_COPY_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_COPY_name as *mut zend_string);
    let mut const_RECURSIVE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_35: *mut zval = &raw mut const_RECURSIVE_value;
    (*__z_35).value.lval = 33 as zend_long;
    (*__z_35).u1.type_info = IS_LONG as uint32_t;
    let mut const_RECURSIVE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"RECURSIVE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_RECURSIVE_name,
        &raw mut const_RECURSIVE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_RECURSIVE_name as *mut zend_string);
    return class_entry;
}
unsafe extern "C" fn register_class_SQLite3Stmt() -> *mut zend_class_entry {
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
        b"SQLite3Stmt\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"SQLite3Stmt\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_SQLite3Stmt_methods
        as *const zend_function_entry
        as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        ZEND_ACC_NOT_SERIALIZABLE as uint32_t,
    );
    let mut const_EXPLAIN_MODE_PREPARED_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut const_EXPLAIN_MODE_PREPARED_value;
    (*__z).value.lval = 0 as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    let mut const_EXPLAIN_MODE_PREPARED_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"EXPLAIN_MODE_PREPARED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_EXPLAIN_MODE_PREPARED_name,
        &raw mut const_EXPLAIN_MODE_PREPARED_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_EXPLAIN_MODE_PREPARED_name as *mut zend_string);
    let mut const_EXPLAIN_MODE_EXPLAIN_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_0: *mut zval = &raw mut const_EXPLAIN_MODE_EXPLAIN_value;
    (*__z_0).value.lval = 1 as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    let mut const_EXPLAIN_MODE_EXPLAIN_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"EXPLAIN_MODE_EXPLAIN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_EXPLAIN_MODE_EXPLAIN_name,
        &raw mut const_EXPLAIN_MODE_EXPLAIN_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_EXPLAIN_MODE_EXPLAIN_name as *mut zend_string);
    let mut const_EXPLAIN_MODE_EXPLAIN_QUERY_PLAN_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_1: *mut zval = &raw mut const_EXPLAIN_MODE_EXPLAIN_QUERY_PLAN_value;
    (*__z_1).value.lval = 2 as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
    let mut const_EXPLAIN_MODE_EXPLAIN_QUERY_PLAN_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"EXPLAIN_MODE_EXPLAIN_QUERY_PLAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    )
        as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_EXPLAIN_MODE_EXPLAIN_QUERY_PLAN_name,
        &raw mut const_EXPLAIN_MODE_EXPLAIN_QUERY_PLAN_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_EXPLAIN_MODE_EXPLAIN_QUERY_PLAN_name as *mut zend_string);
    return class_entry;
}
unsafe extern "C" fn register_class_SQLite3Result() -> *mut zend_class_entry {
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
        b"SQLite3Result\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"SQLite3Result\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_SQLite3Result_methods
        as *const zend_function_entry
        as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        ZEND_ACC_NOT_SERIALIZABLE as uint32_t,
    );
    return class_entry;
}
pub const PHP_VERSION: [::core::ffi::c_char; 11] =
    unsafe { ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"8.5.14-dev\0") };
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long;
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
            name: b"sqlite3.extension_dir\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateString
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
            mh_arg2: &raw mut sqlite3_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"sqlite3.defensive\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 8 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut sqlite3_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint8_t,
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
    class_SQLite3Result_methods = [
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3Result___construct
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3Result___construct
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"numColumns\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3Result_numColumns
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_lastInsertRowID
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"columnName\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3Result_columnName
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3Result_columnName
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"columnType\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3Result_columnType
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3Result_columnType
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"fetchArray\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3Result_fetchArray
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3Result_fetchArray
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"fetchAll\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3Result_fetchAll
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3Result_fetchAll
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"reset\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3Result_reset
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_close as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"finalize\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3Result_finalize
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3Stmt_close as *const _zend_internal_arg_info,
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
    arginfo_class_SQLite3Stmt_close = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL_0,
            type_mask: (if 3 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    as uint32_t
            } else {
                (if 3 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                    (1 as uint32_t) << 21 as ::core::ffi::c_int
                } else {
                    (if 3 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                        (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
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
    arginfo_class_SQLite3_close = [_zend_internal_arg_info {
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
    arginfo_class_SQLite3Result_fetchAll = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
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
            default_value: b"SQLITE3_BOTH\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_SQLite3Result_fetchArray = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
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
            default_value: b"SQLITE3_BOTH\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_SQLite3Result_columnType = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"column\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_SQLite3Result_columnName = [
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
            name: b"column\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_SQLite3_lastInsertRowID = [_zend_internal_arg_info {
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
    arginfo_class_SQLite3Result___construct = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL_0,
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
    class_SQLite3Stmt_methods = [
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3Stmt___construct
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3Stmt___construct
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"bindParam\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3Stmt_bindParam
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3Stmt_bindParam
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"bindValue\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3Stmt_bindValue
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3Stmt_bindValue
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"clear\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3Stmt_clear
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_close as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"close\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3Stmt_close
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3Stmt_close as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"execute\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3Stmt_execute
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3Stmt_execute
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getSQL\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3Stmt_getSQL
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3Stmt_getSQL as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"paramCount\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3Stmt_paramCount
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_lastInsertRowID
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"readOnly\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3Stmt_readOnly
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_close as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"reset\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3Stmt_reset
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_close as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"busy\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3Stmt_busy
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3Stmt_busy as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"explain\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3Stmt_explain
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3Stmt_explain
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"setExplain\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3Stmt_setExplain
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3Stmt_setExplain
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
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
    arginfo_class_SQLite3Stmt_setExplain = [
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
    arginfo_class_SQLite3Stmt_explain = [_zend_internal_arg_info {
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
    arginfo_class_SQLite3Stmt_busy = [_zend_internal_arg_info {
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
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_SQLite3Stmt_getSQL = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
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
            name: b"expand\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_SQLite3Stmt_execute = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: b"SQLite3Result\0" as *const u8 as *const ::core::ffi::c_char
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_SQLite3Stmt_bindValue = [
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
            name: b"param\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"type\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"SQLITE3_TEXT\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_SQLite3Stmt_bindParam = [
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
            name: b"param\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"var\0" as *const u8 as *const ::core::ffi::c_char,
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
                }) | ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"type\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"SQLITE3_TEXT\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_SQLite3Stmt___construct = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"sqlite3\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"SQLite3\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"query\0" as *const u8 as *const ::core::ffi::c_char,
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
    class_SQLite3_methods = [
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_open as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3___construct
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"open\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_open as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_open as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"close\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_close as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_close as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"version\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_version
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_version as *const _zend_internal_arg_info,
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
            fname: b"lastInsertRowID\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_lastInsertRowID
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_lastInsertRowID
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"lastErrorCode\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_lastErrorCode
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_lastInsertRowID
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"lastExtendedErrorCode\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_lastExtendedErrorCode
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_lastInsertRowID
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"lastErrorMsg\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_lastErrorMsg
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_lastErrorMsg
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"changes\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_changes
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_lastInsertRowID
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"busyTimeout\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_busyTimeout
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_busyTimeout
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"loadExtension\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_loadExtension
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_loadExtension
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"backup\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_backup as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_backup as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"escapeString\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_escapeString
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_escapeString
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
            fname: b"prepare\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_prepare
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_prepare as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"exec\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_exec as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_exec as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"query\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_query as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_query as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"querySingle\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_querySingle
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_querySingle
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"createFunction\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_createFunction
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_createFunction
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"createAggregate\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_createAggregate
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_createAggregate
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"createCollation\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_createCollation
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_createCollation
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"openBlob\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_openBlob
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_openBlob as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"enableExceptions\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_enableExceptions
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_enableExceptions
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"enableExtendedResultCodes\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_enableExtendedResultCodes
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_enableExtendedResultCodes
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"setAuthorizer\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SQLite3_setAuthorizer
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SQLite3_setAuthorizer
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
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
    arginfo_class_SQLite3_setAuthorizer = [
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
    ];
    arginfo_class_SQLite3_enableExtendedResultCodes = [
        _zend_internal_arg_info {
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
            name: b"enable\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"true\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_SQLite3_enableExceptions = [
        _zend_internal_arg_info {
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
            name: b"enable\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_SQLite3_openBlob = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"table\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"column\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"rowid\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"database\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"\"main\"\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"SQLITE3_OPEN_READONLY\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_SQLite3_createCollation = [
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
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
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
    ];
    arginfo_class_SQLite3_createAggregate = [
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
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"stepCallback\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"finalCallback\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"argCount\0" as *const u8 as *const ::core::ffi::c_char,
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
    ];
    arginfo_class_SQLite3_createFunction = [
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
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"argCount\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_SQLite3_querySingle = [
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
            name: b"query\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"entireRow\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_SQLite3_query = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"SQLite3Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"query\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_SQLite3_exec = [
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
            name: b"query\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_SQLite3_prepare = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"SQLite3Stmt\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"query\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_SQLite3_escapeString = [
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
            name: b"string\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_SQLite3_backup = [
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
            name: b"destination\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"SQLite3\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"sourceDatabase\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"\"main\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"destinationDatabase\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"\"main\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_SQLite3_loadExtension = [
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
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_SQLite3_busyTimeout = [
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
            name: b"milliseconds\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_SQLite3_lastErrorMsg = [_zend_internal_arg_info {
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
    arginfo_class_SQLite3_version = [_zend_internal_arg_info {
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
    arginfo_class_SQLite3_open = [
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
            name: b"filename\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"SQLITE3_OPEN_READWRITE | SQLITE3_OPEN_CREATE\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"encryptionKey\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"\"\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_SQLite3___construct = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"filename\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"SQLITE3_OPEN_READWRITE | SQLITE3_OPEN_CREATE\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"encryptionKey\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"\"\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_marker {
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
pub struct sqlite3 {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct sqlite3_stmt {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct sqlite3_blob {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct sqlite3_context {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct sqlite3_value {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct sqlite3_backup {
    _private: [u8; 0],
}
