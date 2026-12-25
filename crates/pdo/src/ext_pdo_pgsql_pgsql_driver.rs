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
#[repr(C)]
pub struct pg_conn {
    _private: [u8; 0],
}
#[repr(C)]
pub struct pg_result {
    _private: [u8; 0],
}
extern "C" {
    fn strtoul(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_ulong;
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
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strpbrk(
        __s: *const ::core::ffi::c_char,
        __accept: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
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
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_release_fcall_info_cache(fcc: *mut zend_fcall_info_cache);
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
    fn add_index_long(arg: *mut zval, index: zend_ulong, n: zend_long);
    fn add_index_string(
        arg: *mut zval,
        index: zend_ulong,
        str: *const ::core::ffi::c_char,
    );
    fn add_next_index_long(arg: *mut zval, n: zend_long) -> zend_result;
    fn add_next_index_null(arg: *mut zval) -> zend_result;
    fn add_next_index_string(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn add_next_index_stringl(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
        length: size_t,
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
    fn zend_is_iterable(iterable: *const zval) -> bool;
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
    fn zend_iterator_dtor(iter: *mut zend_object_iterator);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_calloc(nmemb: size_t, len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_strdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_index_add(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_del(ht: *mut HashTable, h: zend_ulong) -> zend_result;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_gc_get_status(status: *mut zend_gc_status);
    fn zend_get_gc_buffer_grow(gc_buffer: *mut zend_get_gc_buffer);
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn _try_convert_to_string(op: *mut zval) -> bool;
    static mut executor_globals: zend_executor_globals;
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_list_close(res: *mut zend_resource);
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
    fn _php_stream_alloc(
        ops: *const php_stream_ops,
        abstract_0: *mut ::core::ffi::c_void,
        persistent_id: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> *mut php_stream;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_write(
        stream: *mut php_stream,
        buf: *const ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
    fn _php_stream_get_line(
        stream: *mut php_stream,
        buf: *mut ::core::ffi::c_char,
        maxlen: size_t,
        returned_len: *mut size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn php_addcslashes_str(
        str: *const ::core::ffi::c_char,
        len: size_t,
        what: *const ::core::ffi::c_char,
        what_len: size_t,
    ) -> *mut zend_string;
    fn poll(
        __fds: *mut pollfd,
        __nfds: nfds_t,
        __timeout: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn pdo_handle_error(dbh: *mut pdo_dbh_t, stmt: *mut pdo_stmt_t);
    fn pdo_parse_params(
        stmt: *mut pdo_stmt_t,
        inquery: *mut zend_string,
        outquery: *mut *mut zend_string,
    ) -> ::core::ffi::c_int;
    fn pdo_get_long_param(lval: *mut zend_long, value: *const zval) -> bool;
    fn pdo_get_bool_param(bval: *mut bool, value: *const zval) -> bool;
    fn pdo_throw_exception(
        driver_errcode: ::core::ffi::c_uint,
        driver_errmsg: *mut ::core::ffi::c_char,
        pdo_error: *mut pdo_error_type,
    );
    static mut file_globals: php_file_globals;
    fn PQconnectdb(conninfo: *const ::core::ffi::c_char) -> *mut PGconn;
    fn PQfinish(conn: *mut PGconn);
    fn PQreset(conn: *mut PGconn);
    fn PQstatus(conn: *const PGconn) -> ConnStatusType;
    fn PQtransactionStatus(conn: *const PGconn) -> PGTransactionStatusType;
    fn PQparameterStatus(
        conn: *const PGconn,
        paramName: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn PQerrorMessage(conn: *const PGconn) -> *mut ::core::ffi::c_char;
    fn PQsocket(conn: *const PGconn) -> ::core::ffi::c_int;
    fn PQbackendPID(conn: *const PGconn) -> ::core::ffi::c_int;
    fn PQsetNoticeProcessor(
        conn: *mut PGconn,
        proc_0: PQnoticeProcessor,
        arg: *mut ::core::ffi::c_void,
    ) -> PQnoticeProcessor;
    fn PQexec(conn: *mut PGconn, query: *const ::core::ffi::c_char) -> *mut PGresult;
    fn PQexecParams(
        conn: *mut PGconn,
        command: *const ::core::ffi::c_char,
        nParams: ::core::ffi::c_int,
        paramTypes: *const Oid,
        paramValues: *const *const ::core::ffi::c_char,
        paramLengths: *const ::core::ffi::c_int,
        paramFormats: *const ::core::ffi::c_int,
        resultFormat: ::core::ffi::c_int,
    ) -> *mut PGresult;
    fn PQgetResult(conn: *mut PGconn) -> *mut PGresult;
    fn PQconsumeInput(conn: *mut PGconn) -> ::core::ffi::c_int;
    fn PQnotifies(conn: *mut PGconn) -> *mut PGnotify;
    fn PQputCopyData(
        conn: *mut PGconn,
        buffer: *const ::core::ffi::c_char,
        nbytes: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn PQputCopyEnd(
        conn: *mut PGconn,
        errormsg: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn PQgetCopyData(
        conn: *mut PGconn,
        buffer: *mut *mut ::core::ffi::c_char,
        async_0: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn PQresultStatus(res: *const PGresult) -> ExecStatusType;
    fn PQresultErrorField(
        res: *const PGresult,
        fieldcode: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn PQoidValue(res: *const PGresult) -> Oid;
    fn PQcmdTuples(res: *mut PGresult) -> *mut ::core::ffi::c_char;
    fn PQgetvalue(
        res: *const PGresult,
        tup_num: ::core::ffi::c_int,
        field_num: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn PQgetlength(
        res: *const PGresult,
        tup_num: ::core::ffi::c_int,
        field_num: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn PQclear(res: *mut PGresult);
    fn PQfreemem(ptr: *mut ::core::ffi::c_void);
    fn PQescapeStringConn(
        conn: *mut PGconn,
        to: *mut ::core::ffi::c_char,
        from: *const ::core::ffi::c_char,
        length: size_t,
        error: *mut ::core::ffi::c_int,
    ) -> size_t;
    fn PQescapeByteaConn(
        conn: *mut PGconn,
        from: *const ::core::ffi::c_uchar,
        from_length: size_t,
        to_length: *mut size_t,
    ) -> *mut ::core::ffi::c_uchar;
    fn lo_open(
        conn: *mut PGconn,
        lobjId: Oid,
        mode: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn lo_close(conn: *mut PGconn, fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn lo_read(
        conn: *mut PGconn,
        fd: ::core::ffi::c_int,
        buf: *mut ::core::ffi::c_char,
        len: size_t,
    ) -> ::core::ffi::c_int;
    fn lo_write(
        conn: *mut PGconn,
        fd: ::core::ffi::c_int,
        buf: *const ::core::ffi::c_char,
        len: size_t,
    ) -> ::core::ffi::c_int;
    fn lo_lseek64(
        conn: *mut PGconn,
        fd: ::core::ffi::c_int,
        offset: pg_int64,
        whence: ::core::ffi::c_int,
    ) -> pg_int64;
    fn lo_creat(conn: *mut PGconn, mode: ::core::ffi::c_int) -> Oid;
    fn lo_unlink(conn: *mut PGconn, lobjId: Oid) -> ::core::ffi::c_int;
    fn PQlibVersion() -> ::core::ffi::c_int;
    fn pdo_pgsql_scanner(s: *mut pdo_scanner_t) -> ::core::ffi::c_int;
    static pgsql_stmt_methods: pdo_stmt_methods;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_append_printf(
        dest: *mut smart_str,
        format: *const ::core::ffi::c_char,
        ...
    );
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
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
pub type int32_t = __int32_t;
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
pub type zend_hrtime_t = uint64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_gc_status {
    pub active: bool,
    pub gc_protected: bool,
    pub full: bool,
    pub runs: uint32_t,
    pub collected: uint32_t,
    pub threshold: uint32_t,
    pub buf_size: uint32_t,
    pub num_roots: uint32_t,
    pub application_time: zend_hrtime_t,
    pub collector_time: zend_hrtime_t,
    pub dtor_time: zend_hrtime_t,
    pub free_time: zend_hrtime_t,
}
pub type zend_gc_status = _zend_gc_status;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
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
// Hand-written bitfield accessors (round 528, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hostent {
    pub h_name: *mut ::core::ffi::c_char,
    pub h_aliases: *mut *mut ::core::ffi::c_char,
    pub h_addrtype: ::core::ffi::c_int,
    pub h_length: ::core::ffi::c_int,
    pub h_addr_list: *mut *mut ::core::ffi::c_char,
}
pub type php_socket_t = ::core::ffi::c_int;
pub type nfds_t = ::core::ffi::c_ulong;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pollfd {
    pub fd: ::core::ffi::c_int,
    pub events: ::core::ffi::c_short,
    pub revents: ::core::ffi::c_short,
}
pub type php_pollfd = pollfd;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _pdo_dbh_t {
    pub methods: *const pdo_dbh_methods,
    pub driver_data: *mut ::core::ffi::c_void,
    pub username: *mut ::core::ffi::c_char,
    pub password: *mut ::core::ffi::c_char,
    pub is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify: [u8; 1],
    pub skip_param_evt: uint8_t,
    pub error_mode: uint8_t,
    pub oracle_nulls: uint8_t,
    pub native_case: uint8_t,
    pub desired_case: uint8_t,
    pub max_escaped_char_length: uint8_t,
    pub data_source: *const ::core::ffi::c_char,
    pub data_source_len: size_t,
    pub error_code: pdo_error_type,
    pub default_fetch_type: uint16_t,
    pub persistent_id: *const ::core::ffi::c_char,
    pub persistent_id_len: size_t,
    pub refcount: uint32_t,
    pub cls_methods: [*mut HashTable; 2],
    pub driver: *mut pdo_driver_t,
    pub def_stmt_ce: *mut zend_class_entry,
    pub def_stmt_ctor_args: zval,
    pub query_stmt: *mut pdo_stmt_t,
    pub query_stmt_obj: *mut zend_object,
}
// Hand-written bitfield accessors (round 528, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
impl _pdo_dbh_t {
    pub fn is_persistent(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 0) & 1) != 0
    }
    pub fn set_is_persistent(&mut self, value: bool) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
    pub fn auto_commit(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 1) & 1) != 0
    }
    pub fn set_auto_commit(&mut self, value: bool) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 1)) | ((value & 1) << 1);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
    pub fn is_closed(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 2) & 1) != 0
    }
    pub fn set_is_closed(&mut self, value: bool) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 2)) | ((value & 1) << 2);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
    pub fn alloc_own_columns(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 3) & 1) != 0
    }
    pub fn set_alloc_own_columns(&mut self, value: bool) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
    pub fn in_txn(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 4) & 1) != 0
    }
    pub fn set_in_txn(&mut self, value: bool) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
    pub fn stringify(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 5) & 1) != 0
    }
    pub fn set_stringify(&mut self, value: bool) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 5)) | ((value & 1) << 5);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
}
pub type pdo_stmt_t = _pdo_stmt_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _pdo_stmt_t {
    pub methods: *const pdo_stmt_methods,
    pub driver_data: *mut ::core::ffi::c_void,
    pub error_code: pdo_error_type,
    pub executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved: [u8; 2],
    pub bound_params: *mut HashTable,
    pub bound_param_map: *mut HashTable,
    pub bound_columns: *mut HashTable,
    pub columns: *mut pdo_column_data,
    pub column_count: int32_t,
    pub default_fetch_type: pdo_fetch_type,
    pub fetch: C2RustUnnamed_15,
    pub lazy_object_ref: *mut zend_object,
    pub dbh: *mut pdo_dbh_t,
    pub database_object_handle: *mut zend_object,
    pub row_count: zend_long,
    pub query_string: *mut zend_string,
    pub active_query_string: *mut zend_string,
    pub named_rewrite_template: *const ::core::ffi::c_char,
    pub std: zend_object,
}
// Hand-written bitfield accessors (round 528, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
impl _pdo_stmt_t {
    pub fn executed(&self) -> u16 {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 0) & 1) as u16
    }
    pub fn set_executed(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
    pub fn in_fetch(&self) -> u16 {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 1) & 1) as u16
    }
    pub fn set_in_fetch(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(1 << 1)) | ((value & 1) << 1);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
    pub fn supports_placeholders(&self) -> u16 {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 2) & 3) as u16
    }
    pub fn set_supports_placeholders(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(3 << 2)) | ((value & 3) << 2);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
    pub fn in_param_event(&self) -> u16 {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 4) & 1) as u16
    }
    pub fn set_in_param_event(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
    pub fn execute_incomplete(&self) -> u16 {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 5) & 1) as u16
    }
    pub fn set_execute_incomplete(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(1 << 5)) | ((value & 1) << 5);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
    pub fn reserved(&self) -> u16 {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 6) & 1023) as u16
    }
    pub fn set_reserved(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(1023 << 6)) | ((value & 1023) << 6);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
}
pub type pdo_dbh_t = _pdo_dbh_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub column: ::core::ffi::c_int,
    pub cls: C2RustUnnamed_17,
    pub func: C2RustUnnamed_16,
    pub into: *mut zend_object,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub fcc: zend_fcall_info_cache,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub ctor_args: *mut HashTable,
    pub ce: *mut zend_class_entry,
}
pub type pdo_fetch_type = ::core::ffi::c_uint;
pub const PDO_FETCH_KEY_PAIR: pdo_fetch_type = 12;
pub const PDO_FETCH_NAMED: pdo_fetch_type = 11;
pub const PDO_FETCH_FUNC: pdo_fetch_type = 10;
pub const PDO_FETCH_INTO: pdo_fetch_type = 9;
pub const PDO_FETCH_CLASS: pdo_fetch_type = 8;
pub const PDO_FETCH_COLUMN: pdo_fetch_type = 7;
pub const PDO_FETCH_BOUND: pdo_fetch_type = 6;
pub const PDO_FETCH_OBJ: pdo_fetch_type = 5;
pub const PDO_FETCH_BOTH: pdo_fetch_type = 4;
pub const PDO_FETCH_NUM: pdo_fetch_type = 3;
pub const PDO_FETCH_ASSOC: pdo_fetch_type = 2;
pub const PDO_FETCH_LAZY: pdo_fetch_type = 1;
pub const PDO_FETCH_USE_DEFAULT: pdo_fetch_type = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_column_data {
    pub name: *mut zend_string,
    pub maxlen: size_t,
    pub precision: zend_ulong,
}
pub type pdo_error_type = [::core::ffi::c_char; 6];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_stmt_methods {
    pub dtor: pdo_stmt_dtor_func,
    pub executer: pdo_stmt_execute_func,
    pub fetcher: pdo_stmt_fetch_func,
    pub describer: pdo_stmt_describe_col_func,
    pub get_col: pdo_stmt_get_col_data_func,
    pub param_hook: pdo_stmt_param_hook_func,
    pub set_attribute: pdo_stmt_set_attr_func,
    pub get_attribute: pdo_stmt_get_attr_func,
    pub get_column_meta: pdo_stmt_get_column_meta_func,
    pub next_rowset: pdo_stmt_next_rowset_func,
    pub cursor_closer: pdo_stmt_cursor_closer_func,
}
pub type pdo_stmt_cursor_closer_func = Option<
    unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int,
>;
pub type pdo_stmt_next_rowset_func = Option<
    unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int,
>;
pub type pdo_stmt_get_column_meta_func = Option<
    unsafe extern "C" fn(*mut pdo_stmt_t, zend_long, *mut zval) -> ::core::ffi::c_int,
>;
pub type pdo_stmt_get_attr_func = Option<
    unsafe extern "C" fn(*mut pdo_stmt_t, zend_long, *mut zval) -> ::core::ffi::c_int,
>;
pub type pdo_stmt_set_attr_func = Option<
    unsafe extern "C" fn(*mut pdo_stmt_t, zend_long, *mut zval) -> ::core::ffi::c_int,
>;
pub type pdo_stmt_param_hook_func = Option<
    unsafe extern "C" fn(
        *mut pdo_stmt_t,
        *mut pdo_bound_param_data,
        pdo_param_event,
    ) -> ::core::ffi::c_int,
>;
pub type pdo_param_event = ::core::ffi::c_uint;
pub const PDO_PARAM_EVT_NORMALIZE: pdo_param_event = 6;
pub const PDO_PARAM_EVT_FETCH_POST: pdo_param_event = 5;
pub const PDO_PARAM_EVT_FETCH_PRE: pdo_param_event = 4;
pub const PDO_PARAM_EVT_EXEC_POST: pdo_param_event = 3;
pub const PDO_PARAM_EVT_EXEC_PRE: pdo_param_event = 2;
pub const PDO_PARAM_EVT_FREE: pdo_param_event = 1;
pub const PDO_PARAM_EVT_ALLOC: pdo_param_event = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_bound_param_data {
    pub parameter: zval,
    pub driver_params: zval,
    pub paramno: zend_long,
    pub name: *mut zend_string,
    pub max_value_len: zend_long,
    pub driver_data: *mut ::core::ffi::c_void,
    pub stmt: *mut pdo_stmt_t,
    pub param_type: pdo_param_type,
    pub is_param: ::core::ffi::c_int,
}
pub type pdo_param_type = ::core::ffi::c_uint;
pub const PDO_PARAM_STR_CHAR: pdo_param_type = 536870912;
pub const PDO_PARAM_STR_NATL: pdo_param_type = 1073741824;
pub const PDO_PARAM_INPUT_OUTPUT: pdo_param_type = 2147483648;
pub const PDO_PARAM_STMT: pdo_param_type = 4;
pub const PDO_PARAM_LOB: pdo_param_type = 3;
pub const PDO_PARAM_STR: pdo_param_type = 2;
pub const PDO_PARAM_INT: pdo_param_type = 1;
pub const PDO_PARAM_BOOL: pdo_param_type = 5;
pub const PDO_PARAM_NULL: pdo_param_type = 0;
pub type pdo_stmt_get_col_data_func = Option<
    unsafe extern "C" fn(
        *mut pdo_stmt_t,
        ::core::ffi::c_int,
        *mut zval,
        *mut pdo_param_type,
    ) -> ::core::ffi::c_int,
>;
pub type pdo_stmt_describe_col_func = Option<
    unsafe extern "C" fn(*mut pdo_stmt_t, ::core::ffi::c_int) -> ::core::ffi::c_int,
>;
pub type pdo_stmt_fetch_func = Option<
    unsafe extern "C" fn(
        *mut pdo_stmt_t,
        pdo_fetch_orientation,
        zend_long,
    ) -> ::core::ffi::c_int,
>;
pub type pdo_fetch_orientation = ::core::ffi::c_uint;
pub const PDO_FETCH_ORI_REL: pdo_fetch_orientation = 5;
pub const PDO_FETCH_ORI_ABS: pdo_fetch_orientation = 4;
pub const PDO_FETCH_ORI_LAST: pdo_fetch_orientation = 3;
pub const PDO_FETCH_ORI_FIRST: pdo_fetch_orientation = 2;
pub const PDO_FETCH_ORI_PRIOR: pdo_fetch_orientation = 1;
pub const PDO_FETCH_ORI_NEXT: pdo_fetch_orientation = 0;
pub type pdo_stmt_execute_func = Option<
    unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int,
>;
pub type pdo_stmt_dtor_func = Option<
    unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_driver_t {
    pub driver_name: *const ::core::ffi::c_char,
    pub driver_name_len: size_t,
    pub api_version: zend_ulong,
    pub db_handle_factory: Option<
        unsafe extern "C" fn(*mut pdo_dbh_t, *mut zval) -> ::core::ffi::c_int,
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_dbh_methods {
    pub closer: pdo_dbh_close_func,
    pub preparer: pdo_dbh_prepare_func,
    pub doer: pdo_dbh_do_func,
    pub quoter: pdo_dbh_quote_func,
    pub begin: pdo_dbh_txn_func,
    pub commit: pdo_dbh_txn_func,
    pub rollback: pdo_dbh_txn_func,
    pub set_attribute: pdo_dbh_set_attr_func,
    pub last_id: pdo_dbh_last_id_func,
    pub fetch_err: pdo_dbh_fetch_error_func,
    pub get_attribute: pdo_dbh_get_attr_func,
    pub check_liveness: pdo_dbh_check_liveness_func,
    pub get_driver_methods: pdo_dbh_get_driver_methods_func,
    pub persistent_shutdown: pdo_dbh_request_shutdown,
    pub in_transaction: pdo_dbh_txn_func,
    pub get_gc: pdo_dbh_get_gc_func,
    pub scanner: pdo_dbh_sql_scanner,
}
pub type pdo_dbh_sql_scanner = Option<
    unsafe extern "C" fn(*mut pdo_scanner_t) -> ::core::ffi::c_int,
>;
pub type pdo_scanner_t = _pdo_scanner_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _pdo_scanner_t {
    pub ptr: *const ::core::ffi::c_char,
    pub cur: *const ::core::ffi::c_char,
    pub tok: *const ::core::ffi::c_char,
    pub end: *const ::core::ffi::c_char,
}
pub type pdo_dbh_get_gc_func = Option<
    unsafe extern "C" fn(*mut pdo_dbh_t, *mut zend_get_gc_buffer) -> (),
>;
pub type pdo_dbh_txn_func = Option<unsafe extern "C" fn(*mut pdo_dbh_t) -> bool>;
pub type pdo_dbh_request_shutdown = Option<unsafe extern "C" fn(*mut pdo_dbh_t) -> ()>;
pub type pdo_dbh_get_driver_methods_func = Option<
    unsafe extern "C" fn(
        *mut pdo_dbh_t,
        ::core::ffi::c_int,
    ) -> *const zend_function_entry,
>;
pub type pdo_dbh_check_liveness_func = Option<
    unsafe extern "C" fn(*mut pdo_dbh_t) -> zend_result,
>;
pub type pdo_dbh_get_attr_func = Option<
    unsafe extern "C" fn(*mut pdo_dbh_t, zend_long, *mut zval) -> ::core::ffi::c_int,
>;
pub type pdo_dbh_fetch_error_func = Option<
    unsafe extern "C" fn(*mut pdo_dbh_t, *mut pdo_stmt_t, *mut zval) -> (),
>;
pub type pdo_dbh_last_id_func = Option<
    unsafe extern "C" fn(*mut pdo_dbh_t, *const zend_string) -> *mut zend_string,
>;
pub type pdo_dbh_set_attr_func = Option<
    unsafe extern "C" fn(*mut pdo_dbh_t, zend_long, *mut zval) -> bool,
>;
pub type pdo_dbh_quote_func = Option<
    unsafe extern "C" fn(
        *mut pdo_dbh_t,
        *const zend_string,
        pdo_param_type,
    ) -> *mut zend_string,
>;
pub type pdo_dbh_do_func = Option<
    unsafe extern "C" fn(*mut pdo_dbh_t, *const zend_string) -> zend_long,
>;
pub type pdo_dbh_prepare_func = Option<
    unsafe extern "C" fn(
        *mut pdo_dbh_t,
        *mut zend_string,
        *mut pdo_stmt_t,
        *mut zval,
    ) -> bool,
>;
pub type pdo_dbh_close_func = Option<unsafe extern "C" fn(*mut pdo_dbh_t) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _pdo_dbh_object_t {
    pub inner: *mut pdo_dbh_t,
    pub std: zend_object,
}
pub type pdo_dbh_object_t = _pdo_dbh_object_t;
pub type pdo_attribute_type = ::core::ffi::c_uint;
pub const PDO_ATTR_DRIVER_SPECIFIC: pdo_attribute_type = 1000;
pub const PDO_ATTR_DEFAULT_STR_PARAM: pdo_attribute_type = 21;
pub const PDO_ATTR_EMULATE_PREPARES: pdo_attribute_type = 20;
pub const PDO_ATTR_DEFAULT_FETCH_MODE: pdo_attribute_type = 19;
pub const PDO_ATTR_MAX_COLUMN_LEN: pdo_attribute_type = 18;
pub const PDO_ATTR_STRINGIFY_FETCHES: pdo_attribute_type = 17;
pub const PDO_ATTR_DRIVER_NAME: pdo_attribute_type = 16;
pub const PDO_ATTR_FETCH_CATALOG_NAMES: pdo_attribute_type = 15;
pub const PDO_ATTR_FETCH_TABLE_NAMES: pdo_attribute_type = 14;
pub const PDO_ATTR_STATEMENT_CLASS: pdo_attribute_type = 13;
pub const PDO_ATTR_PERSISTENT: pdo_attribute_type = 12;
pub const PDO_ATTR_ORACLE_NULLS: pdo_attribute_type = 11;
pub const PDO_ATTR_CURSOR: pdo_attribute_type = 10;
pub const PDO_ATTR_CURSOR_NAME: pdo_attribute_type = 9;
pub const PDO_ATTR_CASE: pdo_attribute_type = 8;
pub const PDO_ATTR_CONNECTION_STATUS: pdo_attribute_type = 7;
pub const PDO_ATTR_SERVER_INFO: pdo_attribute_type = 6;
pub const PDO_ATTR_CLIENT_VERSION: pdo_attribute_type = 5;
pub const PDO_ATTR_SERVER_VERSION: pdo_attribute_type = 4;
pub const PDO_ATTR_ERRMODE: pdo_attribute_type = 3;
pub const PDO_ATTR_TIMEOUT: pdo_attribute_type = 2;
pub const PDO_ATTR_PREFETCH: pdo_attribute_type = 1;
pub const PDO_ATTR_AUTOCOMMIT: pdo_attribute_type = 0;
pub type pdo_cursor_type = ::core::ffi::c_uint;
pub const PDO_CURSOR_SCROLL: pdo_cursor_type = 1;
pub const PDO_CURSOR_FWDONLY: pdo_cursor_type = 0;
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
pub const PDO_DBH_DRIVER_METHOD_KIND__MAX: C2RustUnnamed_18 = 2;
pub const PDO_DBH_DRIVER_METHOD_KIND_STMT: C2RustUnnamed_18 = 1;
pub const PDO_DBH_DRIVER_METHOD_KIND_DBH: C2RustUnnamed_18 = 0;
pub type pdo_placeholder_support = ::core::ffi::c_uint;
pub const PDO_PLACEHOLDER_POSITIONAL: pdo_placeholder_support = 2;
pub const PDO_PLACEHOLDER_NAMED: pdo_placeholder_support = 1;
pub const PDO_PLACEHOLDER_NONE: pdo_placeholder_support = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_file_globals {
    pub pclose_ret: ::core::ffi::c_int,
    pub def_chunk_size: size_t,
    pub auto_detect_line_endings: bool,
    pub default_socket_timeout: zend_long,
    pub user_agent: *mut ::core::ffi::c_char,
    pub from_address: *mut ::core::ffi::c_char,
    pub user_stream_current_filename: *const ::core::ffi::c_char,
    pub default_context: *mut php_stream_context,
    pub stream_wrappers: *mut HashTable,
    pub stream_filters: *mut HashTable,
    pub wrapper_errors: *mut HashTable,
    pub pclose_wait: ::core::ffi::c_int,
    pub tmp_host_info: hostent,
    pub tmp_host_buf: *mut ::core::ffi::c_char,
    pub tmp_host_buf_len: size_t,
}
pub type Oid = ::core::ffi::c_uint;
pub type pg_int64 = ::core::ffi::c_long;
pub type ConnStatusType = ::core::ffi::c_uint;
pub const CONNECTION_CHECK_STANDBY: ConnStatusType = 13;
pub const CONNECTION_CHECK_TARGET: ConnStatusType = 12;
pub const CONNECTION_GSS_STARTUP: ConnStatusType = 11;
pub const CONNECTION_CONSUME: ConnStatusType = 10;
pub const CONNECTION_CHECK_WRITABLE: ConnStatusType = 9;
pub const CONNECTION_NEEDED: ConnStatusType = 8;
pub const CONNECTION_SSL_STARTUP: ConnStatusType = 7;
pub const CONNECTION_SETENV: ConnStatusType = 6;
pub const CONNECTION_AUTH_OK: ConnStatusType = 5;
pub const CONNECTION_AWAITING_RESPONSE: ConnStatusType = 4;
pub const CONNECTION_MADE: ConnStatusType = 3;
pub const CONNECTION_STARTED: ConnStatusType = 2;
pub const CONNECTION_BAD: ConnStatusType = 1;
pub const CONNECTION_OK: ConnStatusType = 0;
pub type ExecStatusType = ::core::ffi::c_uint;
pub const PGRES_PIPELINE_ABORTED: ExecStatusType = 11;
pub const PGRES_PIPELINE_SYNC: ExecStatusType = 10;
pub const PGRES_SINGLE_TUPLE: ExecStatusType = 9;
pub const PGRES_COPY_BOTH: ExecStatusType = 8;
pub const PGRES_FATAL_ERROR: ExecStatusType = 7;
pub const PGRES_NONFATAL_ERROR: ExecStatusType = 6;
pub const PGRES_BAD_RESPONSE: ExecStatusType = 5;
pub const PGRES_COPY_IN: ExecStatusType = 4;
pub const PGRES_COPY_OUT: ExecStatusType = 3;
pub const PGRES_TUPLES_OK: ExecStatusType = 2;
pub const PGRES_COMMAND_OK: ExecStatusType = 1;
pub const PGRES_EMPTY_QUERY: ExecStatusType = 0;
pub type PGTransactionStatusType = ::core::ffi::c_uint;
pub const PQTRANS_UNKNOWN: PGTransactionStatusType = 4;
pub const PQTRANS_INERROR: PGTransactionStatusType = 3;
pub const PQTRANS_INTRANS: PGTransactionStatusType = 2;
pub const PQTRANS_ACTIVE: PGTransactionStatusType = 1;
pub const PQTRANS_IDLE: PGTransactionStatusType = 0;
pub type PGconn = pg_conn;
pub type PGresult = pg_result;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pgNotify {
    pub relname: *mut ::core::ffi::c_char,
    pub be_pid: ::core::ffi::c_int,
    pub extra: *mut ::core::ffi::c_char,
    pub next: *mut pgNotify,
}
pub type PGnotify = pgNotify;
pub type PQnoticeProcessor = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_pgsql_error_info {
    pub file: *const ::core::ffi::c_char,
    pub line: ::core::ffi::c_int,
    pub errcode: ::core::ffi::c_uint,
    pub errmsg: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_pgsql_stmt {
    pub H: *mut pdo_pgsql_db_handle,
    pub result: *mut PGresult,
    pub cols: *mut pdo_pgsql_column,
    pub cursor_name: *mut ::core::ffi::c_char,
    pub stmt_name: *mut ::core::ffi::c_char,
    pub query: *mut zend_string,
    pub param_values: *mut *mut ::core::ffi::c_char,
    pub param_lengths: *mut ::core::ffi::c_int,
    pub param_formats: *mut ::core::ffi::c_int,
    pub param_types: *mut Oid,
    pub current_row: ::core::ffi::c_int,
    pub is_prepared: bool,
    pub is_cursor_declared: bool,
    pub is_unbuffered: bool,
    pub is_running_unbuffered: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_pgsql_column {
    pub pgsql_type: Oid,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_pgsql_db_handle {
    pub server: *mut PGconn,
    pub attached_in_stmt_dtor__reserved: [u8; 4],
    pub c2rust_padding: [u8; 4],
    pub einfo: pdo_pgsql_error_info,
    pub pgoid: Oid,
    pub stmt_counter: ::core::ffi::c_uint,
    pub emulate_prepares: bool,
    pub disable_prepares: bool,
    pub lob_streams: *mut HashTable,
    pub notice_callback: *mut zend_fcall_info_cache,
    pub default_fetching_laziness: bool,
    pub running_stmt: *mut pdo_pgsql_stmt,
}
// Hand-written bitfield accessors (round 528, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
impl pdo_pgsql_db_handle {
    pub fn attached(&self) -> u32 {
        ((u32::from_le_bytes(self.attached_in_stmt_dtor__reserved) >> 0) & 1) as u32
    }
    pub fn set_attached(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.attached_in_stmt_dtor__reserved);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.attached_in_stmt_dtor__reserved = bits.to_le_bytes();
    }
    pub fn in_stmt_dtor(&self) -> u32 {
        ((u32::from_le_bytes(self.attached_in_stmt_dtor__reserved) >> 1) & 1) as u32
    }
    pub fn set_in_stmt_dtor(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.attached_in_stmt_dtor__reserved);
        bits = (bits & !(1 << 1)) | ((value & 1) << 1);
        self.attached_in_stmt_dtor__reserved = bits.to_le_bytes();
    }
    pub fn _reserved(&self) -> u32 {
        ((u32::from_le_bytes(self.attached_in_stmt_dtor__reserved) >> 2) & 1073741823) as u32
    }
    pub fn set__reserved(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.attached_in_stmt_dtor__reserved);
        bits = (bits & !(1073741823 << 2)) | ((value & 1073741823) << 2);
        self.attached_in_stmt_dtor__reserved = bits.to_le_bytes();
    }
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_pgsql_lob_self {
    pub dbh: zval,
    pub conn: *mut PGconn,
    pub lfd: ::core::ffi::c_int,
    pub oid: Oid,
}
pub const PDO_PGSQL_ATTR_DISABLE_PREPARES: C2RustUnnamed_19 = 1000;
pub type C2RustUnnamed_19 = ::core::ffi::c_uint;
pub const PDO_PGSQL_ATTR_RESULT_MEMORY_SIZE: C2RustUnnamed_19 = 1001;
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
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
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
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_RESOURCE_EX: ::core::ffi::c_int = IS_RESOURCE
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn add_assoc_string(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
) {
    add_assoc_string_ex(arg, key, strlen(key), str);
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
    if ((*fcc).function_handler == &raw mut executor_globals.trampoline)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
            } else if ::core::mem::size_of::<zend_function>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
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
        (*(*fcc).function_handler).common.function_name = ::core::ptr::null_mut::<
            zend_string,
        >();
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
        & ((1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int) as uint32_t != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
            } else if ::core::mem::size_of::<zend_function>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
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
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_parse_arg_iterable(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
) -> bool {
    if zend_is_iterable(arg) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        *dest = arg;
        return 1 as ::core::ffi::c_int != 0;
    }
    if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<zval>();
        return 1 as ::core::ffi::c_int != 0;
    }
    return 0 as ::core::ffi::c_int != 0;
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
#[inline(always)]
unsafe extern "C" fn zend_hash_index_add_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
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
    zv = zend_hash_index_add(ht, h, &raw mut tmp);
    return if php_zend_type_core::ptr_is_present(zv.is_null()) { (*zv).value.ptr } else { NULL_0 };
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
unsafe extern "C" fn zend_get_gc_buffer_add_obj(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut obj: *mut zend_object,
) {
    if ((*gc_buffer).cur == (*gc_buffer).end) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_get_gc_buffer_grow(gc_buffer);
    }
    let mut __z: *mut zval = (*gc_buffer).cur;
    (*__z).value.obj = obj;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    (*gc_buffer).cur = (*gc_buffer).cur.offset(1);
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
unsafe extern "C" fn try_convert_to_string(mut op: *mut zval) -> bool {
    if zval_get_type(op) as ::core::ffi::c_int == IS_STRING {
        return 1 as ::core::ffi::c_int != 0;
    }
    return _try_convert_to_string(op);
}
#[inline(always)]
unsafe extern "C" fn zend_object_release(mut obj: *mut zend_object) {
    if zend_gc_delref(&raw mut (*obj).gc) == 0 as uint32_t {
        zend_objects_store_del(obj);
    } else if ((*(obj as *mut zend_refcounted)).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as uint32_t) == 0 as uint32_t)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        gc_possible_root(obj as *mut zend_refcounted);
    }
}
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int = PHP_STREAM_FREE_CALL_DTOR
    | PHP_STREAM_FREE_RELEASE_STREAM;
pub const PHP_POLLREADABLE: ::core::ffi::c_int = POLLIN | POLLERR | POLLHUP;
#[inline]
unsafe extern "C" fn php_pollfd_for_ms(
    mut fd: php_socket_t,
    mut events: ::core::ffi::c_int,
    mut timeout: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut p: php_pollfd = pollfd {
        fd: 0,
        events: 0,
        revents: 0,
    };
    let mut n: ::core::ffi::c_int = 0;
    p.fd = fd as ::core::ffi::c_int;
    p.events = events as ::core::ffi::c_short;
    p.revents = 0 as ::core::ffi::c_short;
    n = poll(&raw mut p, 1 as nfds_t, timeout);
    if n > 0 as ::core::ffi::c_int {
        return p.revents as ::core::ffi::c_int;
    }
    return n;
}
pub const PDO_DRIVER_API: ::core::ffi::c_int = 20240423 as ::core::ffi::c_int;
pub const PDO_ERR_NONE: [::core::ffi::c_char; 6] = unsafe {
    ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"00000\0")
};
#[inline]
unsafe extern "C" fn pdo_attr_lval(
    mut options: *mut zval,
    mut option_name: ::core::ffi::c_uint,
    mut defval: zend_long,
) -> zend_long {
    let mut v: *mut zval = ::core::ptr::null_mut::<zval>();
    if php_zend_type_core::ptr_is_present(options.is_null())
        && {
            v = zend_hash_index_find((*options).value.arr, option_name as zend_ulong)
                as *mut zval;
            php_zend_type_core::ptr_is_present(v.is_null())
        }
    {
        return zval_get_long(v);
    }
    return defval;
}
#[inline]
unsafe extern "C" fn php_pdo_dbh_fetch_inner(
    mut obj: *mut zend_object,
) -> *mut pdo_dbh_t {
    return (*((obj as *mut ::core::ffi::c_char)
        .offset(-(8 as ::core::ffi::c_ulong as isize)) as *mut pdo_dbh_object_t))
        .inner;
}
pub const InvalidOid: Oid = 0 as ::core::ffi::c_int as Oid;
unsafe extern "C" fn _pdo_pgsql_trim_message(
    mut message: *const ::core::ffi::c_char,
    mut persistent: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut i: size_t = strlen(message);
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (php_zend_type_core::value_is_zero(i)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        tmp = (if php_zend_type_core::value_is_nonzero(persistent) {
            __zend_malloc(1 as size_t)
        } else if 0 != 0 {
            if 1 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
                _emalloc_8()
            } else if 1 as ::core::ffi::c_int <= 16 as ::core::ffi::c_int {
                _emalloc_16()
            } else if 1 as ::core::ffi::c_int <= 24 as ::core::ffi::c_int {
                _emalloc_24()
            } else if 1 as ::core::ffi::c_int <= 32 as ::core::ffi::c_int {
                _emalloc_32()
            } else if 1 as ::core::ffi::c_int <= 40 as ::core::ffi::c_int {
                _emalloc_40()
            } else if 1 as ::core::ffi::c_int <= 48 as ::core::ffi::c_int {
                _emalloc_48()
            } else if 1 as ::core::ffi::c_int <= 56 as ::core::ffi::c_int {
                _emalloc_56()
            } else if 1 as ::core::ffi::c_int <= 64 as ::core::ffi::c_int {
                _emalloc_64()
            } else if 1 as ::core::ffi::c_int <= 80 as ::core::ffi::c_int {
                _emalloc_80()
            } else if 1 as ::core::ffi::c_int <= 96 as ::core::ffi::c_int {
                _emalloc_96()
            } else if 1 as ::core::ffi::c_int <= 112 as ::core::ffi::c_int {
                _emalloc_112()
            } else if 1 as ::core::ffi::c_int <= 128 as ::core::ffi::c_int {
                _emalloc_128()
            } else if 1 as ::core::ffi::c_int <= 160 as ::core::ffi::c_int {
                _emalloc_160()
            } else if 1 as ::core::ffi::c_int <= 192 as ::core::ffi::c_int {
                _emalloc_192()
            } else if 1 as ::core::ffi::c_int <= 224 as ::core::ffi::c_int {
                _emalloc_224()
            } else if 1 as ::core::ffi::c_int <= 256 as ::core::ffi::c_int {
                _emalloc_256()
            } else if 1 as ::core::ffi::c_int <= 320 as ::core::ffi::c_int {
                _emalloc_320()
            } else if 1 as ::core::ffi::c_int <= 384 as ::core::ffi::c_int {
                _emalloc_384()
            } else if 1 as ::core::ffi::c_int <= 448 as ::core::ffi::c_int {
                _emalloc_448()
            } else if 1 as ::core::ffi::c_int <= 512 as ::core::ffi::c_int {
                _emalloc_512()
            } else if 1 as ::core::ffi::c_int <= 640 as ::core::ffi::c_int {
                _emalloc_640()
            } else if 1 as ::core::ffi::c_int <= 768 as ::core::ffi::c_int {
                _emalloc_768()
            } else if 1 as ::core::ffi::c_int <= 896 as ::core::ffi::c_int {
                _emalloc_896()
            } else if 1 as ::core::ffi::c_int <= 1024 as ::core::ffi::c_int {
                _emalloc_1024()
            } else if 1 as ::core::ffi::c_int <= 1280 as ::core::ffi::c_int {
                _emalloc_1280()
            } else if 1 as ::core::ffi::c_int <= 1536 as ::core::ffi::c_int {
                _emalloc_1536()
            } else if 1 as ::core::ffi::c_int <= 1792 as ::core::ffi::c_int {
                _emalloc_1792()
            } else if 1 as ::core::ffi::c_int <= 2048 as ::core::ffi::c_int {
                _emalloc_2048()
            } else if 1 as ::core::ffi::c_int <= 2560 as ::core::ffi::c_int {
                _emalloc_2560()
            } else if 1 as ::core::ffi::c_int <= 3072 as ::core::ffi::c_int {
                _emalloc_3072()
            } else if 1 as size_t <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(1 as size_t)
            } else {
                _emalloc_huge(1 as size_t)
            }
        } else {
            _emalloc(1 as size_t)
        }) as *mut ::core::ffi::c_char;
        *tmp.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
            as ::core::ffi::c_char;
        return tmp;
    }
    i = i.wrapping_sub(1);
    if i > 1 as size_t
        && (*message.offset(i.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
            == '\r' as i32
            || *message.offset(i.wrapping_sub(1 as size_t) as isize)
                as ::core::ffi::c_int == '\n' as i32)
        && *message.offset(i as isize) as ::core::ffi::c_int == '.' as i32
    {
        i = i.wrapping_sub(1);
    }
    while php_zend_type_core::value_is_positive(i)
        && (*message.offset(i as isize) as ::core::ffi::c_int == '\r' as i32
            || *message.offset(i as isize) as ::core::ffi::c_int == '\n' as i32)
    {
        i = i.wrapping_sub(1);
    }
    i = i.wrapping_add(1);
    tmp = (if php_zend_type_core::value_is_nonzero(persistent) {
        __zend_malloc(i.wrapping_add(1 as size_t))
    } else if 0 != 0 {
        if i.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if i.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if i.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if i.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if i.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if i.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if i.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if i.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if i.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if i.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if i.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if i.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if i.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if i.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if i.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if i.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if i.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if i.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if i.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if i.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if i.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if i.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if i.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if i.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if i.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if i.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if i.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if i.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if i.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if i.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if i.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(i.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(i.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(i.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    memcpy(tmp as *mut ::core::ffi::c_void, message as *const ::core::ffi::c_void, i);
    *tmp.offset(i as isize) = '\0' as i32 as ::core::ffi::c_char;
    return tmp;
}
unsafe extern "C" fn _pdo_pgsql_escape_credentials(
    mut str: *mut ::core::ffi::c_char,
) -> *mut zend_string {
    if php_zend_type_core::ptr_is_present(str.is_null()) {
        return php_addcslashes_str(
            str,
            strlen(str),
            b"\\'\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t,
        );
    }
    return ::core::ptr::null_mut::<zend_string>();
}
#[no_mangle]
pub unsafe extern "C" fn _pdo_pgsql_error(
    mut dbh: *mut pdo_dbh_t,
    mut stmt: *mut pdo_stmt_t,
    mut errcode: ::core::ffi::c_int,
    mut sqlstate: *const ::core::ffi::c_char,
    mut msg: *const ::core::ffi::c_char,
    mut file: *const ::core::ffi::c_char,
    mut line: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut H: *mut pdo_pgsql_db_handle = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    let mut pdo_err: *mut pdo_error_type = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        &raw mut (*stmt).error_code
    } else {
        &raw mut (*dbh).error_code
    };
    let mut einfo: *mut pdo_pgsql_error_info = &raw mut (*H).einfo;
    let mut errmsg: *mut ::core::ffi::c_char = PQerrorMessage((*H).server);
    (*einfo).errcode = errcode as ::core::ffi::c_uint;
    (*einfo).file = file;
    (*einfo).line = line;
    if php_zend_type_core::ptr_is_present((*einfo).errmsg.is_null()) {
        if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
            free((*einfo).errmsg as *mut ::core::ffi::c_void);
        } else {
            _efree((*einfo).errmsg as *mut ::core::ffi::c_void);
        };
        (*einfo).errmsg = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_absent(sqlstate.is_null())
        || strlen(sqlstate) >= ::core::mem::size_of::<pdo_error_type>() as usize
    {
        strcpy(
            &raw mut *pdo_err as *mut ::core::ffi::c_char,
            b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        strcpy(&raw mut *pdo_err as *mut ::core::ffi::c_char, sqlstate);
    }
    if php_zend_type_core::ptr_is_present(msg.is_null()) {
        (*einfo).errmsg = if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
            __zend_strdup(msg)
        } else {
            _estrdup(msg)
        };
    } else if php_zend_type_core::ptr_is_present(errmsg.is_null()) {
        (*einfo).errmsg = _pdo_pgsql_trim_message(
            errmsg,
            (*dbh).is_persistent() as ::core::ffi::c_int,
        );
    }
    if php_zend_type_core::ptr_is_absent((*dbh).methods.is_null()) {
        pdo_throw_exception((*einfo).errcode, (*einfo).errmsg, pdo_err);
    }
    return errcode;
}
unsafe extern "C" fn pdo_pgsql_gc_active() -> bool {
    let mut status: zend_gc_status = _zend_gc_status {
        active: false,
        gc_protected: false,
        full: false,
        runs: 0,
        collected: 0,
        threshold: 0,
        buf_size: 0,
        num_roots: 0,
        application_time: 0,
        collector_time: 0,
        dtor_time: 0,
        free_time: 0,
    };
    zend_gc_get_status(&raw mut status);
    return status.active;
}
unsafe extern "C" fn _pdo_pgsql_notice(
    mut context: *mut ::core::ffi::c_void,
    mut message: *const ::core::ffi::c_char,
) {
    let mut dbh: *mut pdo_dbh_t = context as *mut pdo_dbh_t;
    let mut H: *mut pdo_pgsql_db_handle = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    let mut fc: *mut zend_fcall_info_cache = (*H).notice_callback;
    if php_zend_type_core::ptr_is_present(fc.is_null()) && !(*dbh).is_closed()
        && !(php_zend_type_core::value_is_nonzero((*H).in_stmt_dtor() as ::core::ffi::c_int)
            && php_zend_type_core::value_is_nonzero(pdo_pgsql_gc_active() as ::core::ffi::c_int))
    {
        let mut zarg: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut _s: *const ::core::ffi::c_char = message;
        let mut __z: *mut zval = &raw mut zarg;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        zend_call_known_fcc(
            fc,
            ::core::ptr::null_mut::<zval>(),
            1 as uint32_t,
            &raw mut zarg,
            ::core::ptr::null_mut::<HashTable>(),
        );
        zval_ptr_dtor_str(&raw mut zarg);
    }
}
unsafe extern "C" fn pdo_pgsql_fetch_error_func(
    mut dbh: *mut pdo_dbh_t,
    mut stmt: *mut pdo_stmt_t,
    mut info: *mut zval,
) {
    let mut H: *mut pdo_pgsql_db_handle = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    let mut einfo: *mut pdo_pgsql_error_info = &raw mut (*H).einfo;
    if php_zend_type_core::value_is_nonzero((*einfo).errcode) {
        add_next_index_long(info, (*einfo).errcode as zend_long);
    } else {
        add_next_index_null(info);
    }
    if php_zend_type_core::ptr_is_present((*einfo).errmsg.is_null()) {
        add_next_index_string(info, (*einfo).errmsg);
    }
}
#[no_mangle]
pub unsafe extern "C" fn pdo_pgsql_cleanup_notice_callback(
    mut H: *mut pdo_pgsql_db_handle,
) {
    if php_zend_type_core::ptr_is_present((*H).notice_callback.is_null()) {
        zend_fcc_dtor((*H).notice_callback);
        _efree((*H).notice_callback as *mut ::core::ffi::c_void);
        (*H).notice_callback = ::core::ptr::null_mut::<zend_fcall_info_cache>();
    }
}
unsafe extern "C" fn pgsql_lob_write(
    mut stream: *mut php_stream,
    mut buf: *const ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut self_0: *mut pdo_pgsql_lob_self = (*stream).abstract_0
        as *mut pdo_pgsql_lob_self;
    return lo_write(
        (*self_0).conn,
        (*self_0).lfd,
        buf as *mut ::core::ffi::c_char,
        count,
    ) as ssize_t;
}
unsafe extern "C" fn pgsql_lob_read(
    mut stream: *mut php_stream,
    mut buf: *mut ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut self_0: *mut pdo_pgsql_lob_self = (*stream).abstract_0
        as *mut pdo_pgsql_lob_self;
    return lo_read((*self_0).conn, (*self_0).lfd, buf, count) as ssize_t;
}
unsafe extern "C" fn pgsql_lob_close(
    mut stream: *mut php_stream,
    mut close_handle: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut self_0: *mut pdo_pgsql_lob_self = (*stream).abstract_0
        as *mut pdo_pgsql_lob_self;
    let mut H: *mut pdo_pgsql_db_handle = (*php_pdo_dbh_fetch_inner(
        (*self_0).dbh.value.obj as *mut zend_object,
    ))
        .driver_data as *mut pdo_pgsql_db_handle;
    if php_zend_type_core::value_is_nonzero(close_handle) {
        lo_close((*self_0).conn, (*self_0).lfd);
    }
    zend_hash_index_del((*H).lob_streams, (*(*stream).res).handle as zend_ulong);
    zval_ptr_dtor(&raw mut (*self_0).dbh);
    _efree(self_0 as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn pgsql_lob_flush(mut stream: *mut php_stream) -> ::core::ffi::c_int {
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn pgsql_lob_seek(
    mut stream: *mut php_stream,
    mut offset: zend_off_t,
    mut whence: ::core::ffi::c_int,
    mut newoffset: *mut zend_off_t,
) -> ::core::ffi::c_int {
    let mut self_0: *mut pdo_pgsql_lob_self = (*stream).abstract_0
        as *mut pdo_pgsql_lob_self;
    let mut pos: zend_off_t = lo_lseek64(
        (*self_0).conn,
        (*self_0).lfd,
        offset as pg_int64,
        whence,
    ) as zend_off_t;
    *newoffset = pos;
    return if php_zend_type_core::value_is_nonnegative(pos) {
        0 as ::core::ffi::c_int
    } else {
        -(1 as ::core::ffi::c_int)
    };
}
#[no_mangle]
pub static mut pdo_pgsql_lob_stream_ops: php_stream_ops = unsafe {
    _php_stream_ops {
        write: Some(
            pgsql_lob_write
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        read: Some(
            pgsql_lob_read
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        close: Some(
            pgsql_lob_close
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        flush: Some(
            pgsql_lob_flush
                as unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int,
        ),
        label: b"pdo_pgsql lob stream\0" as *const u8 as *const ::core::ffi::c_char,
        seek: Some(
            pgsql_lob_seek
                as unsafe extern "C" fn(
                    *mut php_stream,
                    zend_off_t,
                    ::core::ffi::c_int,
                    *mut zend_off_t,
                ) -> ::core::ffi::c_int,
        ),
        cast: None,
        stat: None,
        set_option: None,
    }
};
#[no_mangle]
pub unsafe extern "C" fn pdo_pgsql_create_lob_stream(
    mut dbh: *mut zend_object,
    mut lfd: ::core::ffi::c_int,
    mut oid: Oid,
) -> *mut php_stream {
    let mut stm: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut self_0: *mut pdo_pgsql_lob_self = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<pdo_pgsql_lob_self>() as size_t,
    ) as *mut pdo_pgsql_lob_self;
    let mut H: *mut pdo_pgsql_db_handle = (*php_pdo_dbh_fetch_inner(dbh)).driver_data
        as *mut pdo_pgsql_db_handle;
    let mut __z: *mut zval = &raw mut (*self_0).dbh;
    (*__z).value.obj = dbh as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    (*self_0).lfd = lfd;
    (*self_0).oid = oid;
    (*self_0).conn = (*H).server;
    stm = _php_stream_alloc(
        &raw const pdo_pgsql_lob_stream_ops,
        self_0 as *mut ::core::ffi::c_void,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"r+b\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_present(stm.is_null()) {
        zend_gc_addref(&raw mut (*dbh).gc);
        zend_hash_index_add_ptr(
            (*H).lob_streams,
            (*(*stm).res).handle as zend_ulong,
            (*stm).res as *mut ::core::ffi::c_void,
        );
        return stm;
    }
    _efree(self_0 as *mut ::core::ffi::c_void);
    return ::core::ptr::null_mut::<php_stream>();
}
#[no_mangle]
pub unsafe extern "C" fn pdo_pgsql_close_lob_streams(mut dbh: *mut pdo_dbh_t) {
    let mut res: *mut zend_resource = ::core::ptr::null_mut::<zend_resource>();
    let mut H: *mut pdo_pgsql_db_handle = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    if php_zend_type_core::ptr_is_present((*H).lob_streams.is_null()) {
        let mut __ht: *const HashTable = (*H).lob_streams;
        let mut _idx: uint32_t = (*__ht).nNumUsed;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut _z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        while php_zend_type_core::value_is_positive(_idx) {
            _z = (_z as *mut ::core::ffi::c_char).offset(-(_size as isize)) as *mut zval;
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                res = (*_z).value.ptr as *mut zend_resource;
                if (*res).type_0 >= 0 as ::core::ffi::c_int {
                    zend_list_close(res);
                }
            }
            _idx = _idx.wrapping_sub(1);
        }
    }
}
unsafe extern "C" fn pgsql_handle_closer(mut dbh: *mut pdo_dbh_t) {
    let mut H: *mut pdo_pgsql_db_handle = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    if php_zend_type_core::ptr_is_present(H.is_null()) {
        if php_zend_type_core::ptr_is_present((*H).lob_streams.is_null()) {
            pdo_pgsql_close_lob_streams(dbh);
            zend_hash_destroy((*H).lob_streams);
            if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
                free((*H).lob_streams as *mut ::core::ffi::c_void);
            } else {
                _efree((*H).lob_streams as *mut ::core::ffi::c_void);
            };
            (*H).lob_streams = ::core::ptr::null_mut::<HashTable>();
        }
        pdo_pgsql_cleanup_notice_callback(H);
        if php_zend_type_core::ptr_is_present((*H).server.is_null()) {
            PQfinish((*H).server);
            (*H).server = ::core::ptr::null_mut::<PGconn>();
        }
        if php_zend_type_core::ptr_is_present((*H).einfo.errmsg.is_null()) {
            if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
                free((*H).einfo.errmsg as *mut ::core::ffi::c_void);
            } else {
                _efree((*H).einfo.errmsg as *mut ::core::ffi::c_void);
            };
            (*H).einfo.errmsg = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
            free(H as *mut ::core::ffi::c_void);
        } else {
            _efree(H as *mut ::core::ffi::c_void);
        };
        (*dbh).driver_data = NULL_1;
    }
}
unsafe extern "C" fn pgsql_handle_preparer(
    mut dbh: *mut pdo_dbh_t,
    mut sql: *mut zend_string,
    mut stmt: *mut pdo_stmt_t,
    mut driver_options: *mut zval,
) -> bool {
    let mut H: *mut pdo_pgsql_db_handle = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    let mut S: *mut pdo_pgsql_stmt = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<pdo_pgsql_stmt>() as size_t,
    ) as *mut pdo_pgsql_stmt;
    let mut scrollable: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = 0;
    let mut nsql: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut emulate: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut execute_only: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut lval: zend_long = 0;
    (*S).H = H;
    (*stmt).driver_data = S as *mut ::core::ffi::c_void;
    (*stmt).methods = &raw const pgsql_stmt_methods;
    scrollable = (pdo_attr_lval(
        driver_options,
        PDO_ATTR_CURSOR as ::core::ffi::c_int as ::core::ffi::c_uint,
        PDO_CURSOR_FWDONLY as ::core::ffi::c_int as zend_long,
    ) == PDO_CURSOR_SCROLL as ::core::ffi::c_int as zend_long) as ::core::ffi::c_int;
    (*S).is_unbuffered = if php_zend_type_core::ptr_is_present(driver_options.is_null())
        && {
            val = zend_hash_index_find(
                (*driver_options).value.arr,
                PDO_ATTR_PREFETCH as ::core::ffi::c_int as zend_ulong,
            ) as *mut zval;
            php_zend_type_core::ptr_is_present(val.is_null())
        } && php_zend_type_core::value_is_nonzero(pdo_get_long_param(&raw mut lval, val) as ::core::ffi::c_int)
    {
        (php_zend_type_core::value_is_zero(lval)) as ::core::ffi::c_int
    } else {
        (*H).default_fetching_laziness as ::core::ffi::c_int
    } != 0;
    if php_zend_type_core::value_is_nonzero(scrollable) {
        (*S).is_unbuffered = false_0 != 0;
        if php_zend_type_core::ptr_is_present((*S).cursor_name.is_null()) {
            _efree((*S).cursor_name as *mut ::core::ffi::c_void);
        }
        (*H).stmt_counter = (*H).stmt_counter.wrapping_add(1);
        zend_spprintf(
            &raw mut (*S).cursor_name,
            0 as size_t,
            b"pdo_crsr_%08x\0" as *const u8 as *const ::core::ffi::c_char,
            (*H).stmt_counter,
        );
        emulate = 1 as ::core::ffi::c_int;
    } else if php_zend_type_core::ptr_is_present(driver_options.is_null()) {
        if pdo_attr_lval(
            driver_options,
            PDO_ATTR_EMULATE_PREPARES as ::core::ffi::c_int as ::core::ffi::c_uint,
            (*H).emulate_prepares as zend_long,
        ) == 1 as zend_long
        {
            emulate = 1 as ::core::ffi::c_int;
        }
        if pdo_attr_lval(
            driver_options,
            PDO_PGSQL_ATTR_DISABLE_PREPARES as ::core::ffi::c_int as ::core::ffi::c_uint,
            (*H).disable_prepares as zend_long,
        ) == 1 as zend_long
        {
            execute_only = 1 as ::core::ffi::c_int;
        }
    } else {
        emulate = (*H).emulate_prepares as ::core::ffi::c_int;
        execute_only = (*H).disable_prepares as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(emulate) {
        (*stmt)
            .set_supports_placeholders(
                PDO_PLACEHOLDER_NONE as ::core::ffi::c_int as uint16_t as uint16_t,
            );
    } else {
        (*stmt)
            .set_supports_placeholders(
                PDO_PLACEHOLDER_NAMED as ::core::ffi::c_int as uint16_t as uint16_t,
            );
        (*stmt).named_rewrite_template = b"$%d\0" as *const u8
            as *const ::core::ffi::c_char;
    }
    ret = pdo_parse_params(stmt, sql, &raw mut nsql);
    if ret == -(1 as ::core::ffi::c_int) {
        strcpy(
            &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
            &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
        );
        return false_0 != 0;
    } else if ret == 1 as ::core::ffi::c_int {
        (*S).query = nsql;
    } else {
        (*S).query = zend_string_copy(sql as *mut zend_string) as *mut zend_string;
    }
    if php_zend_type_core::value_is_zero(emulate) && php_zend_type_core::value_is_zero(execute_only) {
        (*H).stmt_counter = (*H).stmt_counter.wrapping_add(1);
        zend_spprintf(
            &raw mut (*S).stmt_name,
            0 as size_t,
            b"pdo_stmt_%08x\0" as *const u8 as *const ::core::ffi::c_char,
            (*H).stmt_counter,
        );
    }
    return true_0 != 0;
}
unsafe extern "C" fn pgsql_handle_doer(
    mut dbh: *mut pdo_dbh_t,
    mut sql: *const zend_string,
) -> zend_long {
    let mut H: *mut pdo_pgsql_db_handle = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    let mut res: *mut PGresult = ::core::ptr::null_mut::<PGresult>();
    let mut ret: zend_long = 1 as zend_long;
    let mut qs: ExecStatusType = PGRES_EMPTY_QUERY;
    let mut in_trans: bool = pgsql_handle_in_transaction(dbh);
    res = PQexec((*H).server, &raw const (*sql).val as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(res.is_null()) {
        _pdo_pgsql_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            PGRES_FATAL_ERROR as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            366 as ::core::ffi::c_int,
        );
        return -(1 as ::core::ffi::c_int) as zend_long;
    }
    qs = PQresultStatus(res);
    if qs as ::core::ffi::c_uint
        != PGRES_COMMAND_OK as ::core::ffi::c_int as ::core::ffi::c_uint
        && qs as ::core::ffi::c_uint
            != PGRES_TUPLES_OK as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        _pdo_pgsql_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            qs as ::core::ffi::c_int,
            PQresultErrorField(res, 'C' as i32),
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            371 as ::core::ffi::c_int,
        );
        PQclear(res);
        return -(1 as ::core::ffi::c_int) as zend_long;
    }
    (*H).pgoid = PQoidValue(res);
    if qs as ::core::ffi::c_uint
        == PGRES_COMMAND_OK as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        ret = atoll(PQcmdTuples(res)) as zend_long;
    } else {
        ret = 0 as ::core::ffi::c_long as zend_long;
    }
    PQclear(res);
    if php_zend_type_core::value_is_nonzero(in_trans as ::core::ffi::c_int) && !pgsql_handle_in_transaction(dbh) {
        pdo_pgsql_close_lob_streams(dbh);
    }
    return ret;
}
unsafe extern "C" fn pgsql_handle_quoter(
    mut dbh: *mut pdo_dbh_t,
    mut unquoted: *const zend_string,
    mut paramtype: pdo_param_type,
) -> *mut zend_string {
    let mut escaped: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut quoted: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut quotedlen: size_t = 0;
    let mut quoted_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut H: *mut pdo_pgsql_db_handle = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    let mut tmp_len: size_t = 0;
    let mut err: ::core::ffi::c_int = 0;
    match paramtype as ::core::ffi::c_uint {
        3 => {
            escaped = PQescapeByteaConn(
                (*H).server,
                &raw const (*unquoted).val as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_uchar,
                (*unquoted).len,
                &raw mut tmp_len,
            );
            if php_zend_type_core::ptr_is_absent(escaped.is_null()) {
                return ::core::ptr::null_mut::<zend_string>();
            }
            quotedlen = tmp_len.wrapping_add(1 as size_t);
            quoted = (if 0 != 0 {
                if quotedlen.wrapping_add(1 as size_t) <= 8 as size_t {
                    _emalloc_8()
                } else if quotedlen.wrapping_add(1 as size_t) <= 16 as size_t {
                    _emalloc_16()
                } else if quotedlen.wrapping_add(1 as size_t) <= 24 as size_t {
                    _emalloc_24()
                } else if quotedlen.wrapping_add(1 as size_t) <= 32 as size_t {
                    _emalloc_32()
                } else if quotedlen.wrapping_add(1 as size_t) <= 40 as size_t {
                    _emalloc_40()
                } else if quotedlen.wrapping_add(1 as size_t) <= 48 as size_t {
                    _emalloc_48()
                } else if quotedlen.wrapping_add(1 as size_t) <= 56 as size_t {
                    _emalloc_56()
                } else if quotedlen.wrapping_add(1 as size_t) <= 64 as size_t {
                    _emalloc_64()
                } else if quotedlen.wrapping_add(1 as size_t) <= 80 as size_t {
                    _emalloc_80()
                } else if quotedlen.wrapping_add(1 as size_t) <= 96 as size_t {
                    _emalloc_96()
                } else if quotedlen.wrapping_add(1 as size_t) <= 112 as size_t {
                    _emalloc_112()
                } else if quotedlen.wrapping_add(1 as size_t) <= 128 as size_t {
                    _emalloc_128()
                } else if quotedlen.wrapping_add(1 as size_t) <= 160 as size_t {
                    _emalloc_160()
                } else if quotedlen.wrapping_add(1 as size_t) <= 192 as size_t {
                    _emalloc_192()
                } else if quotedlen.wrapping_add(1 as size_t) <= 224 as size_t {
                    _emalloc_224()
                } else if quotedlen.wrapping_add(1 as size_t) <= 256 as size_t {
                    _emalloc_256()
                } else if quotedlen.wrapping_add(1 as size_t) <= 320 as size_t {
                    _emalloc_320()
                } else if quotedlen.wrapping_add(1 as size_t) <= 384 as size_t {
                    _emalloc_384()
                } else if quotedlen.wrapping_add(1 as size_t) <= 448 as size_t {
                    _emalloc_448()
                } else if quotedlen.wrapping_add(1 as size_t) <= 512 as size_t {
                    _emalloc_512()
                } else if quotedlen.wrapping_add(1 as size_t) <= 640 as size_t {
                    _emalloc_640()
                } else if quotedlen.wrapping_add(1 as size_t) <= 768 as size_t {
                    _emalloc_768()
                } else if quotedlen.wrapping_add(1 as size_t) <= 896 as size_t {
                    _emalloc_896()
                } else if quotedlen.wrapping_add(1 as size_t) <= 1024 as size_t {
                    _emalloc_1024()
                } else if quotedlen.wrapping_add(1 as size_t) <= 1280 as size_t {
                    _emalloc_1280()
                } else if quotedlen.wrapping_add(1 as size_t) <= 1536 as size_t {
                    _emalloc_1536()
                } else if quotedlen.wrapping_add(1 as size_t) <= 1792 as size_t {
                    _emalloc_1792()
                } else if quotedlen.wrapping_add(1 as size_t) <= 2048 as size_t {
                    _emalloc_2048()
                } else if quotedlen.wrapping_add(1 as size_t) <= 2560 as size_t {
                    _emalloc_2560()
                } else if quotedlen.wrapping_add(1 as size_t) <= 3072 as size_t {
                    _emalloc_3072()
                } else if quotedlen.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                    _emalloc_large(quotedlen.wrapping_add(1 as size_t))
                } else {
                    _emalloc_huge(quotedlen.wrapping_add(1 as size_t))
                }
            } else {
                _emalloc(quotedlen.wrapping_add(1 as size_t))
            }) as *mut ::core::ffi::c_char;
            memcpy(
                quoted.offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                escaped as *const ::core::ffi::c_void,
                quotedlen.wrapping_sub(2 as size_t),
            );
            *quoted.offset(0 as ::core::ffi::c_int as isize) = '\'' as i32
                as ::core::ffi::c_char;
            *quoted.offset(quotedlen.wrapping_sub(1 as size_t) as isize) = '\'' as i32
                as ::core::ffi::c_char;
            *quoted.offset(quotedlen as isize) = '\0' as i32 as ::core::ffi::c_char;
            PQfreemem(escaped as *mut ::core::ffi::c_void);
        }
        _ => {
            quoted = _safe_emalloc(2 as size_t, (*unquoted).len, 3 as size_t)
                as *mut ::core::ffi::c_char;
            *quoted.offset(0 as ::core::ffi::c_int as isize) = '\'' as i32
                as ::core::ffi::c_char;
            quotedlen = PQescapeStringConn(
                (*H).server,
                quoted.offset(1 as ::core::ffi::c_int as isize),
                &raw const (*unquoted).val as *const ::core::ffi::c_char,
                (*unquoted).len,
                &raw mut err,
            );
            if php_zend_type_core::value_is_nonzero(err) {
                _efree(quoted as *mut ::core::ffi::c_void);
                return ::core::ptr::null_mut::<zend_string>();
            }
            *quoted.offset(quotedlen.wrapping_add(1 as size_t) as isize) = '\'' as i32
                as ::core::ffi::c_char;
            *quoted.offset(quotedlen.wrapping_add(2 as size_t) as isize) = '\0' as i32
                as ::core::ffi::c_char;
            quotedlen = quotedlen.wrapping_add(2 as size_t);
        }
    }
    quoted_str = zend_string_init(quoted, quotedlen, 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
    _efree(quoted as *mut ::core::ffi::c_void);
    return quoted_str;
}
unsafe extern "C" fn pdo_pgsql_last_insert_id(
    mut dbh: *mut pdo_dbh_t,
    mut name: *const zend_string,
) -> *mut zend_string {
    let mut H: *mut pdo_pgsql_db_handle = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    let mut id: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut res: *mut PGresult = ::core::ptr::null_mut::<PGresult>();
    let mut status: ExecStatusType = PGRES_EMPTY_QUERY;
    if php_zend_type_core::ptr_is_absent(name.is_null()) {
        res = PQexec(
            (*H).server,
            b"SELECT LASTVAL()\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        let mut q: [*const ::core::ffi::c_char; 1] = [::core::ptr::null::<
            ::core::ffi::c_char,
        >(); 1];
        q[0 as ::core::ffi::c_int as usize] = &raw const (*name).val
            as *const ::core::ffi::c_char;
        res = PQexecParams(
            (*H).server,
            b"SELECT CURRVAL($1)\0" as *const u8 as *const ::core::ffi::c_char,
            1 as ::core::ffi::c_int,
            ::core::ptr::null::<Oid>(),
            &raw mut q as *mut *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_int>(),
            ::core::ptr::null::<::core::ffi::c_int>(),
            0 as ::core::ffi::c_int,
        );
    }
    status = PQresultStatus(res);
    if php_zend_type_core::ptr_is_present(res.is_null())
        && status as ::core::ffi::c_uint
            == PGRES_TUPLES_OK as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        id = zend_string_init(
            PQgetvalue(res, 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int),
            PQgetlength(res, 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int) as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    } else {
        _pdo_pgsql_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            status as ::core::ffi::c_int,
            PQresultErrorField(res, 'C' as i32),
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            452 as ::core::ffi::c_int,
        );
    }
    if php_zend_type_core::ptr_is_present(res.is_null()) {
        PQclear(res);
    }
    return id;
}
#[no_mangle]
pub unsafe extern "C" fn pdo_libpq_version(
    mut buf: *mut ::core::ffi::c_char,
    mut len: size_t,
) {
    let mut version: ::core::ffi::c_int = PQlibVersion();
    let mut major: ::core::ffi::c_int = version / 10000 as ::core::ffi::c_int;
    if major >= 10 as ::core::ffi::c_int {
        let mut minor: ::core::ffi::c_int = version % 10000 as ::core::ffi::c_int;
        ap_php_snprintf(
            buf,
            len,
            b"%d.%d\0" as *const u8 as *const ::core::ffi::c_char,
            major,
            minor,
        );
    } else {
        let mut minor_0: ::core::ffi::c_int = version / 100 as ::core::ffi::c_int
            % 100 as ::core::ffi::c_int;
        let mut revision: ::core::ffi::c_int = version % 100 as ::core::ffi::c_int;
        ap_php_snprintf(
            buf,
            len,
            b"%d.%d.%d\0" as *const u8 as *const ::core::ffi::c_char,
            major,
            minor_0,
            revision,
        );
    };
}
unsafe extern "C" fn pdo_pgsql_get_attribute(
    mut dbh: *mut pdo_dbh_t,
    mut attr: zend_long,
    mut return_value: *mut zval,
) -> ::core::ffi::c_int {
    let mut H: *mut pdo_pgsql_db_handle = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    match attr {
        20 => {
            (*return_value).u1.type_info = (if (*H).emulate_prepares
                as ::core::ffi::c_int != 0
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
        }
        1000 => {
            (*return_value).u1.type_info = (if (*H).disable_prepares
                as ::core::ffi::c_int != 0
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
        }
        5 => {
            let mut buf: [::core::ffi::c_char; 16] = [0; 16];
            pdo_libpq_version(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t,
            );
            let mut _s: *const ::core::ffi::c_char = &raw mut buf
                as *mut ::core::ffi::c_char;
            let mut __z: *mut zval = return_value;
            let mut __s: *mut zend_string = zend_string_init(
                _s,
                strlen(_s),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        }
        4 => {
            let mut _s_0: *const ::core::ffi::c_char = PQparameterStatus(
                (*H).server,
                b"server_version\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut ::core::ffi::c_char;
            let mut __z_0: *mut zval = return_value;
            let mut __s_0: *mut zend_string = zend_string_init(
                _s_0,
                strlen(_s_0),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        }
        7 => {
            match PQstatus((*H).server) as ::core::ffi::c_uint {
                2 => {
                    let mut __z_1: *mut zval = return_value;
                    let mut __s_1: *mut zend_string = zend_string_init(
                        b"Waiting for connection to be made.\0" as *const u8
                            as *const ::core::ffi::c_char,
                        strlen(
                            b"Waiting for connection to be made.\0" as *const u8
                                as *const ::core::ffi::c_char,
                        ),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_1).value.str_0 = __s_1 as *mut zend_string;
                    (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
                }
                3 | 0 => {
                    let mut __z_2: *mut zval = return_value;
                    let mut __s_2: *mut zend_string = zend_string_init(
                        b"Connection OK; waiting to send.\0" as *const u8
                            as *const ::core::ffi::c_char,
                        strlen(
                            b"Connection OK; waiting to send.\0" as *const u8
                                as *const ::core::ffi::c_char,
                        ),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_2).value.str_0 = __s_2 as *mut zend_string;
                    (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
                }
                4 => {
                    let mut __z_3: *mut zval = return_value;
                    let mut __s_3: *mut zend_string = zend_string_init(
                        b"Waiting for a response from the server.\0" as *const u8
                            as *const ::core::ffi::c_char,
                        strlen(
                            b"Waiting for a response from the server.\0" as *const u8
                                as *const ::core::ffi::c_char,
                        ),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_3).value.str_0 = __s_3 as *mut zend_string;
                    (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
                }
                5 => {
                    let mut __z_4: *mut zval = return_value;
                    let mut __s_4: *mut zend_string = zend_string_init(
                        b"Received authentication; waiting for backend start-up to finish.\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        strlen(
                            b"Received authentication; waiting for backend start-up to finish.\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        ),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_4).value.str_0 = __s_4 as *mut zend_string;
                    (*__z_4).u1.type_info = IS_STRING_EX as uint32_t;
                }
                6 => {
                    let mut __z_5: *mut zval = return_value;
                    let mut __s_5: *mut zend_string = zend_string_init(
                        b"Negotiating environment-driven parameter settings.\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        strlen(
                            b"Negotiating environment-driven parameter settings.\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        ),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_5).value.str_0 = __s_5 as *mut zend_string;
                    (*__z_5).u1.type_info = IS_STRING_EX as uint32_t;
                }
                1 | _ => {
                    let mut __z_6: *mut zval = return_value;
                    let mut __s_6: *mut zend_string = zend_string_init(
                        b"Bad connection.\0" as *const u8 as *const ::core::ffi::c_char,
                        strlen(
                            b"Bad connection.\0" as *const u8
                                as *const ::core::ffi::c_char,
                        ),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_6).value.str_0 = __s_6 as *mut zend_string;
                    (*__z_6).u1.type_info = IS_STRING_EX as uint32_t;
                }
            }
        }
        6 => {
            let mut spid: ::core::ffi::c_int = PQbackendPID((*H).server);
            let mut str_info: *mut zend_string = zend_strpprintf(
                0 as size_t,
                b"PID: %d; Client Encoding: %s; Is Superuser: %s; Session Authorization: %s; Date Style: %s\0"
                    as *const u8 as *const ::core::ffi::c_char,
                spid,
                PQparameterStatus(
                    (*H).server,
                    b"client_encoding\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut ::core::ffi::c_char,
                PQparameterStatus(
                    (*H).server,
                    b"is_superuser\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut ::core::ffi::c_char,
                PQparameterStatus(
                    (*H).server,
                    b"session_authorization\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut ::core::ffi::c_char,
                PQparameterStatus(
                    (*H).server,
                    b"DateStyle\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut ::core::ffi::c_char,
            );
            let mut __z_7: *mut zval = return_value;
            let mut __s_7: *mut zend_string = str_info;
            (*__z_7).value.str_0 = __s_7 as *mut zend_string;
            (*__z_7).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_7).gc.u.type_info), IS_STR_INTERNED as uint32_t)
            {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        }
        _ => return 0 as ::core::ffi::c_int,
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_pgsql_check_liveness(mut dbh: *mut pdo_dbh_t) -> zend_result {
    let mut H: *mut pdo_pgsql_db_handle = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    if PQconsumeInput((*H).server) == 0
        || PQstatus((*H).server) as ::core::ffi::c_uint
            == CONNECTION_BAD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        PQreset((*H).server);
    }
    return (if PQstatus((*H).server) as ::core::ffi::c_uint
        == CONNECTION_OK as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
unsafe extern "C" fn pgsql_handle_in_transaction(mut dbh: *mut pdo_dbh_t) -> bool {
    let mut H: *mut pdo_pgsql_db_handle = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    return PQtransactionStatus((*H).server) as ::core::ffi::c_uint
        > PQTRANS_IDLE as ::core::ffi::c_int as ::core::ffi::c_uint;
}
unsafe extern "C" fn pdo_pgsql_transaction_cmd(
    mut cmd: *const ::core::ffi::c_char,
    mut dbh: *mut pdo_dbh_t,
) -> bool {
    let mut H: *mut pdo_pgsql_db_handle = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    let mut res: *mut PGresult = ::core::ptr::null_mut::<PGresult>();
    let mut ret: bool = true_0 != 0;
    res = PQexec((*H).server, cmd);
    if PQresultStatus(res) as ::core::ffi::c_uint
        != PGRES_COMMAND_OK as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        _pdo_pgsql_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            PQresultStatus(res) as ::core::ffi::c_int,
            PQresultErrorField(res, 'C' as i32),
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            605 as ::core::ffi::c_int,
        );
        ret = false_0 != 0;
    }
    PQclear(res);
    return ret;
}
unsafe extern "C" fn pgsql_handle_begin(mut dbh: *mut pdo_dbh_t) -> bool {
    return pdo_pgsql_transaction_cmd(
        b"BEGIN\0" as *const u8 as *const ::core::ffi::c_char,
        dbh,
    );
}
unsafe extern "C" fn pgsql_handle_commit(mut dbh: *mut pdo_dbh_t) -> bool {
    let mut ret: bool = pdo_pgsql_transaction_cmd(
        b"COMMIT\0" as *const u8 as *const ::core::ffi::c_char,
        dbh,
    );
    if ret {
        pdo_pgsql_close_lob_streams(dbh);
    } else {
        (*dbh).set_in_txn(pgsql_handle_in_transaction(dbh) as bool);
    }
    return ret;
}
unsafe extern "C" fn pgsql_handle_rollback(mut dbh: *mut pdo_dbh_t) -> bool {
    let mut ret: ::core::ffi::c_int = pdo_pgsql_transaction_cmd(
        b"ROLLBACK\0" as *const u8 as *const ::core::ffi::c_char,
        dbh,
    ) as ::core::ffi::c_int;
    if php_zend_type_core::value_is_nonzero(ret) {
        pdo_pgsql_close_lob_streams(dbh);
    }
    return php_zend_type_core::value_is_nonzero(ret);
}
unsafe extern "C" fn _pdo_pgsql_send_copy_data(
    mut H: *mut pdo_pgsql_db_handle,
    mut line: *mut zval,
) -> bool {
    let mut query_len: size_t = 0;
    let mut query: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if !try_convert_to_string(line as *mut zval) {
        return false_0 != 0;
    }
    query_len = (*(*line).value.str_0).len;
    query = zend_string_alloc(query_len.wrapping_add(2 as size_t), false_0 != 0)
        as *mut zend_string;
    memcpy(
        &raw mut (*query).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*(*line).value.str_0).val as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        query_len.wrapping_add(1 as size_t),
    );
    (*query).len = query_len;
    if php_zend_type_core::value_is_positive(query_len)
        && *(&raw mut (*query).val as *mut ::core::ffi::c_char)
            .offset(query_len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
            != '\n' as i32
    {
        *(&raw mut (*query).val as *mut ::core::ffi::c_char)
            .offset(query_len as isize) = '\n' as i32 as ::core::ffi::c_char;
        *(&raw mut (*query).val as *mut ::core::ffi::c_char)
            .offset(query_len.wrapping_add(1 as size_t) as isize) = '\0' as i32
            as ::core::ffi::c_char;
        (*query).len = (*query).len.wrapping_add(1);
    }
    if PQputCopyData(
        (*H).server,
        &raw mut (*query).val as *mut ::core::ffi::c_char,
        (*query).len as ::core::ffi::c_int,
    ) != 1 as ::core::ffi::c_int
    {
        zend_string_release_ex(query as *mut zend_string, false_0 != 0);
        return false_0 != 0;
    }
    zend_string_release_ex(query as *mut zend_string, false_0 != 0);
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn pgsqlCopyFromArray_internal(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dbh: *mut pdo_dbh_t = ::core::ptr::null_mut::<pdo_dbh_t>();
    let mut H: *mut pdo_pgsql_db_handle = ::core::ptr::null_mut::<pdo_pgsql_db_handle>();
    let mut pg_rows: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut table_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pg_delim: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pg_null_as: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pg_fields: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut table_name_len: size_t = 0;
    let mut pg_delim_len: size_t = 0 as size_t;
    let mut pg_null_as_len: size_t = 0 as size_t;
    let mut pg_fields_len: size_t = 0;
    let mut query: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pgsql_result: *mut PGresult = ::core::ptr::null_mut::<PGresult>();
    let mut status: ExecStatusType = PGRES_EMPTY_QUERY;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 5 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_158: u64;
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
                current_block_158 = 10253503901371725554;
            } else {
                current_block_158 = 18317007320854588510;
            }
        } else {
            current_block_158 = 18317007320854588510;
        }
        match current_block_158 {
            10253503901371725554 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut table_name,
                    &raw mut table_name_len,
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
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_158 = 10253503901371725554;
                        } else {
                            current_block_158 = 5141539773904409130;
                        }
                    } else {
                        current_block_158 = 5141539773904409130;
                    }
                    match current_block_158 {
                        10253503901371725554 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_iterable(
                                _arg,
                                &raw mut pg_rows,
                                0 as ::core::ffi::c_int != 0,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_ITERABLE_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_ITERABLE as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_158 = 10253503901371725554;
                                    } else {
                                        current_block_158 = 17485376261910781866;
                                    }
                                } else {
                                    current_block_158 = 17485376261910781866;
                                }
                                match current_block_158 {
                                    10253503901371725554 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_string(
                                            _arg,
                                            &raw mut pg_delim,
                                            &raw mut pg_delim_len,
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
                                                    current_block_158 = 10253503901371725554;
                                                } else {
                                                    current_block_158 = 2432552683059077439;
                                                }
                                            } else {
                                                current_block_158 = 2432552683059077439;
                                            }
                                            match current_block_158 {
                                                10253503901371725554 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_string(
                                                        _arg,
                                                        &raw mut pg_null_as,
                                                        &raw mut pg_null_as_len,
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
                                                                current_block_158 = 10253503901371725554;
                                                            } else {
                                                                current_block_158 = 7293850626974290116;
                                                            }
                                                        } else {
                                                            current_block_158 = 7293850626974290116;
                                                        }
                                                        match current_block_158 {
                                                            10253503901371725554 => {}
                                                            _ => {
                                                                _real_arg = _real_arg.offset(1);
                                                                _arg = _real_arg;
                                                                if !zend_parse_arg_string(
                                                                    _arg,
                                                                    &raw mut pg_fields,
                                                                    &raw mut pg_fields_len,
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
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    dbh = php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    memcpy(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    if php_zend_type_core::ptr_is_present((*dbh).query_stmt.is_null()) {
        (*dbh).query_stmt = ::core::ptr::null_mut::<pdo_stmt_t>();
        zend_object_release((*dbh).query_stmt_obj);
        (*dbh).query_stmt_obj = ::core::ptr::null_mut::<zend_object>();
    }
    if php_zend_type_core::ptr_is_present(pg_fields.is_null()) {
        zend_spprintf(
            &raw mut query,
            0 as size_t,
            b"COPY %s (%s) FROM STDIN WITH DELIMITER E'%c' NULL AS E'%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            table_name,
            pg_fields,
            if php_zend_type_core::value_is_nonzero(pg_delim_len) {
                *pg_delim as ::core::ffi::c_int
            } else {
                '\t' as i32
            },
            if php_zend_type_core::value_is_nonzero(pg_null_as_len) {
                pg_null_as as *const ::core::ffi::c_char
            } else {
                b"\\\\N\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    } else {
        zend_spprintf(
            &raw mut query,
            0 as size_t,
            b"COPY %s FROM STDIN WITH DELIMITER E'%c' NULL AS E'%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            table_name,
            if php_zend_type_core::value_is_nonzero(pg_delim_len) {
                *pg_delim as ::core::ffi::c_int
            } else {
                '\t' as i32
            },
            if php_zend_type_core::value_is_nonzero(pg_null_as_len) {
                pg_null_as as *const ::core::ffi::c_char
            } else {
                b"\\\\N\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    }
    H = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    loop {
        pgsql_result = PQgetResult((*H).server);
        if php_zend_type_core::ptr_is_absent(pgsql_result.is_null()) {
            break;
        }
        PQclear(pgsql_result);
    }
    pgsql_result = PQexec((*H).server, query);
    _efree(query as *mut ::core::ffi::c_void);
    query = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if php_zend_type_core::ptr_is_present(pgsql_result.is_null()) {
        status = PQresultStatus(pgsql_result);
    } else {
        status = PQstatus((*H).server) as ExecStatusType;
    }
    if status as ::core::ffi::c_uint
        == PGRES_COPY_IN as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::ptr_is_present(pgsql_result.is_null())
    {
        let mut command_failed: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut iter: *mut zend_object_iterator = ::core::ptr::null_mut::<
            zend_object_iterator,
        >();
        PQclear(pgsql_result);
        if zval_get_type(pg_rows) as ::core::ffi::c_int == IS_ARRAY {
            let mut __ht: *const HashTable = (*pg_rows).value.arr;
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
                    if !_pdo_pgsql_send_copy_data(H, tmp) {
                        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                            return;
                        }
                        _pdo_pgsql_error(
                            dbh,
                            ::core::ptr::null_mut::<pdo_stmt_t>(),
                            PGRES_FATAL_ERROR as ::core::ffi::c_int,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            736 as ::core::ffi::c_int,
                        );
                        if strcmp(
                            &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
                            PDO_ERR_NONE.as_ptr(),
                        ) != 0
                        {
                            pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
                        }
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        return;
                    }
                }
                _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                    as *mut zval;
                _count = _count.wrapping_sub(1);
            }
        } else {
            iter = (*(*(*pg_rows).value.obj).ce)
                .get_iterator
                .expect(
                    "non-null function pointer",
                )(
                (*(*pg_rows).value.obj).ce,
                pg_rows as *mut zval,
                0 as ::core::ffi::c_int,
            ) as *mut zend_object_iterator;
            if php_zend_type_core::ptr_is_absent(iter.is_null()) || php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                return;
            }
            if (*(*iter).funcs).rewind.is_some() {
                (*(*iter).funcs)
                    .rewind
                    .expect(
                        "non-null function pointer",
                    )(iter as *mut zend_object_iterator);
                if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                    return;
                }
            }
            while (*(*iter).funcs)
                .valid
                .expect("non-null function pointer")(iter as *mut zend_object_iterator)
                as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
                && php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null())
            {
                tmp = (*(*iter).funcs)
                    .get_current_data
                    .expect(
                        "non-null function pointer",
                    )(iter as *mut zend_object_iterator) as *mut zval;
                if !_pdo_pgsql_send_copy_data(H, tmp) {
                    zend_iterator_dtor(iter as *mut zend_object_iterator);
                    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                        return;
                    }
                    _pdo_pgsql_error(
                        dbh,
                        ::core::ptr::null_mut::<pdo_stmt_t>(),
                        PGRES_FATAL_ERROR as ::core::ffi::c_int,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        761 as ::core::ffi::c_int,
                    );
                    if strcmp(
                        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
                        PDO_ERR_NONE.as_ptr(),
                    ) != 0
                    {
                        pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
                    }
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
                (*(*iter).funcs)
                    .move_forward
                    .expect(
                        "non-null function pointer",
                    )(iter as *mut zend_object_iterator);
            }
            zend_iterator_dtor(iter as *mut zend_object_iterator);
        }
        if PQputCopyEnd((*H).server, ::core::ptr::null::<::core::ffi::c_char>())
            != 1 as ::core::ffi::c_int
        {
            _pdo_pgsql_error(
                dbh,
                ::core::ptr::null_mut::<pdo_stmt_t>(),
                PGRES_FATAL_ERROR as ::core::ffi::c_int,
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                770 as ::core::ffi::c_int,
            );
            if strcmp(
                &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
                PDO_ERR_NONE.as_ptr(),
            ) != 0
            {
                pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
            }
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        loop {
            pgsql_result = PQgetResult((*H).server);
            if php_zend_type_core::ptr_is_absent(pgsql_result.is_null()) {
                break;
            }
            if PGRES_COMMAND_OK as ::core::ffi::c_int as ::core::ffi::c_uint
                != PQresultStatus(pgsql_result) as ::core::ffi::c_uint
            {
                _pdo_pgsql_error(
                    dbh,
                    ::core::ptr::null_mut::<pdo_stmt_t>(),
                    PGRES_FATAL_ERROR as ::core::ffi::c_int,
                    PQresultErrorField(pgsql_result, 'C' as i32),
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    777 as ::core::ffi::c_int,
                );
                command_failed = 1 as ::core::ffi::c_int;
            }
            PQclear(pgsql_result);
        }
        if strcmp(
            &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0
        {
            pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
        }
        (*return_value).u1.type_info = (if php_zend_type_core::value_is_zero(command_failed) {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
        return;
    } else {
        _pdo_pgsql_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            PGRES_FATAL_ERROR as ::core::ffi::c_int,
            PQresultErrorField(pgsql_result, 'C' as i32),
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            786 as ::core::ffi::c_int,
        );
        PQclear(pgsql_result);
        if strcmp(
            &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0
        {
            pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_PGSql_Ext_pgsqlCopyFromArray(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    pgsqlCopyFromArray_internal(execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn pgsqlCopyFromFile_internal(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dbh: *mut pdo_dbh_t = ::core::ptr::null_mut::<pdo_dbh_t>();
    let mut H: *mut pdo_pgsql_db_handle = ::core::ptr::null_mut::<pdo_pgsql_db_handle>();
    let mut table_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pg_delim: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pg_null_as: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pg_fields: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut table_name_len: size_t = 0;
    let mut filename_len: size_t = 0;
    let mut pg_delim_len: size_t = 0 as size_t;
    let mut pg_null_as_len: size_t = 0 as size_t;
    let mut pg_fields_len: size_t = 0;
    let mut query: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pgsql_result: *mut PGresult = ::core::ptr::null_mut::<PGresult>();
    let mut status: ExecStatusType = PGRES_EMPTY_QUERY;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"sp|sss!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut table_name,
        &raw mut table_name_len,
        &raw mut filename,
        &raw mut filename_len,
        &raw mut pg_delim,
        &raw mut pg_delim_len,
        &raw mut pg_null_as,
        &raw mut pg_null_as_len,
        &raw mut pg_fields,
        &raw mut pg_fields_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    dbh = php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    memcpy(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    if php_zend_type_core::ptr_is_present((*dbh).query_stmt.is_null()) {
        (*dbh).query_stmt = ::core::ptr::null_mut::<pdo_stmt_t>();
        zend_object_release((*dbh).query_stmt_obj);
        (*dbh).query_stmt_obj = ::core::ptr::null_mut::<zend_object>();
    }
    stream = _php_stream_open_wrapper_ex(
        filename,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        file_globals.default_context,
    );
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        _pdo_pgsql_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            PGRES_FATAL_ERROR as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"Unable to open the file\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            825 as ::core::ffi::c_int,
        );
        if strcmp(
            &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0
        {
            pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(pg_fields.is_null()) {
        zend_spprintf(
            &raw mut query,
            0 as size_t,
            b"COPY %s (%s) FROM STDIN WITH DELIMITER E'%c' NULL AS E'%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            table_name,
            pg_fields,
            if php_zend_type_core::value_is_nonzero(pg_delim_len) {
                *pg_delim as ::core::ffi::c_int
            } else {
                '\t' as i32
            },
            if php_zend_type_core::value_is_nonzero(pg_null_as_len) {
                pg_null_as as *const ::core::ffi::c_char
            } else {
                b"\\\\N\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    } else {
        zend_spprintf(
            &raw mut query,
            0 as size_t,
            b"COPY %s FROM STDIN WITH DELIMITER E'%c' NULL AS E'%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            table_name,
            if php_zend_type_core::value_is_nonzero(pg_delim_len) {
                *pg_delim as ::core::ffi::c_int
            } else {
                '\t' as i32
            },
            if php_zend_type_core::value_is_nonzero(pg_null_as_len) {
                pg_null_as as *const ::core::ffi::c_char
            } else {
                b"\\\\N\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    }
    H = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    loop {
        pgsql_result = PQgetResult((*H).server);
        if php_zend_type_core::ptr_is_absent(pgsql_result.is_null()) {
            break;
        }
        PQclear(pgsql_result);
    }
    pgsql_result = PQexec((*H).server, query);
    _efree(query as *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_present(pgsql_result.is_null()) {
        status = PQresultStatus(pgsql_result);
    } else {
        status = PQstatus((*H).server) as ExecStatusType;
    }
    if status as ::core::ffi::c_uint
        == PGRES_COPY_IN as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::ptr_is_present(pgsql_result.is_null())
    {
        let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut command_failed: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut line_len: size_t = 0 as size_t;
        PQclear(pgsql_result);
        loop {
            buf = _php_stream_get_line(
                stream,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                0 as size_t,
                &raw mut line_len,
            );
            if php_zend_type_core::ptr_is_absent(buf.is_null()) {
                break;
            }
            if PQputCopyData((*H).server, buf, line_len as ::core::ffi::c_int)
                != 1 as ::core::ffi::c_int
            {
                _efree(buf as *mut ::core::ffi::c_void);
                _pdo_pgsql_error(
                    dbh,
                    ::core::ptr::null_mut::<pdo_stmt_t>(),
                    PGRES_FATAL_ERROR as ::core::ffi::c_int,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    861 as ::core::ffi::c_int,
                );
                _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                if strcmp(
                    &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
                    PDO_ERR_NONE.as_ptr(),
                ) != 0
                {
                    pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
                }
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            _efree(buf as *mut ::core::ffi::c_void);
        }
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
        if PQputCopyEnd((*H).server, ::core::ptr::null::<::core::ffi::c_char>())
            != 1 as ::core::ffi::c_int
        {
            _pdo_pgsql_error(
                dbh,
                ::core::ptr::null_mut::<pdo_stmt_t>(),
                PGRES_FATAL_ERROR as ::core::ffi::c_int,
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                871 as ::core::ffi::c_int,
            );
            if strcmp(
                &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
                PDO_ERR_NONE.as_ptr(),
            ) != 0
            {
                pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
            }
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        loop {
            pgsql_result = PQgetResult((*H).server);
            if php_zend_type_core::ptr_is_absent(pgsql_result.is_null()) {
                break;
            }
            if PGRES_COMMAND_OK as ::core::ffi::c_int as ::core::ffi::c_uint
                != PQresultStatus(pgsql_result) as ::core::ffi::c_uint
            {
                _pdo_pgsql_error(
                    dbh,
                    ::core::ptr::null_mut::<pdo_stmt_t>(),
                    PGRES_FATAL_ERROR as ::core::ffi::c_int,
                    PQresultErrorField(pgsql_result, 'C' as i32),
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    878 as ::core::ffi::c_int,
                );
                command_failed = 1 as ::core::ffi::c_int;
            }
            PQclear(pgsql_result);
        }
        if strcmp(
            &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0
        {
            pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
        }
        (*return_value).u1.type_info = (if php_zend_type_core::value_is_zero(command_failed) {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
        return;
    } else {
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
        _pdo_pgsql_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            PGRES_FATAL_ERROR as ::core::ffi::c_int,
            PQresultErrorField(pgsql_result, 'C' as i32),
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            888 as ::core::ffi::c_int,
        );
        PQclear(pgsql_result);
        if strcmp(
            &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0
        {
            pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_PGSql_Ext_pgsqlCopyFromFile(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    pgsqlCopyFromFile_internal(execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn pgsqlCopyToFile_internal(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dbh: *mut pdo_dbh_t = ::core::ptr::null_mut::<pdo_dbh_t>();
    let mut H: *mut pdo_pgsql_db_handle = ::core::ptr::null_mut::<pdo_pgsql_db_handle>();
    let mut table_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pg_delim: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pg_null_as: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pg_fields: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut table_name_len: size_t = 0;
    let mut pg_delim_len: size_t = 0 as size_t;
    let mut pg_null_as_len: size_t = 0 as size_t;
    let mut pg_fields_len: size_t = 0;
    let mut filename_len: size_t = 0;
    let mut query: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pgsql_result: *mut PGresult = ::core::ptr::null_mut::<PGresult>();
    let mut status: ExecStatusType = PGRES_EMPTY_QUERY;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"sp|sss!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut table_name,
        &raw mut table_name_len,
        &raw mut filename,
        &raw mut filename_len,
        &raw mut pg_delim,
        &raw mut pg_delim_len,
        &raw mut pg_null_as,
        &raw mut pg_null_as_len,
        &raw mut pg_fields,
        &raw mut pg_fields_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    dbh = php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    memcpy(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    if php_zend_type_core::ptr_is_present((*dbh).query_stmt.is_null()) {
        (*dbh).query_stmt = ::core::ptr::null_mut::<pdo_stmt_t>();
        zend_object_release((*dbh).query_stmt_obj);
        (*dbh).query_stmt_obj = ::core::ptr::null_mut::<zend_object>();
    }
    H = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    stream = _php_stream_open_wrapper_ex(
        filename,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        file_globals.default_context,
    );
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        _pdo_pgsql_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            PGRES_FATAL_ERROR as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"Unable to open the file for writing\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            930 as ::core::ffi::c_int,
        );
        if strcmp(
            &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0
        {
            pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    loop {
        pgsql_result = PQgetResult((*H).server);
        if php_zend_type_core::ptr_is_absent(pgsql_result.is_null()) {
            break;
        }
        PQclear(pgsql_result);
    }
    if php_zend_type_core::ptr_is_present(pg_fields.is_null()) {
        zend_spprintf(
            &raw mut query,
            0 as size_t,
            b"COPY %s (%s) TO STDIN WITH DELIMITER E'%c' NULL AS E'%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            table_name,
            pg_fields,
            if php_zend_type_core::value_is_nonzero(pg_delim_len) {
                *pg_delim as ::core::ffi::c_int
            } else {
                '\t' as i32
            },
            if php_zend_type_core::value_is_nonzero(pg_null_as_len) {
                pg_null_as as *const ::core::ffi::c_char
            } else {
                b"\\\\N\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    } else {
        zend_spprintf(
            &raw mut query,
            0 as size_t,
            b"COPY %s TO STDIN WITH DELIMITER E'%c' NULL AS E'%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            table_name,
            if php_zend_type_core::value_is_nonzero(pg_delim_len) {
                *pg_delim as ::core::ffi::c_int
            } else {
                '\t' as i32
            },
            if php_zend_type_core::value_is_nonzero(pg_null_as_len) {
                pg_null_as as *const ::core::ffi::c_char
            } else {
                b"\\\\N\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    }
    pgsql_result = PQexec((*H).server, query);
    _efree(query as *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_present(pgsql_result.is_null()) {
        status = PQresultStatus(pgsql_result);
    } else {
        status = PQstatus((*H).server) as ExecStatusType;
    }
    if status as ::core::ffi::c_uint
        == PGRES_COPY_OUT as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::ptr_is_present(pgsql_result.is_null())
    {
        PQclear(pgsql_result);
        loop {
            let mut csv: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut ret: ::core::ffi::c_int = PQgetCopyData(
                (*H).server,
                &raw mut csv,
                0 as ::core::ffi::c_int,
            );
            if ret == -(1 as ::core::ffi::c_int) {
                break;
            }
            if ret > 0 as ::core::ffi::c_int {
                if _php_stream_write(stream, csv, ret as size_t) as size_t
                    != ret as size_t
                {
                    _pdo_pgsql_error(
                        dbh,
                        ::core::ptr::null_mut::<pdo_stmt_t>(),
                        PGRES_FATAL_ERROR as ::core::ffi::c_int,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        b"Unable to write to file\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        964 as ::core::ffi::c_int,
                    );
                    PQfreemem(csv as *mut ::core::ffi::c_void);
                    _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                    if strcmp(
                        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
                        PDO_ERR_NONE.as_ptr(),
                    ) != 0
                    {
                        pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
                    }
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                } else {
                    PQfreemem(csv as *mut ::core::ffi::c_void);
                }
            } else {
                _pdo_pgsql_error(
                    dbh,
                    ::core::ptr::null_mut::<pdo_stmt_t>(),
                    PGRES_FATAL_ERROR as ::core::ffi::c_int,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    973 as ::core::ffi::c_int,
                );
                _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                if strcmp(
                    &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
                    PDO_ERR_NONE.as_ptr(),
                ) != 0
                {
                    pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
                }
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        }
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
        loop {
            pgsql_result = PQgetResult((*H).server);
            if php_zend_type_core::ptr_is_absent(pgsql_result.is_null()) {
                break;
            }
            PQclear(pgsql_result);
        }
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
        _pdo_pgsql_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            PGRES_FATAL_ERROR as ::core::ffi::c_int,
            PQresultErrorField(pgsql_result, 'C' as i32),
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            987 as ::core::ffi::c_int,
        );
        PQclear(pgsql_result);
        if strcmp(
            &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0
        {
            pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_PGSql_Ext_pgsqlCopyToFile(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    pgsqlCopyToFile_internal(execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn pgsqlCopyToArray_internal(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dbh: *mut pdo_dbh_t = ::core::ptr::null_mut::<pdo_dbh_t>();
    let mut H: *mut pdo_pgsql_db_handle = ::core::ptr::null_mut::<pdo_pgsql_db_handle>();
    let mut table_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pg_delim: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pg_null_as: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pg_fields: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut table_name_len: size_t = 0;
    let mut pg_delim_len: size_t = 0 as size_t;
    let mut pg_null_as_len: size_t = 0 as size_t;
    let mut pg_fields_len: size_t = 0;
    let mut query: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pgsql_result: *mut PGresult = ::core::ptr::null_mut::<PGresult>();
    let mut status: ExecStatusType = PGRES_EMPTY_QUERY;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s|sss!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut table_name,
        &raw mut table_name_len,
        &raw mut pg_delim,
        &raw mut pg_delim_len,
        &raw mut pg_null_as,
        &raw mut pg_null_as_len,
        &raw mut pg_fields,
        &raw mut pg_fields_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    dbh = php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    memcpy(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    if php_zend_type_core::ptr_is_present((*dbh).query_stmt.is_null()) {
        (*dbh).query_stmt = ::core::ptr::null_mut::<pdo_stmt_t>();
        zend_object_release((*dbh).query_stmt_obj);
        (*dbh).query_stmt_obj = ::core::ptr::null_mut::<zend_object>();
    }
    H = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    loop {
        pgsql_result = PQgetResult((*H).server);
        if php_zend_type_core::ptr_is_absent(pgsql_result.is_null()) {
            break;
        }
        PQclear(pgsql_result);
    }
    if php_zend_type_core::ptr_is_present(pg_fields.is_null()) {
        zend_spprintf(
            &raw mut query,
            0 as size_t,
            b"COPY %s (%s) TO STDIN WITH DELIMITER E'%c' NULL AS E'%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            table_name,
            pg_fields,
            if php_zend_type_core::value_is_nonzero(pg_delim_len) {
                *pg_delim as ::core::ffi::c_int
            } else {
                '\t' as i32
            },
            if php_zend_type_core::value_is_nonzero(pg_null_as_len) {
                pg_null_as as *const ::core::ffi::c_char
            } else {
                b"\\\\N\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    } else {
        zend_spprintf(
            &raw mut query,
            0 as size_t,
            b"COPY %s TO STDIN WITH DELIMITER E'%c' NULL AS E'%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            table_name,
            if php_zend_type_core::value_is_nonzero(pg_delim_len) {
                *pg_delim as ::core::ffi::c_int
            } else {
                '\t' as i32
            },
            if php_zend_type_core::value_is_nonzero(pg_null_as_len) {
                pg_null_as as *const ::core::ffi::c_char
            } else {
                b"\\\\N\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    }
    pgsql_result = PQexec((*H).server, query);
    _efree(query as *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_present(pgsql_result.is_null()) {
        status = PQresultStatus(pgsql_result);
    } else {
        status = PQstatus((*H).server) as ExecStatusType;
    }
    if status as ::core::ffi::c_uint
        == PGRES_COPY_OUT as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::ptr_is_present(pgsql_result.is_null())
    {
        PQclear(pgsql_result);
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
        loop {
            let mut csv: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut ret: ::core::ffi::c_int = PQgetCopyData(
                (*H).server,
                &raw mut csv,
                0 as ::core::ffi::c_int,
            );
            if ret == -(1 as ::core::ffi::c_int) {
                break;
            }
            if ret > 0 as ::core::ffi::c_int {
                add_next_index_stringl(return_value, csv, ret as size_t);
                PQfreemem(csv as *mut ::core::ffi::c_void);
            } else {
                _pdo_pgsql_error(
                    dbh,
                    ::core::ptr::null_mut::<pdo_stmt_t>(),
                    PGRES_FATAL_ERROR as ::core::ffi::c_int,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1058 as ::core::ffi::c_int,
                );
                if strcmp(
                    &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
                    PDO_ERR_NONE.as_ptr(),
                ) != 0
                {
                    pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
                }
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        }
        loop {
            pgsql_result = PQgetResult((*H).server);
            if php_zend_type_core::ptr_is_absent(pgsql_result.is_null()) {
                break;
            }
            PQclear(pgsql_result);
        }
    } else {
        _pdo_pgsql_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            PGRES_FATAL_ERROR as ::core::ffi::c_int,
            PQresultErrorField(pgsql_result, 'C' as i32),
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1068 as ::core::ffi::c_int,
        );
        PQclear(pgsql_result);
        if strcmp(
            &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0
        {
            pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_PGSql_Ext_pgsqlCopyToArray(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    pgsqlCopyToArray_internal(execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn pgsqlLOBCreate_internal(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dbh: *mut pdo_dbh_t = ::core::ptr::null_mut::<pdo_dbh_t>();
    let mut H: *mut pdo_pgsql_db_handle = ::core::ptr::null_mut::<pdo_pgsql_db_handle>();
    let mut lfd: Oid = 0;
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    dbh = php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    memcpy(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    if php_zend_type_core::ptr_is_present((*dbh).query_stmt.is_null()) {
        (*dbh).query_stmt = ::core::ptr::null_mut::<pdo_stmt_t>();
        zend_object_release((*dbh).query_stmt_obj);
        (*dbh).query_stmt_obj = ::core::ptr::null_mut::<zend_object>();
    }
    H = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    lfd = lo_creat((*H).server, INV_READ | INV_WRITE);
    if lfd != InvalidOid {
        let mut buf: *mut zend_string = zend_strpprintf(
            0 as size_t,
            b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
            lfd as zend_long,
        );
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = buf;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
        return;
    }
    _pdo_pgsql_error(
        dbh,
        ::core::ptr::null_mut::<pdo_stmt_t>(),
        PGRES_FATAL_ERROR as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0" as *const u8
            as *const ::core::ffi::c_char,
        1103 as ::core::ffi::c_int,
    );
    if strcmp(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
        PDO_ERR_NONE.as_ptr(),
    ) != 0
    {
        pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_PGSql_Ext_pgsqlLOBCreate(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    pgsqlLOBCreate_internal(execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn pgsqlLOBOpen_internal(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dbh: *mut pdo_dbh_t = ::core::ptr::null_mut::<pdo_dbh_t>();
    let mut H: *mut pdo_pgsql_db_handle = ::core::ptr::null_mut::<pdo_pgsql_db_handle>();
    let mut oid: Oid = 0;
    let mut lfd: ::core::ffi::c_int = 0;
    let mut oidstr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut oidstrlen: size_t = 0;
    let mut modestr: *mut ::core::ffi::c_char = b"rb\0" as *const u8
        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut modestrlen: size_t = 0;
    let mut mode: ::core::ffi::c_int = INV_READ;
    let mut end_ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if FAILURE as ::core::ffi::c_int
        == zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"s|s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut oidstr,
            &raw mut oidstrlen,
            &raw mut modestr,
            &raw mut modestrlen,
        ) as ::core::ffi::c_int
    {
        return;
    }
    oid = strtoul(oidstr, &raw mut end_ptr, 10 as ::core::ffi::c_int) as Oid;
    if php_zend_type_core::value_is_zero(oid)
        && (*__errno_location() == ERANGE || *__errno_location() == EINVAL)
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if !strpbrk(modestr, b"+w\0" as *const u8 as *const ::core::ffi::c_char).is_null() {
        mode = INV_READ | INV_WRITE;
    }
    dbh = php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    memcpy(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    if php_zend_type_core::ptr_is_present((*dbh).query_stmt.is_null()) {
        (*dbh).query_stmt = ::core::ptr::null_mut::<pdo_stmt_t>();
        zend_object_release((*dbh).query_stmt_obj);
        (*dbh).query_stmt_obj = ::core::ptr::null_mut::<zend_object>();
    }
    H = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    lfd = lo_open((*H).server, oid, mode);
    if lfd >= 0 as ::core::ffi::c_int {
        let mut stream: *mut php_stream = pdo_pgsql_create_lob_stream(
            (*execute_data).This.value.obj as *mut zend_object,
            lfd,
            oid,
        );
        if php_zend_type_core::ptr_is_present(stream.is_null()) {
            let mut __z: *mut zval = return_value;
            (*__z).value.res = (*stream).res;
            (*__z).u1.type_info = IS_RESOURCE_EX as uint32_t;
            (*stream).set___exposed(1 as uint16_t as uint16_t);
            return;
        }
    } else {
        _pdo_pgsql_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            PGRES_FATAL_ERROR as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1157 as ::core::ffi::c_int,
        );
    }
    if strcmp(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
        PDO_ERR_NONE.as_ptr(),
    ) != 0
    {
        pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_PGSql_Ext_pgsqlLOBOpen(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    pgsqlLOBOpen_internal(execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn pgsqlLOBUnlink_internal(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dbh: *mut pdo_dbh_t = ::core::ptr::null_mut::<pdo_dbh_t>();
    let mut H: *mut pdo_pgsql_db_handle = ::core::ptr::null_mut::<pdo_pgsql_db_handle>();
    let mut oid: Oid = 0;
    let mut oidstr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut end_ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut oidlen: size_t = 0;
    if FAILURE as ::core::ffi::c_int
        == zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut oidstr,
            &raw mut oidlen,
        ) as ::core::ffi::c_int
    {
        return;
    }
    oid = strtoul(oidstr, &raw mut end_ptr, 10 as ::core::ffi::c_int) as Oid;
    if php_zend_type_core::value_is_zero(oid)
        && (*__errno_location() == ERANGE || *__errno_location() == EINVAL)
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    dbh = php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    memcpy(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    if php_zend_type_core::ptr_is_present((*dbh).query_stmt.is_null()) {
        (*dbh).query_stmt = ::core::ptr::null_mut::<pdo_stmt_t>();
        zend_object_release((*dbh).query_stmt_obj);
        (*dbh).query_stmt_obj = ::core::ptr::null_mut::<zend_object>();
    }
    H = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    if 1 as ::core::ffi::c_int == lo_unlink((*H).server, oid) {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    _pdo_pgsql_error(
        dbh,
        ::core::ptr::null_mut::<pdo_stmt_t>(),
        PGRES_FATAL_ERROR as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0" as *const u8
            as *const ::core::ffi::c_char,
        1199 as ::core::ffi::c_int,
    );
    if strcmp(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
        PDO_ERR_NONE.as_ptr(),
    ) != 0
    {
        pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_PGSql_Ext_pgsqlLOBUnlink(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    pgsqlLOBUnlink_internal(execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn pgsqlGetNotify_internal(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dbh: *mut pdo_dbh_t = ::core::ptr::null_mut::<pdo_dbh_t>();
    let mut H: *mut pdo_pgsql_db_handle = ::core::ptr::null_mut::<pdo_pgsql_db_handle>();
    let mut result_type: zend_long = PDO_FETCH_USE_DEFAULT as ::core::ffi::c_int
        as zend_long;
    let mut ms_timeout: zend_long = 0 as zend_long;
    let mut pgsql_notify: *mut PGnotify = ::core::ptr::null_mut::<PGnotify>();
    if FAILURE as ::core::ffi::c_int
        == zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"|ll\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut result_type,
            &raw mut ms_timeout,
        ) as ::core::ffi::c_int
    {
        return;
    }
    dbh = php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    if result_type == PDO_FETCH_USE_DEFAULT as ::core::ffi::c_int as zend_long {
        result_type = (*dbh).default_fetch_type as zend_long;
    }
    if result_type != PDO_FETCH_BOTH as ::core::ffi::c_int as zend_long
        && result_type != PDO_FETCH_ASSOC as ::core::ffi::c_int as zend_long
        && result_type != PDO_FETCH_NUM as ::core::ffi::c_int as zend_long
    {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be one of PDO::FETCH_BOTH, PDO::FETCH_ASSOC, or PDO::FETCH_NUM\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_negative(ms_timeout) {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    } else if ms_timeout > INT_MAX as zend_long {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Timeout was shrunk to %d\0" as *const u8 as *const ::core::ffi::c_char,
            INT_MAX,
        );
        ms_timeout = INT_MAX as zend_long;
    }
    H = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    if PQconsumeInput((*H).server) == 0 {
        _pdo_pgsql_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            PGRES_FATAL_ERROR as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1249 as ::core::ffi::c_int,
        );
        if strcmp(
            &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0
        {
            pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    pgsql_notify = PQnotifies((*H).server);
    if php_zend_type_core::value_is_nonzero(ms_timeout) && php_zend_type_core::ptr_is_absent(pgsql_notify.is_null()) {
        php_pollfd_for_ms(
            PQsocket((*H).server) as php_socket_t,
            PHP_POLLREADABLE,
            ms_timeout as ::core::ffi::c_int,
        );
        if PQconsumeInput((*H).server) == 0 {
            _pdo_pgsql_error(
                dbh,
                ::core::ptr::null_mut::<pdo_stmt_t>(),
                PGRES_FATAL_ERROR as ::core::ffi::c_int,
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1259 as ::core::ffi::c_int,
            );
            if strcmp(
                &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
                PDO_ERR_NONE.as_ptr(),
            ) != 0
            {
                pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
            }
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        pgsql_notify = PQnotifies((*H).server);
    }
    if php_zend_type_core::ptr_is_absent(pgsql_notify.is_null()) {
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
    if result_type == PDO_FETCH_NUM as ::core::ffi::c_int as zend_long
        || result_type == PDO_FETCH_BOTH as ::core::ffi::c_int as zend_long
    {
        add_index_string(return_value, 0 as zend_ulong, (*pgsql_notify).relname);
        add_index_long(
            return_value,
            1 as zend_ulong,
            (*pgsql_notify).be_pid as zend_long,
        );
        if php_zend_type_core::ptr_is_present((*pgsql_notify).extra.is_null())
            && *(*pgsql_notify).extra.offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int != 0
        {
            add_index_string(return_value, 2 as zend_ulong, (*pgsql_notify).extra);
        }
    }
    if result_type == PDO_FETCH_ASSOC as ::core::ffi::c_int as zend_long
        || result_type == PDO_FETCH_BOTH as ::core::ffi::c_int as zend_long
    {
        add_assoc_string(
            return_value,
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            (*pgsql_notify).relname,
        );
        add_assoc_long(
            return_value,
            b"pid\0" as *const u8 as *const ::core::ffi::c_char,
            (*pgsql_notify).be_pid as zend_long,
        );
        if php_zend_type_core::ptr_is_present((*pgsql_notify).extra.is_null())
            && *(*pgsql_notify).extra.offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int != 0
        {
            add_assoc_string(
                return_value,
                b"payload\0" as *const u8 as *const ::core::ffi::c_char,
                (*pgsql_notify).extra,
            );
        }
    }
    PQfreemem(pgsql_notify as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_PGSql_Ext_pgsqlGetNotify(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    pgsqlGetNotify_internal(execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn pgsqlGetPid_internal(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dbh: *mut pdo_dbh_t = ::core::ptr::null_mut::<pdo_dbh_t>();
    let mut H: *mut pdo_pgsql_db_handle = ::core::ptr::null_mut::<pdo_pgsql_db_handle>();
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    dbh = php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    H = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = PQbackendPID((*H).server) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_PGSql_Ext_pgsqlGetPid(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    pgsqlGetPid_internal(execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_PGSql_Ext_pgsqlSetNoticeCallback(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut H: *mut pdo_pgsql_db_handle = ::core::ptr::null_mut::<pdo_pgsql_db_handle>();
    let mut fci: zend_fcall_info = empty_fcall_info;
    let mut fcc: zend_fcall_info_cache = empty_fcall_info_cache;
    if FAILURE as ::core::ffi::c_int
        == zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"F!\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut fci,
            &raw mut fcc,
        ) as ::core::ffi::c_int
    {
        return;
    }
    let mut dbh: *mut pdo_dbh_t = php_pdo_dbh_fetch_inner(
        (*execute_data).This.value.obj as *mut zend_object,
    );
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(fcc.function_handler.is_null()) {
            zend_fcc_dtor(&raw mut fcc);
        }
        return;
    } else {
        H = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
        pdo_pgsql_cleanup_notice_callback(H);
        if php_zend_type_core::ptr_is_present(fcc.function_handler.is_null()) {
            (*H).notice_callback = (if 0 != 0 {
                if ::core::mem::size_of::<zend_fcall_info_cache>() as usize <= 8 as usize
                {
                    _emalloc_8()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        ::core::mem::size_of::<zend_fcall_info_cache>() as size_t,
                    )
                } else {
                    _emalloc_huge(
                        ::core::mem::size_of::<zend_fcall_info_cache>() as size_t,
                    )
                }
            } else {
                _emalloc(::core::mem::size_of::<zend_fcall_info_cache>() as size_t)
            }) as *mut zend_fcall_info_cache;
            zend_fcc_dup((*H).notice_callback, &raw mut fcc);
        }
        return;
    };
}
unsafe extern "C" fn pdo_pgsql_get_driver_methods(
    mut dbh: *mut pdo_dbh_t,
    mut kind: ::core::ffi::c_int,
) -> *const zend_function_entry {
    match kind {
        0 => return &raw const class_PDO_PGSql_Ext_methods as *const zend_function_entry,
        _ => return ::core::ptr::null::<zend_function_entry>(),
    };
}
unsafe extern "C" fn pdo_pgsql_request_shutdown(mut dbh: *mut pdo_dbh_t) {
    let mut H: *mut pdo_pgsql_db_handle = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    if php_zend_type_core::ptr_is_present(H.is_null()) {
        (*H).set_in_stmt_dtor(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    }
    if php_zend_type_core::ptr_is_present(H.is_null()) && (*dbh).refcount <= 2 as uint32_t {
        pdo_pgsql_cleanup_notice_callback(H);
    }
}
unsafe extern "C" fn pdo_pgsql_set_attr(
    mut dbh: *mut pdo_dbh_t,
    mut attr: zend_long,
    mut val: *mut zval,
) -> bool {
    let mut bval: bool = false;
    let mut H: *mut pdo_pgsql_db_handle = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    match attr {
        20 => {
            if !pdo_get_bool_param(&raw mut bval, val) {
                return false_0 != 0;
            }
            (*H).emulate_prepares = bval;
            return true_0 != 0;
        }
        1000 => {
            if !pdo_get_bool_param(&raw mut bval, val) {
                return false_0 != 0;
            }
            (*H).disable_prepares = bval;
            return true_0 != 0;
        }
        1 => {
            if !pdo_get_bool_param(&raw mut bval, val) {
                return false_0 != 0;
            }
            (*H).default_fetching_laziness = !bval;
            return true_0 != 0;
        }
        _ => return false_0 != 0,
    };
}
unsafe extern "C" fn pdo_pgsql_get_gc(
    mut dbh: *mut pdo_dbh_t,
    mut gc_buffer: *mut zend_get_gc_buffer,
) {
    let mut H: *mut pdo_pgsql_db_handle = (*dbh).driver_data as *mut pdo_pgsql_db_handle;
    if !(*dbh).is_persistent() && php_zend_type_core::ptr_is_present(H.is_null()) && php_zend_type_core::ptr_is_present((*H).notice_callback.is_null()) {
        zend_get_gc_buffer_add_fcc(gc_buffer, (*H).notice_callback);
    }
}
static mut pgsql_methods: pdo_dbh_methods = unsafe {
    pdo_dbh_methods {
        closer: Some(pgsql_handle_closer as unsafe extern "C" fn(*mut pdo_dbh_t) -> ()),
        preparer: Some(
            pgsql_handle_preparer
                as unsafe extern "C" fn(
                    *mut pdo_dbh_t,
                    *mut zend_string,
                    *mut pdo_stmt_t,
                    *mut zval,
                ) -> bool,
        ),
        doer: Some(
            pgsql_handle_doer
                as unsafe extern "C" fn(*mut pdo_dbh_t, *const zend_string) -> zend_long,
        ),
        quoter: Some(
            pgsql_handle_quoter
                as unsafe extern "C" fn(
                    *mut pdo_dbh_t,
                    *const zend_string,
                    pdo_param_type,
                ) -> *mut zend_string,
        ),
        begin: Some(pgsql_handle_begin as unsafe extern "C" fn(*mut pdo_dbh_t) -> bool),
        commit: Some(
            pgsql_handle_commit as unsafe extern "C" fn(*mut pdo_dbh_t) -> bool,
        ),
        rollback: Some(
            pgsql_handle_rollback as unsafe extern "C" fn(*mut pdo_dbh_t) -> bool,
        ),
        set_attribute: Some(
            pdo_pgsql_set_attr
                as unsafe extern "C" fn(*mut pdo_dbh_t, zend_long, *mut zval) -> bool,
        ),
        last_id: Some(
            pdo_pgsql_last_insert_id
                as unsafe extern "C" fn(
                    *mut pdo_dbh_t,
                    *const zend_string,
                ) -> *mut zend_string,
        ),
        fetch_err: Some(
            pdo_pgsql_fetch_error_func
                as unsafe extern "C" fn(*mut pdo_dbh_t, *mut pdo_stmt_t, *mut zval) -> (),
        ),
        get_attribute: Some(
            pdo_pgsql_get_attribute
                as unsafe extern "C" fn(
                    *mut pdo_dbh_t,
                    zend_long,
                    *mut zval,
                ) -> ::core::ffi::c_int,
        ),
        check_liveness: Some(
            pdo_pgsql_check_liveness
                as unsafe extern "C" fn(*mut pdo_dbh_t) -> zend_result,
        ),
        get_driver_methods: Some(
            pdo_pgsql_get_driver_methods
                as unsafe extern "C" fn(
                    *mut pdo_dbh_t,
                    ::core::ffi::c_int,
                ) -> *const zend_function_entry,
        ),
        persistent_shutdown: Some(
            pdo_pgsql_request_shutdown as unsafe extern "C" fn(*mut pdo_dbh_t) -> (),
        ),
        in_transaction: Some(
            pgsql_handle_in_transaction as unsafe extern "C" fn(*mut pdo_dbh_t) -> bool,
        ),
        get_gc: Some(
            pdo_pgsql_get_gc
                as unsafe extern "C" fn(*mut pdo_dbh_t, *mut zend_get_gc_buffer) -> (),
        ),
        scanner: Some(
            pdo_pgsql_scanner
                as unsafe extern "C" fn(*mut pdo_scanner_t) -> ::core::ffi::c_int,
        ),
    }
};
unsafe extern "C" fn pdo_pgsql_handle_factory(
    mut dbh: *mut pdo_dbh_t,
    mut driver_options: *mut zval,
) -> ::core::ffi::c_int {
    let mut H: *mut pdo_pgsql_db_handle = ::core::ptr::null_mut::<pdo_pgsql_db_handle>();
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut e: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut tmp_user: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut tmp_pass: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut conn_str: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut connect_timeout: zend_long = 30 as zend_long;
    H = (if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
        __zend_calloc(
            1 as size_t,
            ::core::mem::size_of::<pdo_pgsql_db_handle>() as size_t,
        )
    } else {
        _ecalloc(1 as size_t, ::core::mem::size_of::<pdo_pgsql_db_handle>() as size_t)
    }) as *mut pdo_pgsql_db_handle;
    (*dbh).driver_data = H as *mut ::core::ffi::c_void;
    (*dbh).skip_param_evt = ((1 as ::core::ffi::c_int)
        << PDO_PARAM_EVT_EXEC_POST as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << PDO_PARAM_EVT_FETCH_PRE as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << PDO_PARAM_EVT_FETCH_POST as ::core::ffi::c_int)
        as uint8_t;
    (*H).einfo.errcode = 0 as ::core::ffi::c_uint;
    (*H).einfo.errmsg = ::core::ptr::null_mut::<::core::ffi::c_char>();
    e = ((*dbh).data_source as *mut ::core::ffi::c_char)
        .offset((*dbh).data_source_len as isize);
    p = (*dbh).data_source as *mut ::core::ffi::c_char;
    loop {
        p = memchr(
            p as *const ::core::ffi::c_void,
            ';' as i32,
            e.offset_from(p) as ::core::ffi::c_long as size_t,
        ) as *mut ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(p.is_null()) {
            break;
        }
        *p = ' ' as i32 as ::core::ffi::c_char;
    }
    if php_zend_type_core::ptr_is_present(driver_options.is_null()) {
        connect_timeout = pdo_attr_lval(
            driver_options,
            PDO_ATTR_TIMEOUT as ::core::ffi::c_int as ::core::ffi::c_uint,
            30 as zend_long,
        );
    }
    tmp_user = if strstr(
            (*dbh).data_source as *mut ::core::ffi::c_char,
            b"user=\0" as *const u8 as *const ::core::ffi::c_char,
        )
        .is_null()
    {
        _pdo_pgsql_escape_credentials((*dbh).username)
    } else {
        ::core::ptr::null_mut::<zend_string>()
    };
    tmp_pass = if strstr(
            (*dbh).data_source as *mut ::core::ffi::c_char,
            b"password=\0" as *const u8 as *const ::core::ffi::c_char,
        )
        .is_null()
    {
        _pdo_pgsql_escape_credentials((*dbh).password)
    } else {
        ::core::ptr::null_mut::<zend_string>()
    };
    smart_str_appendl(&raw mut conn_str, (*dbh).data_source, (*dbh).data_source_len);
    smart_str_append_printf(
        &raw mut conn_str,
        b" connect_timeout=%ld\0" as *const u8 as *const ::core::ffi::c_char,
        connect_timeout,
    );
    if php_zend_type_core::ptr_is_present(tmp_user.is_null()) {
        smart_str_append_printf(
            &raw mut conn_str,
            b" user='%s'\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*tmp_user).val as *mut ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present(tmp_pass.is_null()) {
        smart_str_append_printf(
            &raw mut conn_str,
            b" password='%s'\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*tmp_pass).val as *mut ::core::ffi::c_char,
        );
    }
    smart_str_0(&raw mut conn_str);
    (*H).server = PQconnectdb(&raw mut (*conn_str.s).val as *mut ::core::ffi::c_char);
    (*H).lob_streams = (if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
        __zend_malloc(::core::mem::size_of::<HashTable>() as size_t)
    } else if 0 != 0 {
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
    _zend_hash_init((*H).lob_streams, 0 as uint32_t, None, 1 as ::core::ffi::c_int != 0);
    if php_zend_type_core::ptr_is_present(tmp_user.is_null()) {
        zend_string_release_ex(
            tmp_user as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
    if php_zend_type_core::ptr_is_present(tmp_pass.is_null()) {
        zend_string_release_ex(
            tmp_pass as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
    smart_str_free(&raw mut conn_str);
    if PQstatus((*H).server) as ::core::ffi::c_uint
        != CONNECTION_OK as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        _pdo_pgsql_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            PGRES_FATAL_ERROR as ::core::ffi::c_int,
            b"08006\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1494 as ::core::ffi::c_int,
        );
    } else {
        PQsetNoticeProcessor(
            (*H).server,
            Some(
                _pdo_pgsql_notice
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *const ::core::ffi::c_char,
                    ) -> (),
            ),
            dbh as *mut ::core::ffi::c_void,
        );
        (*H).set_attached(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
        (*H).pgoid = -(1 as ::core::ffi::c_int) as Oid;
        (*dbh).methods = &raw const pgsql_methods;
        (*dbh).set_alloc_own_columns((1 as ::core::ffi::c_int != 0) as bool);
        (*dbh).max_escaped_char_length = 2 as uint8_t;
        ret = 1 as ::core::ffi::c_int;
    }
    (*dbh).methods = &raw const pgsql_methods;
    if php_zend_type_core::value_is_zero(ret) {
        pgsql_handle_closer(dbh);
    }
    return ret;
}
#[no_mangle]
pub static mut pdo_pgsql_driver: pdo_driver_t = pdo_driver_t {
    driver_name: ::core::ptr::null::<::core::ffi::c_char>(),
    driver_name_len: 0,
    api_version: 0,
    db_handle_factory: None,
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
        current_block_11 = 4388319513061198584;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 4388319513061198584;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        4388319513061198584 => {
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
unsafe extern "C" fn smart_str_appendl(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    smart_str_appendl_ex(dest, src, length, false_0 != 0);
}
static mut arginfo_class_PDO_PGSql_Ext_pgsqlCopyFromArray: [zend_internal_arg_info; 6] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut arginfo_class_PDO_PGSql_Ext_pgsqlCopyFromFile: [zend_internal_arg_info; 6] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut arginfo_class_PDO_PGSql_Ext_pgsqlCopyToArray: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_class_PDO_PGSql_Ext_pgsqlLOBCreate: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_PDO_PGSql_Ext_pgsqlLOBOpen: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_PDO_PGSql_Ext_pgsqlLOBUnlink: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_PDO_PGSql_Ext_pgsqlGetNotify: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_PDO_PGSql_Ext_pgsqlGetPid: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut class_PDO_PGSql_Ext_methods: [zend_function_entry; 10] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 10];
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
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const EINVAL: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const ERANGE: ::core::ffi::c_int = 34 as ::core::ffi::c_int;
pub const POLLIN: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const POLLERR: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const POLLHUP: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const INV_WRITE: ::core::ffi::c_int = 0x20000 as ::core::ffi::c_int;
pub const INV_READ: ::core::ffi::c_int = 0x40000 as ::core::ffi::c_int;
unsafe extern "C" fn run_static_initializers() {
    pdo_pgsql_driver = pdo_driver_t {
        driver_name: b"pgsql\0" as *const u8 as *const ::core::ffi::c_char,
        driver_name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
        api_version: PDO_DRIVER_API as zend_ulong,
        db_handle_factory: Some(
            pdo_pgsql_handle_factory
                as unsafe extern "C" fn(*mut pdo_dbh_t, *mut zval) -> ::core::ffi::c_int,
        ),
    };
    class_PDO_PGSql_Ext_methods = [
        _zend_function_entry {
            fname: b"pgsqlCopyFromArray\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_PGSql_Ext_pgsqlCopyFromArray
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_PGSql_Ext_pgsqlCopyFromArray
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"pgsqlCopyFromFile\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_PGSql_Ext_pgsqlCopyFromFile
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_PGSql_Ext_pgsqlCopyFromFile
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"pgsqlCopyToArray\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_PGSql_Ext_pgsqlCopyToArray
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_PGSql_Ext_pgsqlCopyToArray
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"pgsqlCopyToFile\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_PGSql_Ext_pgsqlCopyToFile
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_PGSql_Ext_pgsqlCopyFromFile
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"pgsqlLOBCreate\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_PGSql_Ext_pgsqlLOBCreate
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_PGSql_Ext_pgsqlLOBCreate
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
            fname: b"pgsqlLOBOpen\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_PGSql_Ext_pgsqlLOBOpen
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_PGSql_Ext_pgsqlLOBOpen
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
            fname: b"pgsqlLOBUnlink\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_PGSql_Ext_pgsqlLOBUnlink
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_PGSql_Ext_pgsqlLOBUnlink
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
            fname: b"pgsqlGetNotify\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_PGSql_Ext_pgsqlGetNotify
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_PGSql_Ext_pgsqlGetNotify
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
            fname: b"pgsqlGetPid\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_PGSql_Ext_pgsqlGetPid
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_PGSql_Ext_pgsqlGetPid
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
    arginfo_class_PDO_PGSql_Ext_pgsqlGetPid = [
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
    arginfo_class_PDO_PGSql_Ext_pgsqlGetNotify = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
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
            name: b"fetchMode\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"PDO::FETCH_DEFAULT\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"timeoutMilliseconds\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_PDO_PGSql_Ext_pgsqlLOBUnlink = [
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
            name: b"oid\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_PDO_PGSql_Ext_pgsqlLOBOpen = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"oid\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"mode\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"\"rb\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_PDO_PGSql_Ext_pgsqlLOBCreate = [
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_PDO_PGSql_Ext_pgsqlCopyFromFile = [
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
            name: b"tableName\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"filename\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"separator\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"\"\\t\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"nullAs\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"\"\\\\\\\\N\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"fields\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_PDO_PGSql_Ext_pgsqlCopyToArray = [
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
            name: b"tableName\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"separator\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"\"\\t\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"nullAs\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"\"\\\\\\\\N\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"fields\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_PDO_PGSql_Ext_pgsqlCopyFromArray = [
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
            name: b"tableName\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"rows\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Traversable\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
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
            name: b"separator\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"\"\\t\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"nullAs\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"\"\\\\\\\\N\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"fields\0" as *const u8 as *const ::core::ffi::c_char,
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
