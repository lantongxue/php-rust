// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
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
extern "C" {
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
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
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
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
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    static mut zend_standard_class_def: *mut zend_class_entry;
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
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn object_and_properties_init(
        arg: *mut zval,
        ce: *mut zend_class_entry,
        properties: *mut HashTable,
    ) -> zend_result;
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
    fn zend_argument_type_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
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
    fn zend_parse_arg_str_or_long_slow(
        arg: *mut zval,
        dest_str: *mut *mut zend_string,
        dest_long: *mut zend_long,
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
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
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
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_calloc(nmemb: size_t, len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn read(
        __fd: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_void,
        __nbytes: size_t,
    ) -> ssize_t;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
    static zend_empty_array: HashTable;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_clean(ht: *mut HashTable);
    fn zend_hash_update(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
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
    fn zend_hash_index_add_new(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_update(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_apply(ht: *mut HashTable, apply_func: apply_func_t);
    fn zend_hash_apply_with_argument(
        ht: *mut HashTable,
        apply_func: apply_func_arg_t,
        _: *mut ::core::ffi::c_void,
    );
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_str_del(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> zend_result;
    fn zend_hash_index_del(ht: *mut HashTable, h: zend_ulong) -> zend_result;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_ptr_safe_dtor(zval_ptr: *mut zval);
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    static zend_tolower_map: [::core::ffi::c_uchar; 256];
    static zend_toupper_map: [::core::ffi::c_uchar; 256];
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_object_std_init(object: *mut zend_object, ce: *mut zend_class_entry);
    fn zend_object_std_dtor(object: *mut zend_object);
    fn zend_register_list_destructors_ex(
        ld: rsrc_dtor_func_t,
        pld: rsrc_dtor_func_t,
        type_name: *const ::core::ffi::c_char,
        module_number: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_register_persistent_resource(
        key: *const ::core::ffi::c_char,
        key_len: size_t,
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
    fn zend_register_string_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        strval: *const ::core::ffi::c_char,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn php_printf(format: *const ::core::ffi::c_char, ...) -> size_t;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn php_output_write(str: *const ::core::ffi::c_char, len: size_t) -> size_t;
    static mut core_globals: _php_core_globals;
    fn php_check_open_basedir(path: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn zend_add_attribute(
        attributes: *mut *mut HashTable,
        name: *mut zend_string,
        argc: uint32_t,
        flags: uint32_t,
        offset: uint32_t,
        lineno: uint32_t,
    ) -> *mut zend_attribute;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    fn SQLAllocConnect(
        EnvironmentHandle: SQLHENV,
        ConnectionHandle: *mut SQLHDBC,
    ) -> SQLRETURN;
    fn SQLAllocEnv(EnvironmentHandle: *mut SQLHENV) -> SQLRETURN;
    fn SQLAllocHandle(
        HandleType: SQLSMALLINT,
        InputHandle: SQLHANDLE,
        OutputHandle: *mut SQLHANDLE,
    ) -> SQLRETURN;
    fn SQLBindCol(
        StatementHandle: SQLHSTMT,
        ColumnNumber: SQLUSMALLINT,
        TargetType: SQLSMALLINT,
        TargetValue: SQLPOINTER,
        BufferLength: SQLLEN,
        StrLen_or_Ind: *mut SQLLEN,
    ) -> SQLRETURN;
    fn SQLColAttribute(
        StatementHandle: SQLHSTMT,
        ColumnNumber: SQLUSMALLINT,
        FieldIdentifier: SQLUSMALLINT,
        CharacterAttribute: SQLPOINTER,
        BufferLength: SQLSMALLINT,
        StringLength: *mut SQLSMALLINT,
        NumericAttribute: *mut SQLLEN,
    ) -> SQLRETURN;
    fn SQLColumns(
        StatementHandle: SQLHSTMT,
        CatalogName: *mut SQLCHAR,
        NameLength1: SQLSMALLINT,
        SchemaName: *mut SQLCHAR,
        NameLength2: SQLSMALLINT,
        TableName: *mut SQLCHAR,
        NameLength3: SQLSMALLINT,
        ColumnName: *mut SQLCHAR,
        NameLength4: SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLConnect(
        ConnectionHandle: SQLHDBC,
        ServerName: *mut SQLCHAR,
        NameLength1: SQLSMALLINT,
        UserName: *mut SQLCHAR,
        NameLength2: SQLSMALLINT,
        Authentication: *mut SQLCHAR,
        NameLength3: SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLDataSources(
        EnvironmentHandle: SQLHENV,
        Direction: SQLUSMALLINT,
        ServerName: *mut SQLCHAR,
        BufferLength1: SQLSMALLINT,
        NameLength1: *mut SQLSMALLINT,
        Description: *mut SQLCHAR,
        BufferLength2: SQLSMALLINT,
        NameLength2: *mut SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLDisconnect(ConnectionHandle: SQLHDBC) -> SQLRETURN;
    fn SQLError(
        EnvironmentHandle: SQLHENV,
        ConnectionHandle: SQLHDBC,
        StatementHandle: SQLHSTMT,
        Sqlstate: *mut SQLCHAR,
        NativeError: *mut SQLINTEGER,
        MessageText: *mut SQLCHAR,
        BufferLength: SQLSMALLINT,
        TextLength: *mut SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLExecDirect(
        StatementHandle: SQLHSTMT,
        StatementText: *mut SQLCHAR,
        TextLength: SQLINTEGER,
    ) -> SQLRETURN;
    fn SQLExecute(StatementHandle: SQLHSTMT) -> SQLRETURN;
    fn SQLFetch(StatementHandle: SQLHSTMT) -> SQLRETURN;
    fn SQLFreeConnect(ConnectionHandle: SQLHDBC) -> SQLRETURN;
    fn SQLFreeEnv(EnvironmentHandle: SQLHENV) -> SQLRETURN;
    fn SQLFreeStmt(StatementHandle: SQLHSTMT, Option: SQLUSMALLINT) -> SQLRETURN;
    fn SQLGetConnectAttr(
        ConnectionHandle: SQLHDBC,
        Attribute: SQLINTEGER,
        Value: SQLPOINTER,
        BufferLength: SQLINTEGER,
        StringLength: *mut SQLINTEGER,
    ) -> SQLRETURN;
    fn SQLGetCursorName(
        StatementHandle: SQLHSTMT,
        CursorName: *mut SQLCHAR,
        BufferLength: SQLSMALLINT,
        NameLength: *mut SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLGetData(
        StatementHandle: SQLHSTMT,
        ColumnNumber: SQLUSMALLINT,
        TargetType: SQLSMALLINT,
        TargetValue: SQLPOINTER,
        BufferLength: SQLLEN,
        StrLen_or_Ind: *mut SQLLEN,
    ) -> SQLRETURN;
    fn SQLGetDiagRec(
        HandleType: SQLSMALLINT,
        Handle: SQLHANDLE,
        RecNumber: SQLSMALLINT,
        Sqlstate: *mut SQLCHAR,
        NativeError: *mut SQLINTEGER,
        MessageText: *mut SQLCHAR,
        BufferLength: SQLSMALLINT,
        TextLength: *mut SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLGetInfo(
        ConnectionHandle: SQLHDBC,
        InfoType: SQLUSMALLINT,
        InfoValue: SQLPOINTER,
        BufferLength: SQLSMALLINT,
        StringLength: *mut SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLGetTypeInfo(StatementHandle: SQLHSTMT, DataType: SQLSMALLINT) -> SQLRETURN;
    fn SQLNumResultCols(
        StatementHandle: SQLHSTMT,
        ColumnCount: *mut SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLParamData(StatementHandle: SQLHSTMT, Value: *mut SQLPOINTER) -> SQLRETURN;
    fn SQLPrepare(
        StatementHandle: SQLHSTMT,
        StatementText: *mut SQLCHAR,
        TextLength: SQLINTEGER,
    ) -> SQLRETURN;
    fn SQLPutData(
        StatementHandle: SQLHSTMT,
        Data: SQLPOINTER,
        StrLen_or_Ind: SQLLEN,
    ) -> SQLRETURN;
    fn SQLRowCount(StatementHandle: SQLHSTMT, RowCount: *mut SQLLEN) -> SQLRETURN;
    fn SQLSetConnectAttr(
        ConnectionHandle: SQLHDBC,
        Attribute: SQLINTEGER,
        Value: SQLPOINTER,
        StringLength: SQLINTEGER,
    ) -> SQLRETURN;
    fn SQLSetCursorName(
        StatementHandle: SQLHSTMT,
        CursorName: *mut SQLCHAR,
        NameLength: SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLSetStmtAttr(
        StatementHandle: SQLHSTMT,
        Attribute: SQLINTEGER,
        Value: SQLPOINTER,
        StringLength: SQLINTEGER,
    ) -> SQLRETURN;
    fn SQLSpecialColumns(
        StatementHandle: SQLHSTMT,
        IdentifierType: SQLUSMALLINT,
        CatalogName: *mut SQLCHAR,
        NameLength1: SQLSMALLINT,
        SchemaName: *mut SQLCHAR,
        NameLength2: SQLSMALLINT,
        TableName: *mut SQLCHAR,
        NameLength3: SQLSMALLINT,
        Scope: SQLUSMALLINT,
        Nullable: SQLUSMALLINT,
    ) -> SQLRETURN;
    fn SQLStatistics(
        StatementHandle: SQLHSTMT,
        CatalogName: *mut SQLCHAR,
        NameLength1: SQLSMALLINT,
        SchemaName: *mut SQLCHAR,
        NameLength2: SQLSMALLINT,
        TableName: *mut SQLCHAR,
        NameLength3: SQLSMALLINT,
        Unique: SQLUSMALLINT,
        Reserved: SQLUSMALLINT,
    ) -> SQLRETURN;
    fn SQLTables(
        StatementHandle: SQLHSTMT,
        CatalogName: *mut SQLCHAR,
        NameLength1: SQLSMALLINT,
        SchemaName: *mut SQLCHAR,
        NameLength2: SQLSMALLINT,
        TableName: *mut SQLCHAR,
        NameLength3: SQLSMALLINT,
        TableType: *mut SQLCHAR,
        NameLength4: SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLTransact(
        EnvironmentHandle: SQLHENV,
        ConnectionHandle: SQLHDBC,
        CompletionType: SQLUSMALLINT,
    ) -> SQLRETURN;
    fn SQLDriverConnect(
        hdbc: SQLHDBC,
        hwnd: SQLHWND,
        szConnStrIn: *mut SQLCHAR,
        cbConnStrIn: SQLSMALLINT,
        szConnStrOut: *mut SQLCHAR,
        cbConnStrOutMax: SQLSMALLINT,
        pcbConnStrOut: *mut SQLSMALLINT,
        fDriverCompletion: SQLUSMALLINT,
    ) -> SQLRETURN;
    fn SQLColAttributes(
        hstmt: SQLHSTMT,
        icol: SQLUSMALLINT,
        fDescType: SQLUSMALLINT,
        rgbDesc: SQLPOINTER,
        cbDescMax: SQLSMALLINT,
        pcbDesc: *mut SQLSMALLINT,
        pfDesc: *mut SQLLEN,
    ) -> SQLRETURN;
    fn SQLColumnPrivileges(
        hstmt: SQLHSTMT,
        szCatalogName: *mut SQLCHAR,
        cbCatalogName: SQLSMALLINT,
        szSchemaName: *mut SQLCHAR,
        cbSchemaName: SQLSMALLINT,
        szTableName: *mut SQLCHAR,
        cbTableName: SQLSMALLINT,
        szColumnName: *mut SQLCHAR,
        cbColumnName: SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLDescribeParam(
        hstmt: SQLHSTMT,
        ipar: SQLUSMALLINT,
        pfSqlType: *mut SQLSMALLINT,
        pcbParamDef: *mut SQLULEN,
        pibScale: *mut SQLSMALLINT,
        pfNullable: *mut SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLExtendedFetch(
        hstmt: SQLHSTMT,
        fFetchType: SQLUSMALLINT,
        irow: SQLLEN,
        pcrow: *mut SQLULEN,
        rgfRowStatus: *mut SQLUSMALLINT,
    ) -> SQLRETURN;
    fn SQLForeignKeys(
        hstmt: SQLHSTMT,
        szPkCatalogName: *mut SQLCHAR,
        cbPkCatalogName: SQLSMALLINT,
        szPkSchemaName: *mut SQLCHAR,
        cbPkSchemaName: SQLSMALLINT,
        szPkTableName: *mut SQLCHAR,
        cbPkTableName: SQLSMALLINT,
        szFkCatalogName: *mut SQLCHAR,
        cbFkCatalogName: SQLSMALLINT,
        szFkSchemaName: *mut SQLCHAR,
        cbFkSchemaName: SQLSMALLINT,
        szFkTableName: *mut SQLCHAR,
        cbFkTableName: SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLMoreResults(hstmt: SQLHSTMT) -> SQLRETURN;
    fn SQLNumParams(hstmt: SQLHSTMT, pcpar: *mut SQLSMALLINT) -> SQLRETURN;
    fn SQLPrimaryKeys(
        hstmt: SQLHSTMT,
        szCatalogName: *mut SQLCHAR,
        cbCatalogName: SQLSMALLINT,
        szSchemaName: *mut SQLCHAR,
        cbSchemaName: SQLSMALLINT,
        szTableName: *mut SQLCHAR,
        cbTableName: SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLProcedureColumns(
        hstmt: SQLHSTMT,
        szCatalogName: *mut SQLCHAR,
        cbCatalogName: SQLSMALLINT,
        szSchemaName: *mut SQLCHAR,
        cbSchemaName: SQLSMALLINT,
        szProcName: *mut SQLCHAR,
        cbProcName: SQLSMALLINT,
        szColumnName: *mut SQLCHAR,
        cbColumnName: SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLProcedures(
        hstmt: SQLHSTMT,
        szCatalogName: *mut SQLCHAR,
        cbCatalogName: SQLSMALLINT,
        szSchemaName: *mut SQLCHAR,
        cbSchemaName: SQLSMALLINT,
        szProcName: *mut SQLCHAR,
        cbProcName: SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLTablePrivileges(
        hstmt: SQLHSTMT,
        szCatalogName: *mut SQLCHAR,
        cbCatalogName: SQLSMALLINT,
        szSchemaName: *mut SQLCHAR,
        cbSchemaName: SQLSMALLINT,
        szTableName: *mut SQLCHAR,
        cbTableName: SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLBindParameter(
        hstmt: SQLHSTMT,
        ipar: SQLUSMALLINT,
        fParamType: SQLSMALLINT,
        fCType: SQLSMALLINT,
        fSqlType: SQLSMALLINT,
        cbColDef: SQLULEN,
        ibScale: SQLSMALLINT,
        rgbValue: SQLPOINTER,
        cbValueMax: SQLLEN,
        pcbValue: *mut SQLLEN,
    ) -> SQLRETURN;
    fn php_odbc_connstr_is_quoted(str: *const ::core::ffi::c_char) -> bool;
    fn php_odbc_connstr_should_quote(str: *const ::core::ffi::c_char) -> bool;
    fn php_odbc_connstr_estimate_quote_length(
        in_str: *const ::core::ffi::c_char,
    ) -> size_t;
    fn php_odbc_connstr_quote(
        out_str: *mut ::core::ffi::c_char,
        in_str: *const ::core::ffi::c_char,
        out_str_size: size_t,
    ) -> size_t;
    fn open(
        __file: *const ::core::ffi::c_char,
        __oflag: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn zif_odbc_connection_string_is_quoted(
        execute_data: *mut zend_execute_data,
        return_value: *mut zval,
    );
    fn zif_odbc_connection_string_should_quote(
        execute_data: *mut zend_execute_data,
        return_value: *mut zval,
    );
    fn zif_odbc_connection_string_quote(
        execute_data: *mut zend_execute_data,
        return_value: *mut zval,
    );
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type ssize_t = isize;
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
pub type apply_func_t = Option<unsafe extern "C" fn(*mut zval) -> ::core::ffi::c_int>;
pub type apply_func_arg_t = Option<
    unsafe extern "C" fn(*mut zval, *mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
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
pub type zend_odbc_globals = _zend_odbc_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_odbc_globals {
    pub allow_persistent: bool,
    pub check_persistent: bool,
    pub max_persistent: zend_long,
    pub max_links: zend_long,
    pub num_persistent: zend_long,
    pub num_links: zend_long,
    pub defaultlrl: zend_long,
    pub defaultbinmode: zend_long,
    pub default_cursortype: zend_long,
    pub laststate: [::core::ffi::c_char; 6],
    pub lasterrormsg: [::core::ffi::c_char; 512],
    pub connections: HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct odbc_result {
    pub stmt: SQLHANDLE,
    pub values: *mut odbc_result_value,
    pub numcols: SQLSMALLINT,
    pub numparams: SQLSMALLINT,
    pub fetch_abs: ::core::ffi::c_int,
    pub longreadlen: zend_long,
    pub binmode: ::core::ffi::c_int,
    pub fetched: ::core::ffi::c_int,
    pub param_info: *mut odbc_param_info,
    pub conn_ptr: *mut odbc_connection,
    pub index: uint32_t,
    pub std: zend_object,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct odbc_connection {
    pub henv: SQLHANDLE,
    pub hdbc: SQLHANDLE,
    pub laststate: [::core::ffi::c_char; 6],
    pub lasterrormsg: [::core::ffi::c_char; 512],
    pub results: HashTable,
}
pub type SQLHANDLE = *mut ::core::ffi::c_void;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct odbc_param_info {
    pub sqltype: SQLSMALLINT,
    pub scale: SQLSMALLINT,
    pub nullable: SQLSMALLINT,
    pub precision: SQLULEN,
}
pub type SQLULEN = ::core::ffi::c_ulong;
pub type SQLSMALLINT = ::core::ffi::c_short;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct odbc_result_value {
    pub name: [::core::ffi::c_char; 256],
    pub value: *mut ::core::ffi::c_char,
    pub vallen: SQLLEN,
    pub value_max_len: SQLLEN,
    pub coltype: SQLLEN,
}
pub type SQLLEN = ::core::ffi::c_long;
pub type SQLRETURN = SQLSMALLINT;
pub type SQLUSMALLINT = ::core::ffi::c_ushort;
pub type SQLHSTMT = SQLHANDLE;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct odbc_link {
    pub connection: *mut odbc_connection,
    pub hash: *mut zend_string,
    pub persistent: bool,
    pub std: zend_object,
}
pub type SQLHENV = SQLHANDLE;
pub type SQLHDBC = SQLHANDLE;
pub type RETCODE = ::core::ffi::c_short;
pub type SQLPOINTER = *mut ::core::ffi::c_void;
pub type SQLCHAR = ::core::ffi::c_uchar;
pub type SQLINTEGER = ::core::ffi::c_int;
pub type SQLHWND = *mut ::core::ffi::c_void;
pub type UCHAR = ::core::ffi::c_uchar;
pub type SQLUINTEGER = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct odbc_params_t {
    pub vallen: SQLLEN,
    pub fp: ::core::ffi::c_int,
    pub zstr: *mut zend_string,
}
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
pub const _ZEND_TYPE_NULLABLE_BIT: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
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
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_INI_DISPLAY_ORIG: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_str_has_nul_byte(mut str: *const zend_string) -> bool {
    return (*str).len != strlen(&raw const (*str).val as *const ::core::ffi::c_char);
}
#[inline(always)]
unsafe extern "C" fn zend_try_array_init_size(
    mut zv: *mut zval,
    mut size: uint32_t,
) -> *mut zval {
    let mut arr: *mut zend_array = if 0 != 0 {
        if size <= HT_MIN_SIZE as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(size) as *mut zend_array
        }
    } else {
        _zend_new_array(size) as *mut zend_array
    };
    if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut ref_0: *mut zend_reference = (*zv).value.ref_0;
        if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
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
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest_str = (*arg).value.str_0 as *mut zend_string;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest_str = ::core::ptr::null_mut::<zend_string>();
        *dest_long = (*arg).value.lval;
    } else if php_zend_type_core::value_is_nonzero(allow_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest_str = ::core::ptr::null_mut::<zend_string>();
        *is_null = 1 as ::core::ffi::c_int != 0;
    } else {
        return zend_parse_arg_str_or_long_slow(arg, dest_str, dest_long, arg_num)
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
unsafe extern "C" fn zend_string_ftruncate(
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
        len.wrapping_add(1 as size_t),
    );
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_truncate(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_ftruncate(s, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_efree(mut s: *mut zend_string) {
    _efree(s as *mut ::core::ffi::c_void);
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_KEEP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_REMOVE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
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
unsafe extern "C" fn zend_strnieq(
    mut ptr1: *const ::core::ffi::c_char,
    mut ptr2: *const ::core::ffi::c_char,
    mut num: size_t,
) -> bool {
    let mut end: *const ::core::ffi::c_char = ptr1.offset(num as isize);
    while ptr1 < end {
        let fresh0 = ptr1;
        ptr1 = ptr1.offset(1);
        let fresh1 = ptr2;
        ptr2 = ptr2.offset(1);
        if zend_tolower_map[*fresh0 as ::core::ffi::c_uchar as usize]
            as ::core::ffi::c_int
            != zend_tolower_map[*fresh1 as ::core::ffi::c_uchar as usize]
                as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_memnistr(
    mut haystack: *const ::core::ffi::c_char,
    mut needle: *const ::core::ffi::c_char,
    mut needle_len: size_t,
    mut end: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    if (php_zend_type_core::value_is_zero(needle_len)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return haystack;
    }
    if (needle_len > end.offset_from(haystack) as ::core::ffi::c_long as size_t)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    let first_lower: ::core::ffi::c_char = zend_tolower_map[*needle
        as ::core::ffi::c_uchar as usize] as ::core::ffi::c_char;
    let first_upper: ::core::ffi::c_char = zend_toupper_map[*needle
        as ::core::ffi::c_uchar as usize] as ::core::ffi::c_char;
    let mut p_lower: *const ::core::ffi::c_char = memchr(
        haystack as *const ::core::ffi::c_void,
        first_lower as ::core::ffi::c_int,
        end.offset_from(haystack) as ::core::ffi::c_long as size_t,
    ) as *const ::core::ffi::c_char;
    let mut p_upper: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    if first_lower as ::core::ffi::c_int != first_upper as ::core::ffi::c_int {
        let mut upper_search_length: size_t = (if php_zend_type_core::value_is_one(needle_len)
            && php_zend_type_core::ptr_is_present(p_lower.is_null())
        {
            p_lower.offset_from(haystack) as ::core::ffi::c_long
        } else {
            end.offset_from(haystack) as ::core::ffi::c_long
        }) as size_t;
        p_upper = memchr(
            haystack as *const ::core::ffi::c_void,
            first_upper as ::core::ffi::c_int,
            upper_search_length,
        ) as *const ::core::ffi::c_char;
    }
    let mut p: *const ::core::ffi::c_char = if php_zend_type_core::ptr_is_absent(p_upper.is_null())
        || php_zend_type_core::ptr_is_present(p_lower.is_null()) && p_lower < p_upper
    {
        p_lower
    } else {
        p_upper
    };
    if php_zend_type_core::value_is_one(needle_len) {
        return p;
    }
    let needle_end_lower: ::core::ffi::c_char = zend_tolower_map[*needle
        .offset(needle_len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_uchar
        as usize] as ::core::ffi::c_char;
    let needle_end_upper: ::core::ffi::c_char = zend_toupper_map[*needle
        .offset(needle_len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_uchar
        as usize] as ::core::ffi::c_char;
    end = end.offset(-(needle_len as isize));
    while php_zend_type_core::ptr_is_present(p.is_null()) && p <= end {
        if needle_end_lower as ::core::ffi::c_int
            == *p.offset(needle_len.wrapping_sub(1 as size_t) as isize)
                as ::core::ffi::c_int
            || needle_end_upper as ::core::ffi::c_int
                == *p.offset(needle_len.wrapping_sub(1 as size_t) as isize)
                    as ::core::ffi::c_int
        {
            if zend_strnieq(
                needle.offset(1 as ::core::ffi::c_int as isize),
                p.offset(1 as ::core::ffi::c_int as isize),
                needle_len.wrapping_sub(2 as size_t),
            ) {
                return p;
            }
        }
        if p_lower == p {
            p_lower = memchr(
                p_lower.offset(1 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_void,
                first_lower as ::core::ffi::c_int,
                end.offset_from(p_lower) as ::core::ffi::c_long as size_t,
            ) as *const ::core::ffi::c_char;
        }
        if p_upper == p {
            p_upper = memchr(
                p_upper.offset(1 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_void,
                first_upper as ::core::ffi::c_int,
                end.offset_from(p_upper) as ::core::ffi::c_long as size_t,
            ) as *const ::core::ffi::c_char;
        }
        p = if php_zend_type_core::ptr_is_absent(p_upper.is_null()) || php_zend_type_core::ptr_is_present(p_lower.is_null()) && p_lower < p_upper {
            p_lower
        } else {
            p_upper
        };
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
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
pub const PHP_CONNECTION_TIMEOUT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_ATTRIBUTE_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_add_function_attribute(
    mut func: *mut zend_function,
    mut name: *mut zend_string,
    mut argc: uint32_t,
) -> *mut zend_attribute {
    let mut flags: uint32_t = (if (*func).common.type_0 as ::core::ffi::c_int
        != ZEND_USER_FUNCTION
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
#[inline(always)]
unsafe extern "C" fn zend_add_parameter_attribute(
    mut func: *mut zend_function,
    mut offset: uint32_t,
    mut name: *mut zend_string,
    mut argc: uint32_t,
) -> *mut zend_attribute {
    let mut flags: uint32_t = (if (*func).common.type_0 as ::core::ffi::c_int
        != ZEND_USER_FUNCTION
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
        offset.wrapping_add(1 as uint32_t),
        0 as uint32_t,
    );
}
static mut le_pconn: ::core::ffi::c_int = 0;
static mut odbc_connection_ce: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut odbc_result_ce: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut odbc_connection_object_handlers: zend_object_handlers = _zend_object_handlers {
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
static mut odbc_result_object_handlers: zend_object_handlers = _zend_object_handlers {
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
unsafe extern "C" fn odbc_insert_new_result(
    mut connection: *mut odbc_connection,
    mut result: *mut zval,
) {
    let mut res: *mut odbc_result = odbc_result_from_obj(
        (*result).value.obj as *mut zend_object,
    );
    (*res).index = (*connection).results.nNextFreeElement as uint32_t;
    zend_hash_index_add_new(
        &raw mut (*connection).results,
        (*res).index as zend_ulong,
        result as *mut zval,
    );
}
#[inline]
unsafe extern "C" fn odbc_link_from_obj(mut obj: *mut zend_object) -> *mut odbc_link {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(24 as ::core::ffi::c_ulong as isize)) as *mut odbc_link;
}
unsafe extern "C" fn _close_pconn_with_res(
    mut zv: *mut zval,
    mut p: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut le: *mut zend_resource = (*zv).value.res;
    if (*le).ptr == p {
        return ZEND_HASH_APPLY_REMOVE;
    }
    return ZEND_HASH_APPLY_KEEP;
}
unsafe extern "C" fn _close_pconn(mut zv: *mut zval) -> ::core::ffi::c_int {
    let mut le: *mut zend_resource = (*zv).value.res;
    if (*le).type_0 == le_pconn {
        return ZEND_HASH_APPLY_REMOVE
    } else {
        return ZEND_HASH_APPLY_KEEP
    };
}
unsafe extern "C" fn safe_odbc_disconnect(mut handle: *mut ::core::ffi::c_void) {
    let mut ret: ::core::ffi::c_int = SQLDisconnect(handle as SQLHDBC)
        as ::core::ffi::c_int;
    if ret == SQL_ERROR {
        SQLTransact(NULL_1, handle as SQLHDBC, SQL_ROLLBACK as SQLUSMALLINT);
        SQLDisconnect(handle as SQLHDBC);
    }
}
unsafe extern "C" fn free_connection(
    mut conn: *mut odbc_connection,
    mut persistent: bool,
) {
    if core_globals.connection_status as ::core::ffi::c_int & PHP_CONNECTION_TIMEOUT == 0
    {
        safe_odbc_disconnect((*conn).hdbc as *mut ::core::ffi::c_void);
        SQLFreeConnect((*conn).hdbc as SQLHDBC);
        SQLFreeEnv((*conn).henv as SQLHENV);
    }
    (*conn).hdbc = NULL_1 as SQLHANDLE;
    (*conn).henv = NULL_1 as SQLHANDLE;
    zend_hash_destroy(&raw mut (*conn).results);
    if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        free(conn as *mut ::core::ffi::c_void);
    } else {
        _efree(conn as *mut ::core::ffi::c_void);
    };
    odbc_globals.num_links -= 1;
    if persistent {
        odbc_globals.num_persistent -= 1;
    }
}
unsafe extern "C" fn odbc_link_free(mut link: *mut odbc_link) {
    close_results_with_connection((*link).connection);
    if !(*link).persistent {
        free_connection((*link).connection, (*link).persistent);
    }
    (*link).connection = ::core::ptr::null_mut::<odbc_connection>();
    if php_zend_type_core::ptr_is_present((*link).hash.is_null()) {
        zend_hash_del(
            &raw mut odbc_globals.connections,
            (*link).hash as *mut zend_string,
        );
        zend_string_release_ex((*link).hash as *mut zend_string, (*link).persistent);
        (*link).hash = ::core::ptr::null_mut::<zend_string>();
    }
}
unsafe extern "C" fn odbc_connection_create_object(
    mut class_type: *mut zend_class_entry,
) -> *mut zend_object {
    let mut intern: *mut odbc_link = zend_object_alloc(
        ::core::mem::size_of::<odbc_link>() as size_t,
        class_type,
    ) as *mut odbc_link;
    zend_object_std_init(&raw mut (*intern).std, class_type);
    object_properties_init(&raw mut (*intern).std, class_type);
    return &raw mut (*intern).std;
}
unsafe extern "C" fn odbc_connection_get_constructor(
    mut object: *mut zend_object,
) -> *mut zend_function {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Cannot directly construct Odbc\\Connection, use odbc_connect() or odbc_pconnect() instead\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    return ::core::ptr::null_mut::<zend_function>();
}
unsafe extern "C" fn odbc_connection_cast_object(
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
unsafe extern "C" fn odbc_connection_free_obj(mut obj: *mut zend_object) {
    let mut link: *mut odbc_link = odbc_link_from_obj(obj);
    if php_zend_type_core::ptr_is_present((*link).connection.is_null()) {
        odbc_link_free(link);
    }
    zend_object_std_dtor(&raw mut (*link).std);
}
#[inline]
unsafe extern "C" fn odbc_result_from_obj(
    mut obj: *mut zend_object,
) -> *mut odbc_result {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(64 as ::core::ffi::c_ulong as isize)) as *mut odbc_result;
}
unsafe extern "C" fn odbc_result_create_object(
    mut class_type: *mut zend_class_entry,
) -> *mut zend_object {
    let mut intern: *mut odbc_result = zend_object_alloc(
        ::core::mem::size_of::<odbc_result>() as size_t,
        class_type,
    ) as *mut odbc_result;
    zend_object_std_init(&raw mut (*intern).std, class_type);
    object_properties_init(&raw mut (*intern).std, class_type);
    return &raw mut (*intern).std;
}
unsafe extern "C" fn odbc_result_get_constructor(
    mut object: *mut zend_object,
) -> *mut zend_function {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Cannot directly construct Odbc\\Result, use an appropriate odbc_* function instead\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    return ::core::ptr::null_mut::<zend_function>();
}
unsafe extern "C" fn odbc_result_cast_object(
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
unsafe extern "C" fn odbc_result_free(mut res: *mut odbc_result) {
    if php_zend_type_core::ptr_is_present((*res).values.is_null()) {
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while i < (*res).numcols as ::core::ffi::c_int {
            if !(*(*res).values.offset(i as isize)).value.is_null() {
                _efree(
                    (*(*res).values.offset(i as isize)).value as *mut ::core::ffi::c_void,
                );
            }
            i += 1;
        }
        _efree((*res).values as *mut ::core::ffi::c_void);
        (*res).values = ::core::ptr::null_mut::<odbc_result_value>();
        (*res).numcols = 0 as SQLSMALLINT;
    }
    if php_zend_type_core::ptr_is_present((*res).stmt.is_null())
        && core_globals.connection_status as ::core::ffi::c_int & PHP_CONNECTION_TIMEOUT == 0
    {
        SQLFreeStmt((*res).stmt as SQLHSTMT, SQL_DROP as SQLUSMALLINT);
        (*res).stmt = NULL_1 as SQLHANDLE;
    }
    if php_zend_type_core::ptr_is_present((*res).param_info.is_null()) {
        _efree((*res).param_info as *mut ::core::ffi::c_void);
        (*res).param_info = ::core::ptr::null_mut::<odbc_param_info>();
    }
    let mut results: *mut HashTable = &raw mut (*(*res).conn_ptr).results;
    (*res).conn_ptr = ::core::ptr::null_mut::<odbc_connection>();
    let mut status: zend_result = zend_hash_index_del(
        results,
        (*res).index as zend_ulong,
    );
}
unsafe extern "C" fn odbc_result_free_obj(mut obj: *mut zend_object) {
    let mut result: *mut odbc_result = odbc_result_from_obj(obj);
    if php_zend_type_core::ptr_is_present((*result).conn_ptr.is_null()) {
        odbc_result_free(result);
    }
    zend_object_std_dtor(&raw mut (*result).std);
}
#[no_mangle]
pub static mut odbc_globals: zend_odbc_globals = _zend_odbc_globals {
    allow_persistent: false,
    check_persistent: false,
    max_persistent: 0,
    max_links: 0,
    num_persistent: 0,
    num_links: 0,
    defaultlrl: 0,
    defaultbinmode: 0,
    default_cursortype: 0,
    laststate: [0; 6],
    lasterrormsg: [0; 512],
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
};
#[no_mangle]
pub static mut odbc_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: ::core::ptr::null::<_zend_module_dep>(),
        name: b"odbc\0" as *const u8 as *const ::core::ffi::c_char,
        functions: &raw const ext_functions as *const _zend_function_entry,
        module_startup_func: Some(
            zm_startup_odbc
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        module_shutdown_func: Some(
            zm_shutdown_odbc
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        request_startup_func: Some(
            zm_activate_odbc
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        request_shutdown_func: Some(
            zm_deactivate_odbc
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        info_func: Some(
            zm_info_odbc as unsafe extern "C" fn(*mut zend_module_entry) -> (),
        ),
        version: PHP_ODBC_VERSION.as_ptr(),
        globals_size: ::core::mem::size_of::<zend_odbc_globals>() as size_t,
        globals_ptr: &raw const odbc_globals as *mut zend_odbc_globals
            as *mut ::core::ffi::c_void,
        globals_ctor: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_odbc_globals) -> ()>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        >(
            Some(
                zm_globals_ctor_odbc
                    as unsafe extern "C" fn(*mut zend_odbc_globals) -> (),
            ),
        ),
        globals_dtor: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_odbc_globals) -> ()>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        >(
            Some(
                zm_globals_dtor_odbc
                    as unsafe extern "C" fn(*mut zend_odbc_globals) -> (),
            ),
        ),
        post_deactivate_func: None,
        module_started: 0 as ::core::ffi::c_int,
        type_0: 0 as ::core::ffi::c_uchar,
        handle: NULL_1,
        module_number: 0 as ::core::ffi::c_int,
        build_id: b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
unsafe extern "C" fn close_results_with_connection(mut conn: *mut odbc_connection) {
    let mut p: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut __ht: *const HashTable = &raw mut (*conn).results;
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
            p = _z;
            let mut result: *mut odbc_result = odbc_result_from_obj(
                (*p).value.obj as *mut zend_object,
            );
            if php_zend_type_core::ptr_is_present((*result).conn_ptr.is_null()) {
                odbc_result_free(result);
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    zend_hash_clean(&raw mut (*conn).results);
}
unsafe extern "C" fn _close_odbc_pconn(mut rsrc: *mut zend_resource) {
    let mut conn: *mut odbc_connection = (*rsrc).ptr as *mut odbc_connection;
    close_results_with_connection(conn);
    free_connection(conn, true_0 != 0);
    (*rsrc).ptr = NULL_1;
}
unsafe extern "C" fn display_link_nums(
    mut ini_entry: *mut zend_ini_entry,
    mut type_0: ::core::ffi::c_int,
) {
    let mut value: *const zend_string = ::core::ptr::null::<zend_string>();
    if type_0 == PHP_INI_DISPLAY_ORIG && php_zend_type_core::value_is_nonzero((*ini_entry).modified as ::core::ffi::c_int)
    {
        value = (*ini_entry).orig_value;
    } else if php_zend_type_core::ptr_is_present((*ini_entry).value.is_null()) {
        value = (*ini_entry).value;
    } else {
        value = ::core::ptr::null::<zend_string>();
    }
    if php_zend_type_core::ptr_is_present(value.is_null()) {
        if atoi(&raw const (*value).val as *const ::core::ffi::c_char)
            == -(1 as ::core::ffi::c_int)
        {
            let mut __str: *const ::core::ffi::c_char = b"Unlimited\0" as *const u8
                as *const ::core::ffi::c_char;
            php_output_write(__str, strlen(__str));
        } else {
            php_output_write(
                &raw const (*value).val as *const ::core::ffi::c_char,
                (*value).len,
            );
        }
    }
}
unsafe extern "C" fn display_binmode(
    mut ini_entry: *mut zend_ini_entry,
    mut type_0: ::core::ffi::c_int,
) {
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if type_0 == PHP_INI_DISPLAY_ORIG && php_zend_type_core::value_is_nonzero((*ini_entry).modified as ::core::ffi::c_int)
    {
        value = &raw mut (*(*ini_entry).orig_value).val as *mut ::core::ffi::c_char;
    } else if php_zend_type_core::ptr_is_present((*ini_entry).value.is_null()) {
        value = &raw mut (*(*ini_entry).value).val as *mut ::core::ffi::c_char;
    } else {
        value = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present(value.is_null()) {
        match atoi(value) {
            0 => {
                let mut __str: *const ::core::ffi::c_char = b"passthru\0" as *const u8
                    as *const ::core::ffi::c_char;
                php_output_write(__str, strlen(__str));
            }
            1 => {
                let mut __str_0: *const ::core::ffi::c_char = b"return as is\0"
                    as *const u8 as *const ::core::ffi::c_char;
                php_output_write(__str_0, strlen(__str_0));
            }
            2 => {
                let mut __str_1: *const ::core::ffi::c_char = b"return as char\0"
                    as *const u8 as *const ::core::ffi::c_char;
                php_output_write(__str_1, strlen(__str_1));
            }
            _ => {}
        }
    }
}
unsafe extern "C" fn display_lrl(
    mut ini_entry: *mut zend_ini_entry,
    mut type_0: ::core::ffi::c_int,
) {
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if type_0 == PHP_INI_DISPLAY_ORIG && php_zend_type_core::value_is_nonzero((*ini_entry).modified as ::core::ffi::c_int)
    {
        value = &raw mut (*(*ini_entry).orig_value).val as *mut ::core::ffi::c_char;
    } else if php_zend_type_core::ptr_is_present((*ini_entry).value.is_null()) {
        value = &raw mut (*(*ini_entry).value).val as *mut ::core::ffi::c_char;
    } else {
        value = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present(value.is_null()) {
        if atoi(value) <= 0 as ::core::ffi::c_int {
            let mut __str: *const ::core::ffi::c_char = b"Passthru\0" as *const u8
                as *const ::core::ffi::c_char;
            php_output_write(__str, strlen(__str));
        } else {
            php_printf(
                b"return up to %s bytes\0" as *const u8 as *const ::core::ffi::c_char,
                value,
            );
        }
    }
}
unsafe extern "C" fn display_cursortype(
    mut ini_entry: *mut zend_ini_entry,
    mut type_0: ::core::ffi::c_int,
) {
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if type_0 == PHP_INI_DISPLAY_ORIG && php_zend_type_core::value_is_nonzero((*ini_entry).modified as ::core::ffi::c_int)
    {
        value = &raw mut (*(*ini_entry).orig_value).val as *mut ::core::ffi::c_char;
    } else if php_zend_type_core::ptr_is_present((*ini_entry).value.is_null()) {
        value = &raw mut (*(*ini_entry).value).val as *mut ::core::ffi::c_char;
    } else {
        value = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present(value.is_null()) {
        match atoi(value) {
            0 => {
                let mut __str: *const ::core::ffi::c_char = b"Forward Only cursor\0"
                    as *const u8 as *const ::core::ffi::c_char;
                php_output_write(__str, strlen(__str));
            }
            3 => {
                let mut __str_0: *const ::core::ffi::c_char = b"Static cursor\0"
                    as *const u8 as *const ::core::ffi::c_char;
                php_output_write(__str_0, strlen(__str_0));
            }
            1 => {
                let mut __str_1: *const ::core::ffi::c_char = b"Keyset driven cursor\0"
                    as *const u8 as *const ::core::ffi::c_char;
                php_output_write(__str_1, strlen(__str_1));
            }
            2 => {
                let mut __str_2: *const ::core::ffi::c_char = b"Dynamic cursor\0"
                    as *const u8 as *const ::core::ffi::c_char;
                php_output_write(__str_2, strlen(__str_2));
            }
            _ => {
                php_printf(
                    b"Unknown cursor model %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    value,
                );
            }
        }
    }
}
pub static mut ini_entries: [zend_ini_entry_def; 8] = [_zend_ini_entry_def {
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
}; 8];
pub unsafe extern "C" fn zm_globals_ctor_odbc(mut odbc_globals_0: *mut zend_odbc_globals) {
    (*odbc_globals_0).num_persistent = 0 as zend_long;
    _zend_hash_init(
        &raw mut (*odbc_globals_0).connections,
        0 as uint32_t,
        None,
        1 as ::core::ffi::c_int != 0,
    );
}
unsafe extern "C" fn zm_globals_dtor_odbc(mut odbc_globals_0: *mut zend_odbc_globals) {
    zend_hash_destroy(&raw mut (*odbc_globals_0).connections);
}
#[no_mangle]
pub unsafe extern "C" fn zm_startup_odbc(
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
        zm_globals_ctor_odbc(&raw mut odbc_globals);
        zend_register_ini_entries_ex(
            &raw const ini_entries as *const zend_ini_entry_def,
            module_number,
            type_0,
        );
    }
    // Round 536: REGISTER_INI_ENTRIES stripped from the
    // per-request MINIT; the odbc ini table (7 entries)
    // registers Once in the harness INI_INIT, like the other
    // extensions.
    le_pconn = zend_register_list_destructors_ex(
        None,
        Some(_close_odbc_pconn as unsafe extern "C" fn(*mut zend_resource) -> ()),
        b"odbc link persistent\0" as *const u8 as *const ::core::ffi::c_char,
        module_number,
    );
    odbc_module_entry.type_0 = type_0 as ::core::ffi::c_uchar;
    register_odbc_symbols(module_number);
    odbc_connection_ce = register_class_Odbc_Connection();
    (*odbc_connection_ce).c2rust_unnamed_0.create_object = Some(
        odbc_connection_create_object
            as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    ) as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*odbc_connection_ce).default_object_handlers = &raw mut odbc_connection_object_handlers;
    memcpy(
        &raw mut odbc_connection_object_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    odbc_connection_object_handlers.offset = 24 as ::core::ffi::c_ulong
        as ::core::ffi::c_int;
    odbc_connection_object_handlers.free_obj = Some(
        odbc_connection_free_obj as unsafe extern "C" fn(*mut zend_object) -> (),
    ) as zend_object_free_obj_t;
    odbc_connection_object_handlers.get_constructor = Some(
        odbc_connection_get_constructor
            as unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
    ) as zend_object_get_constructor_t;
    odbc_connection_object_handlers.clone_obj = None;
    odbc_connection_object_handlers.cast_object = Some(
        odbc_connection_cast_object
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zval,
                ::core::ffi::c_int,
            ) -> zend_result,
    ) as zend_object_cast_t;
    odbc_connection_object_handlers.compare = Some(
        zend_objects_not_comparable
            as unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
    ) as zend_object_compare_t;
    odbc_result_ce = register_class_Odbc_Result();
    (*odbc_result_ce).c2rust_unnamed_0.create_object = Some(
        odbc_result_create_object
            as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    ) as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*odbc_result_ce).default_object_handlers = &raw mut odbc_result_object_handlers;
    memcpy(
        &raw mut odbc_result_object_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    odbc_result_object_handlers.offset = 64 as ::core::ffi::c_ulong
        as ::core::ffi::c_int;
    odbc_result_object_handlers.free_obj = Some(
        odbc_result_free_obj as unsafe extern "C" fn(*mut zend_object) -> (),
    ) as zend_object_free_obj_t;
    odbc_result_object_handlers.get_constructor = Some(
        odbc_result_get_constructor
            as unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
    ) as zend_object_get_constructor_t;
    odbc_result_object_handlers.clone_obj = None;
    odbc_result_object_handlers.cast_object = Some(
        odbc_result_cast_object
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zval,
                ::core::ffi::c_int,
            ) -> zend_result,
    ) as zend_object_cast_t;
    odbc_result_object_handlers.compare = Some(
        zend_objects_not_comparable
            as unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
    ) as zend_object_compare_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_activate_odbc(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    odbc_globals.num_links = odbc_globals.num_persistent;
    memset(
        &raw mut odbc_globals.laststate as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_void,
        '\0' as i32,
        6 as size_t,
    );
    memset(
        &raw mut odbc_globals.lasterrormsg as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_void,
        '\0' as i32,
        SQL_MAX_MESSAGE_LENGTH as size_t,
    );
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_deactivate_odbc(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_shutdown_odbc(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    zend_unregister_ini_entries_ex(module_number, type_0);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_info_odbc(mut zend_module: *mut zend_module_entry) {
    let mut buf: [::core::ffi::c_char; 32] = [0; 32];
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"ODBC Support\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ap_php_snprintf(
        &raw mut buf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
        b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
        odbc_globals.num_persistent,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Active Persistent Links\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut buf as *mut ::core::ffi::c_char,
    );
    ap_php_snprintf(
        &raw mut buf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
        b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
        odbc_globals.num_links,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Active Links\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut buf as *mut ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"ODBC library\0" as *const u8 as *const ::core::ffi::c_char,
        PHP_ODBC_TYPE.as_ptr(),
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"ODBC_CFLAGS\0" as *const u8 as *const ::core::ffi::c_char,
        PHP_ODBC_CFLAGS.as_ptr(),
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"ODBC_LFLAGS\0" as *const u8 as *const ::core::ffi::c_char,
        PHP_ODBC_LFLAGS.as_ptr(),
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"ODBC_LIBS\0" as *const u8 as *const ::core::ffi::c_char,
        PHP_ODBC_LIBS.as_ptr(),
    );
    php_info_print_table_end();
    display_ini_entries(zend_module);
}
#[no_mangle]
pub unsafe extern "C" fn odbc_sql_error(
    mut conn_resource: *mut odbc_connection,
    mut stmt: SQLHANDLE,
    mut func: *mut ::core::ffi::c_char,
) {
    let mut error: SQLINTEGER = 0;
    let mut errormsgsize: SQLSMALLINT = 0;
    let mut rc: RETCODE = 0;
    let mut henv: SQLHANDLE = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut conn: SQLHANDLE = ::core::ptr::null_mut::<::core::ffi::c_void>();
    if php_zend_type_core::ptr_is_present(conn_resource.is_null()) {
        henv = (*conn_resource).henv;
        conn = (*conn_resource).hdbc;
    } else {
        henv = ::core::ptr::null_mut::<::core::ffi::c_void>();
        conn = ::core::ptr::null_mut::<::core::ffi::c_void>();
    }
    rc = SQLError(
        henv as SQLHENV,
        conn as SQLHDBC,
        stmt as SQLHSTMT,
        &raw mut odbc_globals.laststate as *mut ::core::ffi::c_char as *mut SQLCHAR,
        &raw mut error,
        &raw mut odbc_globals.lasterrormsg as *mut ::core::ffi::c_char as *mut SQLCHAR,
        (::core::mem::size_of::<[::core::ffi::c_char; 512]>() as usize)
            .wrapping_sub(1 as usize) as SQLSMALLINT,
        &raw mut errormsgsize,
    ) as RETCODE;
    if rc as ::core::ffi::c_int != SQL_SUCCESS
        && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
    {
        ap_php_snprintf(
            &raw mut odbc_globals.laststate as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
            b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ap_php_snprintf(
            &raw mut odbc_globals.lasterrormsg as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
            b"Failed to fetch error message\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present(conn_resource.is_null()) {
        memcpy(
            &raw mut (*conn_resource).laststate as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
            &raw mut odbc_globals.laststate as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
        );
        memcpy(
            &raw mut (*conn_resource).lasterrormsg as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
            &raw mut odbc_globals.lasterrormsg as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
        );
    }
    if php_zend_type_core::ptr_is_present(func.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SQL error: %s, SQL state %s in %s\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut odbc_globals.lasterrormsg as *mut ::core::ffi::c_char,
            &raw mut odbc_globals.laststate as *mut ::core::ffi::c_char,
            func,
        );
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SQL error: %s, SQL state %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut odbc_globals.lasterrormsg as *mut ::core::ffi::c_char,
            &raw mut odbc_globals.laststate as *mut ::core::ffi::c_char,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_odbc_fetch_attribs(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut mode: ::core::ffi::c_int,
) {
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut pv_res: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut flag: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ol\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_res,
        odbc_result_ce,
        &raw mut flag,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    result = odbc_result_from_obj((*pv_res).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*result).conn_ptr.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_nonzero(mode) {
        (*result).longreadlen = flag;
    } else {
        (*result).binmode = flag as ::core::ffi::c_int;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn odbc_bindcols(mut result: *mut odbc_result) {
    let mut rc: RETCODE = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut colnamelen: SQLSMALLINT = 0;
    let mut displaysize: SQLLEN = 0;
    let mut colfieldid: SQLUSMALLINT = 0;
    (*result).values = _safe_emalloc(
        ::core::mem::size_of::<odbc_result_value>() as size_t,
        (*result).numcols as size_t,
        0 as size_t,
    ) as *mut odbc_result_value;
    (*result).longreadlen = odbc_globals.defaultlrl;
    (*result).binmode = odbc_globals.defaultbinmode as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < (*result).numcols as ::core::ffi::c_int {
        let mut char_extra_alloc: bool = false_0 != 0;
        (*(*result).values.offset(i as isize)).value_max_len = 0 as SQLLEN;
        colfieldid = SQL_COLUMN_DISPLAY_SIZE as SQLUSMALLINT;
        (*(*result).values.offset(i as isize)).name[0 as ::core::ffi::c_int as usize] = '\0'
            as i32 as ::core::ffi::c_char;
        rc = SQLColAttribute(
            (*result).stmt as SQLHSTMT,
            (i + 1 as ::core::ffi::c_int) as SQLUSMALLINT,
            SQL_DESC_NAME as SQLUSMALLINT,
            &raw mut (*(*result).values.offset(i as isize)).name
                as *mut ::core::ffi::c_char as SQLPOINTER,
            ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as SQLSMALLINT,
            &raw mut colnamelen,
            ::core::ptr::null_mut::<SQLLEN>(),
        ) as RETCODE;
        (*(*result).values.offset(i as isize)).coltype = 0 as SQLLEN;
        rc = SQLColAttribute(
            (*result).stmt as SQLHSTMT,
            (i + 1 as ::core::ffi::c_int) as SQLUSMALLINT,
            SQL_COLUMN_TYPE as SQLUSMALLINT,
            NULL_1,
            0 as SQLSMALLINT,
            ::core::ptr::null_mut::<SQLSMALLINT>(),
            &raw mut (*(*result).values.offset(i as isize)).coltype,
        ) as RETCODE;
        let mut current_block_43: u64;
        match (*(*result).values.offset(i as isize)).coltype {
            -2 | -3 | -4 | -1 | -10 => {
                let ref mut fresh3 = (*(*result).values.offset(i as isize)).value;
                *fresh3 = ::core::ptr::null_mut::<::core::ffi::c_char>();
                current_block_43 = 2480299350034459858;
            }
            1 | 12 | -8 | -9 => {
                colfieldid = SQL_DESC_OCTET_LENGTH as SQLUSMALLINT;
                current_block_43 = 15188716116351448871;
            }
            _ => {
                current_block_43 = 15188716116351448871;
            }
        }
        match current_block_43 {
            15188716116351448871 => {
                rc = SQLColAttribute(
                    (*result).stmt as SQLHSTMT,
                    (i + 1 as ::core::ffi::c_int) as SQLUSMALLINT,
                    colfieldid,
                    NULL_1,
                    0 as SQLSMALLINT,
                    ::core::ptr::null_mut::<SQLSMALLINT>(),
                    &raw mut displaysize,
                ) as RETCODE;
                if rc as ::core::ffi::c_int != SQL_SUCCESS {
                    displaysize = 0 as SQLLEN;
                }
                if rc as ::core::ffi::c_int != SQL_SUCCESS
                    && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
                    && colfieldid as ::core::ffi::c_int == SQL_DESC_OCTET_LENGTH
                {
                    let mut err: SQLINTEGER = 0;
                    let mut errtxt: [SQLCHAR; 128] = [0; 128];
                    let mut state: [SQLCHAR; 6] = [0; 6];
                    memset(
                        &raw mut errtxt as *mut SQLCHAR as *mut ::core::ffi::c_void,
                        '\0' as i32,
                        128 as size_t,
                    );
                    memset(
                        &raw mut state as *mut SQLCHAR as *mut ::core::ffi::c_void,
                        '\0' as i32,
                        6 as size_t,
                    );
                    if SQL_SUCCESS
                        == SQLGetDiagRec(
                            SQL_HANDLE_STMT as SQLSMALLINT,
                            (*result).stmt,
                            1 as SQLSMALLINT,
                            &raw mut state as *mut SQLCHAR,
                            &raw mut err,
                            &raw mut errtxt as *mut SQLCHAR,
                            128 as SQLSMALLINT,
                            ::core::ptr::null_mut::<SQLSMALLINT>(),
                        ) as ::core::ffi::c_int
                    {
                        errtxt[127 as ::core::ffi::c_int as usize] = '\0' as i32
                            as SQLCHAR;
                        state[5 as ::core::ffi::c_int as usize] = '\0' as i32 as SQLCHAR;
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"SQLColAttribute can't handle SQL_DESC_OCTET_LENGTH: [%s] %s\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut state as *mut SQLCHAR,
                            &raw mut errtxt as *mut SQLCHAR,
                        );
                    }
                    char_extra_alloc = true_0 != 0;
                    rc = SQLColAttributes(
                        (*result).stmt as SQLHSTMT,
                        (i + 1 as ::core::ffi::c_int) as SQLUSMALLINT,
                        SQL_COLUMN_DISPLAY_SIZE as SQLUSMALLINT,
                        NULL_1,
                        0 as SQLSMALLINT,
                        ::core::ptr::null_mut::<SQLSMALLINT>(),
                        &raw mut displaysize,
                    ) as RETCODE;
                    if rc as ::core::ffi::c_int != SQL_SUCCESS {
                        displaysize = 0 as SQLLEN;
                    }
                }
                if (*(*result).values.offset(i as isize)).coltype
                    == SQL_WVARCHAR as SQLLEN && php_zend_type_core::value_is_zero(displaysize)
                {
                    (*(*result).values.offset(i as isize)).coltype = SQL_WLONGVARCHAR
                        as SQLLEN;
                    let ref mut fresh4 = (*(*result).values.offset(i as isize)).value;
                    *fresh4 = ::core::ptr::null_mut::<::core::ffi::c_char>();
                } else if SQL_VARCHAR as SQLLEN
                    == (*(*result).values.offset(i as isize)).coltype
                    && php_zend_type_core::value_is_zero(displaysize)
                {
                    (*(*result).values.offset(i as isize)).coltype = SQL_LONGVARCHAR
                        as SQLLEN;
                    let ref mut fresh5 = (*(*result).values.offset(i as isize)).value;
                    *fresh5 = ::core::ptr::null_mut::<::core::ffi::c_char>();
                } else {
                    if (*(*result).values.offset(i as isize)).coltype
                        == SQL_TIMESTAMP as SQLLEN
                    {
                        displaysize += 3 as SQLLEN;
                    }
                    if char_extra_alloc {
                        displaysize *= 4 as SQLLEN;
                    }
                    let ref mut fresh6 = (*(*result).values.offset(i as isize)).value;
                    *fresh6 = (if 0 != 0 {
                        if displaysize + 1 as SQLLEN <= 8 as SQLLEN {
                            _emalloc_8()
                        } else if displaysize + 1 as SQLLEN <= 16 as SQLLEN {
                            _emalloc_16()
                        } else if displaysize + 1 as SQLLEN <= 24 as SQLLEN {
                            _emalloc_24()
                        } else if displaysize + 1 as SQLLEN <= 32 as SQLLEN {
                            _emalloc_32()
                        } else if displaysize + 1 as SQLLEN <= 40 as SQLLEN {
                            _emalloc_40()
                        } else if displaysize + 1 as SQLLEN <= 48 as SQLLEN {
                            _emalloc_48()
                        } else if displaysize + 1 as SQLLEN <= 56 as SQLLEN {
                            _emalloc_56()
                        } else if displaysize + 1 as SQLLEN <= 64 as SQLLEN {
                            _emalloc_64()
                        } else if displaysize + 1 as SQLLEN <= 80 as SQLLEN {
                            _emalloc_80()
                        } else if displaysize + 1 as SQLLEN <= 96 as SQLLEN {
                            _emalloc_96()
                        } else if displaysize + 1 as SQLLEN <= 112 as SQLLEN {
                            _emalloc_112()
                        } else if displaysize + 1 as SQLLEN <= 128 as SQLLEN {
                            _emalloc_128()
                        } else if displaysize + 1 as SQLLEN <= 160 as SQLLEN {
                            _emalloc_160()
                        } else if displaysize + 1 as SQLLEN <= 192 as SQLLEN {
                            _emalloc_192()
                        } else if displaysize + 1 as SQLLEN <= 224 as SQLLEN {
                            _emalloc_224()
                        } else if displaysize + 1 as SQLLEN <= 256 as SQLLEN {
                            _emalloc_256()
                        } else if displaysize + 1 as SQLLEN <= 320 as SQLLEN {
                            _emalloc_320()
                        } else if displaysize + 1 as SQLLEN <= 384 as SQLLEN {
                            _emalloc_384()
                        } else if displaysize + 1 as SQLLEN <= 448 as SQLLEN {
                            _emalloc_448()
                        } else if displaysize + 1 as SQLLEN <= 512 as SQLLEN {
                            _emalloc_512()
                        } else if displaysize + 1 as SQLLEN <= 640 as SQLLEN {
                            _emalloc_640()
                        } else if displaysize + 1 as SQLLEN <= 768 as SQLLEN {
                            _emalloc_768()
                        } else if displaysize + 1 as SQLLEN <= 896 as SQLLEN {
                            _emalloc_896()
                        } else if displaysize + 1 as SQLLEN <= 1024 as SQLLEN {
                            _emalloc_1024()
                        } else if displaysize + 1 as SQLLEN <= 1280 as SQLLEN {
                            _emalloc_1280()
                        } else if displaysize + 1 as SQLLEN <= 1536 as SQLLEN {
                            _emalloc_1536()
                        } else if displaysize + 1 as SQLLEN <= 1792 as SQLLEN {
                            _emalloc_1792()
                        } else if displaysize + 1 as SQLLEN <= 2048 as SQLLEN {
                            _emalloc_2048()
                        } else if displaysize + 1 as SQLLEN <= 2560 as SQLLEN {
                            _emalloc_2560()
                        } else if displaysize + 1 as SQLLEN <= 3072 as SQLLEN {
                            _emalloc_3072()
                        } else if (displaysize + 1 as SQLLEN) as size_t
                            <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large((displaysize + 1 as SQLLEN) as size_t)
                        } else {
                            _emalloc_huge((displaysize + 1 as SQLLEN) as size_t)
                        }
                    } else {
                        _emalloc((displaysize + 1 as SQLLEN) as size_t)
                    }) as *mut ::core::ffi::c_char;
                    (*(*result).values.offset(i as isize)).value_max_len = displaysize;
                    rc = SQLBindCol(
                        (*result).stmt as SQLHSTMT,
                        (i + 1 as ::core::ffi::c_int) as SQLUSMALLINT,
                        SQL_C_CHAR as SQLSMALLINT,
                        (*(*result).values.offset(i as isize)).value as SQLPOINTER,
                        displaysize + 1 as SQLLEN,
                        &raw mut (*(*result).values.offset(i as isize)).vallen,
                    ) as RETCODE;
                }
            }
            _ => {}
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn odbc_transact(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut type_0: ::core::ffi::c_int,
) {
    let mut rc: RETCODE = 0;
    let mut pv_conn: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_conn,
        odbc_connection_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut conn: *mut odbc_connection = (*odbc_link_from_obj(
        (*pv_conn).value.obj as *mut zend_object,
    ))
        .connection;
    if php_zend_type_core::ptr_is_absent(conn.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    rc = SQLTransact(
        (*conn).henv as SQLHENV,
        (*conn).hdbc as SQLHDBC,
        (if php_zend_type_core::value_is_nonzero(type_0) { SQL_COMMIT } else { SQL_ROLLBACK }) as SQLUSMALLINT,
    ) as RETCODE;
    if rc as ::core::ffi::c_int != SQL_SUCCESS
        && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
    {
        odbc_sql_error(
            conn,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLTransact\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn odbc_colattribute_failed(
    mut result: *mut odbc_result,
    mut pv_num: zend_long,
) {
    let mut diag_error: SQLINTEGER = 0;
    let mut diag_state: [SQLCHAR; 6] = [0; 6];
    let mut diag_text: [SQLCHAR; 128] = [0; 128];
    memset(
        &raw mut diag_state as *mut SQLCHAR as *mut ::core::ffi::c_void,
        '\0' as i32,
        ::core::mem::size_of::<[SQLCHAR; 6]>() as size_t,
    );
    memset(
        &raw mut diag_text as *mut SQLCHAR as *mut ::core::ffi::c_void,
        '\0' as i32,
        ::core::mem::size_of::<[SQLCHAR; 128]>() as size_t,
    );
    if SQL_SUCCESS
        == SQLGetDiagRec(
            SQL_HANDLE_STMT as SQLSMALLINT,
            (*result).stmt,
            1 as SQLSMALLINT,
            &raw mut diag_state as *mut SQLCHAR,
            &raw mut diag_error,
            &raw mut diag_text as *mut SQLCHAR,
            ::core::mem::size_of::<[SQLCHAR; 128]>() as SQLSMALLINT,
            ::core::ptr::null_mut::<SQLSMALLINT>(),
        ) as ::core::ffi::c_int
    {
        diag_state[(::core::mem::size_of::<[SQLCHAR; 6]>() as usize)
            .wrapping_sub(1 as usize) as usize] = '\0' as i32 as SQLCHAR;
        diag_text[(::core::mem::size_of::<[SQLCHAR; 128]>() as usize)
            .wrapping_sub(1 as usize) as usize] = '\0' as i32 as SQLCHAR;
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SQLColAttribute failed for field #%d: [%s] %s\0" as *const u8
                as *const ::core::ffi::c_char,
            pv_num as ::core::ffi::c_int,
            &raw mut diag_state as *mut SQLCHAR,
            &raw mut diag_text as *mut SQLCHAR,
        );
        return;
    }
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"SQLColAttribute failed for field #%d\0" as *const u8
            as *const ::core::ffi::c_char,
        pv_num as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn odbc_column_lengths(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut type_0: ::core::ffi::c_int,
) {
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut rc: RETCODE = 0;
    let mut len: SQLLEN = 0;
    let mut pv_res: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut pv_num: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ol\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_res,
        odbc_result_ce,
        &raw mut pv_num,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    result = odbc_result_from_obj((*pv_res).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*result).conn_ptr.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if pv_num < 1 as zend_long {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be greater than 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero((*result).numcols as ::core::ffi::c_int) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"No tuples available at this result index\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if pv_num > (*result).numcols as zend_long {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Field index larger than number of fields\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    rc = SQLColAttribute(
        (*result).stmt as SQLHSTMT,
        pv_num as SQLUSMALLINT,
        (if php_zend_type_core::value_is_nonzero(type_0) { SQL_COLUMN_SCALE } else { SQL_COLUMN_PRECISION })
            as SQLUSMALLINT,
        NULL_1,
        0 as SQLSMALLINT,
        ::core::ptr::null_mut::<SQLSMALLINT>(),
        &raw mut len,
    ) as RETCODE;
    if rc as ::core::ffi::c_int != SQL_SUCCESS
        && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
    {
        odbc_colattribute_failed(result, pv_num);
        len = 0 as SQLLEN;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = len as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_close_all(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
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
    let mut __ht: *const HashTable = &raw mut odbc_globals.connections;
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
            zv = _z;
            let mut link: *mut odbc_link = odbc_link_from_obj(
                (*zv).value.obj as *mut zend_object,
            );
            if php_zend_type_core::ptr_is_present((*link).connection.is_null()) {
                odbc_link_free(link);
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    zend_hash_clean(&raw mut odbc_globals.connections);
    zend_hash_apply(
        &raw mut executor_globals.persistent_list,
        Some(_close_pconn as unsafe extern "C" fn(*mut zval) -> ::core::ffi::c_int),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_binmode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_odbc_fetch_attribs(execute_data, return_value, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_longreadlen(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_odbc_fetch_attribs(execute_data, return_value, 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_prepare(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pv_conn: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut query: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut query_len: size_t = 0;
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut rc: RETCODE = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut scrollopts: SQLUINTEGER = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Os\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_conn,
        odbc_connection_ce,
        &raw mut query,
        &raw mut query_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut conn: *mut odbc_connection = (*odbc_link_from_obj(
        (*pv_conn).value.obj as *mut zend_object,
    ))
        .connection;
    if php_zend_type_core::ptr_is_absent(conn.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, odbc_result_ce);
    result = odbc_result_from_obj((*return_value).value.obj as *mut zend_object);
    (*result).numparams = 0 as SQLSMALLINT;
    (*result).param_info = ::core::ptr::null_mut::<odbc_param_info>();
    rc = SQLAllocHandle(
        SQL_HANDLE_STMT as SQLSMALLINT,
        (*conn).hdbc,
        &raw mut (*result).stmt,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_INVALID_HANDLE {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SQLAllocStmt error 'Invalid Handle'\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLAllocStmt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    rc = SQLGetInfo(
        (*conn).hdbc as SQLHDBC,
        SQL_FETCH_DIRECTION as SQLUSMALLINT,
        &raw mut scrollopts as SQLPOINTER,
        ::core::mem::size_of::<SQLUINTEGER>() as SQLSMALLINT,
        ::core::ptr::null_mut::<SQLSMALLINT>(),
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_SUCCESS {
        (*result).fetch_abs = (scrollopts as ::core::ffi::c_long & SQL_FD_FETCH_ABSOLUTE)
            as ::core::ffi::c_int;
        if php_zend_type_core::value_is_nonzero((*result).fetch_abs) {
            SQLSetStmtAttr(
                (*result).stmt as SQLHSTMT,
                SQL_ATTR_CURSOR_TYPE,
                odbc_globals.default_cursortype as SQLPOINTER,
                0 as SQLINTEGER,
            );
        }
    } else {
        (*result).fetch_abs = 0 as ::core::ffi::c_int;
    }
    rc = SQLPrepare((*result).stmt as SQLHSTMT, query as *mut SQLCHAR, SQL_NTS)
        as RETCODE;
    match rc as ::core::ffi::c_int {
        SQL_SUCCESS => {}
        SQL_SUCCESS_WITH_INFO => {
            odbc_sql_error(
                conn,
                (*result).stmt,
                b"SQLPrepare\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
        _ => {
            odbc_sql_error(
                conn,
                (*result).stmt,
                b"SQLPrepare\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
            zval_ptr_dtor(return_value as *mut zval);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    }
    SQLNumParams((*result).stmt as SQLHSTMT, &raw mut (*result).numparams);
    SQLNumResultCols((*result).stmt as SQLHSTMT, &raw mut (*result).numcols);
    if php_zend_type_core::value_is_positive((*result).numcols as ::core::ffi::c_int) {
        odbc_bindcols(result);
    } else {
        (*result).values = ::core::ptr::null_mut::<odbc_result_value>();
    }
    (*result).conn_ptr = conn;
    (*result).fetched = 0 as ::core::ffi::c_int;
    odbc_insert_new_result(conn, return_value);
    (*result).param_info = _safe_emalloc(
        ::core::mem::size_of::<odbc_param_info>() as size_t,
        (*result).numparams as size_t,
        0 as size_t,
    ) as *mut odbc_param_info;
    i = 0 as ::core::ffi::c_int;
    while i < (*result).numparams as ::core::ffi::c_int {
        rc = SQLDescribeParam(
            (*result).stmt as SQLHSTMT,
            (i + 1 as ::core::ffi::c_int) as SQLUSMALLINT,
            &raw mut (*(*result).param_info.offset(i as isize)).sqltype,
            &raw mut (*(*result).param_info.offset(i as isize)).precision,
            &raw mut (*(*result).param_info.offset(i as isize)).scale,
            &raw mut (*(*result).param_info.offset(i as isize)).nullable,
        ) as RETCODE;
        if rc as ::core::ffi::c_int == SQL_ERROR {
            odbc_sql_error(
                (*result).conn_ptr,
                (*result).stmt,
                b"SQLDescribeParameter\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
            odbc_result_free(result);
            zval_ptr_dtor(return_value as *mut zval);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        i += 1;
    }
}
unsafe extern "C" fn odbc_release_params(
    mut result: *mut odbc_result,
    mut params: *mut odbc_params_t,
) {
    SQLFreeStmt((*result).stmt as SQLHSTMT, SQL_RESET_PARAMS as SQLUSMALLINT);
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < (*result).numparams as ::core::ffi::c_int {
        if (*params.offset(i as isize)).fp != -(1 as ::core::ffi::c_int) {
            close((*params.offset(i as isize)).fp);
        }
        if !(*params.offset(i as isize)).zstr.is_null() {
            zend_string_release((*params.offset(i as isize)).zstr as *mut zend_string);
        }
        i += 1;
    }
    _efree(params as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_execute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pv_res: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut pv_param_ht: *mut HashTable = &raw const zend_empty_array as *mut HashTable;
    let mut params: *mut odbc_params_t = ::core::ptr::null_mut::<odbc_params_t>();
    let mut ctype: SQLSMALLINT = 0;
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut i: ::core::ffi::c_int = 0;
    let mut rc: RETCODE = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|h\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_res,
        odbc_result_ce,
        &raw mut pv_param_ht,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    result = odbc_result_from_obj((*pv_res).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*result).conn_ptr.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_positive((*result).numparams as ::core::ffi::c_int) {
        let mut ne: uint32_t = zend_hash_num_elements(pv_param_ht);
        if ne < (*result).numparams as uint32_t {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Not enough parameters (%u should be %d) given\0" as *const u8
                    as *const ::core::ffi::c_char,
                ne,
                (*result).numparams as ::core::ffi::c_int,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        params = _safe_emalloc(
            ::core::mem::size_of::<odbc_params_t>() as size_t,
            (*result).numparams as size_t,
            0 as size_t,
        ) as *mut odbc_params_t;
        i = 0 as ::core::ffi::c_int;
        while i < (*result).numparams as ::core::ffi::c_int {
            (*params.offset(i as isize)).fp = -(1 as ::core::ffi::c_int);
            let ref mut fresh7 = (*params.offset(i as isize)).zstr;
            *fresh7 = ::core::ptr::null_mut::<zend_string>();
            i += 1;
        }
        i = 1 as ::core::ffi::c_int;
        let mut __ht: *const HashTable = pv_param_ht;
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
                tmp = _z;
                let mut otype: ::core::ffi::c_uchar = zval_get_type(tmp)
                    as ::core::ffi::c_uchar;
                let mut tmpstr: *mut zend_string = zval_try_get_string(tmp as *mut zval);
                if php_zend_type_core::ptr_is_absent(tmpstr.is_null()) {
                    odbc_release_params(result, params);
                    return;
                }
                (*params.offset((i - 1 as ::core::ffi::c_int) as isize)).vallen = (*tmpstr)
                    .len as SQLLEN;
                (*params.offset((i - 1 as ::core::ffi::c_int) as isize)).fp = -(1
                    as ::core::ffi::c_int);
                let ref mut fresh8 = (*params
                    .offset((i - 1 as ::core::ffi::c_int) as isize))
                    .zstr;
                *fresh8 = tmpstr;
                if (*(*result).param_info.offset((i - 1 as ::core::ffi::c_int) as isize))
                    .sqltype as ::core::ffi::c_int == SQL_BINARY
                    || (*(*result)
                        .param_info
                        .offset((i - 1 as ::core::ffi::c_int) as isize))
                        .sqltype as ::core::ffi::c_int == SQL_VARBINARY
                    || (*(*result)
                        .param_info
                        .offset((i - 1 as ::core::ffi::c_int) as isize))
                        .sqltype as ::core::ffi::c_int == SQL_LONGVARBINARY
                {
                    ctype = SQL_C_BINARY as SQLSMALLINT;
                } else {
                    ctype = SQL_C_CHAR as SQLSMALLINT;
                }
                if (*tmpstr).len > 2 as size_t
                    && *(&raw mut (*tmpstr).val as *mut ::core::ffi::c_char)
                        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == '\'' as i32
                    && *(&raw mut (*tmpstr).val as *mut ::core::ffi::c_char)
                        .offset((*tmpstr).len.wrapping_sub(1 as size_t) as isize)
                        as ::core::ffi::c_int == '\'' as i32
                {
                    if zend_str_has_nul_byte(tmpstr) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        odbc_release_params(result, params);
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        return;
                    }
                    let mut filename: *mut ::core::ffi::c_char = _estrndup(
                        (&raw mut (*tmpstr).val as *mut ::core::ffi::c_char)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_char,
                        (*tmpstr).len.wrapping_sub(2 as size_t),
                    );
                    if php_check_open_basedir(filename) != 0 {
                        _efree(filename as *mut ::core::ffi::c_void);
                        odbc_release_params(result, params);
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        return;
                    }
                    let ref mut fresh9 = (*params
                        .offset((i - 1 as ::core::ffi::c_int) as isize))
                        .fp;
                    *fresh9 = open(filename, O_RDONLY);
                    if *fresh9 == -(1 as ::core::ffi::c_int) {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Can't open file %s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            filename,
                        );
                        odbc_release_params(result, params);
                        _efree(filename as *mut ::core::ffi::c_void);
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        return;
                    }
                    _efree(filename as *mut ::core::ffi::c_void);
                    (*params.offset((i - 1 as ::core::ffi::c_int) as isize)).vallen = (-(0
                        as ::core::ffi::c_int) + SQL_LEN_DATA_AT_EXEC_OFFSET) as SQLLEN;
                    rc = SQLBindParameter(
                        (*result).stmt as SQLHSTMT,
                        i as SQLUSMALLINT,
                        SQL_PARAM_INPUT as SQLSMALLINT,
                        ctype,
                        (*(*result)
                            .param_info
                            .offset((i - 1 as ::core::ffi::c_int) as isize))
                            .sqltype,
                        (*(*result)
                            .param_info
                            .offset((i - 1 as ::core::ffi::c_int) as isize))
                            .precision,
                        (*(*result)
                            .param_info
                            .offset((i - 1 as ::core::ffi::c_int) as isize))
                            .scale,
                        (*params.offset((i - 1 as ::core::ffi::c_int) as isize)).fp
                            as intptr_t as SQLPOINTER,
                        0 as SQLLEN,
                        &raw mut (*params.offset((i - 1 as ::core::ffi::c_int) as isize))
                            .vallen,
                    ) as RETCODE;
                } else {
                    if otype as ::core::ffi::c_int == IS_NULL {
                        (*params.offset((i - 1 as ::core::ffi::c_int) as isize))
                            .vallen = SQL_NULL_DATA as SQLLEN;
                    }
                    rc = SQLBindParameter(
                        (*result).stmt as SQLHSTMT,
                        i as SQLUSMALLINT,
                        SQL_PARAM_INPUT as SQLSMALLINT,
                        ctype,
                        (*(*result)
                            .param_info
                            .offset((i - 1 as ::core::ffi::c_int) as isize))
                            .sqltype,
                        (*(*result)
                            .param_info
                            .offset((i - 1 as ::core::ffi::c_int) as isize))
                            .precision,
                        (*(*result)
                            .param_info
                            .offset((i - 1 as ::core::ffi::c_int) as isize))
                            .scale,
                        &raw mut (*tmpstr).val as *mut ::core::ffi::c_char as SQLPOINTER,
                        0 as SQLLEN,
                        &raw mut (*params.offset((i - 1 as ::core::ffi::c_int) as isize))
                            .vallen,
                    ) as RETCODE;
                }
                if rc as ::core::ffi::c_int == SQL_ERROR {
                    odbc_sql_error(
                        (*result).conn_ptr,
                        (*result).stmt,
                        b"SQLBindParameter\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                    );
                    odbc_release_params(result, params);
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
                i += 1;
                if i > (*result).numparams as ::core::ffi::c_int {
                    break;
                }
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
    }
    rc = SQLFreeStmt((*result).stmt as SQLHSTMT, SQL_CLOSE as SQLUSMALLINT) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            (*result).conn_ptr,
            (*result).stmt,
            b"SQLFreeStmt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    (*result).fetched = 0 as ::core::ffi::c_int;
    rc = SQLExecute((*result).stmt as SQLHSTMT) as RETCODE;
    match rc as ::core::ffi::c_int {
        SQL_NEED_DATA => {
            let mut buf: [::core::ffi::c_char; 4096] = [0; 4096];
            let mut fp: ::core::ffi::c_int = 0;
            let mut nbytes: ::core::ffi::c_int = 0;
            while rc as ::core::ffi::c_int == SQL_NEED_DATA {
                rc = SQLParamData(
                    (*result).stmt as SQLHSTMT,
                    &raw mut fp as *mut ::core::ffi::c_void as *mut SQLPOINTER,
                ) as RETCODE;
                if rc as ::core::ffi::c_int == SQL_NEED_DATA {
                    loop {
                        nbytes = read(
                            fp,
                            &raw mut buf as *mut ::core::ffi::c_void,
                            4096 as size_t,
                        ) as ::core::ffi::c_int;
                        if !(nbytes > 0 as ::core::ffi::c_int) {
                            break;
                        }
                        SQLPutData(
                            (*result).stmt as SQLHSTMT,
                            &raw mut buf as SQLPOINTER,
                            nbytes as SQLLEN,
                        );
                    }
                }
            }
        }
        SQL_SUCCESS => {}
        SQL_NO_DATA_FOUND | SQL_SUCCESS_WITH_INFO => {
            odbc_sql_error(
                (*result).conn_ptr,
                (*result).stmt,
                b"SQLExecute\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
        _ => {
            odbc_sql_error(
                (*result).conn_ptr,
                (*result).stmt,
                b"SQLExecute\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        }
    }
    if php_zend_type_core::value_is_positive((*result).numparams as ::core::ffi::c_int) {
        odbc_release_params(result, params);
    }
    if rc as ::core::ffi::c_int == SQL_SUCCESS
        || rc as ::core::ffi::c_int == SQL_SUCCESS_WITH_INFO
        || rc as ::core::ffi::c_int == SQL_NO_DATA_FOUND
    {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
    }
    if php_zend_type_core::value_is_zero((*result).numcols as ::core::ffi::c_int) {
        SQLNumResultCols((*result).stmt as SQLHSTMT, &raw mut (*result).numcols);
        if php_zend_type_core::value_is_positive((*result).numcols as ::core::ffi::c_int) {
            odbc_bindcols(result);
        } else {
            (*result).values = ::core::ptr::null_mut::<odbc_result_value>();
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_cursor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pv_res: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut max_len: SQLUSMALLINT = 0;
    let mut len: SQLSMALLINT = 0;
    let mut cursorname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut rc: RETCODE = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_res,
        odbc_result_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    result = odbc_result_from_obj((*pv_res).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*result).conn_ptr.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    rc = SQLGetInfo(
        (*(*result).conn_ptr).hdbc as SQLHDBC,
        SQL_MAX_CURSOR_NAME_LEN as SQLUSMALLINT,
        &raw mut max_len as SQLPOINTER,
        ::core::mem::size_of::<SQLUSMALLINT>() as SQLSMALLINT,
        &raw mut len,
    ) as RETCODE;
    if rc as ::core::ffi::c_int != SQL_SUCCESS
        && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::value_is_positive(max_len as ::core::ffi::c_int) {
        cursorname = (if 0 != 0 {
            if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 8 as ::core::ffi::c_int
            {
                _emalloc_8()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 16 as ::core::ffi::c_int
            {
                _emalloc_16()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 24 as ::core::ffi::c_int
            {
                _emalloc_24()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 32 as ::core::ffi::c_int
            {
                _emalloc_32()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 40 as ::core::ffi::c_int
            {
                _emalloc_40()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 48 as ::core::ffi::c_int
            {
                _emalloc_48()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 56 as ::core::ffi::c_int
            {
                _emalloc_56()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 64 as ::core::ffi::c_int
            {
                _emalloc_64()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 80 as ::core::ffi::c_int
            {
                _emalloc_80()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 96 as ::core::ffi::c_int
            {
                _emalloc_96()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 112 as ::core::ffi::c_int
            {
                _emalloc_112()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 128 as ::core::ffi::c_int
            {
                _emalloc_128()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 160 as ::core::ffi::c_int
            {
                _emalloc_160()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 192 as ::core::ffi::c_int
            {
                _emalloc_192()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 224 as ::core::ffi::c_int
            {
                _emalloc_224()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 256 as ::core::ffi::c_int
            {
                _emalloc_256()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 320 as ::core::ffi::c_int
            {
                _emalloc_320()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 384 as ::core::ffi::c_int
            {
                _emalloc_384()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 448 as ::core::ffi::c_int
            {
                _emalloc_448()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 512 as ::core::ffi::c_int
            {
                _emalloc_512()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 640 as ::core::ffi::c_int
            {
                _emalloc_640()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 768 as ::core::ffi::c_int
            {
                _emalloc_768()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 896 as ::core::ffi::c_int
            {
                _emalloc_896()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 1024 as ::core::ffi::c_int
            {
                _emalloc_1024()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 1280 as ::core::ffi::c_int
            {
                _emalloc_1280()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 1536 as ::core::ffi::c_int
            {
                _emalloc_1536()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 1792 as ::core::ffi::c_int
            {
                _emalloc_1792()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 2048 as ::core::ffi::c_int
            {
                _emalloc_2048()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 2560 as ::core::ffi::c_int
            {
                _emalloc_2560()
            } else if max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 3072 as ::core::ffi::c_int
            {
                _emalloc_3072()
            } else if (max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t,
                )
            } else {
                _emalloc_huge(
                    (max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t,
                )
            }
        } else {
            _emalloc((max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t)
        }) as *mut ::core::ffi::c_char;
        rc = SQLGetCursorName(
            (*result).stmt as SQLHSTMT,
            cursorname as *mut SQLCHAR,
            max_len as SQLSMALLINT,
            &raw mut len,
        ) as RETCODE;
        if rc as ::core::ffi::c_int != SQL_SUCCESS
            && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
        {
            let mut state: [::core::ffi::c_char; 6] = [0; 6];
            let mut error: SQLINTEGER = 0;
            let mut errormsg: [::core::ffi::c_char; 512] = [0; 512];
            let mut errormsgsize: SQLSMALLINT = 0;
            SQLError(
                (*(*result).conn_ptr).henv as SQLHENV,
                (*(*result).conn_ptr).hdbc as SQLHDBC,
                (*result).stmt as SQLHSTMT,
                &raw mut state as *mut ::core::ffi::c_char as *mut SQLCHAR,
                &raw mut error,
                &raw mut errormsg as *mut ::core::ffi::c_char as *mut SQLCHAR,
                (::core::mem::size_of::<[::core::ffi::c_char; 512]>() as usize)
                    .wrapping_sub(1 as usize) as SQLSMALLINT,
                &raw mut errormsgsize,
            );
            if strncmp(
                &raw mut state as *mut ::core::ffi::c_char,
                b"S1015\0" as *const u8 as *const ::core::ffi::c_char,
                5 as size_t,
            ) == 0
            {
                ap_php_snprintf(
                    cursorname,
                    (max_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t,
                    b"php_curs_%lu\0" as *const u8 as *const ::core::ffi::c_char,
                    (*result).stmt as zend_ulong,
                );
                if SQLSetCursorName(
                    (*result).stmt as SQLHSTMT,
                    cursorname as *mut SQLCHAR,
                    SQL_NTS as SQLSMALLINT,
                ) as ::core::ffi::c_int != SQL_SUCCESS
                {
                    odbc_sql_error(
                        (*result).conn_ptr,
                        (*result).stmt,
                        b"SQLSetCursorName\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                    );
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                } else {
                    let mut _s: *const ::core::ffi::c_char = cursorname;
                    let mut __z: *mut zval = return_value;
                    let mut __s: *mut zend_string = zend_string_init(
                        _s,
                        strlen(_s),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z).value.str_0 = __s as *mut zend_string;
                    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                }
            } else {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"SQL error: %s, SQL state %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut errormsg as *mut ::core::ffi::c_char,
                    &raw mut state as *mut ::core::ffi::c_char,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
            }
        } else {
            let mut _s_0: *const ::core::ffi::c_char = cursorname;
            let mut __z_0: *mut zval = return_value;
            let mut __s_0: *mut zend_string = zend_string_init(
                _s_0,
                strlen(_s_0),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        }
        _efree(cursorname as *mut ::core::ffi::c_void);
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_data_source(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zv_conn: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zv_fetch_type: zend_long = 0;
    let mut rc: RETCODE = 0 as RETCODE;
    let mut server_name: [UCHAR; 100] = [0; 100];
    let mut desc: [UCHAR; 200] = [0; 200];
    let mut len1: SQLSMALLINT = 0 as SQLSMALLINT;
    let mut len2: SQLSMALLINT = 0 as SQLSMALLINT;
    let mut fetch_type: SQLSMALLINT = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ol\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zv_conn,
        odbc_connection_ce,
        &raw mut zv_fetch_type,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    fetch_type = zv_fetch_type as SQLSMALLINT;
    if !(fetch_type as ::core::ffi::c_int == SQL_FETCH_FIRST
        || fetch_type as ::core::ffi::c_int == SQL_FETCH_NEXT)
    {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be either SQL_FETCH_FIRST or SQL_FETCH_NEXT\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut conn: *mut odbc_connection = (*odbc_link_from_obj(
        (*zv_conn).value.obj as *mut zend_object,
    ))
        .connection;
    if php_zend_type_core::ptr_is_absent(conn.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    rc = SQLDataSources(
        (*conn).henv as SQLHENV,
        fetch_type as SQLUSMALLINT,
        &raw mut server_name as *mut SQLCHAR,
        ::core::mem::size_of::<[UCHAR; 100]>() as SQLSMALLINT,
        &raw mut len1,
        &raw mut desc as *mut SQLCHAR,
        ::core::mem::size_of::<[UCHAR; 200]>() as SQLSMALLINT,
        &raw mut len2,
    ) as RETCODE;
    if SQL_NO_DATA == rc as ::core::ffi::c_int {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    } else if rc as ::core::ffi::c_int != SQL_SUCCESS {
        odbc_sql_error(
            conn,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLDataSources\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::value_is_zero(len1 as ::core::ffi::c_int)
        || php_zend_type_core::value_is_zero(len2 as ::core::ffi::c_int)
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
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
    add_assoc_string_ex(
        return_value,
        b"server\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut server_name as *mut UCHAR as *mut ::core::ffi::c_char,
    );
    add_assoc_string_ex(
        return_value,
        b"description\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut desc as *mut UCHAR as *mut ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_exec(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pv_conn: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut query: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut query_len: size_t = 0;
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut rc: RETCODE = 0;
    let mut scrollopts: SQLUINTEGER = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Os\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_conn,
        odbc_connection_ce,
        &raw mut query,
        &raw mut query_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut conn: *mut odbc_connection = (*odbc_link_from_obj(
        (*pv_conn).value.obj as *mut zend_object,
    ))
        .connection;
    if php_zend_type_core::ptr_is_absent(conn.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, odbc_result_ce);
    result = odbc_result_from_obj((*return_value).value.obj as *mut zend_object);
    rc = SQLAllocHandle(
        SQL_HANDLE_STMT as SQLSMALLINT,
        (*conn).hdbc,
        &raw mut (*result).stmt,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_INVALID_HANDLE {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SQLAllocStmt error 'Invalid Handle'\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLAllocStmt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    rc = SQLGetInfo(
        (*conn).hdbc as SQLHDBC,
        SQL_FETCH_DIRECTION as SQLUSMALLINT,
        &raw mut scrollopts as SQLPOINTER,
        ::core::mem::size_of::<SQLUINTEGER>() as SQLSMALLINT,
        ::core::ptr::null_mut::<SQLSMALLINT>(),
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_SUCCESS {
        (*result).fetch_abs = (scrollopts as ::core::ffi::c_long & SQL_FD_FETCH_ABSOLUTE)
            as ::core::ffi::c_int;
        if php_zend_type_core::value_is_nonzero((*result).fetch_abs) {
            SQLSetStmtAttr(
                (*result).stmt as SQLHSTMT,
                SQL_ATTR_CURSOR_TYPE,
                odbc_globals.default_cursortype as SQLPOINTER,
                0 as SQLINTEGER,
            );
        }
    } else {
        (*result).fetch_abs = 0 as ::core::ffi::c_int;
    }
    rc = SQLExecDirect((*result).stmt as SQLHSTMT, query as *mut SQLCHAR, SQL_NTS)
        as RETCODE;
    if rc as ::core::ffi::c_int != SQL_SUCCESS
        && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
        && rc as ::core::ffi::c_int != SQL_NO_DATA_FOUND
    {
        odbc_sql_error(
            conn,
            (*result).stmt,
            b"SQLExecDirect\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        SQLFreeStmt((*result).stmt as SQLHSTMT, SQL_DROP as SQLUSMALLINT);
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    SQLNumResultCols((*result).stmt as SQLHSTMT, &raw mut (*result).numcols);
    if php_zend_type_core::value_is_positive((*result).numcols as ::core::ffi::c_int) {
        odbc_bindcols(result);
    } else {
        (*result).values = ::core::ptr::null_mut::<odbc_result_value>();
    }
    (*result).conn_ptr = conn;
    (*result).fetched = 0 as ::core::ffi::c_int;
    odbc_insert_new_result(conn, return_value);
}
pub const ODBC_NUM: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ODBC_OBJECT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
unsafe extern "C" fn php_odbc_fetch_hash(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut result_type: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut rc: RETCODE = 0;
    let mut sql_c_type: SQLSMALLINT = 0;
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pv_row: zend_long = 0 as zend_long;
    let mut pv_row_is_null: bool = true_0 != 0;
    let mut pv_res: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut crow: SQLULEN = 0;
    let mut RowStatus: [SQLUSMALLINT; 1] = [0; 1];
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|l!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_res,
        odbc_result_ce,
        &raw mut pv_row,
        &raw mut pv_row_is_null,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    result = odbc_result_from_obj((*pv_res).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*result).conn_ptr.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero((*result).numcols as ::core::ffi::c_int) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"No tuples available at this result index\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::value_is_nonzero((*result).fetch_abs) {
        if !pv_row_is_null && php_zend_type_core::value_is_positive(pv_row) {
            rc = SQLExtendedFetch(
                (*result).stmt as SQLHSTMT,
                SQL_FETCH_ABSOLUTE as SQLUSMALLINT,
                pv_row as SQLLEN,
                &raw mut crow,
                &raw mut RowStatus as *mut SQLUSMALLINT,
            ) as RETCODE;
        } else {
            rc = SQLExtendedFetch(
                (*result).stmt as SQLHSTMT,
                SQL_FETCH_NEXT as SQLUSMALLINT,
                1 as SQLLEN,
                &raw mut crow,
                &raw mut RowStatus as *mut SQLUSMALLINT,
            ) as RETCODE;
        }
    } else {
        rc = SQLFetch((*result).stmt as SQLHSTMT) as RETCODE;
    }
    if rc as ::core::ffi::c_int != SQL_SUCCESS
        && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
    {
        if rc as ::core::ffi::c_int == SQL_ERROR {
            odbc_sql_error(
                (*result).conn_ptr,
                (*result).stmt,
                b"SQLExtendedFetch\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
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
    if !pv_row_is_null && php_zend_type_core::value_is_positive(pv_row) && php_zend_type_core::value_is_nonzero((*result).fetch_abs) {
        (*result).fetched = pv_row as SQLLEN as ::core::ffi::c_int;
    } else {
        (*result).fetched += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < (*result).numcols as ::core::ffi::c_int {
        sql_c_type = SQL_C_CHAR as SQLSMALLINT;
        let mut current_block_129: u64;
        match (*(*result).values.offset(i as isize)).coltype {
            -2 | -3 | -4 => {
                if (*result).binmode <= 0 as ::core::ffi::c_int {
                    let mut __z_0: *mut zval = &raw mut tmp;
                    let mut __s: *mut zend_string = zend_empty_string
                        as *mut zend_string;
                    (*__z_0).value.str_0 = __s as *mut zend_string;
                    (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                    current_block_129 = 228501038991332163;
                } else {
                    if (*result).binmode == 1 as ::core::ffi::c_int {
                        sql_c_type = SQL_C_BINARY as SQLSMALLINT;
                    }
                    current_block_129 = 10852919796535775752;
                }
            }
            -1 | -10 => {
                current_block_129 = 10852919796535775752;
            }
            _ => {
                if (*(*result).values.offset(i as isize)).vallen
                    == SQL_NULL_DATA as SQLLEN
                {
                    tmp.u1.type_info = IS_NULL as uint32_t;
                } else if (*(*result).values.offset(i as isize)).vallen
                    == SQL_NO_TOTAL as SQLLEN
                {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Cannot get data of column #%d (driver cannot determine length)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        i + 1 as ::core::ffi::c_int,
                    );
                    tmp.u1.type_info = IS_FALSE as uint32_t;
                } else {
                    let mut str_len: SQLLEN = (*(*result).values.offset(i as isize))
                        .vallen;
                    if str_len > (*(*result).values.offset(i as isize)).value_max_len {
                        str_len = (*(*result).values.offset(i as isize)).value_max_len;
                    }
                    let mut __z_4: *mut zval = &raw mut tmp;
                    let mut __s_3: *mut zend_string = zend_string_init(
                        (*(*result).values.offset(i as isize)).value,
                        str_len as size_t,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_4).value.str_0 = __s_3 as *mut zend_string;
                    (*__z_4).u1.type_info = IS_STRING_EX as uint32_t;
                }
                current_block_129 = 228501038991332163;
            }
        }
        match current_block_129 {
            10852919796535775752 => {
                if ((*(*result).values.offset(i as isize)).coltype
                    == SQL_LONGVARBINARY as SQLLEN
                    || (*(*result).values.offset(i as isize)).coltype
                        == SQL_LONGVARCHAR as SQLLEN
                    || (*(*result).values.offset(i as isize)).coltype
                        == SQL_WLONGVARCHAR as SQLLEN)
                    && php_zend_type_core::value_is_nonpositive((*result).longreadlen)
                {
                    let mut __z_1: *mut zval = &raw mut tmp;
                    let mut __s_0: *mut zend_string = zend_empty_string
                        as *mut zend_string;
                    (*__z_1).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                } else {
                    if php_zend_type_core::ptr_is_absent(buf.is_null()) {
                        buf = (if 0 != 0 {
                            if (*result).longreadlen + 1 as zend_long <= 8 as zend_long {
                                _emalloc_8()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 16 as zend_long
                            {
                                _emalloc_16()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 24 as zend_long
                            {
                                _emalloc_24()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 32 as zend_long
                            {
                                _emalloc_32()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 40 as zend_long
                            {
                                _emalloc_40()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 48 as zend_long
                            {
                                _emalloc_48()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 56 as zend_long
                            {
                                _emalloc_56()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 64 as zend_long
                            {
                                _emalloc_64()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 80 as zend_long
                            {
                                _emalloc_80()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 96 as zend_long
                            {
                                _emalloc_96()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 112 as zend_long
                            {
                                _emalloc_112()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 128 as zend_long
                            {
                                _emalloc_128()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 160 as zend_long
                            {
                                _emalloc_160()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 192 as zend_long
                            {
                                _emalloc_192()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 224 as zend_long
                            {
                                _emalloc_224()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 256 as zend_long
                            {
                                _emalloc_256()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 320 as zend_long
                            {
                                _emalloc_320()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 384 as zend_long
                            {
                                _emalloc_384()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 448 as zend_long
                            {
                                _emalloc_448()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 512 as zend_long
                            {
                                _emalloc_512()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 640 as zend_long
                            {
                                _emalloc_640()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 768 as zend_long
                            {
                                _emalloc_768()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 896 as zend_long
                            {
                                _emalloc_896()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 1024 as zend_long
                            {
                                _emalloc_1024()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 1280 as zend_long
                            {
                                _emalloc_1280()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 1536 as zend_long
                            {
                                _emalloc_1536()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 1792 as zend_long
                            {
                                _emalloc_1792()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 2048 as zend_long
                            {
                                _emalloc_2048()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 2560 as zend_long
                            {
                                _emalloc_2560()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 3072 as zend_long
                            {
                                _emalloc_3072()
                            } else if ((*result).longreadlen + 1 as zend_long) as size_t
                                <= ZEND_MM_MAX_LARGE_SIZE
                            {
                                _emalloc_large(
                                    ((*result).longreadlen + 1 as zend_long) as size_t,
                                )
                            } else {
                                _emalloc_huge(
                                    ((*result).longreadlen + 1 as zend_long) as size_t,
                                )
                            }
                        } else {
                            _emalloc(((*result).longreadlen + 1 as zend_long) as size_t)
                        }) as *mut ::core::ffi::c_char;
                    }
                    rc = SQLGetData(
                        (*result).stmt as SQLHSTMT,
                        (i + 1 as ::core::ffi::c_int) as SQLUSMALLINT,
                        sql_c_type,
                        buf as SQLPOINTER,
                        (*result).longreadlen as SQLLEN + 1 as SQLLEN,
                        &raw mut (*(*result).values.offset(i as isize)).vallen,
                    ) as RETCODE;
                    if rc as ::core::ffi::c_int == SQL_ERROR {
                        odbc_sql_error(
                            (*result).conn_ptr,
                            (*result).stmt,
                            b"SQLGetData\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                        );
                        _efree(buf as *mut ::core::ffi::c_void);
                        zval_ptr_dtor(return_value as *mut zval);
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        return;
                    }
                    if rc as ::core::ffi::c_int == SQL_SUCCESS_WITH_INFO {
                        let mut __z_2: *mut zval = &raw mut tmp;
                        let mut __s_1: *mut zend_string = zend_string_init(
                            buf,
                            (*result).longreadlen as size_t,
                            0 as ::core::ffi::c_int != 0,
                        ) as *mut zend_string;
                        (*__z_2).value.str_0 = __s_1 as *mut zend_string;
                        (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
                    } else if rc as ::core::ffi::c_int != SQL_SUCCESS {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Cannot get data of column #%d (retcode %u)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i + 1 as ::core::ffi::c_int,
                            rc as ::core::ffi::c_int,
                        );
                        tmp.u1.type_info = IS_FALSE as uint32_t;
                    } else if (*(*result).values.offset(i as isize)).vallen
                        == SQL_NULL_DATA as SQLLEN
                    {
                        tmp.u1.type_info = IS_NULL as uint32_t;
                    } else if (*(*result).values.offset(i as isize)).vallen
                        == SQL_NO_TOTAL as SQLLEN
                    {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Cannot get data of column #%d (driver cannot determine length)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            i + 1 as ::core::ffi::c_int,
                        );
                        tmp.u1.type_info = IS_FALSE as uint32_t;
                    } else {
                        let mut __z_3: *mut zval = &raw mut tmp;
                        let mut __s_2: *mut zend_string = zend_string_init(
                            buf,
                            (*(*result).values.offset(i as isize)).vallen as size_t,
                            0 as ::core::ffi::c_int != 0,
                        ) as *mut zend_string;
                        (*__z_3).value.str_0 = __s_2 as *mut zend_string;
                        (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
                    }
                }
            }
            _ => {}
        }
        if php_zend_type_core::flags_any_set(result_type, ODBC_NUM) {
            zend_hash_index_update(
                (*return_value).value.arr as *mut HashTable,
                i as zend_ulong,
                &raw mut tmp,
            );
        } else if *(&raw mut (*(*result).values.offset(i as isize)).name
            as *mut ::core::ffi::c_char) == 0
            && zval_get_type(&raw mut tmp) as ::core::ffi::c_int == IS_STRING
        {
            zend_hash_update(
                (*return_value).value.arr as *mut HashTable,
                tmp.value.str_0 as *mut zend_string,
                &raw mut tmp,
            );
        } else {
            zend_hash_str_update(
                (*return_value).value.arr as *mut HashTable,
                &raw mut (*(*result).values.offset(i as isize)).name
                    as *mut ::core::ffi::c_char,
                strlen(
                    &raw mut (*(*result).values.offset(i as isize)).name
                        as *mut ::core::ffi::c_char,
                ),
                &raw mut tmp,
            );
        }
        i += 1;
    }
    if php_zend_type_core::ptr_is_present(buf.is_null()) {
        _efree(buf as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_fetch_object(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_odbc_fetch_hash(execute_data, return_value, ODBC_OBJECT);
    if zval_get_type(return_value) as ::core::ffi::c_int == IS_ARRAY {
        object_and_properties_init(
            return_value,
            zend_standard_class_def as *mut zend_class_entry,
            (*return_value).value.arr as *mut HashTable,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_fetch_array(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_odbc_fetch_hash(execute_data, return_value, ODBC_OBJECT);
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_fetch_into(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut rc: RETCODE = 0;
    let mut sql_c_type: SQLSMALLINT = 0;
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pv_res: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut pv_res_arr: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut pv_row: zend_long = 0 as zend_long;
    let mut pv_row_is_null: bool = true_0 != 0;
    let mut crow: SQLULEN = 0;
    let mut RowStatus: [SQLUSMALLINT; 1] = [0; 1];
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Oz|l!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_res,
        odbc_result_ce,
        &raw mut pv_res_arr,
        &raw mut pv_row,
        &raw mut pv_row_is_null,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    result = odbc_result_from_obj((*pv_res).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*result).conn_ptr.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero((*result).numcols as ::core::ffi::c_int) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"No tuples available at this result index\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    pv_res_arr = zend_try_array_init(pv_res_arr);
    if php_zend_type_core::ptr_is_absent(pv_res_arr.is_null()) {
        return;
    }
    if php_zend_type_core::value_is_nonzero((*result).fetch_abs) {
        if !pv_row_is_null && php_zend_type_core::value_is_positive(pv_row) {
            rc = SQLExtendedFetch(
                (*result).stmt as SQLHSTMT,
                SQL_FETCH_ABSOLUTE as SQLUSMALLINT,
                pv_row as SQLLEN,
                &raw mut crow,
                &raw mut RowStatus as *mut SQLUSMALLINT,
            ) as RETCODE;
        } else {
            rc = SQLExtendedFetch(
                (*result).stmt as SQLHSTMT,
                SQL_FETCH_NEXT as SQLUSMALLINT,
                1 as SQLLEN,
                &raw mut crow,
                &raw mut RowStatus as *mut SQLUSMALLINT,
            ) as RETCODE;
        }
    } else {
        rc = SQLFetch((*result).stmt as SQLHSTMT) as RETCODE;
    }
    if rc as ::core::ffi::c_int != SQL_SUCCESS
        && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
    {
        if rc as ::core::ffi::c_int == SQL_ERROR {
            odbc_sql_error(
                (*result).conn_ptr,
                (*result).stmt,
                b"SQLExtendedFetch\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if !pv_row_is_null && php_zend_type_core::value_is_positive(pv_row) && php_zend_type_core::value_is_nonzero((*result).fetch_abs) {
        (*result).fetched = pv_row as SQLLEN as ::core::ffi::c_int;
    } else {
        (*result).fetched += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < (*result).numcols as ::core::ffi::c_int {
        sql_c_type = SQL_C_CHAR as SQLSMALLINT;
        let mut current_block_131: u64;
        match (*(*result).values.offset(i as isize)).coltype {
            -2 | -3 | -4 => {
                if (*result).binmode <= 0 as ::core::ffi::c_int {
                    let mut __z: *mut zval = &raw mut tmp;
                    let mut __s: *mut zend_string = zend_empty_string
                        as *mut zend_string;
                    (*__z).value.str_0 = __s as *mut zend_string;
                    (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                    current_block_131 = 228501038991332163;
                } else {
                    if (*result).binmode == 1 as ::core::ffi::c_int {
                        sql_c_type = SQL_C_BINARY as SQLSMALLINT;
                    }
                    current_block_131 = 17869056112867716403;
                }
            }
            -1 | -10 => {
                current_block_131 = 17869056112867716403;
            }
            _ => {
                if (*(*result).values.offset(i as isize)).vallen
                    == SQL_NULL_DATA as SQLLEN
                {
                    tmp.u1.type_info = IS_NULL as uint32_t;
                } else if (*(*result).values.offset(i as isize)).vallen
                    == SQL_NO_TOTAL as SQLLEN
                {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Cannot get data of column #%d (driver cannot determine length)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        i + 1 as ::core::ffi::c_int,
                    );
                    tmp.u1.type_info = IS_FALSE as uint32_t;
                } else {
                    let mut str_len: SQLLEN = (*(*result).values.offset(i as isize))
                        .vallen;
                    if str_len > (*(*result).values.offset(i as isize)).value_max_len {
                        str_len = (*(*result).values.offset(i as isize)).value_max_len;
                    }
                    let mut __z_3: *mut zval = &raw mut tmp;
                    let mut __s_3: *mut zend_string = zend_string_init(
                        (*(*result).values.offset(i as isize)).value,
                        str_len as size_t,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_3).value.str_0 = __s_3 as *mut zend_string;
                    (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
                }
                current_block_131 = 228501038991332163;
            }
        }
        match current_block_131 {
            17869056112867716403 => {
                if ((*(*result).values.offset(i as isize)).coltype
                    == SQL_LONGVARBINARY as SQLLEN
                    || (*(*result).values.offset(i as isize)).coltype
                        == SQL_LONGVARCHAR as SQLLEN
                    || (*(*result).values.offset(i as isize)).coltype
                        == SQL_WLONGVARCHAR as SQLLEN)
                    && php_zend_type_core::value_is_nonpositive((*result).longreadlen)
                {
                    let mut __z_0: *mut zval = &raw mut tmp;
                    let mut __s_0: *mut zend_string = zend_empty_string
                        as *mut zend_string;
                    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                } else {
                    if php_zend_type_core::ptr_is_absent(buf.is_null()) {
                        buf = (if 0 != 0 {
                            if (*result).longreadlen + 1 as zend_long <= 8 as zend_long {
                                _emalloc_8()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 16 as zend_long
                            {
                                _emalloc_16()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 24 as zend_long
                            {
                                _emalloc_24()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 32 as zend_long
                            {
                                _emalloc_32()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 40 as zend_long
                            {
                                _emalloc_40()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 48 as zend_long
                            {
                                _emalloc_48()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 56 as zend_long
                            {
                                _emalloc_56()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 64 as zend_long
                            {
                                _emalloc_64()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 80 as zend_long
                            {
                                _emalloc_80()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 96 as zend_long
                            {
                                _emalloc_96()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 112 as zend_long
                            {
                                _emalloc_112()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 128 as zend_long
                            {
                                _emalloc_128()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 160 as zend_long
                            {
                                _emalloc_160()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 192 as zend_long
                            {
                                _emalloc_192()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 224 as zend_long
                            {
                                _emalloc_224()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 256 as zend_long
                            {
                                _emalloc_256()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 320 as zend_long
                            {
                                _emalloc_320()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 384 as zend_long
                            {
                                _emalloc_384()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 448 as zend_long
                            {
                                _emalloc_448()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 512 as zend_long
                            {
                                _emalloc_512()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 640 as zend_long
                            {
                                _emalloc_640()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 768 as zend_long
                            {
                                _emalloc_768()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 896 as zend_long
                            {
                                _emalloc_896()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 1024 as zend_long
                            {
                                _emalloc_1024()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 1280 as zend_long
                            {
                                _emalloc_1280()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 1536 as zend_long
                            {
                                _emalloc_1536()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 1792 as zend_long
                            {
                                _emalloc_1792()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 2048 as zend_long
                            {
                                _emalloc_2048()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 2560 as zend_long
                            {
                                _emalloc_2560()
                            } else if (*result).longreadlen + 1 as zend_long
                                <= 3072 as zend_long
                            {
                                _emalloc_3072()
                            } else if ((*result).longreadlen + 1 as zend_long) as size_t
                                <= ZEND_MM_MAX_LARGE_SIZE
                            {
                                _emalloc_large(
                                    ((*result).longreadlen + 1 as zend_long) as size_t,
                                )
                            } else {
                                _emalloc_huge(
                                    ((*result).longreadlen + 1 as zend_long) as size_t,
                                )
                            }
                        } else {
                            _emalloc(((*result).longreadlen + 1 as zend_long) as size_t)
                        }) as *mut ::core::ffi::c_char;
                    }
                    rc = SQLGetData(
                        (*result).stmt as SQLHSTMT,
                        (i + 1 as ::core::ffi::c_int) as SQLUSMALLINT,
                        sql_c_type,
                        buf as SQLPOINTER,
                        (*result).longreadlen as SQLLEN + 1 as SQLLEN,
                        &raw mut (*(*result).values.offset(i as isize)).vallen,
                    ) as RETCODE;
                    if rc as ::core::ffi::c_int == SQL_ERROR {
                        odbc_sql_error(
                            (*result).conn_ptr,
                            (*result).stmt,
                            b"SQLGetData\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                        );
                        _efree(buf as *mut ::core::ffi::c_void);
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        return;
                    }
                    if rc as ::core::ffi::c_int == SQL_SUCCESS_WITH_INFO {
                        let mut __z_1: *mut zval = &raw mut tmp;
                        let mut __s_1: *mut zend_string = zend_string_init(
                            buf,
                            (*result).longreadlen as size_t,
                            0 as ::core::ffi::c_int != 0,
                        ) as *mut zend_string;
                        (*__z_1).value.str_0 = __s_1 as *mut zend_string;
                        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
                    } else if rc as ::core::ffi::c_int != SQL_SUCCESS {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Cannot get data of column #%d (retcode %u)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i + 1 as ::core::ffi::c_int,
                            rc as ::core::ffi::c_int,
                        );
                        tmp.u1.type_info = IS_FALSE as uint32_t;
                    } else if (*(*result).values.offset(i as isize)).vallen
                        == SQL_NULL_DATA as SQLLEN
                    {
                        tmp.u1.type_info = IS_NULL as uint32_t;
                    } else if (*(*result).values.offset(i as isize)).vallen
                        == SQL_NO_TOTAL as SQLLEN
                    {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Cannot get data of column #%d (driver cannot determine length)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            i + 1 as ::core::ffi::c_int,
                        );
                        tmp.u1.type_info = IS_FALSE as uint32_t;
                    } else {
                        let mut __z_2: *mut zval = &raw mut tmp;
                        let mut __s_2: *mut zend_string = zend_string_init(
                            buf,
                            (*(*result).values.offset(i as isize)).vallen as size_t,
                            0 as ::core::ffi::c_int != 0,
                        ) as *mut zend_string;
                        (*__z_2).value.str_0 = __s_2 as *mut zend_string;
                        (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
                    }
                }
            }
            _ => {}
        }
        zend_hash_index_update(
            (*pv_res_arr).value.arr as *mut HashTable,
            i as zend_ulong,
            &raw mut tmp,
        );
        i += 1;
    }
    if php_zend_type_core::ptr_is_present(buf.is_null()) {
        _efree(buf as *mut ::core::ffi::c_void);
    }
    let mut __z_4: *mut zval = return_value;
    (*__z_4).value.lval = (*result).numcols as zend_long;
    (*__z_4).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_fetch_row(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut rc: RETCODE = 0;
    let mut pv_res: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut pv_row: zend_long = 0 as zend_long;
    let mut pv_row_is_null: bool = true_0 != 0;
    let mut crow: SQLULEN = 0;
    let mut RowStatus: [SQLUSMALLINT; 1] = [0; 1];
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|l!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_res,
        odbc_result_ce,
        &raw mut pv_row,
        &raw mut pv_row_is_null,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    result = odbc_result_from_obj((*pv_res).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*result).conn_ptr.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if !pv_row_is_null && pv_row < 1 as zend_long {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Argument #3 ($row) must be greater than or equal to 1\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::value_is_zero((*result).numcols as ::core::ffi::c_int) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"No tuples available at this result index\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::value_is_nonzero((*result).fetch_abs) {
        if !pv_row_is_null {
            rc = SQLExtendedFetch(
                (*result).stmt as SQLHSTMT,
                SQL_FETCH_ABSOLUTE as SQLUSMALLINT,
                pv_row as SQLLEN,
                &raw mut crow,
                &raw mut RowStatus as *mut SQLUSMALLINT,
            ) as RETCODE;
        } else {
            rc = SQLExtendedFetch(
                (*result).stmt as SQLHSTMT,
                SQL_FETCH_NEXT as SQLUSMALLINT,
                1 as SQLLEN,
                &raw mut crow,
                &raw mut RowStatus as *mut SQLUSMALLINT,
            ) as RETCODE;
        }
    } else {
        rc = SQLFetch((*result).stmt as SQLHSTMT) as RETCODE;
    }
    if rc as ::core::ffi::c_int != SQL_SUCCESS
        && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
    {
        if rc as ::core::ffi::c_int == SQL_ERROR {
            odbc_sql_error(
                (*result).conn_ptr,
                (*result).stmt,
                b"SQLExtendedFetch\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if !pv_row_is_null {
        (*result).fetched = pv_row as SQLLEN as ::core::ffi::c_int;
    } else {
        (*result).fetched += 1;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_result(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut field: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut field_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut pv_field_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut pv_field_long: zend_long = 0;
    let mut field_ind: ::core::ffi::c_int = 0;
    let mut sql_c_type: SQLSMALLINT = SQL_C_CHAR as SQLSMALLINT;
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut rc: RETCODE = 0;
    let mut fieldsize: SQLLEN = 0;
    let mut pv_res: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut crow: SQLULEN = 0;
    let mut RowStatus: [SQLUSMALLINT; 1] = [0; 1];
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
    let mut current_block_73: u64;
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
                current_block_73 = 17167606947040001567;
            } else {
                current_block_73 = 11194104282611034094;
            }
        } else {
            current_block_73 = 11194104282611034094;
        }
        match current_block_73 {
            17167606947040001567 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut pv_res,
                    odbc_result_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(odbc_result_ce.is_null()) {
                        _error = &raw mut (*(*odbc_result_ce).name).val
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
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_73 = 17167606947040001567;
                        } else {
                            current_block_73 = 7343950298149844727;
                        }
                    } else {
                        current_block_73 = 7343950298149844727;
                    }
                    match current_block_73 {
                        17167606947040001567 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str_or_long(
                                _arg,
                                &raw mut pv_field_str,
                                &raw mut pv_field_long,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING_OR_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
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
    if php_zend_type_core::ptr_is_present(pv_field_str.is_null()) {
        field = &raw mut (*pv_field_str).val as *mut ::core::ffi::c_char;
        field_ind = -(1 as ::core::ffi::c_int);
    } else {
        field = ::core::ptr::null_mut::<::core::ffi::c_char>();
        field_ind = pv_field_long as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    }
    result = odbc_result_from_obj((*pv_res).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*result).conn_ptr.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero((*result).numcols as ::core::ffi::c_int) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"No tuples available at this result index\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(field.is_null()) {
        if php_zend_type_core::ptr_is_absent((*result).values.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Result set contains no data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        i = 0 as ::core::ffi::c_int;
        while i < (*result).numcols as ::core::ffi::c_int {
            if strcasecmp(
                &raw mut (*(*result).values.offset(i as isize)).name
                    as *mut ::core::ffi::c_char,
                field,
            ) == 0
            {
                field_ind = i;
                break;
            } else {
                i += 1;
            }
        }
        if field_ind < 0 as ::core::ffi::c_int {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Field %s not found\0" as *const u8 as *const ::core::ffi::c_char,
                field,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    } else if field_ind >= (*result).numcols as ::core::ffi::c_int
        || field_ind < 0 as ::core::ffi::c_int
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Field index is larger than the number of fields\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if (*result).fetched == 0 as ::core::ffi::c_int {
        if php_zend_type_core::value_is_nonzero((*result).fetch_abs) {
            rc = SQLExtendedFetch(
                (*result).stmt as SQLHSTMT,
                SQL_FETCH_NEXT as SQLUSMALLINT,
                1 as SQLLEN,
                &raw mut crow,
                &raw mut RowStatus as *mut SQLUSMALLINT,
            ) as RETCODE;
        } else {
            rc = SQLFetch((*result).stmt as SQLHSTMT) as RETCODE;
        }
        if rc as ::core::ffi::c_int != SQL_SUCCESS
            && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
        {
            if rc as ::core::ffi::c_int == SQL_ERROR {
                odbc_sql_error(
                    (*result).conn_ptr,
                    (*result).stmt,
                    b"SQLExtendedFetch\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                );
            }
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        (*result).fetched += 1;
    }
    let mut current_block_252: u64;
    match (*(*result).values.offset(field_ind as isize)).coltype {
        -2 | -3 | -4 => {
            if (*result).binmode <= 1 as ::core::ffi::c_int {
                sql_c_type = SQL_C_BINARY as SQLSMALLINT;
            }
            if (*result).binmode <= 0 as ::core::ffi::c_int {
                current_block_252 = 5583171084533732733;
            } else {
                current_block_252 = 15524239674911745723;
            }
        }
        -1 | -10 => {
            current_block_252 = 15524239674911745723;
        }
        _ => {
            if (*(*result).values.offset(field_ind as isize)).vallen
                == SQL_NULL_DATA as SQLLEN
            {
                (*return_value).u1.type_info = IS_NULL as uint32_t;
                return;
            } else if (*(*result).values.offset(field_ind as isize)).vallen
                == SQL_NO_TOTAL as SQLLEN
            {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Cannot get data of column #%d (driver cannot determine length)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    field_ind + 1 as ::core::ffi::c_int,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            } else {
                let mut str_len: SQLLEN = (*(*result).values.offset(field_ind as isize))
                    .vallen;
                if str_len > (*(*result).values.offset(field_ind as isize)).value_max_len
                {
                    str_len = (*(*result).values.offset(field_ind as isize))
                        .value_max_len;
                }
                let mut __z_2: *mut zval = return_value;
                let mut __s_0: *mut zend_string = zend_string_init(
                    (*(*result).values.offset(field_ind as isize)).value,
                    str_len as size_t,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_2).value.str_0 = __s_0 as *mut zend_string;
                (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
                return;
            }
        }
    }
    match current_block_252 {
        15524239674911745723 => {
            if (*(*result).values.offset(field_ind as isize)).coltype
                == SQL_LONGVARBINARY as SQLLEN
                || (*(*result).values.offset(field_ind as isize)).coltype
                    == SQL_LONGVARCHAR as SQLLEN
                || (*(*result).values.offset(field_ind as isize)).coltype
                    == SQL_WLONGVARCHAR as SQLLEN
            {
                if php_zend_type_core::value_is_nonpositive((*result).longreadlen) {
                    current_block_252 = 5583171084533732733;
                } else {
                    fieldsize = (*result).longreadlen as SQLLEN;
                    current_block_252 = 7198204517578597543;
                }
            } else {
                SQLColAttribute(
                    (*result).stmt as SQLHSTMT,
                    (field_ind + 1 as ::core::ffi::c_int) as SQLUSMALLINT,
                    (if sql_c_type as ::core::ffi::c_int == SQL_C_BINARY {
                        SQL_COLUMN_LENGTH
                    } else {
                        SQL_COLUMN_DISPLAY_SIZE
                    }) as SQLUSMALLINT,
                    NULL_1,
                    0 as SQLSMALLINT,
                    ::core::ptr::null_mut::<SQLSMALLINT>(),
                    &raw mut fieldsize,
                );
                current_block_252 = 7198204517578597543;
            }
            match current_block_252 {
                5583171084533732733 => {}
                _ => {
                    fieldsize = (if php_zend_type_core::value_is_nonpositive((*result).longreadlen) {
                        4096 as zend_long
                    } else {
                        (*result).longreadlen
                    }) as SQLLEN;
                    field_str = zend_string_alloc(
                        fieldsize as size_t,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    rc = SQLGetData(
                        (*result).stmt as SQLHSTMT,
                        (field_ind + 1 as ::core::ffi::c_int) as SQLUSMALLINT,
                        sql_c_type,
                        &raw mut (*field_str).val as *mut ::core::ffi::c_char
                            as SQLPOINTER,
                        fieldsize,
                        &raw mut (*(*result).values.offset(field_ind as isize)).vallen,
                    ) as RETCODE;
                    if rc as ::core::ffi::c_int == SQL_ERROR {
                        odbc_sql_error(
                            (*result).conn_ptr,
                            (*result).stmt,
                            b"SQLGetData\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                        );
                        zend_string_efree(field_str as *mut zend_string);
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        return;
                    }
                    if rc as ::core::ffi::c_int != SQL_SUCCESS
                        && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
                    {
                        zend_string_efree(field_str as *mut zend_string);
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Cannot get data of column #%d (retcode %u)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            field_ind + 1 as ::core::ffi::c_int,
                            rc as ::core::ffi::c_int,
                        );
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        return;
                    } else if (*(*result).values.offset(field_ind as isize)).vallen
                        == SQL_NULL_DATA as SQLLEN
                    {
                        zend_string_efree(field_str as *mut zend_string);
                        (*return_value).u1.type_info = IS_NULL as uint32_t;
                        return;
                    } else if (*(*result).values.offset(field_ind as isize)).vallen
                        == SQL_NO_TOTAL as SQLLEN
                    {
                        zend_string_efree(field_str as *mut zend_string);
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Cannot get data of column #%d (driver cannot determine length)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            field_ind + 1 as ::core::ffi::c_int,
                        );
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        return;
                    }
                    if (*(*result).values.offset(field_ind as isize)).coltype
                        == SQL_LONGVARCHAR as SQLLEN
                        || (*(*result).values.offset(field_ind as isize)).coltype
                            == SQL_WLONGVARCHAR as SQLLEN
                    {
                        fieldsize -= 1 as SQLLEN;
                    }
                    if rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO {
                        field_str = zend_string_truncate(
                            field_str as *mut zend_string,
                            (*(*result).values.offset(field_ind as isize)).vallen
                                as size_t,
                            0 as ::core::ffi::c_int != 0,
                        ) as *mut zend_string;
                    }
                    *(&raw mut (*field_str).val as *mut ::core::ffi::c_char)
                        .offset((*field_str).len as isize) = '\0' as i32
                        as ::core::ffi::c_char;
                    let mut __z_1: *mut zval = return_value;
                    let mut __s: *mut zend_string = field_str;
                    (*__z_1).value.str_0 = __s as *mut zend_string;
                    (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
                    return;
                }
            }
        }
        _ => {}
    }
    fieldsize = (if sql_c_type as ::core::ffi::c_int == SQL_C_CHAR {
        4096 as ::core::ffi::c_int
    } else {
        4095 as ::core::ffi::c_int
    }) as SQLLEN;
    field = (if 0 != 0 {
        if fieldsize <= 8 as SQLLEN {
            _emalloc_8()
        } else if fieldsize <= 16 as SQLLEN {
            _emalloc_16()
        } else if fieldsize <= 24 as SQLLEN {
            _emalloc_24()
        } else if fieldsize <= 32 as SQLLEN {
            _emalloc_32()
        } else if fieldsize <= 40 as SQLLEN {
            _emalloc_40()
        } else if fieldsize <= 48 as SQLLEN {
            _emalloc_48()
        } else if fieldsize <= 56 as SQLLEN {
            _emalloc_56()
        } else if fieldsize <= 64 as SQLLEN {
            _emalloc_64()
        } else if fieldsize <= 80 as SQLLEN {
            _emalloc_80()
        } else if fieldsize <= 96 as SQLLEN {
            _emalloc_96()
        } else if fieldsize <= 112 as SQLLEN {
            _emalloc_112()
        } else if fieldsize <= 128 as SQLLEN {
            _emalloc_128()
        } else if fieldsize <= 160 as SQLLEN {
            _emalloc_160()
        } else if fieldsize <= 192 as SQLLEN {
            _emalloc_192()
        } else if fieldsize <= 224 as SQLLEN {
            _emalloc_224()
        } else if fieldsize <= 256 as SQLLEN {
            _emalloc_256()
        } else if fieldsize <= 320 as SQLLEN {
            _emalloc_320()
        } else if fieldsize <= 384 as SQLLEN {
            _emalloc_384()
        } else if fieldsize <= 448 as SQLLEN {
            _emalloc_448()
        } else if fieldsize <= 512 as SQLLEN {
            _emalloc_512()
        } else if fieldsize <= 640 as SQLLEN {
            _emalloc_640()
        } else if fieldsize <= 768 as SQLLEN {
            _emalloc_768()
        } else if fieldsize <= 896 as SQLLEN {
            _emalloc_896()
        } else if fieldsize <= 1024 as SQLLEN {
            _emalloc_1024()
        } else if fieldsize <= 1280 as SQLLEN {
            _emalloc_1280()
        } else if fieldsize <= 1536 as SQLLEN {
            _emalloc_1536()
        } else if fieldsize <= 1792 as SQLLEN {
            _emalloc_1792()
        } else if fieldsize <= 2048 as SQLLEN {
            _emalloc_2048()
        } else if fieldsize <= 2560 as SQLLEN {
            _emalloc_2560()
        } else if fieldsize <= 3072 as SQLLEN {
            _emalloc_3072()
        } else if fieldsize as size_t <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(fieldsize as size_t)
        } else {
            _emalloc_huge(fieldsize as size_t)
        }
    } else {
        _emalloc(fieldsize as size_t)
    }) as *mut ::core::ffi::c_char;
    loop {
        rc = SQLGetData(
            (*result).stmt as SQLHSTMT,
            (field_ind + 1 as ::core::ffi::c_int) as SQLUSMALLINT,
            sql_c_type,
            field as SQLPOINTER,
            fieldsize,
            &raw mut (*(*result).values.offset(field_ind as isize)).vallen,
        ) as RETCODE;
        if rc as ::core::ffi::c_int == SQL_ERROR {
            odbc_sql_error(
                (*result).conn_ptr,
                (*result).stmt,
                b"SQLGetData\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
            _efree(field as *mut ::core::ffi::c_void);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        if rc as ::core::ffi::c_int != SQL_SUCCESS
            && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Cannot get data of column #%d (retcode %u)\0" as *const u8
                    as *const ::core::ffi::c_char,
                field_ind + 1 as ::core::ffi::c_int,
                rc as ::core::ffi::c_int,
            );
            _efree(field as *mut ::core::ffi::c_void);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        if (*(*result).values.offset(field_ind as isize)).vallen
            == SQL_NULL_DATA as SQLLEN
        {
            _efree(field as *mut ::core::ffi::c_void);
            (*return_value).u1.type_info = IS_NULL as uint32_t;
            return;
        } else if (*(*result).values.offset(field_ind as isize)).vallen
            == SQL_NO_TOTAL as SQLLEN
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Cannot get data of column #%d (driver cannot determine length)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                field_ind + 1 as ::core::ffi::c_int,
            );
            _efree(field as *mut ::core::ffi::c_void);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        php_output_write(
            field,
            (if php_zend_type_core::value_is_one(rc as ::core::ffi::c_int) {
                4095 as SQLLEN
            } else {
                (*(*result).values.offset(field_ind as isize)).vallen
            }) as size_t,
        );
        if rc as ::core::ffi::c_int == SQL_SUCCESS {
            _efree(field as *mut ::core::ffi::c_void);
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_result_all(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut rc: RETCODE = 0;
    let mut pv_res: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut pv_format: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut i: size_t = 0;
    let mut pv_format_len: size_t = 0 as size_t;
    let mut sql_c_type: SQLSMALLINT = 0;
    let mut crow: SQLULEN = 0;
    let mut RowStatus: [SQLUSMALLINT; 1] = [0; 1];
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_res,
        odbc_result_ce,
        &raw mut pv_format,
        &raw mut pv_format_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    result = odbc_result_from_obj((*pv_res).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*result).conn_ptr.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero((*result).numcols as ::core::ffi::c_int) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"No tuples available at this result index\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::value_is_nonzero((*result).fetch_abs) {
        rc = SQLExtendedFetch(
            (*result).stmt as SQLHSTMT,
            SQL_FETCH_NEXT as SQLUSMALLINT,
            1 as SQLLEN,
            &raw mut crow,
            &raw mut RowStatus as *mut SQLUSMALLINT,
        ) as RETCODE;
    } else {
        rc = SQLFetch((*result).stmt as SQLHSTMT) as RETCODE;
    }
    if rc as ::core::ffi::c_int != SQL_SUCCESS
        && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
    {
        php_printf(
            b"<h2>No rows found</h2>\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = 0 as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(pv_format.is_null()) {
        php_printf(
            b"<table %s ><tr>\0" as *const u8 as *const ::core::ffi::c_char,
            pv_format,
        );
    } else {
        php_printf(b"<table><tr>\0" as *const u8 as *const ::core::ffi::c_char);
    }
    i = 0 as size_t;
    while i < (*result).numcols as size_t {
        php_printf(
            b"<th>%s</th>\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*result).values.offset(i as isize)).name
                as *mut ::core::ffi::c_char,
        );
        i = i.wrapping_add(1);
    }
    php_printf(b"</tr>\n\0" as *const u8 as *const ::core::ffi::c_char);
    while rc as ::core::ffi::c_int == SQL_SUCCESS
        || rc as ::core::ffi::c_int == SQL_SUCCESS_WITH_INFO
    {
        (*result).fetched += 1;
        php_printf(b"<tr>\0" as *const u8 as *const ::core::ffi::c_char);
        i = 0 as size_t;
        while i < (*result).numcols as size_t {
            sql_c_type = SQL_C_CHAR as SQLSMALLINT;
            let mut current_block_110: u64;
            match (*(*result).values.offset(i as isize)).coltype {
                -2 | -3 | -4 => {
                    if (*result).binmode <= 0 as ::core::ffi::c_int {
                        php_printf(
                            b"<td>Not printable</td>\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        current_block_110 = 2362946907345824597;
                    } else {
                        if (*result).binmode <= 1 as ::core::ffi::c_int {
                            sql_c_type = SQL_C_BINARY as SQLSMALLINT;
                        }
                        current_block_110 = 17545539947074517465;
                    }
                }
                -1 | -10 => {
                    current_block_110 = 17545539947074517465;
                }
                _ => {
                    if (*(*result).values.offset(i as isize)).vallen
                        == SQL_NULL_DATA as SQLLEN
                    {
                        php_printf(
                            b"<td>NULL</td>\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    } else if (*(*result).values.offset(i as isize)).vallen
                        == SQL_NO_TOTAL as SQLLEN
                    {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Cannot get data of column #%zu (driver cannot determine length)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            i.wrapping_add(1 as size_t),
                        );
                        php_printf(
                            b"<td>FALSE</td>\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    } else {
                        php_printf(
                            b"<td>%s</td>\0" as *const u8 as *const ::core::ffi::c_char,
                            (*(*result).values.offset(i as isize)).value,
                        );
                    }
                    current_block_110 = 2362946907345824597;
                }
            }
            match current_block_110 {
                17545539947074517465 => {
                    if ((*(*result).values.offset(i as isize)).coltype
                        == SQL_LONGVARBINARY as SQLLEN
                        || (*(*result).values.offset(i as isize)).coltype
                            == SQL_LONGVARCHAR as SQLLEN
                        || (*(*result).values.offset(i as isize)).coltype
                            == SQL_WLONGVARCHAR as SQLLEN)
                        && php_zend_type_core::value_is_nonpositive((*result).longreadlen)
                    {
                        php_printf(
                            b"<td>Not printable</td>\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    } else {
                        if php_zend_type_core::ptr_is_absent(buf.is_null()) {
                            buf = (if 0 != 0 {
                                if (*result).longreadlen <= 8 as zend_long {
                                    _emalloc_8()
                                } else if (*result).longreadlen <= 16 as zend_long {
                                    _emalloc_16()
                                } else if (*result).longreadlen <= 24 as zend_long {
                                    _emalloc_24()
                                } else if (*result).longreadlen <= 32 as zend_long {
                                    _emalloc_32()
                                } else if (*result).longreadlen <= 40 as zend_long {
                                    _emalloc_40()
                                } else if (*result).longreadlen <= 48 as zend_long {
                                    _emalloc_48()
                                } else if (*result).longreadlen <= 56 as zend_long {
                                    _emalloc_56()
                                } else if (*result).longreadlen <= 64 as zend_long {
                                    _emalloc_64()
                                } else if (*result).longreadlen <= 80 as zend_long {
                                    _emalloc_80()
                                } else if (*result).longreadlen <= 96 as zend_long {
                                    _emalloc_96()
                                } else if (*result).longreadlen <= 112 as zend_long {
                                    _emalloc_112()
                                } else if (*result).longreadlen <= 128 as zend_long {
                                    _emalloc_128()
                                } else if (*result).longreadlen <= 160 as zend_long {
                                    _emalloc_160()
                                } else if (*result).longreadlen <= 192 as zend_long {
                                    _emalloc_192()
                                } else if (*result).longreadlen <= 224 as zend_long {
                                    _emalloc_224()
                                } else if (*result).longreadlen <= 256 as zend_long {
                                    _emalloc_256()
                                } else if (*result).longreadlen <= 320 as zend_long {
                                    _emalloc_320()
                                } else if (*result).longreadlen <= 384 as zend_long {
                                    _emalloc_384()
                                } else if (*result).longreadlen <= 448 as zend_long {
                                    _emalloc_448()
                                } else if (*result).longreadlen <= 512 as zend_long {
                                    _emalloc_512()
                                } else if (*result).longreadlen <= 640 as zend_long {
                                    _emalloc_640()
                                } else if (*result).longreadlen <= 768 as zend_long {
                                    _emalloc_768()
                                } else if (*result).longreadlen <= 896 as zend_long {
                                    _emalloc_896()
                                } else if (*result).longreadlen <= 1024 as zend_long {
                                    _emalloc_1024()
                                } else if (*result).longreadlen <= 1280 as zend_long {
                                    _emalloc_1280()
                                } else if (*result).longreadlen <= 1536 as zend_long {
                                    _emalloc_1536()
                                } else if (*result).longreadlen <= 1792 as zend_long {
                                    _emalloc_1792()
                                } else if (*result).longreadlen <= 2048 as zend_long {
                                    _emalloc_2048()
                                } else if (*result).longreadlen <= 2560 as zend_long {
                                    _emalloc_2560()
                                } else if (*result).longreadlen <= 3072 as zend_long {
                                    _emalloc_3072()
                                } else if (*result).longreadlen as size_t
                                    <= ZEND_MM_MAX_LARGE_SIZE
                                {
                                    _emalloc_large((*result).longreadlen as size_t)
                                } else {
                                    _emalloc_huge((*result).longreadlen as size_t)
                                }
                            } else {
                                _emalloc((*result).longreadlen as size_t)
                            }) as *mut ::core::ffi::c_char;
                        }
                        rc = SQLGetData(
                            (*result).stmt as SQLHSTMT,
                            i.wrapping_add(1 as size_t) as SQLUSMALLINT,
                            sql_c_type,
                            buf as SQLPOINTER,
                            (*result).longreadlen as SQLLEN,
                            &raw mut (*(*result).values.offset(i as isize)).vallen,
                        ) as RETCODE;
                        php_printf(b"<td>\0" as *const u8 as *const ::core::ffi::c_char);
                        if rc as ::core::ffi::c_int == SQL_ERROR {
                            odbc_sql_error(
                                (*result).conn_ptr,
                                (*result).stmt,
                                b"SQLGetData\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                            );
                            php_printf(
                                b"</td></tr></table>\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            _efree(buf as *mut ::core::ffi::c_void);
                            (*return_value).u1.type_info = IS_FALSE as uint32_t;
                            return;
                        }
                        if rc as ::core::ffi::c_int == SQL_SUCCESS_WITH_INFO {
                            if (*(*result).values.offset(i as isize)).vallen
                                == SQL_NO_TOTAL as SQLLEN
                            {
                                php_printf(
                                    b"</td></tr></table>\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"Cannot get data of column #%zu (driver cannot determine length)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    i.wrapping_add(1 as size_t),
                                );
                                _efree(buf as *mut ::core::ffi::c_void);
                                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                                return;
                            } else {
                                php_output_write(buf, (*result).longreadlen as size_t);
                            }
                            current_block_110 = 8102658916883067714;
                        } else if rc as ::core::ffi::c_int != SQL_SUCCESS {
                            php_printf(
                                b"</td></tr></table>\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Cannot get data of column #%zu (retcode %u)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                i.wrapping_add(1 as size_t),
                                rc as ::core::ffi::c_int,
                            );
                            _efree(buf as *mut ::core::ffi::c_void);
                            (*return_value).u1.type_info = IS_FALSE as uint32_t;
                            return;
                        } else if (*(*result).values.offset(i as isize)).vallen
                            == SQL_NULL_DATA as SQLLEN
                        {
                            php_printf(
                                b"<td>NULL</td>\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            current_block_110 = 2362946907345824597;
                        } else {
                            php_output_write(
                                buf,
                                (*(*result).values.offset(i as isize)).vallen as size_t,
                            );
                            current_block_110 = 8102658916883067714;
                        }
                        match current_block_110 {
                            2362946907345824597 => {}
                            _ => {
                                php_printf(
                                    b"</td>\0" as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        }
                    }
                }
                _ => {}
            }
            i = i.wrapping_add(1);
        }
        php_printf(b"</tr>\n\0" as *const u8 as *const ::core::ffi::c_char);
        if php_zend_type_core::value_is_nonzero((*result).fetch_abs) {
            rc = SQLExtendedFetch(
                (*result).stmt as SQLHSTMT,
                SQL_FETCH_NEXT as SQLUSMALLINT,
                1 as SQLLEN,
                &raw mut crow,
                &raw mut RowStatus as *mut SQLUSMALLINT,
            ) as RETCODE;
        } else {
            rc = SQLFetch((*result).stmt as SQLHSTMT) as RETCODE;
        }
    }
    php_printf(b"</table>\n\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_present(buf.is_null()) {
        _efree(buf as *mut ::core::ffi::c_void);
    }
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval = (*result).fetched as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_free_result(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pv_res: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_res,
        odbc_result_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    result = odbc_result_from_obj((*pv_res).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*result).conn_ptr.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    odbc_result_free(result);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_connect(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    odbc_do_connect(execute_data, return_value, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_pconnect(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    odbc_do_connect(execute_data, return_value, 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn odbc_sqlconnect(
    mut zv: *mut zval,
    mut db: *mut ::core::ffi::c_char,
    mut uid: *mut ::core::ffi::c_char,
    mut pwd: *mut ::core::ffi::c_char,
    mut cur_opt: ::core::ffi::c_int,
    mut persistent: bool,
    mut hash: *mut ::core::ffi::c_char,
    mut hash_len: ::core::ffi::c_int,
) -> bool {
    let mut rc: RETCODE = 0;
    let mut ret: SQLRETURN = 0;
    let mut link: *mut odbc_link = ::core::ptr::null_mut::<odbc_link>();
    object_init_ex(zv, odbc_connection_ce);
    link = odbc_link_from_obj((*zv).value.obj as *mut zend_object);
    (*link).connection = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_calloc(1 as size_t, ::core::mem::size_of::<odbc_connection>() as size_t)
    } else {
        _ecalloc(1 as size_t, ::core::mem::size_of::<odbc_connection>() as size_t)
    }) as *mut odbc_connection;
    _zend_hash_init(
        &raw mut (*(*link).connection).results,
        0 as uint32_t,
        None,
        1 as ::core::ffi::c_int != 0,
    );
    (*link).persistent = persistent;
    (*link).hash = zend_string_init(hash, hash_len as size_t, persistent)
        as *mut zend_string;
    persistent;
    ret = SQLAllocEnv(&raw mut (*(*link).connection).henv);
    if ret as ::core::ffi::c_int != SQL_SUCCESS
        && ret as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
    {
        odbc_sql_error(
            (*link).connection,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLAllocEnv\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    ret = SQLAllocConnect(
        (*(*link).connection).henv as SQLHENV,
        &raw mut (*(*link).connection).hdbc,
    );
    if ret as ::core::ffi::c_int != SQL_SUCCESS
        && ret as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
    {
        odbc_sql_error(
            (*link).connection,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLAllocConnect\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    if cur_opt as ::core::ffi::c_ulong != SQL_CUR_DEFAULT {
        rc = SQLSetConnectAttr(
            (*(*link).connection).hdbc as SQLHDBC,
            SQL_ATTR_ODBC_CURSORS,
            cur_opt as intptr_t as SQLPOINTER,
            0 as SQLINTEGER,
        ) as RETCODE;
        if rc as ::core::ffi::c_int != SQL_SUCCESS {
            odbc_sql_error(
                (*link).connection,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                b"SQLSetConnectOption\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
            return false_0 != 0;
        }
    }
    let mut direct: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut dsnbuf: [SQLCHAR; 1024] = [0; 1024];
    let mut dsnbuflen: ::core::ffi::c_short = 0;
    let mut ldb: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if !strstr(db, b"=\0" as *const u8 as *const ::core::ffi::c_char).is_null() {
        direct = 1 as ::core::ffi::c_int;
        let mut db_len: size_t = strlen(db);
        let mut db_end: *mut ::core::ffi::c_char = db.offset(db_len as isize);
        let mut use_uid_arg: bool = php_zend_type_core::ptr_is_present(uid.is_null())
            && zend_memnistr(
                    db,
                    b"uid=\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"uid=\0" as *const u8 as *const ::core::ffi::c_char),
                    db_end,
                )
                .is_null();
        let mut use_pwd_arg: bool = php_zend_type_core::ptr_is_present(pwd.is_null())
            && zend_memnistr(
                    db,
                    b"pwd=\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"pwd=\0" as *const u8 as *const ::core::ffi::c_char),
                    db_end,
                )
                .is_null();
        if php_zend_type_core::value_is_nonzero(use_uid_arg as ::core::ffi::c_int)
            || php_zend_type_core::value_is_nonzero(use_pwd_arg as ::core::ffi::c_int)
        {
            let mut base_len: size_t = db_len;
            if php_zend_type_core::value_is_positive(base_len)
                && *db.offset(base_len.wrapping_sub(1 as size_t) as isize)
                    as ::core::ffi::c_int == ';' as i32
            {
                base_len = base_len.wrapping_sub(1);
            }
            let mut uid_quoted: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut pwd_quoted: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut should_quote_uid: bool = false;
            let mut should_quote_pwd: bool = false;
            if use_uid_arg {
                should_quote_uid = !php_odbc_connstr_is_quoted(uid)
                    && php_zend_type_core::value_is_nonzero(php_odbc_connstr_should_quote(uid) as ::core::ffi::c_int);
                if should_quote_uid {
                    let mut estimated_length: size_t = php_odbc_connstr_estimate_quote_length(
                        uid,
                    );
                    uid_quoted = (if 0 != 0 {
                        if estimated_length <= 8 as size_t {
                            _emalloc_8()
                        } else if estimated_length <= 16 as size_t {
                            _emalloc_16()
                        } else if estimated_length <= 24 as size_t {
                            _emalloc_24()
                        } else if estimated_length <= 32 as size_t {
                            _emalloc_32()
                        } else if estimated_length <= 40 as size_t {
                            _emalloc_40()
                        } else if estimated_length <= 48 as size_t {
                            _emalloc_48()
                        } else if estimated_length <= 56 as size_t {
                            _emalloc_56()
                        } else if estimated_length <= 64 as size_t {
                            _emalloc_64()
                        } else if estimated_length <= 80 as size_t {
                            _emalloc_80()
                        } else if estimated_length <= 96 as size_t {
                            _emalloc_96()
                        } else if estimated_length <= 112 as size_t {
                            _emalloc_112()
                        } else if estimated_length <= 128 as size_t {
                            _emalloc_128()
                        } else if estimated_length <= 160 as size_t {
                            _emalloc_160()
                        } else if estimated_length <= 192 as size_t {
                            _emalloc_192()
                        } else if estimated_length <= 224 as size_t {
                            _emalloc_224()
                        } else if estimated_length <= 256 as size_t {
                            _emalloc_256()
                        } else if estimated_length <= 320 as size_t {
                            _emalloc_320()
                        } else if estimated_length <= 384 as size_t {
                            _emalloc_384()
                        } else if estimated_length <= 448 as size_t {
                            _emalloc_448()
                        } else if estimated_length <= 512 as size_t {
                            _emalloc_512()
                        } else if estimated_length <= 640 as size_t {
                            _emalloc_640()
                        } else if estimated_length <= 768 as size_t {
                            _emalloc_768()
                        } else if estimated_length <= 896 as size_t {
                            _emalloc_896()
                        } else if estimated_length <= 1024 as size_t {
                            _emalloc_1024()
                        } else if estimated_length <= 1280 as size_t {
                            _emalloc_1280()
                        } else if estimated_length <= 1536 as size_t {
                            _emalloc_1536()
                        } else if estimated_length <= 1792 as size_t {
                            _emalloc_1792()
                        } else if estimated_length <= 2048 as size_t {
                            _emalloc_2048()
                        } else if estimated_length <= 2560 as size_t {
                            _emalloc_2560()
                        } else if estimated_length <= 3072 as size_t {
                            _emalloc_3072()
                        } else if estimated_length <= ZEND_MM_MAX_LARGE_SIZE {
                            _emalloc_large(estimated_length)
                        } else {
                            _emalloc_huge(estimated_length)
                        }
                    } else {
                        _emalloc(estimated_length)
                    }) as *mut ::core::ffi::c_char;
                    php_odbc_connstr_quote(uid_quoted, uid, estimated_length);
                } else {
                    uid_quoted = uid;
                }
                if !use_pwd_arg {
                    zend_spprintf(
                        &raw mut ldb,
                        0 as size_t,
                        b"%.*s;UID=%s;\0" as *const u8 as *const ::core::ffi::c_char,
                        base_len as ::core::ffi::c_int,
                        db,
                        uid_quoted,
                    );
                }
            }
            if use_pwd_arg {
                should_quote_pwd = !php_odbc_connstr_is_quoted(pwd)
                    && php_zend_type_core::value_is_nonzero(php_odbc_connstr_should_quote(pwd) as ::core::ffi::c_int);
                if should_quote_pwd {
                    let mut estimated_length_0: size_t = php_odbc_connstr_estimate_quote_length(
                        pwd,
                    );
                    pwd_quoted = (if 0 != 0 {
                        if estimated_length_0 <= 8 as size_t {
                            _emalloc_8()
                        } else if estimated_length_0 <= 16 as size_t {
                            _emalloc_16()
                        } else if estimated_length_0 <= 24 as size_t {
                            _emalloc_24()
                        } else if estimated_length_0 <= 32 as size_t {
                            _emalloc_32()
                        } else if estimated_length_0 <= 40 as size_t {
                            _emalloc_40()
                        } else if estimated_length_0 <= 48 as size_t {
                            _emalloc_48()
                        } else if estimated_length_0 <= 56 as size_t {
                            _emalloc_56()
                        } else if estimated_length_0 <= 64 as size_t {
                            _emalloc_64()
                        } else if estimated_length_0 <= 80 as size_t {
                            _emalloc_80()
                        } else if estimated_length_0 <= 96 as size_t {
                            _emalloc_96()
                        } else if estimated_length_0 <= 112 as size_t {
                            _emalloc_112()
                        } else if estimated_length_0 <= 128 as size_t {
                            _emalloc_128()
                        } else if estimated_length_0 <= 160 as size_t {
                            _emalloc_160()
                        } else if estimated_length_0 <= 192 as size_t {
                            _emalloc_192()
                        } else if estimated_length_0 <= 224 as size_t {
                            _emalloc_224()
                        } else if estimated_length_0 <= 256 as size_t {
                            _emalloc_256()
                        } else if estimated_length_0 <= 320 as size_t {
                            _emalloc_320()
                        } else if estimated_length_0 <= 384 as size_t {
                            _emalloc_384()
                        } else if estimated_length_0 <= 448 as size_t {
                            _emalloc_448()
                        } else if estimated_length_0 <= 512 as size_t {
                            _emalloc_512()
                        } else if estimated_length_0 <= 640 as size_t {
                            _emalloc_640()
                        } else if estimated_length_0 <= 768 as size_t {
                            _emalloc_768()
                        } else if estimated_length_0 <= 896 as size_t {
                            _emalloc_896()
                        } else if estimated_length_0 <= 1024 as size_t {
                            _emalloc_1024()
                        } else if estimated_length_0 <= 1280 as size_t {
                            _emalloc_1280()
                        } else if estimated_length_0 <= 1536 as size_t {
                            _emalloc_1536()
                        } else if estimated_length_0 <= 1792 as size_t {
                            _emalloc_1792()
                        } else if estimated_length_0 <= 2048 as size_t {
                            _emalloc_2048()
                        } else if estimated_length_0 <= 2560 as size_t {
                            _emalloc_2560()
                        } else if estimated_length_0 <= 3072 as size_t {
                            _emalloc_3072()
                        } else if estimated_length_0 <= ZEND_MM_MAX_LARGE_SIZE {
                            _emalloc_large(estimated_length_0)
                        } else {
                            _emalloc_huge(estimated_length_0)
                        }
                    } else {
                        _emalloc(estimated_length_0)
                    }) as *mut ::core::ffi::c_char;
                    php_odbc_connstr_quote(pwd_quoted, pwd, estimated_length_0);
                } else {
                    pwd_quoted = pwd;
                }
                if !use_uid_arg {
                    zend_spprintf(
                        &raw mut ldb,
                        0 as size_t,
                        b"%.*s;PWD=%s;\0" as *const u8 as *const ::core::ffi::c_char,
                        base_len as ::core::ffi::c_int,
                        db,
                        pwd_quoted,
                    );
                }
            }
            if php_zend_type_core::value_is_nonzero(use_uid_arg as ::core::ffi::c_int)
                && php_zend_type_core::value_is_nonzero(use_pwd_arg as ::core::ffi::c_int)
            {
                zend_spprintf(
                    &raw mut ldb,
                    0 as size_t,
                    b"%.*s;UID=%s;PWD=%s;\0" as *const u8 as *const ::core::ffi::c_char,
                    base_len as ::core::ffi::c_int,
                    db,
                    uid_quoted,
                    pwd_quoted,
                );
            }
            if php_zend_type_core::ptr_is_present(uid_quoted.is_null()) && php_zend_type_core::value_is_nonzero(should_quote_uid as ::core::ffi::c_int) {
                _efree(uid_quoted as *mut ::core::ffi::c_void);
            }
            if php_zend_type_core::ptr_is_present(pwd_quoted.is_null()) && php_zend_type_core::value_is_nonzero(should_quote_pwd as ::core::ffi::c_int) {
                _efree(pwd_quoted as *mut ::core::ffi::c_void);
            }
        } else {
            let mut ldb_len: size_t = strlen(db).wrapping_add(1 as size_t);
            ldb = (if 0 != 0 {
                if ldb_len <= 8 as size_t {
                    _emalloc_8()
                } else if ldb_len <= 16 as size_t {
                    _emalloc_16()
                } else if ldb_len <= 24 as size_t {
                    _emalloc_24()
                } else if ldb_len <= 32 as size_t {
                    _emalloc_32()
                } else if ldb_len <= 40 as size_t {
                    _emalloc_40()
                } else if ldb_len <= 48 as size_t {
                    _emalloc_48()
                } else if ldb_len <= 56 as size_t {
                    _emalloc_56()
                } else if ldb_len <= 64 as size_t {
                    _emalloc_64()
                } else if ldb_len <= 80 as size_t {
                    _emalloc_80()
                } else if ldb_len <= 96 as size_t {
                    _emalloc_96()
                } else if ldb_len <= 112 as size_t {
                    _emalloc_112()
                } else if ldb_len <= 128 as size_t {
                    _emalloc_128()
                } else if ldb_len <= 160 as size_t {
                    _emalloc_160()
                } else if ldb_len <= 192 as size_t {
                    _emalloc_192()
                } else if ldb_len <= 224 as size_t {
                    _emalloc_224()
                } else if ldb_len <= 256 as size_t {
                    _emalloc_256()
                } else if ldb_len <= 320 as size_t {
                    _emalloc_320()
                } else if ldb_len <= 384 as size_t {
                    _emalloc_384()
                } else if ldb_len <= 448 as size_t {
                    _emalloc_448()
                } else if ldb_len <= 512 as size_t {
                    _emalloc_512()
                } else if ldb_len <= 640 as size_t {
                    _emalloc_640()
                } else if ldb_len <= 768 as size_t {
                    _emalloc_768()
                } else if ldb_len <= 896 as size_t {
                    _emalloc_896()
                } else if ldb_len <= 1024 as size_t {
                    _emalloc_1024()
                } else if ldb_len <= 1280 as size_t {
                    _emalloc_1280()
                } else if ldb_len <= 1536 as size_t {
                    _emalloc_1536()
                } else if ldb_len <= 1792 as size_t {
                    _emalloc_1792()
                } else if ldb_len <= 2048 as size_t {
                    _emalloc_2048()
                } else if ldb_len <= 2560 as size_t {
                    _emalloc_2560()
                } else if ldb_len <= 3072 as size_t {
                    _emalloc_3072()
                } else if ldb_len <= ZEND_MM_MAX_LARGE_SIZE {
                    _emalloc_large(ldb_len)
                } else {
                    _emalloc_huge(ldb_len)
                }
            } else {
                _emalloc(ldb_len)
            }) as *mut ::core::ffi::c_char;
            memcpy(
                ldb as *mut ::core::ffi::c_void,
                db as *const ::core::ffi::c_void,
                ldb_len,
            );
        }
    }
    if php_zend_type_core::value_is_nonzero(direct) {
        rc = SQLDriverConnect(
            (*(*link).connection).hdbc as SQLHDBC,
            NULL_1,
            ldb as *mut SQLCHAR,
            strlen(ldb) as SQLSMALLINT,
            &raw mut dsnbuf as *mut SQLCHAR,
            (::core::mem::size_of::<[SQLCHAR; 1024]>() as usize).wrapping_sub(1 as usize)
                as SQLSMALLINT,
            &raw mut dsnbuflen,
            SQL_DRIVER_NOPROMPT as SQLUSMALLINT,
        ) as RETCODE;
    } else {
        rc = SQLConnect(
            (*(*link).connection).hdbc as SQLHDBC,
            db as *mut SQLCHAR,
            SQL_NTS as SQLSMALLINT,
            uid as *mut SQLCHAR,
            SQL_NTS as SQLSMALLINT,
            pwd as *mut SQLCHAR,
            SQL_NTS as SQLSMALLINT,
        ) as RETCODE;
    }
    if php_zend_type_core::ptr_is_present(ldb.is_null()) {
        _efree(ldb as *mut ::core::ffi::c_void);
    }
    if rc as ::core::ffi::c_int != SQL_SUCCESS
        && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
    {
        odbc_sql_error(
            (*link).connection,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLConnect\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn odbc_do_connect(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut persistent: ::core::ffi::c_int,
) {
    let mut le: *mut zend_resource = ::core::ptr::null_mut::<zend_resource>();
    let mut current_block: u64;
    let mut db: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut uid: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pwd: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut db_len: size_t = 0;
    let mut uid_len: size_t = 0;
    let mut pwd_len: size_t = 0;
    let mut pv_opt: zend_long = SQL_CUR_DEFAULT as zend_long;
    let mut db_conn: *mut odbc_connection = ::core::ptr::null_mut::<odbc_connection>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_129: u64;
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
                current_block_129 = 17294538769010429813;
            } else {
                current_block_129 = 12147880666119273379;
            }
        } else {
            current_block_129 = 12147880666119273379;
        }
        match current_block_129 {
            17294538769010429813 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut db,
                    &raw mut db_len,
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
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_129 = 17294538769010429813;
                        } else {
                            current_block_129 = 13678349939556791712;
                        }
                    } else {
                        current_block_129 = 13678349939556791712;
                    }
                    match current_block_129 {
                        17294538769010429813 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_string(
                                _arg,
                                &raw mut uid,
                                &raw mut uid_len,
                                1 as ::core::ffi::c_int != 0,
                                _i,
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
                                        current_block_129 = 17294538769010429813;
                                    } else {
                                        current_block_129 = 7318352876044315808;
                                    }
                                } else {
                                    current_block_129 = 7318352876044315808;
                                }
                                match current_block_129 {
                                    17294538769010429813 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_string(
                                            _arg,
                                            &raw mut pwd,
                                            &raw mut pwd_len,
                                            1 as ::core::ffi::c_int != 0,
                                            _i,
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
                                                    current_block_129 = 17294538769010429813;
                                                } else {
                                                    current_block_129 = 5846959088466685742;
                                                }
                                            } else {
                                                current_block_129 = 5846959088466685742;
                                            }
                                            match current_block_129 {
                                                17294538769010429813 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_long(
                                                        _arg,
                                                        &raw mut pv_opt,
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
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if pv_opt as ::core::ffi::c_ulong != SQL_CUR_DEFAULT
        && pv_opt as ::core::ffi::c_ulong != SQL_CUR_USE_IF_NEEDED
        && pv_opt as ::core::ffi::c_ulong != SQL_CUR_USE_ODBC
        && pv_opt as ::core::ffi::c_ulong != SQL_CUR_USE_DRIVER
    {
        zend_argument_value_error(
            4 as uint32_t,
            b"must be one of SQL_CUR_USE_IF_NEEDED, SQL_CUR_USE_ODBC, or SQL_CUR_USE_DRIVER\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut cur_opt: ::core::ffi::c_int = pv_opt as ::core::ffi::c_int;
    if !odbc_globals.allow_persistent {
        persistent = 0 as ::core::ffi::c_int;
    }
    let mut hashed_details: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut hashed_details_len: size_t = zend_spprintf(
        &raw mut hashed_details,
        0 as size_t,
        b"odbc_%d_%s_%s_%s_%s_%d\0" as *const u8 as *const ::core::ffi::c_char,
        persistent,
        ODBC_TYPE.as_ptr(),
        db,
        uid,
        pwd,
        cur_opt,
    );
    loop {
        if php_zend_type_core::value_is_nonzero(persistent) {
            le = ::core::ptr::null_mut::<zend_resource>();
            le = zend_hash_str_find_ptr(
                &raw mut executor_globals.persistent_list,
                hashed_details,
                hashed_details_len,
            ) as *mut zend_resource;
            if php_zend_type_core::ptr_is_absent(le.is_null()) {
                if odbc_globals.max_links != -(1 as ::core::ffi::c_int) as zend_long
                    && odbc_globals.num_links >= odbc_globals.max_links
                {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Too many open links (%ld)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        odbc_globals.num_links,
                    );
                    _efree(hashed_details as *mut ::core::ffi::c_void);
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
                if odbc_globals.max_persistent != -(1 as ::core::ffi::c_int) as zend_long
                    && odbc_globals.num_persistent >= odbc_globals.max_persistent
                {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Too many open persistent links (%ld)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        odbc_globals.num_persistent,
                    );
                    _efree(hashed_details as *mut ::core::ffi::c_void);
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
                if !odbc_sqlconnect(
                    return_value,
                    db,
                    uid,
                    pwd,
                    cur_opt,
                    true_0 != 0,
                    hashed_details,
                    hashed_details_len as ::core::ffi::c_int,
                ) {
                    _efree(hashed_details as *mut ::core::ffi::c_void);
                    zval_ptr_dtor(return_value as *mut zval);
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
                db_conn = (*odbc_link_from_obj(
                    (*return_value).value.obj as *mut zend_object,
                ))
                    .connection;
                if zend_register_persistent_resource(
                        hashed_details,
                        hashed_details_len,
                        db_conn as *mut ::core::ffi::c_void,
                        le_pconn,
                    )
                    .is_null()
                {
                    _efree(hashed_details as *mut ::core::ffi::c_void);
                    zval_ptr_dtor(return_value as *mut zval);
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
                zend_hash_str_add_new(
                    &raw mut odbc_globals.connections,
                    hashed_details,
                    hashed_details_len,
                    return_value as *mut zval,
                );
                odbc_globals.num_persistent += 1;
                odbc_globals.num_links += 1;
                current_block = 15115612870595956036;
                break;
            } else {
                db_conn = (*le).ptr as *mut odbc_connection;
                if !odbc_globals.check_persistent {
                    current_block = 12717620301112128284;
                    break;
                }
                let mut ret: RETCODE = 0;
                let mut d_name: [UCHAR; 32] = [0; 32];
                let mut len: SQLSMALLINT = 0;
                let mut dead: SQLUINTEGER = SQL_CD_FALSE as SQLUINTEGER;
                ret = SQLGetConnectAttr(
                    (*db_conn).hdbc as SQLHDBC,
                    SQL_ATTR_CONNECTION_DEAD,
                    &raw mut dead as SQLPOINTER,
                    0 as SQLINTEGER,
                    ::core::ptr::null_mut::<SQLINTEGER>(),
                ) as RETCODE;
                if ret as ::core::ffi::c_int == SQL_SUCCESS
                    && dead as ::core::ffi::c_long == SQL_CD_TRUE
                {
                    zend_hash_str_del(
                        &raw mut executor_globals.persistent_list,
                        hashed_details,
                        hashed_details_len,
                    );
                } else {
                    ret = SQLGetInfo(
                        (*db_conn).hdbc as SQLHDBC,
                        SQL_DATA_SOURCE_READ_ONLY as SQLUSMALLINT,
                        &raw mut d_name as *mut UCHAR as SQLPOINTER,
                        ::core::mem::size_of::<[UCHAR; 32]>() as SQLSMALLINT,
                        &raw mut len,
                    ) as RETCODE;
                    if !(ret as ::core::ffi::c_int != SQL_SUCCESS
                        || php_zend_type_core::value_is_zero(len as ::core::ffi::c_int))
                    {
                        current_block = 12717620301112128284;
                        break;
                    }
                    zend_hash_str_del(
                        &raw mut executor_globals.persistent_list,
                        hashed_details,
                        hashed_details_len,
                    );
                }
            }
        } else {
            let mut link_zval_0: *mut zval = ::core::ptr::null_mut::<zval>();
            link_zval_0 = zend_hash_str_find(
                &raw mut odbc_globals.connections,
                hashed_details,
                hashed_details_len,
            ) as *mut zval;
            if php_zend_type_core::ptr_is_absent(link_zval_0.is_null()) {
                if odbc_globals.max_links != -(1 as ::core::ffi::c_int) as zend_long
                    && odbc_globals.num_links >= odbc_globals.max_links
                {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Too many open connections (%ld)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        odbc_globals.num_links,
                    );
                    _efree(hashed_details as *mut ::core::ffi::c_void);
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
                if !odbc_sqlconnect(
                    return_value,
                    db,
                    uid,
                    pwd,
                    cur_opt,
                    false_0 != 0,
                    hashed_details,
                    hashed_details_len as ::core::ffi::c_int,
                ) {
                    _efree(hashed_details as *mut ::core::ffi::c_void);
                    zval_ptr_dtor(return_value as *mut zval);
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
                odbc_globals.num_links += 1;
                zend_hash_str_add_new(
                    &raw mut odbc_globals.connections,
                    hashed_details,
                    hashed_details_len,
                    return_value as *mut zval,
                );
            } else {
                let mut _z1_0: *mut zval = return_value;
                let mut _z2_0: *const zval = link_zval_0;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if php_zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc_0).gc);
                }
            }
            current_block = 15115612870595956036;
            break;
        }
    }
    match current_block {
        12717620301112128284 => {
            let mut link_zval: *mut zval = ::core::ptr::null_mut::<zval>();
            link_zval = zend_hash_str_find(
                &raw mut odbc_globals.connections,
                hashed_details,
                hashed_details_len,
            ) as *mut zval;
            if php_zend_type_core::ptr_is_absent(link_zval.is_null()) {
                object_init_ex(return_value, odbc_connection_ce);
                let mut link: *mut odbc_link = odbc_link_from_obj(
                    (*return_value).value.obj as *mut zend_object,
                );
                (*link).connection = db_conn;
                (*link).hash = zend_string_init(
                    hashed_details,
                    hashed_details_len,
                    php_zend_type_core::value_is_nonzero(persistent),
                ) as *mut zend_string;
                (*link).persistent = true_0 != 0;
            } else {
                let mut _z1: *mut zval = return_value;
                let mut _z2: *const zval = link_zval;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc).gc);
                }
            }
        }
        _ => {}
    }
    _efree(hashed_details as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_close(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pv_conn: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut link: *mut odbc_link = ::core::ptr::null_mut::<odbc_link>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_conn,
        odbc_connection_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    link = odbc_link_from_obj((*pv_conn).value.obj as *mut zend_object);
    let mut connection: *mut odbc_connection = (*odbc_link_from_obj(
        (*pv_conn).value.obj as *mut zend_object,
    ))
        .connection;
    if php_zend_type_core::ptr_is_absent(connection.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    odbc_link_free(link);
    if (*link).persistent {
        zend_hash_apply_with_argument(
            &raw mut executor_globals.persistent_list,
            Some(
                _close_pconn_with_res
                    as unsafe extern "C" fn(
                        *mut zval,
                        *mut ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
            connection as *mut ::core::ffi::c_void,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_num_rows(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut rows: SQLLEN = 0;
    let mut pv_res: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_res,
        odbc_result_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    result = odbc_result_from_obj((*pv_res).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*result).conn_ptr.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    SQLRowCount((*result).stmt as SQLHSTMT, &raw mut rows);
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = rows as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_next_result(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut pv_res: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut rc: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_res,
        odbc_result_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    result = odbc_result_from_obj((*pv_res).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*result).conn_ptr.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present((*result).values.is_null()) {
        i = 0 as ::core::ffi::c_int;
        while i < (*result).numcols as ::core::ffi::c_int {
            if !(*(*result).values.offset(i as isize)).value.is_null() {
                _efree(
                    (*(*result).values.offset(i as isize)).value
                        as *mut ::core::ffi::c_void,
                );
            }
            i += 1;
        }
        _efree((*result).values as *mut ::core::ffi::c_void);
        (*result).values = ::core::ptr::null_mut::<odbc_result_value>();
        (*result).numcols = 0 as SQLSMALLINT;
    }
    (*result).fetched = 0 as ::core::ffi::c_int;
    rc = SQLMoreResults((*result).stmt as SQLHSTMT) as ::core::ffi::c_int;
    if rc == SQL_SUCCESS_WITH_INFO || rc == SQL_SUCCESS {
        rc = SQLFreeStmt((*result).stmt as SQLHSTMT, SQL_UNBIND as SQLUSMALLINT)
            as ::core::ffi::c_int;
        SQLNumParams((*result).stmt as SQLHSTMT, &raw mut (*result).numparams);
        SQLNumResultCols((*result).stmt as SQLHSTMT, &raw mut (*result).numcols);
        if php_zend_type_core::value_is_positive((*result).numcols as ::core::ffi::c_int) {
            odbc_bindcols(result);
        } else {
            (*result).values = ::core::ptr::null_mut::<odbc_result_value>();
        }
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else if rc == SQL_NO_DATA_FOUND {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        odbc_sql_error(
            (*result).conn_ptr,
            (*result).stmt,
            b"SQLMoreResults\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_num_fields(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut pv_res: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_res,
        odbc_result_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    result = odbc_result_from_obj((*pv_res).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*result).conn_ptr.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = (*result).numcols as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_field_name(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut pv_res: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut pv_num: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ol\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_res,
        odbc_result_ce,
        &raw mut pv_num,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    result = odbc_result_from_obj((*pv_res).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*result).conn_ptr.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if pv_num < 1 as zend_long {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be greater than 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero((*result).numcols as ::core::ffi::c_int) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"No tuples available at this result index\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if pv_num > (*result).numcols as zend_long {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Field index larger than number of fields\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut _s: *const ::core::ffi::c_char = &raw mut (*(*result)
        .values
        .offset((pv_num - 1 as zend_long) as isize))
        .name as *mut ::core::ffi::c_char;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_field_type(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut tmp: [::core::ffi::c_char; 32] = [0; 32];
    let mut tmplen: SQLSMALLINT = 0;
    let mut rc: RETCODE = 0;
    let mut pv_res: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut pv_num: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ol\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_res,
        odbc_result_ce,
        &raw mut pv_num,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    result = odbc_result_from_obj((*pv_res).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*result).conn_ptr.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if pv_num < 1 as zend_long {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be greater than 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero((*result).numcols as ::core::ffi::c_int) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"No tuples available at this result index\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if pv_num > (*result).numcols as zend_long {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Field index larger than number of fields\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    tmp[0 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
    rc = SQLColAttribute(
        (*result).stmt as SQLHSTMT,
        pv_num as SQLUSMALLINT,
        SQL_COLUMN_TYPE_NAME as SQLUSMALLINT,
        &raw mut tmp as *mut ::core::ffi::c_char as SQLPOINTER,
        (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize)
            .wrapping_sub(1 as usize) as SQLSMALLINT,
        &raw mut tmplen,
        ::core::ptr::null_mut::<SQLLEN>(),
    ) as RETCODE;
    if rc as ::core::ffi::c_int != SQL_SUCCESS
        && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
    {
        odbc_colattribute_failed(result, pv_num);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut _s: *const ::core::ffi::c_char = &raw mut tmp as *mut ::core::ffi::c_char;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_field_len(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    odbc_column_lengths(execute_data, return_value, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_field_scale(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    odbc_column_lengths(execute_data, return_value, 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_field_num(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut i: size_t = 0;
    let mut field_ind: size_t = 0;
    let mut fname_len: size_t = 0;
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut pv_res: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Os\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_res,
        odbc_result_ce,
        &raw mut fname,
        &raw mut fname_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    result = odbc_result_from_obj((*pv_res).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*result).conn_ptr.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero((*result).numcols as ::core::ffi::c_int) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"No tuples available at this result index\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    field_ind = -(1 as ::core::ffi::c_int) as size_t;
    i = 0 as size_t;
    while i < (*result).numcols as size_t {
        if strcasecmp(
            &raw mut (*(*result).values.offset(i as isize)).name
                as *mut ::core::ffi::c_char,
            fname,
        ) == 0 as ::core::ffi::c_int
        {
            field_ind = i.wrapping_add(1 as size_t);
        }
        i = i.wrapping_add(1);
    }
    if field_ind == -(1 as ::core::ffi::c_int) as size_t {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = field_ind as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_autocommit(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut rc: RETCODE = 0;
    let mut pv_conn: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut pv_onoff: bool = 0 as ::core::ffi::c_int != 0;
    let mut pv_onoff_is_null: bool = true_0 != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|b!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_conn,
        odbc_connection_ce,
        &raw mut pv_onoff,
        &raw mut pv_onoff_is_null,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut conn: *mut odbc_connection = (*odbc_link_from_obj(
        (*pv_conn).value.obj as *mut zend_object,
    ))
        .connection;
    if php_zend_type_core::ptr_is_absent(conn.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if !pv_onoff_is_null {
        rc = SQLSetConnectAttr(
            (*conn).hdbc as SQLHDBC,
            SQL_ATTR_AUTOCOMMIT,
            (if php_zend_type_core::value_is_nonzero(pv_onoff as ::core::ffi::c_int) {
                SQL_AUTOCOMMIT_ON
            } else {
                SQL_AUTOCOMMIT_OFF
            }) as intptr_t as SQLPOINTER,
            0 as SQLINTEGER,
        ) as RETCODE;
        if rc as ::core::ffi::c_int != SQL_SUCCESS
            && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
        {
            odbc_sql_error(
                conn,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                b"Set autocommit\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        let mut status: SQLINTEGER = 0;
        rc = SQLGetConnectAttr(
            (*conn).hdbc as SQLHDBC,
            SQL_ATTR_AUTOCOMMIT,
            &raw mut status as SQLPOINTER,
            SQL_IS_INTEGER,
            ::core::ptr::null_mut::<SQLINTEGER>(),
        ) as RETCODE;
        if rc as ::core::ffi::c_int != SQL_SUCCESS
            && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
        {
            odbc_sql_error(
                conn,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                b"Get commit status\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = status as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_commit(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    odbc_transact(execute_data, return_value, 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_rollback(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    odbc_transact(execute_data, return_value, 0 as ::core::ffi::c_int);
}
unsafe extern "C" fn php_odbc_lasterror(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut mode: ::core::ffi::c_int,
) {
    let mut conn: *mut odbc_connection = ::core::ptr::null_mut::<odbc_connection>();
    let mut pv_handle: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ret: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|O!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_handle,
        odbc_connection_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(pv_handle.is_null()) {
        conn = (*odbc_link_from_obj((*pv_handle).value.obj as *mut zend_object))
            .connection;
        if php_zend_type_core::ptr_is_absent(conn.is_null()) {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"ODBC connection has already been closed\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        if mode == 0 as ::core::ffi::c_int {
            ret = &raw mut (*conn).laststate as *mut ::core::ffi::c_char;
        } else {
            ret = &raw mut (*conn).lasterrormsg as *mut ::core::ffi::c_char;
        }
    } else if mode == 0 as ::core::ffi::c_int {
        ret = &raw mut odbc_globals.laststate as *mut ::core::ffi::c_char;
    } else {
        ret = &raw mut odbc_globals.lasterrormsg as *mut ::core::ffi::c_char;
    }
    let mut _s: *const ::core::ffi::c_char = ret;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_error(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_odbc_lasterror(execute_data, return_value, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_errormsg(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_odbc_lasterror(execute_data, return_value, 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_setoption(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut odbc_link = ::core::ptr::null_mut::<odbc_link>();
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut rc: RETCODE = 0;
    let mut pv_handle: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut pv_which: zend_long = 0;
    let mut pv_opt: zend_long = 0;
    let mut pv_val: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"olll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_handle,
        &raw mut pv_which,
        &raw mut pv_opt,
        &raw mut pv_val,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    match pv_which {
        1 => {
            if !instanceof_function((*(*pv_handle).value.obj).ce, odbc_connection_ce) {
                zend_argument_type_error(
                    1 as uint32_t,
                    b"must be of type Odbc\\Connection for SQLSetConnectOption()\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            link = odbc_link_from_obj((*pv_handle).value.obj as *mut zend_object);
            if php_zend_type_core::ptr_is_absent((*link).connection.is_null()) {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"ODBC connection has already been closed\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            if (*link).persistent {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Unable to set option for persistent connection\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            rc = SQLSetConnectAttr(
                (*(*link).connection).hdbc as SQLHDBC,
                pv_opt as SQLINTEGER,
                pv_val as SQLPOINTER,
                0 as SQLINTEGER,
            ) as RETCODE;
            if rc as ::core::ffi::c_int != SQL_SUCCESS
                && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
            {
                odbc_sql_error(
                    (*link).connection,
                    ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    b"SetConnectOption\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        }
        2 => {
            if !instanceof_function((*(*pv_handle).value.obj).ce, odbc_result_ce) {
                zend_argument_type_error(
                    1 as uint32_t,
                    b"must be of type Odbc\\Result for SQLSetStmtOption()\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            result = odbc_result_from_obj((*pv_handle).value.obj as *mut zend_object);
            if php_zend_type_core::ptr_is_absent((*result).conn_ptr.is_null()) {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"ODBC result has already been closed\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            rc = SQLSetStmtAttr(
                (*result).stmt as SQLHSTMT,
                pv_opt as SQLINTEGER,
                pv_val as SQLPOINTER,
                0 as SQLINTEGER,
            ) as RETCODE;
            if rc as ::core::ffi::c_int != SQL_SUCCESS
                && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
            {
                odbc_sql_error(
                    (*result).conn_ptr,
                    (*result).stmt,
                    b"SetStmtOption\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        }
        _ => {
            zend_argument_value_error(
                2 as uint32_t,
                b"must be 1 for SQLSetConnectOption(), or 2 for SQLSetStmtOption()\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_tables(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pv_conn: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut cat: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut schema: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut table: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut type_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cat_len: size_t = 0 as size_t;
    let mut schema_len: size_t = 0 as size_t;
    let mut table_len: size_t = 0 as size_t;
    let mut type_len: size_t = 0 as size_t;
    let mut rc: RETCODE = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|s!s!s!s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_conn,
        odbc_connection_ce,
        &raw mut cat,
        &raw mut cat_len,
        &raw mut schema,
        &raw mut schema_len,
        &raw mut table,
        &raw mut table_len,
        &raw mut type_0,
        &raw mut type_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut conn: *mut odbc_connection = (*odbc_link_from_obj(
        (*pv_conn).value.obj as *mut zend_object,
    ))
        .connection;
    if php_zend_type_core::ptr_is_absent(conn.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, odbc_result_ce);
    result = odbc_result_from_obj((*return_value).value.obj as *mut zend_object);
    rc = SQLAllocHandle(
        SQL_HANDLE_STMT as SQLSMALLINT,
        (*conn).hdbc,
        &raw mut (*result).stmt,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_INVALID_HANDLE {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SQLAllocStmt error 'Invalid Handle'\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLAllocStmt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(schema.is_null()) && php_zend_type_core::value_is_zero(schema_len) && php_zend_type_core::ptr_is_present(table.is_null())
        && php_zend_type_core::value_is_nonzero(table_len)
    {
        schema = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    rc = SQLTables(
        (*result).stmt as SQLHSTMT,
        cat as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(cat.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        schema as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(schema.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        table as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(table.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        type_0 as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(type_0.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            (*result).stmt,
            b"SQLTables\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*result).numparams = 0 as SQLSMALLINT;
    SQLNumResultCols((*result).stmt as SQLHSTMT, &raw mut (*result).numcols);
    if php_zend_type_core::value_is_positive((*result).numcols as ::core::ffi::c_int) {
        odbc_bindcols(result);
    } else {
        (*result).values = ::core::ptr::null_mut::<odbc_result_value>();
    }
    (*result).conn_ptr = conn;
    (*result).fetched = 0 as ::core::ffi::c_int;
    odbc_insert_new_result(conn, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_columns(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pv_conn: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut cat: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut schema: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut table: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut column: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cat_len: size_t = 0 as size_t;
    let mut schema_len: size_t = 0 as size_t;
    let mut table_len: size_t = 0 as size_t;
    let mut column_len: size_t = 0 as size_t;
    let mut rc: RETCODE = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|s!s!s!s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_conn,
        odbc_connection_ce,
        &raw mut cat,
        &raw mut cat_len,
        &raw mut schema,
        &raw mut schema_len,
        &raw mut table,
        &raw mut table_len,
        &raw mut column,
        &raw mut column_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut conn: *mut odbc_connection = (*odbc_link_from_obj(
        (*pv_conn).value.obj as *mut zend_object,
    ))
        .connection;
    if php_zend_type_core::ptr_is_absent(conn.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, odbc_result_ce);
    result = odbc_result_from_obj((*return_value).value.obj as *mut zend_object);
    rc = SQLAllocHandle(
        SQL_HANDLE_STMT as SQLSMALLINT,
        (*conn).hdbc,
        &raw mut (*result).stmt,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_INVALID_HANDLE {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SQLAllocStmt error 'Invalid Handle'\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLAllocStmt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(table.is_null()) && php_zend_type_core::value_is_nonzero(table_len) && php_zend_type_core::ptr_is_present(schema.is_null())
        && php_zend_type_core::value_is_zero(schema_len)
    {
        schema = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    rc = SQLColumns(
        (*result).stmt as SQLHSTMT,
        cat as *mut SQLCHAR,
        cat_len as SQLSMALLINT,
        schema as *mut SQLCHAR,
        schema_len as SQLSMALLINT,
        table as *mut SQLCHAR,
        table_len as SQLSMALLINT,
        column as *mut SQLCHAR,
        column_len as SQLSMALLINT,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            (*result).stmt,
            b"SQLColumns\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*result).numparams = 0 as SQLSMALLINT;
    SQLNumResultCols((*result).stmt as SQLHSTMT, &raw mut (*result).numcols);
    if php_zend_type_core::value_is_positive((*result).numcols as ::core::ffi::c_int) {
        odbc_bindcols(result);
    } else {
        (*result).values = ::core::ptr::null_mut::<odbc_result_value>();
    }
    (*result).conn_ptr = conn;
    (*result).fetched = 0 as ::core::ffi::c_int;
    odbc_insert_new_result(conn, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_columnprivileges(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pv_conn: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut cat: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut schema: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut table: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut column: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cat_len: size_t = 0 as size_t;
    let mut schema_len: size_t = 0;
    let mut table_len: size_t = 0;
    let mut column_len: size_t = 0;
    let mut rc: RETCODE = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Os!sss\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_conn,
        odbc_connection_ce,
        &raw mut cat,
        &raw mut cat_len,
        &raw mut schema,
        &raw mut schema_len,
        &raw mut table,
        &raw mut table_len,
        &raw mut column,
        &raw mut column_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut conn: *mut odbc_connection = (*odbc_link_from_obj(
        (*pv_conn).value.obj as *mut zend_object,
    ))
        .connection;
    if php_zend_type_core::ptr_is_absent(conn.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, odbc_result_ce);
    result = odbc_result_from_obj((*return_value).value.obj as *mut zend_object);
    rc = SQLAllocHandle(
        SQL_HANDLE_STMT as SQLSMALLINT,
        (*conn).hdbc,
        &raw mut (*result).stmt,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_INVALID_HANDLE {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SQLAllocStmt error 'Invalid Handle'\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLAllocStmt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    rc = SQLColumnPrivileges(
        (*result).stmt as SQLHSTMT,
        cat as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(cat.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        schema as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(schema.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        table as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(table.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        column as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(column.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            (*result).stmt,
            b"SQLColumnPrivileges\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*result).numparams = 0 as SQLSMALLINT;
    SQLNumResultCols((*result).stmt as SQLHSTMT, &raw mut (*result).numcols);
    if php_zend_type_core::value_is_positive((*result).numcols as ::core::ffi::c_int) {
        odbc_bindcols(result);
    } else {
        (*result).values = ::core::ptr::null_mut::<odbc_result_value>();
    }
    (*result).conn_ptr = conn;
    (*result).fetched = 0 as ::core::ffi::c_int;
    odbc_insert_new_result(conn, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_foreignkeys(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pv_conn: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut pcat: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pschema: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ptable: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut fcat: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut fschema: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ftable: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pcat_len: size_t = 0 as size_t;
    let mut pschema_len: size_t = 0;
    let mut ptable_len: size_t = 0;
    let mut fcat_len: size_t = 0;
    let mut fschema_len: size_t = 0;
    let mut ftable_len: size_t = 0;
    let mut rc: RETCODE = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Os!sssss\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_conn,
        odbc_connection_ce,
        &raw mut pcat,
        &raw mut pcat_len,
        &raw mut pschema,
        &raw mut pschema_len,
        &raw mut ptable,
        &raw mut ptable_len,
        &raw mut fcat,
        &raw mut fcat_len,
        &raw mut fschema,
        &raw mut fschema_len,
        &raw mut ftable,
        &raw mut ftable_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut conn: *mut odbc_connection = (*odbc_link_from_obj(
        (*pv_conn).value.obj as *mut zend_object,
    ))
        .connection;
    if php_zend_type_core::ptr_is_absent(conn.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, odbc_result_ce);
    result = odbc_result_from_obj((*return_value).value.obj as *mut zend_object);
    rc = SQLAllocHandle(
        SQL_HANDLE_STMT as SQLSMALLINT,
        (*conn).hdbc,
        &raw mut (*result).stmt,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_INVALID_HANDLE {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SQLAllocStmt error 'Invalid Handle'\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLAllocStmt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    rc = SQLForeignKeys(
        (*result).stmt as SQLHSTMT,
        pcat as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(pcat.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        pschema as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(pschema.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        ptable as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(ptable.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        fcat as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(fcat.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        fschema as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(fschema.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        ftable as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(ftable.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            (*result).stmt,
            b"SQLForeignKeys\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*result).numparams = 0 as SQLSMALLINT;
    SQLNumResultCols((*result).stmt as SQLHSTMT, &raw mut (*result).numcols);
    if php_zend_type_core::value_is_positive((*result).numcols as ::core::ffi::c_int) {
        odbc_bindcols(result);
    } else {
        (*result).values = ::core::ptr::null_mut::<odbc_result_value>();
    }
    (*result).conn_ptr = conn;
    (*result).fetched = 0 as ::core::ffi::c_int;
    odbc_insert_new_result(conn, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_gettypeinfo(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pv_conn: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut pv_data_type: zend_long = SQL_ALL_TYPES as zend_long;
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut rc: RETCODE = 0;
    let mut data_type: SQLSMALLINT = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_conn,
        odbc_connection_ce,
        &raw mut pv_data_type,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    data_type = pv_data_type as SQLSMALLINT;
    let mut conn: *mut odbc_connection = (*odbc_link_from_obj(
        (*pv_conn).value.obj as *mut zend_object,
    ))
        .connection;
    if php_zend_type_core::ptr_is_absent(conn.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, odbc_result_ce);
    result = odbc_result_from_obj((*return_value).value.obj as *mut zend_object);
    rc = SQLAllocHandle(
        SQL_HANDLE_STMT as SQLSMALLINT,
        (*conn).hdbc,
        &raw mut (*result).stmt,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_INVALID_HANDLE {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SQLAllocStmt error 'Invalid Handle'\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLAllocStmt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    rc = SQLGetTypeInfo((*result).stmt as SQLHSTMT, data_type) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            (*result).stmt,
            b"SQLGetTypeInfo\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*result).numparams = 0 as SQLSMALLINT;
    SQLNumResultCols((*result).stmt as SQLHSTMT, &raw mut (*result).numcols);
    if php_zend_type_core::value_is_positive((*result).numcols as ::core::ffi::c_int) {
        odbc_bindcols(result);
    } else {
        (*result).values = ::core::ptr::null_mut::<odbc_result_value>();
    }
    (*result).conn_ptr = conn;
    (*result).fetched = 0 as ::core::ffi::c_int;
    odbc_insert_new_result(conn, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_primarykeys(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pv_conn: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut cat: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut schema: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut table: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cat_len: size_t = 0 as size_t;
    let mut schema_len: size_t = 0;
    let mut table_len: size_t = 0;
    let mut rc: RETCODE = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Os!ss\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_conn,
        odbc_connection_ce,
        &raw mut cat,
        &raw mut cat_len,
        &raw mut schema,
        &raw mut schema_len,
        &raw mut table,
        &raw mut table_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut conn: *mut odbc_connection = (*odbc_link_from_obj(
        (*pv_conn).value.obj as *mut zend_object,
    ))
        .connection;
    if php_zend_type_core::ptr_is_absent(conn.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, odbc_result_ce);
    result = odbc_result_from_obj((*return_value).value.obj as *mut zend_object);
    rc = SQLAllocHandle(
        SQL_HANDLE_STMT as SQLSMALLINT,
        (*conn).hdbc,
        &raw mut (*result).stmt,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_INVALID_HANDLE {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SQLAllocStmt error 'Invalid Handle'\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLAllocStmt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    rc = SQLPrimaryKeys(
        (*result).stmt as SQLHSTMT,
        cat as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(cat.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        schema as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(schema.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        table as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(table.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            (*result).stmt,
            b"SQLPrimaryKeys\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*result).numparams = 0 as SQLSMALLINT;
    SQLNumResultCols((*result).stmt as SQLHSTMT, &raw mut (*result).numcols);
    if php_zend_type_core::value_is_positive((*result).numcols as ::core::ffi::c_int) {
        odbc_bindcols(result);
    } else {
        (*result).values = ::core::ptr::null_mut::<odbc_result_value>();
    }
    (*result).conn_ptr = conn;
    (*result).fetched = 0 as ::core::ffi::c_int;
    odbc_insert_new_result(conn, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_procedurecolumns(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pv_conn: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut cat: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut schema: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut proc_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut col: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cat_len: size_t = 0 as size_t;
    let mut schema_len: size_t = 0 as size_t;
    let mut proc_len: size_t = 0 as size_t;
    let mut col_len: size_t = 0 as size_t;
    let mut rc: RETCODE = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|s!s!s!s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_conn,
        odbc_connection_ce,
        &raw mut cat,
        &raw mut cat_len,
        &raw mut schema,
        &raw mut schema_len,
        &raw mut proc_0,
        &raw mut proc_len,
        &raw mut col,
        &raw mut col_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut conn: *mut odbc_connection = (*odbc_link_from_obj(
        (*pv_conn).value.obj as *mut zend_object,
    ))
        .connection;
    if php_zend_type_core::ptr_is_absent(conn.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, odbc_result_ce);
    result = odbc_result_from_obj((*return_value).value.obj as *mut zend_object);
    rc = SQLAllocHandle(
        SQL_HANDLE_STMT as SQLSMALLINT,
        (*conn).hdbc,
        &raw mut (*result).stmt,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_INVALID_HANDLE {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SQLAllocStmt error 'Invalid Handle'\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLAllocStmt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    rc = SQLProcedureColumns(
        (*result).stmt as SQLHSTMT,
        cat as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(cat.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        schema as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(schema.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        proc_0 as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(proc_0.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        col as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(col.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            (*result).stmt,
            b"SQLProcedureColumns\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*result).numparams = 0 as SQLSMALLINT;
    SQLNumResultCols((*result).stmt as SQLHSTMT, &raw mut (*result).numcols);
    if php_zend_type_core::value_is_positive((*result).numcols as ::core::ffi::c_int) {
        odbc_bindcols(result);
    } else {
        (*result).values = ::core::ptr::null_mut::<odbc_result_value>();
    }
    (*result).conn_ptr = conn;
    (*result).fetched = 0 as ::core::ffi::c_int;
    odbc_insert_new_result(conn, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_procedures(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pv_conn: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut cat: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut schema: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut proc_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cat_len: size_t = 0 as size_t;
    let mut schema_len: size_t = 0 as size_t;
    let mut proc_len: size_t = 0 as size_t;
    let mut rc: RETCODE = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|s!s!s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_conn,
        odbc_connection_ce,
        &raw mut cat,
        &raw mut cat_len,
        &raw mut schema,
        &raw mut schema_len,
        &raw mut proc_0,
        &raw mut proc_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut conn: *mut odbc_connection = (*odbc_link_from_obj(
        (*pv_conn).value.obj as *mut zend_object,
    ))
        .connection;
    if php_zend_type_core::ptr_is_absent(conn.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, odbc_result_ce);
    result = odbc_result_from_obj((*return_value).value.obj as *mut zend_object);
    rc = SQLAllocHandle(
        SQL_HANDLE_STMT as SQLSMALLINT,
        (*conn).hdbc,
        &raw mut (*result).stmt,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_INVALID_HANDLE {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SQLAllocStmt error 'Invalid Handle'\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLAllocStmt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    rc = SQLProcedures(
        (*result).stmt as SQLHSTMT,
        cat as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(cat.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        schema as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(schema.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        proc_0 as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(proc_0.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            (*result).stmt,
            b"SQLProcedures\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*result).numparams = 0 as SQLSMALLINT;
    SQLNumResultCols((*result).stmt as SQLHSTMT, &raw mut (*result).numcols);
    if php_zend_type_core::value_is_positive((*result).numcols as ::core::ffi::c_int) {
        odbc_bindcols(result);
    } else {
        (*result).values = ::core::ptr::null_mut::<odbc_result_value>();
    }
    (*result).conn_ptr = conn;
    (*result).fetched = 0 as ::core::ffi::c_int;
    odbc_insert_new_result(conn, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_specialcolumns(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pv_conn: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut vtype: zend_long = 0;
    let mut vscope: zend_long = 0;
    let mut vnullable: zend_long = 0;
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut cat: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut schema: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cat_len: size_t = 0 as size_t;
    let mut schema_len: size_t = 0;
    let mut name_len: size_t = 0;
    let mut type_0: SQLUSMALLINT = 0;
    let mut scope: SQLUSMALLINT = 0;
    let mut nullable: SQLUSMALLINT = 0;
    let mut rc: RETCODE = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ols!ssll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_conn,
        odbc_connection_ce,
        &raw mut vtype,
        &raw mut cat,
        &raw mut cat_len,
        &raw mut schema,
        &raw mut schema_len,
        &raw mut name,
        &raw mut name_len,
        &raw mut vscope,
        &raw mut vnullable,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    type_0 = vtype as SQLUSMALLINT;
    scope = vscope as SQLUSMALLINT;
    nullable = vnullable as SQLUSMALLINT;
    let mut conn: *mut odbc_connection = (*odbc_link_from_obj(
        (*pv_conn).value.obj as *mut zend_object,
    ))
        .connection;
    if php_zend_type_core::ptr_is_absent(conn.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, odbc_result_ce);
    result = odbc_result_from_obj((*return_value).value.obj as *mut zend_object);
    rc = SQLAllocHandle(
        SQL_HANDLE_STMT as SQLSMALLINT,
        (*conn).hdbc,
        &raw mut (*result).stmt,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_INVALID_HANDLE {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SQLAllocStmt error 'Invalid Handle'\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLAllocStmt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    rc = SQLSpecialColumns(
        (*result).stmt as SQLHSTMT,
        type_0,
        cat as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(cat.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        schema as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(schema.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        name as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(name.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        scope,
        nullable,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            (*result).stmt,
            b"SQLSpecialColumns\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*result).numparams = 0 as SQLSMALLINT;
    SQLNumResultCols((*result).stmt as SQLHSTMT, &raw mut (*result).numcols);
    if php_zend_type_core::value_is_positive((*result).numcols as ::core::ffi::c_int) {
        odbc_bindcols(result);
    } else {
        (*result).values = ::core::ptr::null_mut::<odbc_result_value>();
    }
    (*result).conn_ptr = conn;
    (*result).fetched = 0 as ::core::ffi::c_int;
    odbc_insert_new_result(conn, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_statistics(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pv_conn: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut vunique: zend_long = 0;
    let mut vreserved: zend_long = 0;
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut cat: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut schema: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cat_len: size_t = 0 as size_t;
    let mut schema_len: size_t = 0;
    let mut name_len: size_t = 0;
    let mut unique: SQLUSMALLINT = 0;
    let mut reserved: SQLUSMALLINT = 0;
    let mut rc: RETCODE = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Os!ssll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_conn,
        odbc_connection_ce,
        &raw mut cat,
        &raw mut cat_len,
        &raw mut schema,
        &raw mut schema_len,
        &raw mut name,
        &raw mut name_len,
        &raw mut vunique,
        &raw mut vreserved,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    unique = vunique as SQLUSMALLINT;
    reserved = vreserved as SQLUSMALLINT;
    let mut conn: *mut odbc_connection = (*odbc_link_from_obj(
        (*pv_conn).value.obj as *mut zend_object,
    ))
        .connection;
    if php_zend_type_core::ptr_is_absent(conn.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, odbc_result_ce);
    result = odbc_result_from_obj((*return_value).value.obj as *mut zend_object);
    rc = SQLAllocHandle(
        SQL_HANDLE_STMT as SQLSMALLINT,
        (*conn).hdbc,
        &raw mut (*result).stmt,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_INVALID_HANDLE {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SQLAllocStmt error 'Invalid Handle'\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLAllocStmt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    rc = SQLStatistics(
        (*result).stmt as SQLHSTMT,
        cat as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(cat.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        schema as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(schema.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        name as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(name.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        unique,
        reserved,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            (*result).stmt,
            b"SQLStatistics\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*result).numparams = 0 as SQLSMALLINT;
    SQLNumResultCols((*result).stmt as SQLHSTMT, &raw mut (*result).numcols);
    if php_zend_type_core::value_is_positive((*result).numcols as ::core::ffi::c_int) {
        odbc_bindcols(result);
    } else {
        (*result).values = ::core::ptr::null_mut::<odbc_result_value>();
    }
    (*result).conn_ptr = conn;
    (*result).fetched = 0 as ::core::ffi::c_int;
    odbc_insert_new_result(conn, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zif_odbc_tableprivileges(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pv_conn: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result: *mut odbc_result = ::core::ptr::null_mut::<odbc_result>();
    let mut cat: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut schema: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut table: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cat_len: size_t = 0 as size_t;
    let mut schema_len: size_t = 0;
    let mut table_len: size_t = 0;
    let mut rc: RETCODE = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Os!ss\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pv_conn,
        odbc_connection_ce,
        &raw mut cat,
        &raw mut cat_len,
        &raw mut schema,
        &raw mut schema_len,
        &raw mut table,
        &raw mut table_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut conn: *mut odbc_connection = (*odbc_link_from_obj(
        (*pv_conn).value.obj as *mut zend_object,
    ))
        .connection;
    if php_zend_type_core::ptr_is_absent(conn.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"ODBC connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, odbc_result_ce);
    result = odbc_result_from_obj((*return_value).value.obj as *mut zend_object);
    rc = SQLAllocHandle(
        SQL_HANDLE_STMT as SQLSMALLINT,
        (*conn).hdbc,
        &raw mut (*result).stmt,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_INVALID_HANDLE {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SQLAllocStmt error 'Invalid Handle'\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLAllocStmt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    rc = SQLTablePrivileges(
        (*result).stmt as SQLHSTMT,
        cat as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(cat.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        schema as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(schema.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
        table as *mut SQLCHAR,
        (if php_zend_type_core::ptr_is_present(table.is_null()) {
            -(3 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as SQLSMALLINT,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_ERROR {
        odbc_sql_error(
            conn,
            (*result).stmt,
            b"SQLTablePrivileges\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*result).numparams = 0 as SQLSMALLINT;
    SQLNumResultCols((*result).stmt as SQLHSTMT, &raw mut (*result).numcols);
    if php_zend_type_core::value_is_positive((*result).numcols as ::core::ffi::c_int) {
        odbc_bindcols(result);
    } else {
        (*result).values = ::core::ptr::null_mut::<odbc_result_value>();
    }
    (*result).conn_ptr = conn;
    (*result).fetched = 0 as ::core::ffi::c_int;
    odbc_insert_new_result(conn, return_value);
}
pub const PHP_ODBC_VERSION: [::core::ffi::c_char; 11] = PHP_VERSION;
pub const PHP_INI_DISPLAY_ORIG: ::core::ffi::c_int = ZEND_INI_DISPLAY_ORIG;
pub const SQL_NULL_DATA: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SQL_SUCCESS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SQL_SUCCESS_WITH_INFO: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SQL_NO_DATA: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
pub const SQL_ERROR: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SQL_INVALID_HANDLE: ::core::ffi::c_int = -(2 as ::core::ffi::c_int);
pub const SQL_NEED_DATA: ::core::ffi::c_int = 99 as ::core::ffi::c_int;
pub const SQL_NTS: ::core::ffi::c_int = -(3 as ::core::ffi::c_int);
pub const SQL_MAX_MESSAGE_LENGTH: ::core::ffi::c_int = 512 as ::core::ffi::c_int;
pub const SQL_HANDLE_STMT: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const SQL_DESC_NAME: ::core::ffi::c_int = 1011 as ::core::ffi::c_int;
pub const SQL_DESC_OCTET_LENGTH: ::core::ffi::c_int = 1013 as ::core::ffi::c_int;
pub const SQL_CHAR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SQL_VARCHAR: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const SQL_ALL_TYPES: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SQL_CLOSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SQL_DROP: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SQL_UNBIND: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SQL_RESET_PARAMS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const SQL_FETCH_NEXT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SQL_FETCH_FIRST: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SQL_FETCH_ABSOLUTE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const SQL_COMMIT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SQL_ROLLBACK: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SQL_NULL_HENV: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SQL_NULL_HDBC: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SQL_NULL_HSTMT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SQL_FETCH_DIRECTION: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const SQL_DATA_SOURCE_READ_ONLY: ::core::ffi::c_int = 25 as ::core::ffi::c_int;
pub const SQL_MAX_CURSOR_NAME_LEN: ::core::ffi::c_int = 31 as ::core::ffi::c_int;
pub const SQL_FD_FETCH_ABSOLUTE: ::core::ffi::c_long = 0x10 as ::core::ffi::c_long;
pub const SQL_NO_DATA_FOUND: ::core::ffi::c_int = SQL_NO_DATA;
pub const SQL_AUTOCOMMIT: ::core::ffi::c_int = 102 as ::core::ffi::c_int;
pub const SQL_ODBC_CURSORS: ::core::ffi::c_int = 110 as ::core::ffi::c_int;
pub const SQL_ATTR_AUTOCOMMIT: ::core::ffi::c_int = SQL_AUTOCOMMIT;
pub const SQL_ATTR_ODBC_CURSORS: ::core::ffi::c_int = SQL_ODBC_CURSORS;
pub const SQL_ATTR_CONNECTION_DEAD: ::core::ffi::c_int = 1209 as ::core::ffi::c_int;
pub const SQL_AUTOCOMMIT_OFF: ::core::ffi::c_ulong = 0 as ::core::ffi::c_ulong;
pub const SQL_AUTOCOMMIT_ON: ::core::ffi::c_ulong = 1 as ::core::ffi::c_ulong;
pub const SQL_CUR_USE_IF_NEEDED: ::core::ffi::c_ulong = 0 as ::core::ffi::c_ulong;
pub const SQL_CUR_USE_ODBC: ::core::ffi::c_ulong = 1 as ::core::ffi::c_ulong;
pub const SQL_CUR_USE_DRIVER: ::core::ffi::c_ulong = 2 as ::core::ffi::c_ulong;
pub const SQL_CUR_DEFAULT: ::core::ffi::c_ulong = SQL_CUR_USE_DRIVER;
pub const SQL_CD_TRUE: ::core::ffi::c_long = 1 as ::core::ffi::c_long;
pub const SQL_CD_FALSE: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
pub const SQL_CURSOR_TYPE: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const SQL_ATTR_CURSOR_TYPE: ::core::ffi::c_int = SQL_CURSOR_TYPE;
pub const SQL_IS_INTEGER: ::core::ffi::c_int = -(6 as ::core::ffi::c_int);
pub const SQL_CURSOR_FORWARD_ONLY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SQL_CURSOR_KEYSET_DRIVEN: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SQL_CURSOR_DYNAMIC: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SQL_CURSOR_STATIC: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const SQL_TIMESTAMP: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const SQL_LONGVARCHAR: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SQL_BINARY: ::core::ffi::c_int = -(2 as ::core::ffi::c_int);
pub const SQL_VARBINARY: ::core::ffi::c_int = -(3 as ::core::ffi::c_int);
pub const SQL_LONGVARBINARY: ::core::ffi::c_int = -(4 as ::core::ffi::c_int);
pub const SQL_C_CHAR: ::core::ffi::c_int = SQL_CHAR;
pub const SQL_C_BINARY: ::core::ffi::c_int = SQL_BINARY;
pub const SQL_LEN_DATA_AT_EXEC_OFFSET: ::core::ffi::c_int = -(100 as ::core::ffi::c_int);
pub const SQL_COLUMN_TYPE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SQL_COLUMN_LENGTH: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const SQL_COLUMN_PRECISION: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const SQL_COLUMN_SCALE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const SQL_COLUMN_DISPLAY_SIZE: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const SQL_COLUMN_TYPE_NAME: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
pub const SQL_NO_TOTAL: ::core::ffi::c_int = -(4 as ::core::ffi::c_int);
pub const SQL_DRIVER_NOPROMPT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SQL_PARAM_INPUT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SQL_WCHAR: SQLLEN = -8 as SQLLEN;
pub const SQL_WVARCHAR: ::core::ffi::c_int = -(9 as ::core::ffi::c_int);
pub const SQL_WLONGVARCHAR: ::core::ffi::c_int = -(10 as ::core::ffi::c_int);
pub const ODBC_TYPE: [::core::ffi::c_char; 9] = unsafe {
    ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"unixODBC\0")
};
pub const O_RDONLY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut arginfo_odbc_close_all: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_odbc_binmode: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_odbc_longreadlen: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_odbc_prepare: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_odbc_execute: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_odbc_cursor: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_odbc_data_source: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_odbc_fetch_object: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_odbc_fetch_array: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_odbc_fetch_into: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_odbc_fetch_row: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_odbc_result: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_odbc_result_all: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_odbc_free_result: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_odbc_connect: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_odbc_close: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_odbc_num_rows: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_odbc_next_result: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_odbc_field_name: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_odbc_field_len: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_odbc_field_num: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_odbc_autocommit: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_odbc_commit: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_odbc_error: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_odbc_setoption: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_odbc_tables: [zend_internal_arg_info; 6] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut arginfo_odbc_columns: [zend_internal_arg_info; 6] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut arginfo_odbc_gettypeinfo: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_odbc_primarykeys: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_odbc_procedurecolumns: [zend_internal_arg_info; 6] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut arginfo_odbc_procedures: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_odbc_foreignkeys: [zend_internal_arg_info; 8] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 8];
static mut arginfo_odbc_specialcolumns: [zend_internal_arg_info; 8] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 8];
static mut arginfo_odbc_statistics: [zend_internal_arg_info; 7] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 7];
static mut arginfo_odbc_columnprivileges: [zend_internal_arg_info; 6] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut arginfo_odbc_connection_string_is_quoted: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_odbc_connection_string_quote: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
pub static mut ext_functions: [zend_function_entry; 49] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 49];
unsafe extern "C" fn register_odbc_symbols(mut module_number: ::core::ffi::c_int) {
    zend_register_string_constant(
        b"ODBC_TYPE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"unixODBC\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"ODBC_BINMODE_PASSTHRU\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"ODBC_BINMODE_RETURN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"ODBC_BINMODE_CONVERT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_ODBC_CURSORS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        110 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_CUR_USE_DRIVER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_CUR_USE_IF_NEEDED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_CUR_USE_ODBC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_CONCURRENCY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        7 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_CONCUR_READ_ONLY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_CONCUR_LOCK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_CONCUR_ROWVER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        3 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_CONCUR_VALUES\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_CURSOR_TYPE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        6 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_CURSOR_FORWARD_ONLY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_CURSOR_KEYSET_DRIVEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_CURSOR_DYNAMIC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_CURSOR_STATIC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        3 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_KEYSET_SIZE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        8 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_FETCH_FIRST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_FETCH_NEXT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_CHAR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_VARCHAR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        12 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_LONGVARCHAR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        -(1 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_DECIMAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        3 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_NUMERIC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_BIT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        -(7 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_TINYINT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        -(6 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_SMALLINT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        5 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_INTEGER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_BIGINT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        -(5 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_REAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        7 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_FLOAT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        6 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_DOUBLE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        8 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_BINARY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        -(2 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_VARBINARY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        -(3 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_LONGVARBINARY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        -(4 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_DATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        9 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_TIME\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        10 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_TIMESTAMP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        11 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_TYPE_DATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        91 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_TYPE_TIME\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        92 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_TYPE_TIMESTAMP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        93 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_WCHAR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        -(8 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_WVARCHAR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        -(9 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_WLONGVARCHAR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        -(10 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_BEST_ROWID\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_ROWVER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_SCOPE_CURROW\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_SCOPE_TRANSACTION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_SCOPE_SESSION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_NO_NULLS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_NULLABLE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_INDEX_UNIQUE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_INDEX_ALL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_ENSURE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SQL_QUICK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    let mut attribute_Deprecated_func_odbc_result_all_0: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"odbc_result_all\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        *zend_known_strings
            .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string,
        1 as uint32_t,
    );
    let mut __z: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_odbc_result_all_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_8_DOT_1 as ::core::ffi::c_int as isize) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh2 = (*(&raw mut (*attribute_Deprecated_func_odbc_result_all_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh2 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    zend_add_parameter_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"odbc_connect\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        2 as uint32_t,
        *zend_known_strings
            .offset(ZEND_STR_SENSITIVEPARAMETER as ::core::ffi::c_int as isize)
            as *mut zend_string,
        0 as uint32_t,
    );
    zend_add_parameter_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"odbc_pconnect\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        2 as uint32_t,
        *zend_known_strings
            .offset(ZEND_STR_SENSITIVEPARAMETER as ::core::ffi::c_int as isize)
            as *mut zend_string,
        0 as uint32_t,
    );
}
unsafe extern "C" fn register_class_Odbc_Connection() -> *mut zend_class_entry {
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
        b"Odbc\\Connection\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"Odbc\\Connection\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        (ZEND_ACC_NO_DYNAMIC_PROPERTIES | ZEND_ACC_NOT_SERIALIZABLE) as uint32_t,
    );
    return class_entry;
}
unsafe extern "C" fn register_class_Odbc_Result() -> *mut zend_class_entry {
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
        b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        (ZEND_ACC_NO_DYNAMIC_PROPERTIES | ZEND_ACC_NOT_SERIALIZABLE) as uint32_t,
    );
    return class_entry;
}
pub const PHP_ODBC_CFLAGS: [::core::ffi::c_char; 59] = unsafe {
    ::core::mem::transmute::<
        [u8; 59],
        [::core::ffi::c_char; 59],
    >(*b"-I/home/hatch/workspace/php-rust/tmp/r536/root/usr/include\0")
};
pub const PHP_ODBC_LFLAGS: [::core::ffi::c_char; 55] = unsafe {
    ::core::mem::transmute::<
        [u8; 55],
        [::core::ffi::c_char; 55],
    >(*b"-L/home/hatch/workspace/php-rust/tmp/r536/root/usr/lib\0")
};
pub const PHP_ODBC_LIBS: [::core::ffi::c_char; 7] = unsafe {
    ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"-lodbc\0")
};
pub const PHP_ODBC_TYPE: [::core::ffi::c_char; 9] = unsafe {
    ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"unixODBC\0")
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
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const PHP_VERSION: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"8.5.15-dev\0")
};
unsafe extern "C" fn run_static_initializers() {
    ini_entries = [
        _zend_ini_entry_def {
            name: b"odbc.allow_persistent\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: &raw mut odbc_globals as *mut ::core::ffi::c_void,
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
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"odbc.max_persistent\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 8 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut odbc_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                display_link_nums
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"odbc.max_links\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 16 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut odbc_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                display_link_nums
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"odbc.defaultlrl\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 40 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut odbc_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"4096\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                display_lrl
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"odbc.defaultbinmode\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 48 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut odbc_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                display_binmode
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
            name: b"odbc.check_persistent\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 1 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut odbc_globals as *mut ::core::ffi::c_void,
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
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"odbc.default_cursortype\0" as *const u8
                as *const ::core::ffi::c_char,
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
            mh_arg1: 56 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut odbc_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"3\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                display_cursortype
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
            fname: b"odbc_close_all\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_close_all
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_close_all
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
            fname: b"odbc_binmode\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_binmode
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_binmode as *const _zend_internal_arg_info,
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
            fname: b"odbc_longreadlen\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_longreadlen
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_longreadlen
                as *const _zend_internal_arg_info,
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
            fname: b"odbc_prepare\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_prepare
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_prepare as *const _zend_internal_arg_info,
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
            fname: b"odbc_execute\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_execute
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_execute as *const _zend_internal_arg_info,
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
            fname: b"odbc_cursor\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_cursor
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_cursor as *const _zend_internal_arg_info,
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
            fname: b"odbc_data_source\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_data_source
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_data_source
                as *const _zend_internal_arg_info,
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
            fname: b"odbc_exec\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_exec
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_prepare as *const _zend_internal_arg_info,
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
            fname: b"odbc_do\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_exec
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_prepare as *const _zend_internal_arg_info,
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
            fname: b"odbc_fetch_object\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_fetch_object
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_fetch_object
                as *const _zend_internal_arg_info,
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
            fname: b"odbc_fetch_array\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_fetch_array
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_fetch_array
                as *const _zend_internal_arg_info,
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
            fname: b"odbc_fetch_into\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_fetch_into
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_fetch_into
                as *const _zend_internal_arg_info,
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
            fname: b"odbc_fetch_row\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_fetch_row
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_fetch_row
                as *const _zend_internal_arg_info,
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
            fname: b"odbc_result\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_result
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_result as *const _zend_internal_arg_info,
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
            fname: b"odbc_result_all\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_result_all
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_result_all
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"odbc_free_result\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_free_result
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_free_result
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
            fname: b"odbc_connect\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_connect
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_connect as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"odbc_pconnect\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_pconnect
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_connect as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"odbc_close\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_close
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_close as *const _zend_internal_arg_info,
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
            fname: b"odbc_num_rows\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_num_rows
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_num_rows as *const _zend_internal_arg_info,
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
            fname: b"odbc_next_result\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_next_result
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_next_result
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
            fname: b"odbc_num_fields\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_num_fields
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_num_rows as *const _zend_internal_arg_info,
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
            fname: b"odbc_field_name\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_field_name
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_field_name
                as *const _zend_internal_arg_info,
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
            fname: b"odbc_field_type\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_field_type
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_field_name
                as *const _zend_internal_arg_info,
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
            fname: b"odbc_field_len\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_field_len
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_field_len
                as *const _zend_internal_arg_info,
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
            fname: b"odbc_field_precision\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_field_len
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_field_len
                as *const _zend_internal_arg_info,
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
            fname: b"odbc_field_scale\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_field_scale
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_field_len
                as *const _zend_internal_arg_info,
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
            fname: b"odbc_field_num\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_field_num
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_field_num
                as *const _zend_internal_arg_info,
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
            fname: b"odbc_autocommit\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_autocommit
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_autocommit
                as *const _zend_internal_arg_info,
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
            fname: b"odbc_commit\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_commit
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_commit as *const _zend_internal_arg_info,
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
            fname: b"odbc_rollback\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_rollback
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_commit as *const _zend_internal_arg_info,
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
            fname: b"odbc_error\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_error
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_error as *const _zend_internal_arg_info,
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
            fname: b"odbc_errormsg\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_errormsg
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_error as *const _zend_internal_arg_info,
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
            fname: b"odbc_setoption\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_setoption
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_setoption
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"odbc_tables\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_tables
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_tables as *const _zend_internal_arg_info,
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
            fname: b"odbc_columns\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_columns
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_columns as *const _zend_internal_arg_info,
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
            fname: b"odbc_gettypeinfo\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_gettypeinfo
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_gettypeinfo
                as *const _zend_internal_arg_info,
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
            fname: b"odbc_primarykeys\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_primarykeys
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_primarykeys
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"odbc_procedurecolumns\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_procedurecolumns
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_procedurecolumns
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
            fname: b"odbc_procedures\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_procedures
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_procedures
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"odbc_foreignkeys\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_foreignkeys
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_foreignkeys
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 8]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"odbc_specialcolumns\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_specialcolumns
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_specialcolumns
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 8]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"odbc_statistics\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_statistics
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_statistics
                as *const _zend_internal_arg_info,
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
            fname: b"odbc_tableprivileges\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_tableprivileges
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_primarykeys
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"odbc_columnprivileges\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_columnprivileges
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_columnprivileges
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
            fname: b"odbc_connection_string_is_quoted\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_connection_string_is_quoted
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_connection_string_is_quoted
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
            fname: b"odbc_connection_string_should_quote\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_connection_string_should_quote
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_connection_string_is_quoted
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
            fname: b"odbc_connection_string_quote\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_odbc_connection_string_quote
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_odbc_connection_string_quote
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
    arginfo_odbc_connection_string_quote = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"str\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_connection_string_is_quoted = [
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
            name: b"str\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_columnprivileges = [
        _zend_internal_arg_info {
            name: 5 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"odbc\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"catalog\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"schema\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"table\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"column\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_primarykeys = [
        _zend_internal_arg_info {
            name: 4 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"odbc\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"catalog\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"schema\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"table\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_statistics = [
        _zend_internal_arg_info {
            name: 6 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"odbc\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"catalog\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"schema\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"table\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"unique\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"accuracy\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_specialcolumns = [
        _zend_internal_arg_info {
            name: 7 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"odbc\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"type\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"catalog\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"schema\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"table\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"scope\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"nullable\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_foreignkeys = [
        _zend_internal_arg_info {
            name: 7 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"odbc\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"pk_catalog\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"pk_schema\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"pk_table\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"fk_catalog\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"fk_schema\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"fk_table\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_procedures = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"odbc\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"catalog\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"schema\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"procedure\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_procedurecolumns = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"odbc\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"catalog\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"schema\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"procedure\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"column\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_gettypeinfo = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"odbc\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"data_type\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_odbc_columns = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"odbc\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"catalog\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"schema\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"table\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"column\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_tables = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"odbc\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"catalog\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"schema\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"table\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"types\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_setoption = [
        _zend_internal_arg_info {
            name: 4 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"odbc\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Connection|Odbc\\Result\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (0 as ::core::ffi::c_int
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
            name: b"which\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"option\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_error = [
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
            name: b"odbc\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_odbc_commit = [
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
            name: b"odbc\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
    arginfo_odbc_autocommit = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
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
            name: b"odbc\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"enable\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_field_num = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"statement\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"field\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_field_len = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"statement\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"field\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_field_name = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"statement\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"field\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_num_rows = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"statement\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
    arginfo_odbc_next_result = [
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
            name: b"statement\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
    arginfo_odbc_close = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"odbc\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
    arginfo_odbc_connect = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"dsn\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"user\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"password\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"cursor_option\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"SQL_CUR_USE_DRIVER\0" as *const u8
                as *const ::core::ffi::c_char,
        },
    ];
    arginfo_odbc_free_result = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            name: b"statement\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
    arginfo_odbc_result_all = [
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
            name: b"statement\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"format\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_result = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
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
            name: b"statement\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"field\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
    ];
    arginfo_odbc_fetch_row = [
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
            name: b"statement\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"row\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_fetch_into = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"statement\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"array\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"row\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_fetch_array = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            name: b"statement\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"row\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_fetch_object = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"stdClass\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"statement\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"row\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_prepare = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"odbc\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
    arginfo_odbc_data_source = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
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
            name: b"odbc\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Connection\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"fetch_type\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_cursor = [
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
            name: b"statement\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
    arginfo_odbc_execute = [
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
            name: b"statement\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"params\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_longreadlen = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            name: b"statement\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"length\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_binmode = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            name: b"statement\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Odbc\\Result\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"mode\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_odbc_close_all = [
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
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
