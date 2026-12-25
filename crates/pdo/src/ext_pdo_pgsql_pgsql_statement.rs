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
pub struct pg_conn {
    _private: [u8; 0],
}
#[repr(C)]
pub struct pg_result {
    _private: [u8; 0],
}
#[repr(C)]
pub struct pg_cancel {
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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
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
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_one_char_string: [*mut zend_string; 256];
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zend_strtod(
        s00: *const ::core::ffi::c_char,
        se: *mut *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_double;
    fn _convert_to_string(op: *mut zval);
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_fetch_resource2_ex(
        res: *mut zval,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
        resource_type2: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn php_file_le_stream() -> ::core::ffi::c_int;
    fn php_file_le_pstream() -> ::core::ffi::c_int;
    fn _php_stream_copy_to_mem(
        src: *mut php_stream,
        maxlen: size_t,
        persistent: bool,
    ) -> *mut zend_string;
    fn _php_stream_memory_open(
        mode: ::core::ffi::c_int,
        buf: *mut zend_string,
    ) -> *mut php_stream;
    fn php_pdo_stmt_valid_db_obj_handle(stmt: *const pdo_stmt_t) -> bool;
    fn PQgetCancel(conn: *mut PGconn) -> *mut PGcancel;
    fn PQfreeCancel(cancel: *mut PGcancel);
    fn PQcancel(
        cancel: *mut PGcancel,
        errbuf: *mut ::core::ffi::c_char,
        errbufsize: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn PQtransactionStatus(conn: *const PGconn) -> PGTransactionStatusType;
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
    fn PQprepare(
        conn: *mut PGconn,
        stmtName: *const ::core::ffi::c_char,
        query: *const ::core::ffi::c_char,
        nParams: ::core::ffi::c_int,
        paramTypes: *const Oid,
    ) -> *mut PGresult;
    fn PQexecPrepared(
        conn: *mut PGconn,
        stmtName: *const ::core::ffi::c_char,
        nParams: ::core::ffi::c_int,
        paramValues: *const *const ::core::ffi::c_char,
        paramLengths: *const ::core::ffi::c_int,
        paramFormats: *const ::core::ffi::c_int,
        resultFormat: ::core::ffi::c_int,
    ) -> *mut PGresult;
    fn PQsendQuery(
        conn: *mut PGconn,
        query: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn PQsendQueryParams(
        conn: *mut PGconn,
        command: *const ::core::ffi::c_char,
        nParams: ::core::ffi::c_int,
        paramTypes: *const Oid,
        paramValues: *const *const ::core::ffi::c_char,
        paramLengths: *const ::core::ffi::c_int,
        paramFormats: *const ::core::ffi::c_int,
        resultFormat: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn PQsendQueryPrepared(
        conn: *mut PGconn,
        stmtName: *const ::core::ffi::c_char,
        nParams: ::core::ffi::c_int,
        paramValues: *const *const ::core::ffi::c_char,
        paramLengths: *const ::core::ffi::c_int,
        paramFormats: *const ::core::ffi::c_int,
        resultFormat: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn PQsetSingleRowMode(conn: *mut PGconn) -> ::core::ffi::c_int;
    fn PQgetResult(conn: *mut PGconn) -> *mut PGresult;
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
    fn PQntuples(res: *const PGresult) -> ::core::ffi::c_int;
    fn PQnfields(res: *const PGresult) -> ::core::ffi::c_int;
    fn PQfname(
        res: *const PGresult,
        field_num: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn PQftable(res: *const PGresult, field_num: ::core::ffi::c_int) -> Oid;
    fn PQftype(res: *const PGresult, field_num: ::core::ffi::c_int) -> Oid;
    fn PQfsize(
        res: *const PGresult,
        field_num: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn PQfmod(res: *const PGresult, field_num: ::core::ffi::c_int) -> ::core::ffi::c_int;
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
    fn PQgetisnull(
        res: *const PGresult,
        tup_num: ::core::ffi::c_int,
        field_num: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn PQclear(res: *mut PGresult);
    fn PQfreemem(ptr: *mut ::core::ffi::c_void);
    fn PQresultMemorySize(res: *const PGresult) -> size_t;
    fn PQunescapeBytea(
        strtext: *const ::core::ffi::c_uchar,
        retbuflen: *mut size_t,
    ) -> *mut ::core::ffi::c_uchar;
    fn lo_open(
        conn: *mut PGconn,
        lobjId: Oid,
        mode: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _pdo_pgsql_error(
        dbh: *mut pdo_dbh_t,
        stmt: *mut pdo_stmt_t,
        errcode: ::core::ffi::c_int,
        sqlstate: *const ::core::ffi::c_char,
        msg: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn pdo_pgsql_create_lob_stream(
        pdh: *mut zend_object,
        lfd: ::core::ffi::c_int,
        oid: Oid,
    ) -> *mut php_stream;
    static pdo_pgsql_lob_stream_ops: php_stream_ops;
    fn pdo_pgsql_close_lob_streams(dbh: *mut pdo_dbh_t);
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
pub struct _zend_fcall_info_cache {
    pub function_handler: *mut zend_function,
    pub calling_scope: *mut zend_class_entry,
    pub called_scope: *mut zend_class_entry,
    pub object: *mut zend_object,
    pub closure: *mut zend_object,
}
pub type zend_fcall_info_cache = _zend_fcall_info_cache;
pub type zend_function_entry = _zend_function_entry;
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
pub type pdo_placeholder_support = ::core::ffi::c_uint;
pub const PDO_PLACEHOLDER_POSITIONAL: pdo_placeholder_support = 2;
pub const PDO_PLACEHOLDER_NAMED: pdo_placeholder_support = 1;
pub const PDO_PLACEHOLDER_NONE: pdo_placeholder_support = 0;
pub type Oid = ::core::ffi::c_uint;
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
pub type PGcancel = pg_cancel;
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
pub struct pdo_pgsql_bound_param {
    pub oid: Oid,
}
pub const PDO_PGSQL_ATTR_RESULT_MEMORY_SIZE: C2RustUnnamed_18 = 1001;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_pgsql_lob_self {
    pub dbh: zval,
    pub conn: *mut PGconn,
    pub lfd: ::core::ffi::c_int,
    pub oid: Oid,
}
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
pub const PDO_PGSQL_ATTR_DISABLE_PREPARES: C2RustUnnamed_18 = 1000;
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
#[inline]
unsafe extern "C" fn __bswap_32(mut __bsx: __uint32_t) -> __uint32_t {
    return (__bsx & 0xff000000 as __uint32_t) >> 24 as ::core::ffi::c_int
        | (__bsx & 0xff0000 as __uint32_t) >> 8 as ::core::ffi::c_int
        | (__bsx & 0xff00 as __uint32_t) << 8 as ::core::ffi::c_int
        | (__bsx & 0xff as __uint32_t) << 24 as ::core::ffi::c_int;
}
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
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
pub const IS_RESOURCE_EX: ::core::ffi::c_int = IS_RESOURCE
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
#[inline(always)]
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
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
    (*ret).len = n.wrapping_mul(m).wrapping_add(l);
    return ret;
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
unsafe extern "C" fn zend_string_finit(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = zend_string_safe_falloc(
        len,
        1 as size_t,
        0 as size_t,
        persistent,
        fallible,
    );
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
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
unsafe extern "C" fn zend_string_finit_fast(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut fallible: bool,
) -> *mut zend_string {
    if len > 1 as size_t {
        return zend_string_finit(str, len, 0 as ::core::ffi::c_int != 0, fallible)
    } else if php_zend_type_core::value_is_zero(len) {
        return zend_empty_string
    } else {
        return zend_one_char_string[*str as zend_uchar as usize]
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
unsafe extern "C" fn zend_hash_index_exists(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> bool {
    return !zend_hash_index_find(ht, h).is_null();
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
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL_0 };
}
pub const PDO_PARAM_FLAGS: ::core::ffi::c_uint = 0xffff0000 as ::core::ffi::c_uint;
pub const PG_DIAG_SQLSTATE: ::core::ffi::c_int = 'C' as i32;
pub const BOOLLABEL: [::core::ffi::c_char; 5] = unsafe {
    ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"bool\0")
};
pub const BOOLOID: Oid = 16 as Oid;
pub const BYTEALABEL: [::core::ffi::c_char; 6] = unsafe {
    ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"bytea\0")
};
pub const BYTEAOID: Oid = 17 as Oid;
pub const DATELABEL: [::core::ffi::c_char; 5] = unsafe {
    ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"date\0")
};
pub const DATEOID: Oid = 1082 as Oid;
pub const INT2LABEL: [::core::ffi::c_char; 5] = unsafe {
    ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"int2\0")
};
pub const INT2OID: Oid = 21 as Oid;
pub const INT4LABEL: [::core::ffi::c_char; 5] = unsafe {
    ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"int4\0")
};
pub const INT4OID: Oid = 23 as Oid;
pub const INT8LABEL: [::core::ffi::c_char; 5] = unsafe {
    ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"int8\0")
};
pub const INT8OID: Oid = 20 as Oid;
pub const OIDOID: ::core::ffi::c_int = 26 as ::core::ffi::c_int;
pub const TEXTLABEL: [::core::ffi::c_char; 5] = unsafe {
    ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"text\0")
};
pub const TEXTOID: Oid = 25 as Oid;
pub const TIMESTAMPLABEL: [::core::ffi::c_char; 10] = unsafe {
    ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"timestamp\0")
};
pub const TIMESTAMPOID: Oid = 1114 as Oid;
pub const VARCHARLABEL: [::core::ffi::c_char; 8] = unsafe {
    ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"varchar\0")
};
pub const VARCHAROID: Oid = 1043 as Oid;
pub const FLOAT4LABEL: [::core::ffi::c_char; 7] = unsafe {
    ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"float4\0")
};
pub const FLOAT4OID: Oid = 700 as Oid;
pub const FLOAT8LABEL: [::core::ffi::c_char; 7] = unsafe {
    ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"float8\0")
};
pub const FLOAT8OID: Oid = 701 as Oid;
pub const FIN_DISCARD: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const FIN_CLOSE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const FIN_ABORT: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
unsafe extern "C" fn pdo_pgsql_try_cmd(
    mut cmd: *const ::core::ffi::c_char,
    mut ok_sqlstate: *const ::core::ffi::c_char,
    mut H: *mut pdo_pgsql_db_handle,
) -> bool {
    let mut result: bool = false_0 != 0;
    let mut q: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut res: *mut PGresult = ::core::ptr::null_mut::<PGresult>();
    let mut status: PGTransactionStatusType = PQtransactionStatus((*H).server);
    match status as ::core::ffi::c_uint {
        1 | 3 => {}
        2 => {
            zend_spprintf(
                &raw mut q,
                0 as size_t,
                b"SAVEPOINT pdo_pgsql_savepoint; %s; RELEASE SAVEPOINT pdo_pgsql_savepoint;\0"
                    as *const u8 as *const ::core::ffi::c_char,
                cmd,
            );
            res = PQexec((*H).server, q);
            if PQresultStatus(res) as ::core::ffi::c_uint
                != PGRES_COMMAND_OK as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                PQclear(
                    PQexec(
                        (*H).server,
                        b"ROLLBACK TO SAVEPOINT pdo_pgsql_savepoint; RELEASE SAVEPOINT pdo_pgsql_savepoint\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    ),
                );
            }
        }
        _ => {
            res = PQexec((*H).server, cmd);
        }
    }
    if PQresultStatus(res) as ::core::ffi::c_uint
        == PGRES_COMMAND_OK as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        result = true_0 != 0;
    } else if php_zend_type_core::ptr_is_present(res.is_null()) {
        let mut sqlstate: *const ::core::ffi::c_char = PQresultErrorField(
            res,
            PG_DIAG_SQLSTATE,
        );
        result = php_zend_type_core::ptr_is_present(sqlstate.is_null()) && strcmp(sqlstate, ok_sqlstate) == 0;
    }
    if php_zend_type_core::ptr_is_present(q.is_null()) {
        _efree(q as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(res.is_null()) {
        PQclear(res);
    }
    return result;
}
unsafe extern "C" fn pgsql_stmt_finish(
    mut S: *mut pdo_pgsql_stmt,
    mut fin_mode: ::core::ffi::c_int,
) {
    let mut H: *mut pdo_pgsql_db_handle = (*S).H;
    if php_zend_type_core::value_is_nonzero((*S).is_running_unbuffered as ::core::ffi::c_int) && (*H).running_stmt == S
        && php_zend_type_core::ptr_is_present((*S).result.is_null()) && php_zend_type_core::flags_any_set(fin_mode, FIN_ABORT)
    {
        let mut cancel: *mut PGcancel = PQgetCancel((*H).server);
        let mut errbuf: [::core::ffi::c_char; 256] = [0; 256];
        PQcancel(
            cancel,
            &raw mut errbuf as *mut ::core::ffi::c_char,
            256 as ::core::ffi::c_int,
        );
        PQfreeCancel(cancel);
    }
    if php_zend_type_core::ptr_is_present((*S).result.is_null()) {
        PQclear((*S).result);
        (*S).result = ::core::ptr::null_mut::<PGresult>();
    }
    if php_zend_type_core::value_is_nonzero((*S).is_running_unbuffered as ::core::ffi::c_int) && (*H).running_stmt == S {
        loop {
            (*S).result = PQgetResult((*H).server);
            if php_zend_type_core::ptr_is_absent((*S).result.is_null()) {
                break;
            }
            let mut status: ExecStatusType = PQresultStatus((*S).result);
            PQclear((*S).result);
            (*S).result = ::core::ptr::null_mut::<PGresult>();
            if status as ::core::ffi::c_uint
                == PGRES_COPY_IN as ::core::ffi::c_int as ::core::ffi::c_uint
                || status as ::core::ffi::c_uint
                    == PGRES_COPY_BOTH as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut error: *const ::core::ffi::c_char = if status
                    as ::core::ffi::c_uint
                    == PGRES_COPY_IN as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    b"COPY terminated by PDO\0" as *const u8
                        as *const ::core::ffi::c_char
                } else {
                    ::core::ptr::null::<::core::ffi::c_char>()
                };
                if PQputCopyEnd((*H).server, error) < 0 as ::core::ffi::c_int {
                    break;
                }
            }
            if !(status as ::core::ffi::c_uint
                == PGRES_COPY_OUT as ::core::ffi::c_int as ::core::ffi::c_uint
                || status as ::core::ffi::c_uint
                    == PGRES_COPY_BOTH as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                continue;
            }
            let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut nbytes: ::core::ffi::c_int = 0;
            loop {
                nbytes = PQgetCopyData(
                    (*H).server,
                    &raw mut buf,
                    0 as ::core::ffi::c_int,
                );
                if !(nbytes > 0 as ::core::ffi::c_int) {
                    break;
                }
                PQfreemem(buf as *mut ::core::ffi::c_void);
            }
            if nbytes < -(1 as ::core::ffi::c_int) {
                break;
            }
        }
        (*S).is_running_unbuffered = false_0 != 0;
    }
    if php_zend_type_core::ptr_is_present((*S).stmt_name.is_null()) && php_zend_type_core::value_is_nonzero((*S).is_prepared as ::core::ffi::c_int)
        && php_zend_type_core::flags_any_set(fin_mode, FIN_CLOSE)
    {
        let mut res: *mut PGresult = ::core::ptr::null_mut::<PGresult>();
        let mut q: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        zend_spprintf(
            &raw mut q,
            0 as size_t,
            b"DEALLOCATE %s\0" as *const u8 as *const ::core::ffi::c_char,
            (*S).stmt_name,
        );
        res = PQexec((*H).server, q);
        _efree(q as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(res.is_null()) {
            PQclear(res);
        }
        (*S).is_prepared = false_0 != 0;
    }
}
unsafe extern "C" fn pgsql_stmt_dtor(mut stmt: *mut pdo_stmt_t) -> ::core::ffi::c_int {
    let mut S: *mut pdo_pgsql_stmt = (*stmt).driver_data as *mut pdo_pgsql_stmt;
    let mut server_obj_usable: bool = php_pdo_stmt_valid_db_obj_handle(stmt);
    if server_obj_usable {
        (*(*S).H).set_in_stmt_dtor(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    }
    pgsql_stmt_finish(
        S,
        FIN_DISCARD
            | (if php_zend_type_core::value_is_nonzero(server_obj_usable as ::core::ffi::c_int) {
                FIN_CLOSE | FIN_ABORT
            } else {
                0 as ::core::ffi::c_int
            }),
    );
    if (php_zend_type_core::value_is_nonzero(server_obj_usable as ::core::ffi::c_int)
        || php_zend_type_core::ptr_is_absent((*stmt).database_object_handle.is_null())) && (*(*S).H).running_stmt == S
    {
        (*(*S).H).running_stmt = ::core::ptr::null_mut::<pdo_pgsql_stmt>();
    }
    if php_zend_type_core::ptr_is_present((*S).stmt_name.is_null()) {
        _efree((*S).stmt_name as *mut ::core::ffi::c_void);
        (*S).stmt_name = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present((*S).param_lengths.is_null()) {
        _efree((*S).param_lengths as *mut ::core::ffi::c_void);
        (*S).param_lengths = ::core::ptr::null_mut::<::core::ffi::c_int>();
    }
    if php_zend_type_core::ptr_is_present((*S).param_values.is_null()) {
        _efree((*S).param_values as *mut ::core::ffi::c_void);
        (*S).param_values = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present((*S).param_formats.is_null()) {
        _efree((*S).param_formats as *mut ::core::ffi::c_void);
        (*S).param_formats = ::core::ptr::null_mut::<::core::ffi::c_int>();
    }
    if php_zend_type_core::ptr_is_present((*S).param_types.is_null()) {
        _efree((*S).param_types as *mut ::core::ffi::c_void);
        (*S).param_types = ::core::ptr::null_mut::<Oid>();
    }
    if php_zend_type_core::ptr_is_present((*S).query.is_null()) {
        zend_string_release((*S).query as *mut zend_string);
        (*S).query = ::core::ptr::null_mut::<zend_string>();
    }
    if php_zend_type_core::ptr_is_present((*S).cursor_name.is_null()) {
        if php_zend_type_core::value_is_nonzero((*S).is_cursor_declared as ::core::ffi::c_int)
            && php_zend_type_core::value_is_nonzero(server_obj_usable as ::core::ffi::c_int)
        {
            let mut H: *mut pdo_pgsql_db_handle = (*S).H;
            let mut q: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            zend_spprintf(
                &raw mut q,
                0 as size_t,
                b"CLOSE %s\0" as *const u8 as *const ::core::ffi::c_char,
                (*S).cursor_name,
            );
            pdo_pgsql_try_cmd(
                q,
                b"34000\0" as *const u8 as *const ::core::ffi::c_char,
                H,
            );
            _efree(q as *mut ::core::ffi::c_void);
        }
        _efree((*S).cursor_name as *mut ::core::ffi::c_void);
        (*S).cursor_name = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if server_obj_usable {
        (*(*S).H).set_in_stmt_dtor(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    }
    if php_zend_type_core::ptr_is_present((*S).cols.is_null()) {
        _efree((*S).cols as *mut ::core::ffi::c_void);
        (*S).cols = ::core::ptr::null_mut::<pdo_pgsql_column>();
    }
    _efree(S as *mut ::core::ffi::c_void);
    (*stmt).driver_data = NULL_1;
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn pgsql_stmt_execute(
    mut stmt: *mut pdo_stmt_t,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_pgsql_stmt = (*stmt).driver_data as *mut pdo_pgsql_stmt;
    let mut H: *mut pdo_pgsql_db_handle = (*S).H;
    let mut status: ExecStatusType = PGRES_EMPTY_QUERY;
    let mut dispatch_result: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut in_trans: bool = (*(*(*stmt).dbh).methods)
        .in_transaction
        .expect("non-null function pointer")((*stmt).dbh);
    if php_zend_type_core::value_is_nonzero((*S).is_unbuffered as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present((*H).running_stmt.is_null()) {
        pgsql_stmt_finish((*H).running_stmt, FIN_CLOSE);
        (*H).running_stmt = ::core::ptr::null_mut::<pdo_pgsql_stmt>();
    }
    pgsql_stmt_finish(S, 0 as ::core::ffi::c_int);
    (*S).current_row = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_present((*S).cursor_name.is_null()) {
        let mut q: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        if (*S).is_cursor_declared {
            zend_spprintf(
                &raw mut q,
                0 as size_t,
                b"CLOSE %s\0" as *const u8 as *const ::core::ffi::c_char,
                (*S).cursor_name,
            );
            if pdo_pgsql_try_cmd(
                q,
                b"34000\0" as *const u8 as *const ::core::ffi::c_char,
                H,
            ) {
                (*S).is_cursor_declared = false_0 != 0;
            }
            _efree(q as *mut ::core::ffi::c_void);
        }
        zend_spprintf(
            &raw mut q,
            0 as size_t,
            b"DECLARE %s SCROLL CURSOR WITH HOLD FOR %s\0" as *const u8
                as *const ::core::ffi::c_char,
            (*S).cursor_name,
            &raw mut (*(*stmt).active_query_string).val as *mut ::core::ffi::c_char,
        );
        (*S).result = PQexec((*H).server, q);
        _efree(q as *mut ::core::ffi::c_void);
        status = PQresultStatus((*S).result);
        if status as ::core::ffi::c_uint
            != PGRES_COMMAND_OK as ::core::ffi::c_int as ::core::ffi::c_uint
            && status as ::core::ffi::c_uint
                != PGRES_TUPLES_OK as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            _pdo_pgsql_error(
                (*stmt).dbh,
                stmt,
                status as ::core::ffi::c_int,
                PQresultErrorField((*S).result, 'C' as i32),
                ::core::ptr::null::<::core::ffi::c_char>(),
                b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_statement.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                309 as ::core::ffi::c_int,
            );
            return 0 as ::core::ffi::c_int;
        }
        PQclear((*S).result);
        (*S).is_cursor_declared = true_0 != 0;
        zend_spprintf(
            &raw mut q,
            0 as size_t,
            b"FETCH FORWARD 0 FROM %s\0" as *const u8 as *const ::core::ffi::c_char,
            (*S).cursor_name,
        );
        (*S).result = PQexec((*H).server, q);
        _efree(q as *mut ::core::ffi::c_void);
    } else if php_zend_type_core::ptr_is_present((*S).stmt_name.is_null()) {
        if !(*S).is_prepared {
            's_191: {
                loop {
                    (*S).result = PQprepare(
                        (*H).server,
                        (*S).stmt_name,
                        &raw mut (*(*S).query).val as *mut ::core::ffi::c_char,
                        (if php_zend_type_core::ptr_is_present((*stmt).bound_params.is_null()) {
                            zend_hash_num_elements((*stmt).bound_params)
                        } else {
                            0 as uint32_t
                        }) as ::core::ffi::c_int,
                        (*S).param_types,
                    );
                    status = PQresultStatus((*S).result);
                    match status as ::core::ffi::c_uint {
                        1 | 2 => {
                            (*S).is_prepared = 1 as ::core::ffi::c_int != 0;
                            PQclear((*S).result);
                            (*S).result = ::core::ptr::null_mut::<PGresult>();
                            break 's_191;
                        }
                        _ => {
                            let mut sqlstate: *mut ::core::ffi::c_char = PQresultErrorField(
                                (*S).result,
                                PG_DIAG_SQLSTATE,
                            );
                            if php_zend_type_core::ptr_is_present(sqlstate.is_null())
                                && strcmp(
                                    sqlstate,
                                    b"42P05\0" as *const u8 as *const ::core::ffi::c_char,
                                ) == 0
                            {
                                let mut res: *mut PGresult = ::core::ptr::null_mut::<
                                    PGresult,
                                >();
                                let mut buf: [::core::ffi::c_char; 100] = [0; 100];
                                ap_php_snprintf(
                                    &raw mut buf as *mut ::core::ffi::c_char,
                                    ::core::mem::size_of::<[::core::ffi::c_char; 100]>()
                                        as size_t,
                                    b"DEALLOCATE %s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*S).stmt_name,
                                );
                                res = PQexec(
                                    (*H).server,
                                    &raw mut buf as *mut ::core::ffi::c_char,
                                );
                                if php_zend_type_core::ptr_is_present(res.is_null()) {
                                    PQclear(res);
                                }
                            } else {
                                _pdo_pgsql_error(
                                    (*stmt).dbh,
                                    stmt,
                                    status as ::core::ffi::c_int,
                                    sqlstate,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_statement.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    362 as ::core::ffi::c_int,
                                );
                                return 0 as ::core::ffi::c_int;
                            }
                        }
                    }
                }
            }
        }
        if (*S).is_unbuffered {
            dispatch_result = PQsendQueryPrepared(
                (*H).server,
                (*S).stmt_name,
                (if php_zend_type_core::ptr_is_present((*stmt).bound_params.is_null()) {
                    zend_hash_num_elements((*stmt).bound_params)
                } else {
                    0 as uint32_t
                }) as ::core::ffi::c_int,
                (*S).param_values as *mut *const ::core::ffi::c_char,
                (*S).param_lengths,
                (*S).param_formats,
                0 as ::core::ffi::c_int,
            );
        } else {
            (*S).result = PQexecPrepared(
                (*H).server,
                (*S).stmt_name,
                (if php_zend_type_core::ptr_is_present((*stmt).bound_params.is_null()) {
                    zend_hash_num_elements((*stmt).bound_params)
                } else {
                    0 as uint32_t
                }) as ::core::ffi::c_int,
                (*S).param_values as *mut *const ::core::ffi::c_char,
                (*S).param_lengths,
                (*S).param_formats,
                0 as ::core::ffi::c_int,
            );
        }
    } else if (*stmt).supports_placeholders() as ::core::ffi::c_int
        == PDO_PLACEHOLDER_NAMED as ::core::ffi::c_int
    {
        if (*S).is_unbuffered {
            dispatch_result = PQsendQueryParams(
                (*H).server,
                &raw mut (*(*S).query).val as *mut ::core::ffi::c_char,
                (if php_zend_type_core::ptr_is_present((*stmt).bound_params.is_null()) {
                    zend_hash_num_elements((*stmt).bound_params)
                } else {
                    0 as uint32_t
                }) as ::core::ffi::c_int,
                (*S).param_types,
                (*S).param_values as *mut *const ::core::ffi::c_char,
                (*S).param_lengths,
                (*S).param_formats,
                0 as ::core::ffi::c_int,
            );
        } else {
            (*S).result = PQexecParams(
                (*H).server,
                &raw mut (*(*S).query).val as *mut ::core::ffi::c_char,
                (if php_zend_type_core::ptr_is_present((*stmt).bound_params.is_null()) {
                    zend_hash_num_elements((*stmt).bound_params)
                } else {
                    0 as uint32_t
                }) as ::core::ffi::c_int,
                (*S).param_types,
                (*S).param_values as *mut *const ::core::ffi::c_char,
                (*S).param_lengths,
                (*S).param_formats,
                0 as ::core::ffi::c_int,
            );
        }
    } else if (*S).is_unbuffered {
        dispatch_result = PQsendQuery(
            (*H).server,
            &raw mut (*(*stmt).active_query_string).val as *mut ::core::ffi::c_char,
        );
    } else {
        (*S).result = PQexec(
            (*H).server,
            &raw mut (*(*stmt).active_query_string).val as *mut ::core::ffi::c_char,
        );
    }
    (*H).running_stmt = S;
    if (*S).is_unbuffered {
        if php_zend_type_core::value_is_zero(dispatch_result) {
            _pdo_pgsql_error(
                (*stmt).dbh,
                stmt,
                0 as ::core::ffi::c_int,
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_statement.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                419 as ::core::ffi::c_int,
            );
            (*H).running_stmt = ::core::ptr::null_mut::<pdo_pgsql_stmt>();
            return 0 as ::core::ffi::c_int;
        }
        (*S).is_running_unbuffered = true_0 != 0;
        PQsetSingleRowMode((*H).server);
        (*S).result = PQgetResult((*(*S).H).server);
    }
    status = PQresultStatus((*S).result);
    if status as ::core::ffi::c_uint
        != PGRES_COMMAND_OK as ::core::ffi::c_int as ::core::ffi::c_uint
        && status as ::core::ffi::c_uint
            != PGRES_TUPLES_OK as ::core::ffi::c_int as ::core::ffi::c_uint
        && status as ::core::ffi::c_uint
            != PGRES_SINGLE_TUPLE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        _pdo_pgsql_error(
            (*stmt).dbh,
            stmt,
            status as ::core::ffi::c_int,
            PQresultErrorField((*S).result, 'C' as i32),
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_statement.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            434 as ::core::ffi::c_int,
        );
        return 0 as ::core::ffi::c_int;
    }
    (*stmt).column_count = PQnfields((*S).result) as int32_t;
    if php_zend_type_core::ptr_is_absent((*S).cols.is_null()) {
        (*S).cols = _ecalloc(
            (*stmt).column_count as size_t,
            ::core::mem::size_of::<pdo_pgsql_column>() as size_t,
        ) as *mut pdo_pgsql_column;
    }
    if status as ::core::ffi::c_uint
        == PGRES_COMMAND_OK as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*stmt).row_count = atoll(PQcmdTuples((*S).result)) as zend_long;
        (*H).pgoid = PQoidValue((*S).result);
    } else {
        (*stmt).row_count = PQntuples((*S).result) as zend_long;
    }
    if php_zend_type_core::value_is_nonzero(in_trans as ::core::ffi::c_int)
        && !(*(*(*stmt).dbh).methods)
            .in_transaction
            .expect("non-null function pointer")((*stmt).dbh)
    {
        pdo_pgsql_close_lob_streams((*stmt).dbh);
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn pgsql_stmt_param_hook(
    mut stmt: *mut pdo_stmt_t,
    mut param: *mut pdo_bound_param_data,
    mut event_type: pdo_param_event,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_pgsql_stmt = (*stmt).driver_data as *mut pdo_pgsql_stmt;
    if (*stmt).supports_placeholders() as ::core::ffi::c_int
        == PDO_PLACEHOLDER_NAMED as ::core::ffi::c_int && php_zend_type_core::value_is_nonzero((*param).is_param)
    {
        let mut current_block_97: u64;
        match event_type as ::core::ffi::c_uint {
            1 => {
                if php_zend_type_core::ptr_is_present((*param).driver_data.is_null()) {
                    _efree((*param).driver_data);
                }
                current_block_97 = 18383263831861166299;
            }
            6 => {
                if php_zend_type_core::ptr_is_present((*param).name.is_null()) {
                    if *(&raw mut (*(*param).name).val as *mut ::core::ffi::c_char)
                        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == '$' as i32
                    {
                        (*param).paramno = atoll(
                            (&raw mut (*(*param).name).val as *mut ::core::ffi::c_char)
                                .offset(1 as ::core::ffi::c_int as isize),
                        ) as zend_long;
                    } else {
                        let mut namevar: *mut zend_string = ::core::ptr::null_mut::<
                            zend_string,
                        >();
                        if php_zend_type_core::ptr_is_present((*stmt).bound_param_map.is_null())
                            && {
                                namevar = zend_hash_find_ptr(
                                    (*stmt).bound_param_map,
                                    (*param).name as *mut zend_string,
                                ) as *mut zend_string;
                                php_zend_type_core::ptr_is_present(namevar.is_null())
                            }
                        {
                            (*param).paramno = atoll(
                                (&raw mut (*namevar).val as *mut ::core::ffi::c_char)
                                    .offset(1 as ::core::ffi::c_int as isize),
                            ) as zend_long;
                            (*param).paramno -= 1;
                        } else {
                            _pdo_pgsql_error(
                                (*stmt).dbh,
                                stmt,
                                0 as ::core::ffi::c_int,
                                b"HY093\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw mut (*(*param).name).val as *mut ::core::ffi::c_char,
                                b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_statement.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                484 as ::core::ffi::c_int,
                            );
                            return 0 as ::core::ffi::c_int;
                        }
                    }
                }
                current_block_97 = 18383263831861166299;
            }
            0 => {
                if php_zend_type_core::ptr_is_absent((*stmt).bound_param_map.is_null()) {
                    return 1 as ::core::ffi::c_int;
                }
                if !zend_hash_index_exists(
                    (*stmt).bound_param_map,
                    (*param).paramno as zend_ulong,
                ) {
                    _pdo_pgsql_error(
                        (*stmt).dbh,
                        stmt,
                        0 as ::core::ffi::c_int,
                        b"HY093\0" as *const u8 as *const ::core::ffi::c_char,
                        b"parameter was not defined\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_statement.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        496 as ::core::ffi::c_int,
                    );
                    return 0 as ::core::ffi::c_int;
                }
                current_block_97 = 5663898600610560778;
            }
            3 | 4 | 5 => {
                current_block_97 = 5663898600610560778;
            }
            2 => {
                if php_zend_type_core::ptr_is_absent((*stmt).bound_param_map.is_null()) {
                    return 1 as ::core::ffi::c_int;
                }
                if php_zend_type_core::ptr_is_absent((*S).param_values.is_null()) {
                    (*S).param_values = _ecalloc(
                        zend_hash_num_elements((*stmt).bound_param_map) as size_t,
                        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
                    ) as *mut *mut ::core::ffi::c_char;
                    (*S).param_lengths = _ecalloc(
                        zend_hash_num_elements((*stmt).bound_param_map) as size_t,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    ) as *mut ::core::ffi::c_int;
                    (*S).param_formats = _ecalloc(
                        zend_hash_num_elements((*stmt).bound_param_map) as size_t,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    ) as *mut ::core::ffi::c_int;
                    (*S).param_types = _ecalloc(
                        zend_hash_num_elements((*stmt).bound_param_map) as size_t,
                        ::core::mem::size_of::<Oid>() as size_t,
                    ) as *mut Oid;
                }
                if php_zend_type_core::value_is_nonnegative((*param).paramno) {
                    let mut parameter: *mut zval = ::core::ptr::null_mut::<zval>();
                    if zval_get_type(&raw mut (*param).parameter) as ::core::ffi::c_int
                        == IS_REFERENCE
                    {
                        parameter = &raw mut (*(*param).parameter.value.ref_0).val
                            as *mut zval;
                    } else {
                        parameter = &raw mut (*param).parameter;
                    }
                    if (*param).param_type as ::core::ffi::c_uint & !PDO_PARAM_FLAGS
                        == PDO_PARAM_LOB as ::core::ffi::c_int as ::core::ffi::c_uint
                        && zval_get_type(parameter) as ::core::ffi::c_int == IS_RESOURCE
                    {
                        let mut stm: *mut php_stream = ::core::ptr::null_mut::<
                            php_stream,
                        >();
                        stm = zend_fetch_resource2_ex(
                            parameter,
                            b"stream\0" as *const u8 as *const ::core::ffi::c_char,
                            php_file_le_stream(),
                            php_file_le_pstream(),
                        ) as *mut php_stream;
                        if php_zend_type_core::ptr_is_present(stm.is_null()) {
                            if (*stm).ops == &raw const pdo_pgsql_lob_stream_ops {
                                let mut self_0: *mut pdo_pgsql_lob_self = (*stm).abstract_0
                                    as *mut pdo_pgsql_lob_self;
                                let mut P: *mut pdo_pgsql_bound_param = (*param).driver_data
                                    as *mut pdo_pgsql_bound_param;
                                if php_zend_type_core::ptr_is_absent(P.is_null()) {
                                    P = _ecalloc(
                                        1 as size_t,
                                        ::core::mem::size_of::<pdo_pgsql_bound_param>() as size_t,
                                    ) as *mut pdo_pgsql_bound_param;
                                    (*param).driver_data = P as *mut ::core::ffi::c_void;
                                }
                                (*P).oid = __bswap_32((*self_0).oid as __uint32_t) as Oid;
                                let ref mut fresh0 = *(*S)
                                    .param_values
                                    .offset((*param).paramno as isize);
                                *fresh0 = &raw mut (*P).oid as *mut ::core::ffi::c_char;
                                *(*S).param_lengths.offset((*param).paramno as isize) = ::core::mem::size_of::<
                                    Oid,
                                >() as ::core::ffi::c_int;
                                *(*S).param_formats.offset((*param).paramno as isize) = 1
                                    as ::core::ffi::c_int;
                                *(*S).param_types.offset((*param).paramno as isize) = OIDOID
                                    as Oid;
                                return 1 as ::core::ffi::c_int;
                            } else {
                                let mut str: *mut zend_string = _php_stream_copy_to_mem(
                                    stm,
                                    -(1 as ::core::ffi::c_int) as size_t,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                if php_zend_type_core::ptr_is_present(str.is_null()) {
                                    let mut __z: *mut zval = parameter;
                                    let mut __s: *mut zend_string = str;
                                    (*__z).value.str_0 = __s as *mut zend_string;
                                    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags(
                                        (*__s).gc.u.type_info,
                                    ), IS_STR_INTERNED as uint32_t)
                                    {
                                        IS_INTERNED_STRING_EX
                                    } else {
                                        IS_STRING_EX
                                    }) as uint32_t;
                                } else {
                                    let mut __z_0: *mut zval = parameter;
                                    let mut __s_0: *mut zend_string = zend_empty_string
                                        as *mut zend_string;
                                    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                                    (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                                }
                            }
                        } else {
                            _pdo_pgsql_error(
                                (*stmt).dbh,
                                stmt,
                                PGRES_FATAL_ERROR as ::core::ffi::c_int,
                                b"HY105\0" as *const u8 as *const ::core::ffi::c_char,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_statement.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                569 as ::core::ffi::c_int,
                            );
                            return 0 as ::core::ffi::c_int;
                        }
                    }
                    if (*param).param_type as ::core::ffi::c_uint & !PDO_PARAM_FLAGS
                        == PDO_PARAM_NULL as ::core::ffi::c_int as ::core::ffi::c_uint
                        || zval_get_type(parameter) as ::core::ffi::c_int == IS_NULL
                    {
                        let ref mut fresh1 = *(*S)
                            .param_values
                            .offset((*param).paramno as isize);
                        *fresh1 = ::core::ptr::null_mut::<::core::ffi::c_char>();
                        *(*S).param_lengths.offset((*param).paramno as isize) = 0
                            as ::core::ffi::c_int;
                    } else if zval_get_type(parameter) as ::core::ffi::c_int == IS_FALSE
                        || zval_get_type(parameter) as ::core::ffi::c_int == IS_TRUE
                    {
                        let ref mut fresh2 = *(*S)
                            .param_values
                            .offset((*param).paramno as isize);
                        *fresh2 = (if zval_get_type(parameter) as ::core::ffi::c_int
                            == IS_TRUE
                        {
                            b"t\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"f\0" as *const u8 as *const ::core::ffi::c_char
                        }) as *mut ::core::ffi::c_char;
                        *(*S).param_lengths.offset((*param).paramno as isize) = 1
                            as ::core::ffi::c_int;
                        *(*S).param_formats.offset((*param).paramno as isize) = 0
                            as ::core::ffi::c_int;
                    } else {
                        if zval_get_type(parameter) as ::core::ffi::c_int != IS_STRING {
                            _convert_to_string(parameter as *mut zval);
                        }
                        let ref mut fresh3 = *(*S)
                            .param_values
                            .offset((*param).paramno as isize);
                        *fresh3 = &raw mut (*(*parameter).value.str_0).val
                            as *mut ::core::ffi::c_char;
                        *(*S).param_lengths.offset((*param).paramno as isize) = (*(*parameter)
                            .value
                            .str_0)
                            .len as ::core::ffi::c_int;
                        *(*S).param_formats.offset((*param).paramno as isize) = 0
                            as ::core::ffi::c_int;
                    }
                    if (*param).param_type as ::core::ffi::c_uint & !PDO_PARAM_FLAGS
                        == PDO_PARAM_LOB as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        *(*S).param_types.offset((*param).paramno as isize) = 0 as Oid;
                        *(*S).param_formats.offset((*param).paramno as isize) = 1
                            as ::core::ffi::c_int;
                    } else {
                        *(*S).param_types.offset((*param).paramno as isize) = 0 as Oid;
                    }
                }
                current_block_97 = 18383263831861166299;
            }
            _ => {
                current_block_97 = 18383263831861166299;
            }
        }
        match current_block_97 {
            18383263831861166299 => {}
            _ => return 1 as ::core::ffi::c_int,
        }
    } else if php_zend_type_core::value_is_nonzero((*param).is_param)
        && event_type as ::core::ffi::c_uint
            == PDO_PARAM_EVT_NORMALIZE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*param).param_type as ::core::ffi::c_uint & !PDO_PARAM_FLAGS
            == PDO_PARAM_BOOL as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*param).param_type as ::core::ffi::c_uint & PDO_PARAM_INPUT_OUTPUT as ::core::ffi::c_uint
                != PDO_PARAM_INPUT_OUTPUT as ::core::ffi::c_uint
        {
            let mut s: *const ::core::ffi::c_char = if zend_is_true(
                &raw mut (*param).parameter,
            ) as ::core::ffi::c_int != 0
            {
                b"t\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"f\0" as *const u8 as *const ::core::ffi::c_char
            };
            (*param).param_type = PDO_PARAM_STR;
            zval_ptr_dtor(&raw mut (*param).parameter);
            let mut __z_1: *mut zval = &raw mut (*param).parameter;
            let mut __s_1: *mut zend_string = zend_string_init(
                s,
                1 as size_t,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_1).value.str_0 = __s_1 as *mut zend_string;
            (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        }
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn pgsql_stmt_fetch(
    mut stmt: *mut pdo_stmt_t,
    mut ori: pdo_fetch_orientation,
    mut offset: zend_long,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_pgsql_stmt = (*stmt).driver_data as *mut pdo_pgsql_stmt;
    if php_zend_type_core::ptr_is_present((*S).cursor_name.is_null()) {
        let mut ori_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut q: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut status: ExecStatusType = PGRES_EMPTY_QUERY;
        match ori as ::core::ffi::c_uint {
            0 => {
                ori_str = b"NEXT\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
            1 => {
                ori_str = b"BACKWARD\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
            2 => {
                ori_str = b"FIRST\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
            3 => {
                ori_str = b"LAST\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
            4 => {
                zend_spprintf(
                    &raw mut ori_str,
                    0 as size_t,
                    b"ABSOLUTE %ld\0" as *const u8 as *const ::core::ffi::c_char,
                    offset,
                );
            }
            5 => {
                zend_spprintf(
                    &raw mut ori_str,
                    0 as size_t,
                    b"RELATIVE %ld\0" as *const u8 as *const ::core::ffi::c_char,
                    offset,
                );
            }
            _ => return 0 as ::core::ffi::c_int,
        }
        if php_zend_type_core::ptr_is_present((*S).result.is_null()) {
            PQclear((*S).result);
            (*S).result = ::core::ptr::null_mut::<PGresult>();
        }
        zend_spprintf(
            &raw mut q,
            0 as size_t,
            b"FETCH %s FROM %s\0" as *const u8 as *const ::core::ffi::c_char,
            ori_str,
            (*S).cursor_name,
        );
        if ori as ::core::ffi::c_uint
            == PDO_FETCH_ORI_ABS as ::core::ffi::c_int as ::core::ffi::c_uint
            || ori as ::core::ffi::c_uint
                == PDO_FETCH_ORI_REL as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            _efree(ori_str as *mut ::core::ffi::c_void);
        }
        (*S).result = PQexec((*(*S).H).server, q);
        _efree(q as *mut ::core::ffi::c_void);
        status = PQresultStatus((*S).result);
        if status as ::core::ffi::c_uint
            != PGRES_COMMAND_OK as ::core::ffi::c_int as ::core::ffi::c_uint
            && status as ::core::ffi::c_uint
                != PGRES_TUPLES_OK as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            _pdo_pgsql_error(
                (*stmt).dbh,
                stmt,
                status as ::core::ffi::c_int,
                PQresultErrorField((*S).result, 'C' as i32),
                ::core::ptr::null::<::core::ffi::c_char>(),
                b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_statement.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                646 as ::core::ffi::c_int,
            );
            return 0 as ::core::ffi::c_int;
        }
        if PQntuples((*S).result) != 0 {
            (*S).current_row = 1 as ::core::ffi::c_int;
            return 1 as ::core::ffi::c_int;
        } else {
            return 0 as ::core::ffi::c_int
        }
    } else {
        if php_zend_type_core::value_is_nonzero((*S).is_running_unbuffered as ::core::ffi::c_int)
            && (*(*S).H).running_stmt == S
            && (*S).current_row as zend_long >= (*stmt).row_count
        {
            let mut status_0: ExecStatusType = PGRES_EMPTY_QUERY;
            if php_zend_type_core::ptr_is_present((*S).result.is_null()) {
                PQclear((*S).result);
                (*S).result = ::core::ptr::null_mut::<PGresult>();
            }
            (*S).result = PQgetResult((*(*S).H).server);
            if php_zend_type_core::ptr_is_absent((*S).result.is_null()) {
                (*S).is_running_unbuffered = false_0 != 0;
                (*stmt).row_count = 0 as zend_long;
                (*S).current_row = 0 as ::core::ffi::c_int;
                return 0 as ::core::ffi::c_int;
            }
            status_0 = PQresultStatus((*S).result);
            if status_0 as ::core::ffi::c_uint
                != PGRES_COMMAND_OK as ::core::ffi::c_int as ::core::ffi::c_uint
                && status_0 as ::core::ffi::c_uint
                    != PGRES_TUPLES_OK as ::core::ffi::c_int as ::core::ffi::c_uint
                && status_0 as ::core::ffi::c_uint
                    != PGRES_SINGLE_TUPLE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                _pdo_pgsql_error(
                    (*stmt).dbh,
                    stmt,
                    status_0 as ::core::ffi::c_int,
                    PQresultErrorField((*S).result, 'C' as i32),
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_statement.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    678 as ::core::ffi::c_int,
                );
                return 0 as ::core::ffi::c_int;
            }
            (*stmt).row_count = PQntuples((*S).result) as zend_long;
            (*S).current_row = 0 as ::core::ffi::c_int;
            if php_zend_type_core::value_is_zero((*stmt).row_count) {
                pgsql_stmt_finish(S, 0 as ::core::ffi::c_int);
            }
        }
        if php_zend_type_core::ptr_is_present((*S).result.is_null()) && ((*S).current_row as zend_long) < (*stmt).row_count
        {
            (*S).current_row += 1;
            return 1 as ::core::ffi::c_int;
        } else {
            return 0 as ::core::ffi::c_int
        }
    };
}
unsafe extern "C" fn pgsql_stmt_describe(
    mut stmt: *mut pdo_stmt_t,
    mut colno: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_pgsql_stmt = (*stmt).driver_data as *mut pdo_pgsql_stmt;
    let mut cols: *mut pdo_column_data = (*stmt).columns;
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_absent((*S).result.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    str = PQfname((*S).result, colno);
    let ref mut fresh4 = (*cols.offset(colno as isize)).name;
    *fresh4 = zend_string_init(str, strlen(str), 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
    (*cols.offset(colno as isize)).maxlen = PQfsize((*S).result, colno) as size_t;
    (*cols.offset(colno as isize)).precision = PQfmod((*S).result, colno) as zend_ulong;
    (*(*S).cols.offset(colno as isize)).pgsql_type = PQftype((*S).result, colno);
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn pgsql_stmt_get_col(
    mut stmt: *mut pdo_stmt_t,
    mut colno: ::core::ffi::c_int,
    mut result: *mut zval,
    mut type_0: *mut pdo_param_type,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_pgsql_stmt = (*stmt).driver_data as *mut pdo_pgsql_stmt;
    if php_zend_type_core::ptr_is_absent((*S).result.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    if PQgetisnull((*S).result, (*S).current_row - 1 as ::core::ffi::c_int, colno) != 0 {
        (*result).u1.type_info = IS_NULL as uint32_t;
    } else {
        let mut ptr: *mut ::core::ffi::c_char = PQgetvalue(
            (*S).result,
            (*S).current_row - 1 as ::core::ffi::c_int,
            colno,
        );
        let mut len: size_t = PQgetlength(
            (*S).result,
            (*S).current_row - 1 as ::core::ffi::c_int,
            colno,
        ) as size_t;
        match (*(*S).cols.offset(colno as isize)).pgsql_type {
            16 => {
                (*result).u1.type_info = (if *ptr as ::core::ffi::c_int == 't' as i32 {
                    IS_TRUE
                } else {
                    IS_FALSE
                }) as uint32_t;
            }
            21 | 23 | 20 => {
                let mut __z: *mut zval = result;
                (*__z).value.lval = atoll(ptr) as zend_long;
                (*__z).u1.type_info = IS_LONG as uint32_t;
            }
            700 | 701 => {
                if strncmp(
                    ptr,
                    b"Infinity\0" as *const u8 as *const ::core::ffi::c_char,
                    len,
                ) == 0 as ::core::ffi::c_int
                {
                    let mut __z_0: *mut zval = result;
                    (*__z_0).value.dval = ::core::f32::INFINITY as ::core::ffi::c_double;
                    (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
                } else if strncmp(
                    ptr,
                    b"-Infinity\0" as *const u8 as *const ::core::ffi::c_char,
                    len,
                ) == 0 as ::core::ffi::c_int
                {
                    let mut __z_1: *mut zval = result;
                    (*__z_1).value.dval = -::core::f32::INFINITY
                        as ::core::ffi::c_double;
                    (*__z_1).u1.type_info = IS_DOUBLE as uint32_t;
                } else if strncmp(
                    ptr,
                    b"NaN\0" as *const u8 as *const ::core::ffi::c_char,
                    len,
                ) == 0 as ::core::ffi::c_int
                {
                    let mut __z_2: *mut zval = result;
                    (*__z_2).value.dval = ::core::f32::NAN as ::core::ffi::c_double;
                    (*__z_2).u1.type_info = IS_DOUBLE as uint32_t;
                } else {
                    let mut __z_3: *mut zval = result;
                    (*__z_3).value.dval = zend_strtod(
                        ptr,
                        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
                    );
                    (*__z_3).u1.type_info = IS_DOUBLE as uint32_t;
                }
            }
            26 => {
                let mut end_ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                let mut oid: Oid = strtoul(
                    ptr,
                    &raw mut end_ptr,
                    10 as ::core::ffi::c_int,
                ) as Oid;
                if php_zend_type_core::ptr_is_present(type_0.is_null())
                    && *type_0 as ::core::ffi::c_uint
                        == PDO_PARAM_LOB as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    let mut loid: ::core::ffi::c_int = lo_open(
                        (*(*S).H).server,
                        oid,
                        INV_READ,
                    );
                    if loid >= 0 as ::core::ffi::c_int {
                        let mut stream: *mut php_stream = pdo_pgsql_create_lob_stream(
                            (*stmt).database_object_handle,
                            loid,
                            oid,
                        );
                        if php_zend_type_core::ptr_is_present(stream.is_null()) {
                            let mut __z_4: *mut zval = result;
                            (*__z_4).value.res = (*stream).res;
                            (*__z_4).u1.type_info = IS_RESOURCE_EX as uint32_t;
                            (*stream).set___exposed(1 as uint16_t as uint16_t);
                            return 1 as ::core::ffi::c_int;
                        }
                    }
                    return 0 as ::core::ffi::c_int;
                } else {
                    let mut __z_5: *mut zval = result;
                    (*__z_5).value.lval = oid as zend_long;
                    (*__z_5).u1.type_info = IS_LONG as uint32_t;
                }
            }
            17 => {
                let mut tmp_len: size_t = 0;
                let mut tmp_ptr: *mut ::core::ffi::c_char = PQunescapeBytea(
                    ptr as *mut ::core::ffi::c_uchar,
                    &raw mut tmp_len,
                ) as *mut ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_absent(tmp_ptr.is_null()) {
                    return 0 as ::core::ffi::c_int;
                }
                let mut str: *mut zend_string = zend_string_init(
                    tmp_ptr,
                    tmp_len,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                let mut stream_0: *mut php_stream = _php_stream_memory_open(
                    0x1 as ::core::ffi::c_int,
                    str,
                );
                let mut __z_6: *mut zval = result;
                (*__z_6).value.res = (*stream_0).res;
                (*__z_6).u1.type_info = IS_RESOURCE_EX as uint32_t;
                (*stream_0).set___exposed(1 as uint16_t as uint16_t);
                zend_string_release(str as *mut zend_string);
                PQfreemem(tmp_ptr as *mut ::core::ffi::c_void);
            }
            _ => {
                let mut __z_7: *mut zval = result;
                let mut __s: *mut zend_string = zend_string_init_fast(ptr, len)
                    as *mut zend_string;
                (*__z_7).value.str_0 = __s as *mut zend_string;
                (*__z_7).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
            }
        }
    }
    return 1 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn pdo_pgsql_translate_oid_to_table(
    mut oid: Oid,
    mut conn: *mut PGconn,
) -> *mut ::core::ffi::c_char {
    let mut table_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut tmp_res: *mut PGresult = ::core::ptr::null_mut::<PGresult>();
    let mut querystr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    zend_spprintf(
        &raw mut querystr,
        0 as size_t,
        b"SELECT RELNAME FROM PG_CLASS WHERE OID=%d\0" as *const u8
            as *const ::core::ffi::c_char,
        oid,
    );
    tmp_res = PQexec(conn, querystr);
    if php_zend_type_core::ptr_is_absent(tmp_res.is_null())
        || PQresultStatus(tmp_res) as ::core::ffi::c_uint
            != PGRES_TUPLES_OK as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_present(tmp_res.is_null()) {
            PQclear(tmp_res);
        }
        _efree(querystr as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    _efree(querystr as *mut ::core::ffi::c_void);
    if 1 as ::core::ffi::c_int
        == PQgetisnull(tmp_res, 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int)
        || {
            table_name = PQgetvalue(
                tmp_res,
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            php_zend_type_core::ptr_is_absent(table_name.is_null())
        }
    {
        PQclear(tmp_res);
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    table_name = _estrdup(table_name);
    PQclear(tmp_res);
    return table_name;
}
unsafe extern "C" fn pgsql_stmt_get_column_meta(
    mut stmt: *mut pdo_stmt_t,
    mut colno: zend_long,
    mut return_value: *mut zval,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_pgsql_stmt = (*stmt).driver_data as *mut pdo_pgsql_stmt;
    let mut res: *mut PGresult = ::core::ptr::null_mut::<PGresult>();
    let mut q: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut status: ExecStatusType = PGRES_EMPTY_QUERY;
    let mut table_oid: Oid = 0;
    let mut table_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_absent((*S).result.is_null()) {
        return FAILURE as ::core::ffi::c_int;
    }
    if colno >= (*stmt).column_count as zend_long {
        return FAILURE as ::core::ffi::c_int;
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
        b"pgsql:oid\0" as *const u8 as *const ::core::ffi::c_char,
        (*(*S).cols.offset(colno as isize)).pgsql_type as zend_long,
    );
    table_oid = PQftable((*S).result, colno as ::core::ffi::c_int);
    add_assoc_long(
        return_value,
        b"pgsql:table_oid\0" as *const u8 as *const ::core::ffi::c_char,
        table_oid as zend_long,
    );
    table_name = pdo_pgsql_translate_oid_to_table(table_oid, (*(*S).H).server);
    if php_zend_type_core::ptr_is_present(table_name.is_null()) {
        add_assoc_string(
            return_value,
            b"table\0" as *const u8 as *const ::core::ffi::c_char,
            table_name,
        );
        _efree(table_name as *mut ::core::ffi::c_void);
    }
    match (*(*S).cols.offset(colno as isize)).pgsql_type {
        16 => {
            add_assoc_string(
                return_value,
                b"native_type\0" as *const u8 as *const ::core::ffi::c_char,
                BOOLLABEL.as_ptr(),
            );
        }
        17 => {
            add_assoc_string(
                return_value,
                b"native_type\0" as *const u8 as *const ::core::ffi::c_char,
                BYTEALABEL.as_ptr(),
            );
        }
        20 => {
            add_assoc_string(
                return_value,
                b"native_type\0" as *const u8 as *const ::core::ffi::c_char,
                INT8LABEL.as_ptr(),
            );
        }
        21 => {
            add_assoc_string(
                return_value,
                b"native_type\0" as *const u8 as *const ::core::ffi::c_char,
                INT2LABEL.as_ptr(),
            );
        }
        23 => {
            add_assoc_string(
                return_value,
                b"native_type\0" as *const u8 as *const ::core::ffi::c_char,
                INT4LABEL.as_ptr(),
            );
        }
        700 => {
            add_assoc_string(
                return_value,
                b"native_type\0" as *const u8 as *const ::core::ffi::c_char,
                FLOAT4LABEL.as_ptr(),
            );
        }
        701 => {
            add_assoc_string(
                return_value,
                b"native_type\0" as *const u8 as *const ::core::ffi::c_char,
                FLOAT8LABEL.as_ptr(),
            );
        }
        25 => {
            add_assoc_string(
                return_value,
                b"native_type\0" as *const u8 as *const ::core::ffi::c_char,
                TEXTLABEL.as_ptr(),
            );
        }
        1043 => {
            add_assoc_string(
                return_value,
                b"native_type\0" as *const u8 as *const ::core::ffi::c_char,
                VARCHARLABEL.as_ptr(),
            );
        }
        1082 => {
            add_assoc_string(
                return_value,
                b"native_type\0" as *const u8 as *const ::core::ffi::c_char,
                DATELABEL.as_ptr(),
            );
        }
        1114 => {
            add_assoc_string(
                return_value,
                b"native_type\0" as *const u8 as *const ::core::ffi::c_char,
                TIMESTAMPLABEL.as_ptr(),
            );
        }
        _ => {
            zend_spprintf(
                &raw mut q,
                0 as size_t,
                b"SELECT TYPNAME FROM PG_TYPE WHERE OID=%u\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*S).cols.offset(colno as isize)).pgsql_type,
            );
            res = PQexec((*(*S).H).server, q);
            _efree(q as *mut ::core::ffi::c_void);
            status = PQresultStatus(res);
            if status as ::core::ffi::c_uint
                == PGRES_TUPLES_OK as ::core::ffi::c_int as ::core::ffi::c_uint
                && 1 as ::core::ffi::c_int == PQntuples(res)
            {
                add_assoc_string(
                    return_value,
                    b"native_type\0" as *const u8 as *const ::core::ffi::c_char,
                    PQgetvalue(res, 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int),
                );
            }
            PQclear(res);
        }
    }
    let mut param_type: pdo_param_type = PDO_PARAM_NULL;
    match (*(*S).cols.offset(colno as isize)).pgsql_type {
        16 => {
            param_type = PDO_PARAM_BOOL;
        }
        21 | 23 | 20 => {
            param_type = PDO_PARAM_INT;
        }
        26 | 17 => {
            param_type = PDO_PARAM_LOB;
        }
        _ => {
            param_type = PDO_PARAM_STR;
        }
    }
    add_assoc_long(
        return_value,
        b"pdo_type\0" as *const u8 as *const ::core::ffi::c_char,
        param_type as zend_long,
    );
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_pgsql_stmt_cursor_closer(
    mut stmt: *mut pdo_stmt_t,
) -> ::core::ffi::c_int {
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn pgsql_stmt_get_attr(
    mut stmt: *mut pdo_stmt_t,
    mut attr: zend_long,
    mut val: *mut zval,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_pgsql_stmt = (*stmt).driver_data as *mut pdo_pgsql_stmt;
    match attr {
        1001 => {
            if (*stmt).executed() != 0 {
                let mut __z: *mut zval = val;
                (*__z).value.lval = PQresultMemorySize((*S).result) as zend_long;
                (*__z).u1.type_info = IS_LONG as uint32_t;
            } else {
                let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                zend_spprintf(
                    &raw mut tmp,
                    0 as size_t,
                    b"statement '%s' has not been executed yet\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*S).stmt_name,
                );
                _pdo_pgsql_error(
                    (*stmt).dbh,
                    stmt,
                    0 as ::core::ffi::c_int,
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                    tmp,
                    b"/home/hatch/workspace/php-src/ext/pdo_pgsql/pgsql_statement.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    946 as ::core::ffi::c_int,
                );
                _efree(tmp as *mut ::core::ffi::c_void);
                (*val).u1.type_info = IS_NULL as uint32_t;
            }
            return 1 as ::core::ffi::c_int;
        }
        _ => return 0 as ::core::ffi::c_int,
    };
}
#[no_mangle]
pub static mut pgsql_stmt_methods: pdo_stmt_methods = unsafe {
    pdo_stmt_methods {
        dtor: Some(
            pgsql_stmt_dtor
                as unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int,
        ),
        executer: Some(
            pgsql_stmt_execute
                as unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int,
        ),
        fetcher: Some(
            pgsql_stmt_fetch
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    pdo_fetch_orientation,
                    zend_long,
                ) -> ::core::ffi::c_int,
        ),
        describer: Some(
            pgsql_stmt_describe
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        get_col: Some(
            pgsql_stmt_get_col
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    ::core::ffi::c_int,
                    *mut zval,
                    *mut pdo_param_type,
                ) -> ::core::ffi::c_int,
        ),
        param_hook: Some(
            pgsql_stmt_param_hook
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    *mut pdo_bound_param_data,
                    pdo_param_event,
                ) -> ::core::ffi::c_int,
        ),
        set_attribute: None,
        get_attribute: Some(
            pgsql_stmt_get_attr
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    zend_long,
                    *mut zval,
                ) -> ::core::ffi::c_int,
        ),
        get_column_meta: Some(
            pgsql_stmt_get_column_meta
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    zend_long,
                    *mut zval,
                ) -> ::core::ffi::c_int,
        ),
        next_rowset: None,
        cursor_closer: Some(
            pdo_pgsql_stmt_cursor_closer
                as unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int,
        ),
    }
};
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
pub const INV_READ: ::core::ffi::c_int = 0x40000 as ::core::ffi::c_int;
