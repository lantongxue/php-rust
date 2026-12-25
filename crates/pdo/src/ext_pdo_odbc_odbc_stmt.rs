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
extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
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
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_one_char_string: [*mut zend_string; 256];
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn _convert_to_string(op: *mut zval);
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_fetch_resource2_ex(
        res: *mut zval,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
        resource_type2: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn php_file_le_stream() -> ::core::ffi::c_int;
    fn php_file_le_pstream() -> ::core::ffi::c_int;
    fn _php_stream_read(
        stream: *mut php_stream,
        buf: *mut ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
    fn _php_stream_stat(
        stream: *mut php_stream,
        ssb: *mut php_stream_statbuf,
    ) -> ::core::ffi::c_int;
    fn php_pdo_stmt_valid_db_obj_handle(stmt: *const pdo_stmt_t) -> bool;
    fn SQLBindCol(
        StatementHandle: SQLHSTMT,
        ColumnNumber: SQLUSMALLINT,
        TargetType: SQLSMALLINT,
        TargetValue: SQLPOINTER,
        BufferLength: SQLINTEGER,
        StrLen_or_Ind: *mut SQLINTEGER,
    ) -> SQLRETURN;
    fn SQLCloseCursor(StatementHandle: SQLHSTMT) -> SQLRETURN;
    fn SQLColAttribute(
        StatementHandle: SQLHSTMT,
        ColumnNumber: SQLUSMALLINT,
        FieldIdentifier: SQLUSMALLINT,
        CharacterAttribute: SQLPOINTER,
        BufferLength: SQLSMALLINT,
        StringLength: *mut SQLSMALLINT,
        NumericAttribute: *mut SQLINTEGER,
    ) -> SQLRETURN;
    fn SQLDescribeCol(
        StatementHandle: SQLHSTMT,
        ColumnNumber: SQLUSMALLINT,
        ColumnName: *mut SQLCHAR,
        BufferLength: SQLSMALLINT,
        NameLength: *mut SQLSMALLINT,
        DataType: *mut SQLSMALLINT,
        ColumnSize: *mut SQLUINTEGER,
        DecimalDigits: *mut SQLSMALLINT,
        Nullable: *mut SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLExecute(StatementHandle: SQLHSTMT) -> SQLRETURN;
    fn SQLFetchScroll(
        StatementHandle: SQLHSTMT,
        FetchOrientation: SQLSMALLINT,
        FetchOffset: SQLINTEGER,
    ) -> SQLRETURN;
    fn SQLFreeHandle(HandleType: SQLSMALLINT, Handle: SQLHANDLE) -> SQLRETURN;
    fn SQLFreeStmt(StatementHandle: SQLHSTMT, Option: SQLUSMALLINT) -> SQLRETURN;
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
        BufferLength: SQLINTEGER,
        StrLen_or_Ind: *mut SQLINTEGER,
    ) -> SQLRETURN;
    fn SQLNumResultCols(
        StatementHandle: SQLHSTMT,
        ColumnCount: *mut SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLParamData(StatementHandle: SQLHSTMT, Value: *mut SQLPOINTER) -> SQLRETURN;
    fn SQLPutData(
        StatementHandle: SQLHSTMT,
        Data: SQLPOINTER,
        StrLen_or_Ind: SQLINTEGER,
    ) -> SQLRETURN;
    fn SQLRowCount(StatementHandle: SQLHSTMT, RowCount: *mut SQLINTEGER) -> SQLRETURN;
    fn SQLSetCursorName(
        StatementHandle: SQLHSTMT,
        CursorName: *mut SQLCHAR,
        NameLength: SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLDescribeParam(
        hstmt: SQLHSTMT,
        ipar: SQLUSMALLINT,
        pfSqlType: *mut SQLSMALLINT,
        pcbParamDef: *mut SQLUINTEGER,
        pibScale: *mut SQLSMALLINT,
        pfNullable: *mut SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLMoreResults(hstmt: SQLHSTMT) -> SQLRETURN;
    fn SQLBindParameter(
        hstmt: SQLHSTMT,
        ipar: SQLUSMALLINT,
        fParamType: SQLSMALLINT,
        fCType: SQLSMALLINT,
        fSqlType: SQLSMALLINT,
        cbColDef: SQLUINTEGER,
        ibScale: SQLSMALLINT,
        rgbValue: SQLPOINTER,
        cbValueMax: SQLINTEGER,
        pcbValue: *mut SQLINTEGER,
    ) -> SQLRETURN;
    fn pdo_odbc_error(
        dbh: *mut pdo_dbh_t,
        stmt: *mut pdo_stmt_t,
        statement: HSTMT,
        what: *mut ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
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
// Hand-written bitfield accessors (round 544, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
// Hand-written bitfield accessors (round 544, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
// Hand-written bitfield accessors (round 544, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
pub type SQLCHAR = ::core::ffi::c_uchar;
pub type SQLINTEGER = ::core::ffi::c_long;
pub type SQLUINTEGER = ::core::ffi::c_ulong;
pub type SQLPOINTER = *mut ::core::ffi::c_void;
pub type SQLSMALLINT = ::core::ffi::c_short;
pub type SQLUSMALLINT = ::core::ffi::c_ushort;
pub type SQLRETURN = SQLSMALLINT;
pub type SQLHANDLE = *mut ::core::ffi::c_void;
pub type SQLHSTMT = SQLHANDLE;
pub type HENV = SQLHANDLE;
pub type HDBC = SQLHANDLE;
pub type HSTMT = SQLHANDLE;
pub type RETCODE = ::core::ffi::c_short;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_odbc_errinfo {
    pub last_state: [::core::ffi::c_char; 6],
    pub last_err_msg: [::core::ffi::c_char; 512],
    pub last_error: SQLINTEGER,
    pub file: *const ::core::ffi::c_char,
    pub what: *const ::core::ffi::c_char,
    pub line: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_odbc_db_handle {
    pub env: HENV,
    pub dbc: HDBC,
    pub einfo: pdo_odbc_errinfo,
    pub assume_utf8__spare: [u8; 4],
    pub c2rust_padding: [u8; 4],
}
// Hand-written bitfield accessors (round 544, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
impl pdo_odbc_db_handle {
    pub fn assume_utf8(&self) -> u32 {
        ((u32::from_le_bytes(self.assume_utf8__spare) >> 0) & 1) as u32
    }
    pub fn set_assume_utf8(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.assume_utf8__spare);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.assume_utf8__spare = bits.to_le_bytes();
    }
    pub fn _spare(&self) -> u32 {
        ((u32::from_le_bytes(self.assume_utf8__spare) >> 1) & 2147483647) as u32
    }
    pub fn set__spare(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.assume_utf8__spare);
        bits = (bits & !(2147483647 << 1)) | ((value & 2147483647) << 1);
        self.assume_utf8__spare = bits.to_le_bytes();
    }
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_odbc_column {
    pub data: *mut ::core::ffi::c_char,
    pub datalen: zend_ulong,
    pub fetched_len: SQLINTEGER,
    pub coltype: SQLSMALLINT,
    pub colname: [::core::ffi::c_char; 128],
    pub is_long: ::core::ffi::c_uint,
    pub is_unicode__spare: [u8; 4],
    pub c2rust_padding: [u8; 4],
}
// Hand-written bitfield accessors (round 544, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
impl pdo_odbc_column {
    pub fn is_unicode(&self) -> u32 {
        ((u32::from_le_bytes(self.is_unicode__spare) >> 0) & 1) as u32
    }
    pub fn set_is_unicode(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.is_unicode__spare);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_unicode__spare = bits.to_le_bytes();
    }
    pub fn _spare(&self) -> u32 {
        ((u32::from_le_bytes(self.is_unicode__spare) >> 1) & 2147483647) as u32
    }
    pub fn set__spare(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.is_unicode__spare);
        bits = (bits & !(2147483647 << 1)) | ((value & 2147483647) << 1);
        self.is_unicode__spare = bits.to_le_bytes();
    }
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_odbc_stmt {
    pub stmt: HSTMT,
    pub cols: *mut pdo_odbc_column,
    pub H: *mut pdo_odbc_db_handle,
    pub einfo: pdo_odbc_errinfo,
    pub convbuf: *mut ::core::ffi::c_char,
    pub convbufsize: zend_ulong,
    pub out_buffers: *mut HashTable,
    pub going_long_assume_utf8_params_dirty_col_count__spare: [u8; 4],
    pub c2rust_padding: [u8; 4],
}
// Hand-written bitfield accessors (round 544, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
impl pdo_odbc_stmt {
    pub fn going_long(&self) -> u32 {
        ((u32::from_le_bytes(self.going_long_assume_utf8_params_dirty_col_count__spare) >> 0) & 1) as u32
    }
    pub fn set_going_long(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.going_long_assume_utf8_params_dirty_col_count__spare);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.going_long_assume_utf8_params_dirty_col_count__spare = bits.to_le_bytes();
    }
    pub fn assume_utf8(&self) -> u32 {
        ((u32::from_le_bytes(self.going_long_assume_utf8_params_dirty_col_count__spare) >> 1) & 1) as u32
    }
    pub fn set_assume_utf8(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.going_long_assume_utf8_params_dirty_col_count__spare);
        bits = (bits & !(1 << 1)) | ((value & 1) << 1);
        self.going_long_assume_utf8_params_dirty_col_count__spare = bits.to_le_bytes();
    }
    pub fn params_dirty(&self) -> u32 {
        ((u32::from_le_bytes(self.going_long_assume_utf8_params_dirty_col_count__spare) >> 2) & 1) as u32
    }
    pub fn set_params_dirty(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.going_long_assume_utf8_params_dirty_col_count__spare);
        bits = (bits & !(1 << 2)) | ((value & 1) << 2);
        self.going_long_assume_utf8_params_dirty_col_count__spare = bits.to_le_bytes();
    }
    pub fn col_count(&self) -> i32 {
        ((u32::from_le_bytes(self.going_long_assume_utf8_params_dirty_col_count__spare) >> 3) & 65535) as i32
    }
    pub fn set_col_count(&mut self, value: i32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.going_long_assume_utf8_params_dirty_col_count__spare);
        bits = (bits & !(65535 << 3)) | ((value & 65535) << 3);
        self.going_long_assume_utf8_params_dirty_col_count__spare = bits.to_le_bytes();
    }
    pub fn _spare(&self) -> u32 {
        ((u32::from_le_bytes(self.going_long_assume_utf8_params_dirty_col_count__spare) >> 19) & 8191) as u32
    }
    pub fn set__spare(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.going_long_assume_utf8_params_dirty_col_count__spare);
        bits = (bits & !(8191 << 19)) | ((value & 8191) << 19);
        self.going_long_assume_utf8_params_dirty_col_count__spare = bits.to_le_bytes();
    }
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_odbc_param {
    pub len: SQLINTEGER,
    pub outbuflen: SQLINTEGER,
    pub paramtype: SQLSMALLINT,
    pub sqltype: SQLSMALLINT,
    pub ctype: SQLSMALLINT,
    pub scale: SQLSMALLINT,
    pub precision: SQLUINTEGER,
    pub outbuf: *mut ::core::ffi::c_char,
    pub is_unicode__spare: [u8; 4],
    pub c2rust_padding: [u8; 4],
}
// Hand-written bitfield accessors (round 544, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
impl pdo_odbc_param {
    pub fn is_unicode(&self) -> u32 {
        ((u32::from_le_bytes(self.is_unicode__spare) >> 0) & 1) as u32
    }
    pub fn set_is_unicode(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.is_unicode__spare);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_unicode__spare = bits.to_le_bytes();
    }
    pub fn _spare(&self) -> u32 {
        ((u32::from_le_bytes(self.is_unicode__spare) >> 1) & 2147483647) as u32
    }
    pub fn set__spare(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.is_unicode__spare);
        bits = (bits & !(2147483647 << 1)) | ((value & 2147483647) << 1);
        self.is_unicode__spare = bits.to_le_bytes();
    }
}
pub const PDO_ODBC_ATTR_ASSUME_UTF8: C2RustUnnamed_18 = 1001;
pub const PDO_ODBC_CONV_OK: pdo_odbc_conv_result = 1;
pub const PDO_ODBC_CONV_NOT_REQUIRED: pdo_odbc_conv_result = 0;
pub const PDO_ODBC_CONV_FAIL: pdo_odbc_conv_result = 2;
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
pub const PDO_ODBC_ATTR_USE_CURSOR_LIBRARY: C2RustUnnamed_18 = 1000;
pub type pdo_odbc_conv_result = ::core::ffi::c_uint;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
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
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
pub const ZSTR_MAX_OVERHEAD: size_t = (24 as size_t)
    .wrapping_add(1 as size_t)
    .wrapping_add(ZEND_MM_ALIGNMENT)
    .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK;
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_next_index_insert_ptr(
    mut ht: *mut HashTable,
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
    zv = zend_hash_next_index_insert(ht, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
pub const PDO_PARAM_FLAGS: ::core::ffi::c_uint = 0xffff0000 as ::core::ffi::c_uint;
pub const SQL_WVARCHAR: ::core::ffi::c_int = -(9 as ::core::ffi::c_int);
pub const SQL_WLONGVARCHAR: ::core::ffi::c_int = -(10 as ::core::ffi::c_int);
pub const SQL_NULL_DATA: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SQL_SUCCESS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SQL_SUCCESS_WITH_INFO: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SQL_NO_DATA: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
pub const SQL_NEED_DATA: ::core::ffi::c_int = 99 as ::core::ffi::c_int;
pub const SQL_HANDLE_STMT: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const SQL_UNKNOWN_TYPE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SQL_CHAR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SQL_INTEGER: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const SQL_VARCHAR: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const SQL_RESET_PARAMS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const SQL_FETCH_NEXT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SQL_FETCH_FIRST: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SQL_FETCH_LAST: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const SQL_FETCH_PRIOR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const SQL_FETCH_ABSOLUTE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const SQL_FETCH_RELATIVE: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const SQL_NULL_HSTMT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SQL_NULL_HANDLE: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
pub const SQL_NO_DATA_FOUND: ::core::ffi::c_int = SQL_NO_DATA;
pub const SQL_DESC_DISPLAY_SIZE: ::core::ffi::c_int = SQL_COLUMN_DISPLAY_SIZE;
pub const SQL_LONGVARCHAR: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SQL_BINARY: ::core::ffi::c_int = -(2 as ::core::ffi::c_int);
pub const SQL_VARBINARY: ::core::ffi::c_int = -(3 as ::core::ffi::c_int);
pub const SQL_LONGVARBINARY: ::core::ffi::c_int = -(4 as ::core::ffi::c_int);
pub const SQL_C_CHAR: ::core::ffi::c_int = SQL_CHAR;
pub const SQL_C_BINARY: ::core::ffi::c_int = SQL_BINARY;
pub const SQL_LEN_DATA_AT_EXEC_OFFSET: ::core::ffi::c_int = -(100 as ::core::ffi::c_int);
pub const SQL_COLUMN_DISPLAY_SIZE: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const SQL_NO_TOTAL: ::core::ffi::c_int = -(4 as ::core::ffi::c_int);
pub const SQL_PARAM_INPUT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SQL_PARAM_INPUT_OUTPUT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SQL_PARAM_OUTPUT: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const LONG_COLUMN_BUFFER_SIZE: SQLINTEGER = (ZEND_MM_PAGE_SIZE as size_t)
    .wrapping_sub(ZSTR_MAX_OVERHEAD) as SQLINTEGER;
unsafe extern "C" fn pdo_odbc_sqltype_is_unicode(
    mut S: *mut pdo_odbc_stmt,
    mut sqltype: SQLSMALLINT,
) -> ::core::ffi::c_int {
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_odbc_utf82ucs2(
    mut stmt: *mut pdo_stmt_t,
    mut is_unicode: ::core::ffi::c_int,
    mut buf: *const ::core::ffi::c_char,
    mut buflen: zend_ulong,
    mut outlen: *mut zend_ulong,
) -> ::core::ffi::c_int {
    return PDO_ODBC_CONV_NOT_REQUIRED as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_odbc_ucs22utf8(
    mut is_unicode: ::core::ffi::c_int,
    mut result: *mut zval,
) -> ::core::ffi::c_int {
    return PDO_ODBC_CONV_NOT_REQUIRED as ::core::ffi::c_int;
}
unsafe extern "C" fn free_cols(mut stmt: *mut pdo_stmt_t, mut S: *mut pdo_odbc_stmt) {
    if php_zend_type_core::ptr_is_present((*S).cols.is_null()) {
        let mut i: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        while i < (*S).col_count() {
            if !(*(*S).cols.offset(i as isize)).data.is_null() {
                _efree((*(*S).cols.offset(i as isize)).data as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
        _efree((*S).cols as *mut ::core::ffi::c_void);
        (*S).cols = ::core::ptr::null_mut::<pdo_odbc_column>();
        (*S).set_col_count(0 as ::core::ffi::c_int as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn odbc_free_out_buffer(mut el: *mut zval) {
    _efree((*el).value.ptr);
}
unsafe extern "C" fn odbc_stmt_dtor(mut stmt: *mut pdo_stmt_t) -> ::core::ffi::c_int {
    let mut S: *mut pdo_odbc_stmt = (*stmt).driver_data as *mut pdo_odbc_stmt;
    if php_zend_type_core::ptr_is_present((*S).stmt.is_null())
        && php_zend_type_core::value_is_nonzero(php_pdo_stmt_valid_db_obj_handle(stmt) as ::core::ffi::c_int)
    {
        if (*stmt).executed() != 0 {
            SQLCloseCursor((*S).stmt as SQLHSTMT);
        }
        SQLFreeHandle(SQL_HANDLE_STMT as SQLSMALLINT, (*S).stmt as SQLHANDLE);
        (*S).stmt = ::core::ptr::null_mut::<::core::ffi::c_void>();
    }
    free_cols(stmt, S);
    if php_zend_type_core::ptr_is_present((*S).convbuf.is_null()) {
        _efree((*S).convbuf as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*S).out_buffers.is_null()) {
        zend_hash_destroy((*S).out_buffers);
        if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _efree_8((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _efree_16((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _efree_24((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _efree_32((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _efree_40((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _efree_48((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _efree_56((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _efree_64((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _efree_80((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _efree_96((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _efree_112((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _efree_128((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _efree_160((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _efree_192((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _efree_224((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _efree_256((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _efree_320((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _efree_384((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _efree_448((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _efree_512((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _efree_640((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _efree_768((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _efree_896((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _efree_1024((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _efree_1280((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _efree_1536((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _efree_1792((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _efree_2048((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _efree_2560((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _efree_3072((*S).out_buffers as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _efree_large(
                    (*S).out_buffers as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            } else {
                _efree_huge(
                    (*S).out_buffers as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            }
        } else {
            _efree((*S).out_buffers as *mut ::core::ffi::c_void);
        }
    }
    _efree(S as *mut ::core::ffi::c_void);
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn odbc_bind_param(
    mut stmt: *mut pdo_stmt_t,
    mut param: *mut pdo_bound_param_data,
) -> bool {
    let mut S: *mut pdo_odbc_stmt = (*stmt).driver_data as *mut pdo_odbc_stmt;
    let mut P: *mut pdo_odbc_param = (*param).driver_data as *mut pdo_odbc_param;
    let mut rc: RETCODE = 0;
    if php_zend_type_core::ptr_is_absent(P.is_null()) {
        return true_0 != 0;
    }
    rc = SQLBindParameter(
        (*S).stmt as SQLHSTMT,
        ((*param).paramno as SQLUSMALLINT as ::core::ffi::c_int
            + 1 as ::core::ffi::c_int) as SQLUSMALLINT,
        (*P).paramtype,
        (*P).ctype,
        (*P).sqltype,
        (*P).precision,
        (*P).scale,
        if (*P).paramtype as ::core::ffi::c_int == SQL_PARAM_INPUT {
            param as SQLPOINTER
        } else {
            (*P).outbuf as SQLPOINTER
        },
        if php_zend_type_core::ptr_is_present((*P).outbuf.is_null()) { (*P).outbuflen } else { 0 as SQLINTEGER },
        &raw mut (*P).len,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_SUCCESS
        || rc as ::core::ffi::c_int == SQL_SUCCESS_WITH_INFO
    {
        return true_0 != 0;
    }
    pdo_odbc_error(
        (*stmt).dbh,
        stmt,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        b"SQLBindParameter\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_stmt.c\0" as *const u8
            as *const ::core::ffi::c_char,
        194 as ::core::ffi::c_int,
    );
    return false_0 != 0;
}
unsafe extern "C" fn odbc_stmt_execute(mut stmt: *mut pdo_stmt_t) -> ::core::ffi::c_int {
    let mut rc: RETCODE = 0;
    let mut rc1: RETCODE = 0;
    let mut S: *mut pdo_odbc_stmt = (*stmt).driver_data as *mut pdo_odbc_stmt;
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut row_count: SQLINTEGER = -(1 as ::core::ffi::c_int) as SQLINTEGER;
    if (*stmt).executed() != 0 {
        SQLCloseCursor((*S).stmt as SQLHSTMT);
    }
    if (*S).params_dirty() != 0 {
        rc = SQLFreeStmt((*S).stmt as SQLHSTMT, SQL_RESET_PARAMS as SQLUSMALLINT)
            as RETCODE;
        if rc as ::core::ffi::c_int != SQL_SUCCESS
            && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
        {
            pdo_odbc_error(
                (*stmt).dbh,
                stmt,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                b"SQLFreeStmt: SQL_RESET_PARAMS\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_stmt.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                212 as ::core::ffi::c_int,
            );
            return 0 as ::core::ffi::c_int;
        }
        if php_zend_type_core::ptr_is_present((*stmt).bound_params.is_null()) {
            let mut param: *mut pdo_bound_param_data = ::core::ptr::null_mut::<
                pdo_bound_param_data,
            >();
            let mut __ht: *const HashTable = (*stmt).bound_params;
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
                    param = (*_z).value.ptr as *mut pdo_bound_param_data;
                    if !odbc_bind_param(stmt, param) {
                        return 0 as ::core::ffi::c_int;
                    }
                }
                _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                    as *mut zval;
                _count = _count.wrapping_sub(1);
            }
        }
        (*S).set_params_dirty(false_0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    }
    rc = SQLExecute((*S).stmt as SQLHSTMT) as RETCODE;
    while rc as ::core::ffi::c_int == SQL_NEED_DATA {
        let mut param_0: *mut pdo_bound_param_data = ::core::ptr::null_mut::<
            pdo_bound_param_data,
        >();
        rc = SQLParamData((*S).stmt as SQLHSTMT, &raw mut param_0 as *mut SQLPOINTER)
            as RETCODE;
        if !(rc as ::core::ffi::c_int == SQL_NEED_DATA) {
            continue;
        }
        let mut stm: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
        let mut len: ::core::ffi::c_int = 0;
        let mut P: *mut pdo_odbc_param = ::core::ptr::null_mut::<pdo_odbc_param>();
        let mut parameter: *mut zval = ::core::ptr::null_mut::<zval>();
        P = (*param_0).driver_data as *mut pdo_odbc_param;
        if zval_get_type(&raw mut (*param_0).parameter) as ::core::ffi::c_int
            == IS_REFERENCE
        {
            parameter = &raw mut (*(*param_0).parameter.value.ref_0).val as *mut zval;
        } else {
            parameter = &raw mut (*param_0).parameter;
        }
        if zval_get_type(parameter) as ::core::ffi::c_int != IS_RESOURCE {
            let mut ulen: zend_ulong = 0;
            if zval_get_type(parameter) as ::core::ffi::c_int != IS_STRING {
                _convert_to_string(parameter as *mut zval);
            }
            match pdo_odbc_utf82ucs2(
                stmt,
                (*P).is_unicode() as ::core::ffi::c_int,
                &raw mut (*(*parameter).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*parameter).value.str_0).len as zend_ulong,
                &raw mut ulen,
            ) {
                0 => {
                    rc1 = SQLPutData(
                        (*S).stmt as SQLHSTMT,
                        &raw mut (*(*parameter).value.str_0).val
                            as *mut ::core::ffi::c_char as SQLPOINTER,
                        (*(*parameter).value.str_0).len as SQLINTEGER,
                    ) as RETCODE;
                    if rc1 as ::core::ffi::c_int != SQL_SUCCESS
                        && rc1 as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
                    {
                        rc = rc1;
                    }
                }
                1 => {
                    rc1 = SQLPutData(
                        (*S).stmt as SQLHSTMT,
                        (*S).convbuf as SQLPOINTER,
                        ulen as SQLINTEGER,
                    ) as RETCODE;
                    if rc1 as ::core::ffi::c_int != SQL_SUCCESS
                        && rc1 as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
                    {
                        rc = rc1;
                    }
                }
                2 => {
                    pdo_odbc_error(
                        (*stmt).dbh,
                        stmt,
                        ::core::ptr::null_mut::<::core::ffi::c_void>(),
                        b"error converting input string\0" as *const u8
                            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                        b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_stmt.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        268 as ::core::ffi::c_int,
                    );
                    SQLCloseCursor((*S).stmt as SQLHSTMT);
                    if php_zend_type_core::ptr_is_present(buf.is_null()) {
                        _efree(buf as *mut ::core::ffi::c_void);
                    }
                    return 0 as ::core::ffi::c_int;
                }
                _ => {}
            }
        } else {
            stm = zend_fetch_resource2_ex(
                parameter,
                b"stream\0" as *const u8 as *const ::core::ffi::c_char,
                php_file_le_stream(),
                php_file_le_pstream(),
            ) as *mut php_stream;
            if php_zend_type_core::ptr_is_absent(stm.is_null()) {
                pdo_odbc_error(
                    (*stmt).dbh,
                    stmt,
                    ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    b"input LOB is no longer a stream\0" as *const u8
                        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_stmt.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    284 as ::core::ffi::c_int,
                );
                SQLCloseCursor((*S).stmt as SQLHSTMT);
                if php_zend_type_core::ptr_is_present(buf.is_null()) {
                    _efree(buf as *mut ::core::ffi::c_void);
                }
                return 0 as ::core::ffi::c_int;
            }
            if php_zend_type_core::ptr_is_absent(buf.is_null()) {
                buf = (if 0 != 0 {
                    if 8192 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
                        _emalloc_8()
                    } else if 8192 as ::core::ffi::c_int <= 16 as ::core::ffi::c_int {
                        _emalloc_16()
                    } else if 8192 as ::core::ffi::c_int <= 24 as ::core::ffi::c_int {
                        _emalloc_24()
                    } else if 8192 as ::core::ffi::c_int <= 32 as ::core::ffi::c_int {
                        _emalloc_32()
                    } else if 8192 as ::core::ffi::c_int <= 40 as ::core::ffi::c_int {
                        _emalloc_40()
                    } else if 8192 as ::core::ffi::c_int <= 48 as ::core::ffi::c_int {
                        _emalloc_48()
                    } else if 8192 as ::core::ffi::c_int <= 56 as ::core::ffi::c_int {
                        _emalloc_56()
                    } else if 8192 as ::core::ffi::c_int <= 64 as ::core::ffi::c_int {
                        _emalloc_64()
                    } else if 8192 as ::core::ffi::c_int <= 80 as ::core::ffi::c_int {
                        _emalloc_80()
                    } else if 8192 as ::core::ffi::c_int <= 96 as ::core::ffi::c_int {
                        _emalloc_96()
                    } else if 8192 as ::core::ffi::c_int <= 112 as ::core::ffi::c_int {
                        _emalloc_112()
                    } else if 8192 as ::core::ffi::c_int <= 128 as ::core::ffi::c_int {
                        _emalloc_128()
                    } else if 8192 as ::core::ffi::c_int <= 160 as ::core::ffi::c_int {
                        _emalloc_160()
                    } else if 8192 as ::core::ffi::c_int <= 192 as ::core::ffi::c_int {
                        _emalloc_192()
                    } else if 8192 as ::core::ffi::c_int <= 224 as ::core::ffi::c_int {
                        _emalloc_224()
                    } else if 8192 as ::core::ffi::c_int <= 256 as ::core::ffi::c_int {
                        _emalloc_256()
                    } else if 8192 as ::core::ffi::c_int <= 320 as ::core::ffi::c_int {
                        _emalloc_320()
                    } else if 8192 as ::core::ffi::c_int <= 384 as ::core::ffi::c_int {
                        _emalloc_384()
                    } else if 8192 as ::core::ffi::c_int <= 448 as ::core::ffi::c_int {
                        _emalloc_448()
                    } else if 8192 as ::core::ffi::c_int <= 512 as ::core::ffi::c_int {
                        _emalloc_512()
                    } else if 8192 as ::core::ffi::c_int <= 640 as ::core::ffi::c_int {
                        _emalloc_640()
                    } else if 8192 as ::core::ffi::c_int <= 768 as ::core::ffi::c_int {
                        _emalloc_768()
                    } else if 8192 as ::core::ffi::c_int <= 896 as ::core::ffi::c_int {
                        _emalloc_896()
                    } else if 8192 as ::core::ffi::c_int <= 1024 as ::core::ffi::c_int {
                        _emalloc_1024()
                    } else if 8192 as ::core::ffi::c_int <= 1280 as ::core::ffi::c_int {
                        _emalloc_1280()
                    } else if 8192 as ::core::ffi::c_int <= 1536 as ::core::ffi::c_int {
                        _emalloc_1536()
                    } else if 8192 as ::core::ffi::c_int <= 1792 as ::core::ffi::c_int {
                        _emalloc_1792()
                    } else if 8192 as ::core::ffi::c_int <= 2048 as ::core::ffi::c_int {
                        _emalloc_2048()
                    } else if 8192 as ::core::ffi::c_int <= 2560 as ::core::ffi::c_int {
                        _emalloc_2560()
                    } else if 8192 as ::core::ffi::c_int <= 3072 as ::core::ffi::c_int {
                        _emalloc_3072()
                    } else if 8192 as size_t <= ZEND_MM_MAX_LARGE_SIZE {
                        _emalloc_large(8192 as size_t)
                    } else {
                        _emalloc_huge(8192 as size_t)
                    }
                } else {
                    _emalloc(8192 as size_t)
                }) as *mut ::core::ffi::c_char;
            }
            loop {
                len = _php_stream_read(stm, buf, 8192 as size_t) as ::core::ffi::c_int;
                if len == 0 as ::core::ffi::c_int {
                    break;
                }
                rc1 = SQLPutData(
                    (*S).stmt as SQLHSTMT,
                    buf as SQLPOINTER,
                    len as SQLINTEGER,
                ) as RETCODE;
                if rc1 as ::core::ffi::c_int != SQL_SUCCESS
                    && rc1 as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
                {
                    rc = rc1;
                }
            }
        }
    }
    if php_zend_type_core::ptr_is_present(buf.is_null()) {
        _efree(buf as *mut ::core::ffi::c_void);
    }
    match rc as ::core::ffi::c_int {
        SQL_SUCCESS => {}
        SQL_NO_DATA_FOUND | SQL_SUCCESS_WITH_INFO => {
            pdo_odbc_error(
                (*stmt).dbh,
                stmt,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                b"SQLExecute\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_stmt.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                319 as ::core::ffi::c_int,
            );
        }
        _ => {
            pdo_odbc_error(
                (*stmt).dbh,
                stmt,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                b"SQLExecute\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_stmt.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                323 as ::core::ffi::c_int,
            );
            return 0 as ::core::ffi::c_int;
        }
    }
    SQLRowCount((*S).stmt as SQLHSTMT, &raw mut row_count);
    (*stmt).row_count = row_count as zend_long;
    if php_zend_type_core::ptr_is_absent((*S).cols.is_null()) {
        let mut colcount: SQLSMALLINT = 0;
        SQLNumResultCols((*S).stmt as SQLHSTMT, &raw mut colcount);
        (*S).set_col_count(colcount as ::core::ffi::c_int as ::core::ffi::c_int);
        (*stmt).column_count = (*S).col_count() as int32_t;
        (*S).cols = _ecalloc(
            colcount as size_t,
            ::core::mem::size_of::<pdo_odbc_column>() as size_t,
        ) as *mut pdo_odbc_column;
        (*S).set_going_long(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn odbc_stmt_param_hook(
    mut stmt: *mut pdo_stmt_t,
    mut param: *mut pdo_bound_param_data,
    mut event_type: pdo_param_event,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_odbc_stmt = (*stmt).driver_data as *mut pdo_odbc_stmt;
    let mut rc: RETCODE = 0;
    let mut sqltype: SQLSMALLINT = 0 as SQLSMALLINT;
    let mut ctype: SQLSMALLINT = 0 as SQLSMALLINT;
    let mut scale: SQLSMALLINT = 0 as SQLSMALLINT;
    let mut nullable: SQLSMALLINT = 0 as SQLSMALLINT;
    let mut precision: SQLUINTEGER = 0 as SQLUINTEGER;
    let mut P: *mut pdo_odbc_param = ::core::ptr::null_mut::<pdo_odbc_param>();
    let mut parameter: *mut zval = ::core::ptr::null_mut::<zval>();
    if php_zend_type_core::value_is_nonzero((*param).is_param) {
        match event_type as ::core::ffi::c_uint {
            1 => {
                P = (*param).driver_data as *mut pdo_odbc_param;
                if php_zend_type_core::ptr_is_present(P.is_null()) {
                    _efree(P as *mut ::core::ffi::c_void);
                }
                (*S)
                    .set_params_dirty(
                        true_0 as ::core::ffi::c_uint as ::core::ffi::c_uint,
                    );
            }
            0 => {
                match (*param).param_type as ::core::ffi::c_uint & !PDO_PARAM_FLAGS {
                    4 => return 0 as ::core::ffi::c_int,
                    3 | _ => {}
                }
                rc = SQLDescribeParam(
                    (*S).stmt as SQLHSTMT,
                    ((*param).paramno as SQLUSMALLINT as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int) as SQLUSMALLINT,
                    &raw mut sqltype,
                    &raw mut precision,
                    &raw mut scale,
                    &raw mut nullable,
                ) as RETCODE;
                if rc as ::core::ffi::c_int != SQL_SUCCESS
                    && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
                    || sqltype as ::core::ffi::c_int == SQL_UNKNOWN_TYPE
                {
                    match (*param).param_type as ::core::ffi::c_uint & !PDO_PARAM_FLAGS {
                        1 => {
                            sqltype = SQL_INTEGER as SQLSMALLINT;
                        }
                        3 => {
                            sqltype = SQL_LONGVARBINARY as SQLSMALLINT;
                        }
                        _ => {
                            sqltype = SQL_LONGVARCHAR as SQLSMALLINT;
                        }
                    }
                    precision = 4000 as SQLUINTEGER;
                    scale = 5 as SQLSMALLINT;
                    nullable = 1 as SQLSMALLINT;
                    if php_zend_type_core::value_is_positive((*param).max_value_len) {
                        precision = (*param).max_value_len as SQLUINTEGER;
                    }
                }
                if sqltype as ::core::ffi::c_int == SQL_BINARY
                    || sqltype as ::core::ffi::c_int == SQL_VARBINARY
                    || sqltype as ::core::ffi::c_int == SQL_LONGVARBINARY
                {
                    ctype = SQL_C_BINARY as SQLSMALLINT;
                } else {
                    ctype = SQL_C_CHAR as SQLSMALLINT;
                }
                P = (if 0 != 0 {
                    if ::core::mem::size_of::<pdo_odbc_param>() as usize <= 8 as usize {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= 3072 as usize
                    {
                        _emalloc_3072()
                    } else if ::core::mem::size_of::<pdo_odbc_param>() as usize
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(
                            ::core::mem::size_of::<pdo_odbc_param>() as size_t,
                        )
                    } else {
                        _emalloc_huge(::core::mem::size_of::<pdo_odbc_param>() as size_t)
                    }
                } else {
                    _emalloc(::core::mem::size_of::<pdo_odbc_param>() as size_t)
                }) as *mut pdo_odbc_param;
                (*param).driver_data = P as *mut ::core::ffi::c_void;
                (*P).len = 0 as SQLINTEGER;
                (*P).outbuflen = 0 as SQLINTEGER;
                (*P).outbuf = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*P)
                    .set_is_unicode(
                        pdo_odbc_sqltype_is_unicode(S, sqltype) as ::core::ffi::c_uint
                            as ::core::ffi::c_uint,
                    );
                if (*P).is_unicode() != 0 {
                    ctype = SQL_C_BINARY as SQLSMALLINT;
                }
                if (*param).param_type as ::core::ffi::c_uint & PDO_PARAM_INPUT_OUTPUT as ::core::ffi::c_uint
                    == PDO_PARAM_INPUT_OUTPUT as ::core::ffi::c_uint
                {
                    (*P).paramtype = SQL_PARAM_INPUT_OUTPUT as SQLSMALLINT;
                } else if php_zend_type_core::value_is_nonpositive((*param).max_value_len) {
                    (*P).paramtype = SQL_PARAM_INPUT as SQLSMALLINT;
                } else {
                    (*P).paramtype = SQL_PARAM_OUTPUT as SQLSMALLINT;
                }
                if (*P).paramtype as ::core::ffi::c_int != SQL_PARAM_INPUT {
                    if (*param).param_type as ::core::ffi::c_uint & !PDO_PARAM_FLAGS
                        != PDO_PARAM_NULL as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        (*P).len = (if php_zend_type_core::value_is_positive((*param).max_value_len) {
                            (*param).max_value_len as SQLUINTEGER
                        } else {
                            precision
                        }) as SQLINTEGER;
                        if (*P).is_unicode() != 0 {
                            (*P).len *= 2 as SQLINTEGER;
                        }
                        (*P).outbuf = (if 0 != 0 {
                            if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 8 as SQLINTEGER
                            {
                                _emalloc_8()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 16 as SQLINTEGER
                            {
                                _emalloc_16()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 24 as SQLINTEGER
                            {
                                _emalloc_24()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 32 as SQLINTEGER
                            {
                                _emalloc_32()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 40 as SQLINTEGER
                            {
                                _emalloc_40()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 48 as SQLINTEGER
                            {
                                _emalloc_48()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 56 as SQLINTEGER
                            {
                                _emalloc_56()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 64 as SQLINTEGER
                            {
                                _emalloc_64()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 80 as SQLINTEGER
                            {
                                _emalloc_80()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 96 as SQLINTEGER
                            {
                                _emalloc_96()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 112 as SQLINTEGER
                            {
                                _emalloc_112()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 128 as SQLINTEGER
                            {
                                _emalloc_128()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 160 as SQLINTEGER
                            {
                                _emalloc_160()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 192 as SQLINTEGER
                            {
                                _emalloc_192()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 224 as SQLINTEGER
                            {
                                _emalloc_224()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 256 as SQLINTEGER
                            {
                                _emalloc_256()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 320 as SQLINTEGER
                            {
                                _emalloc_320()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 384 as SQLINTEGER
                            {
                                _emalloc_384()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 448 as SQLINTEGER
                            {
                                _emalloc_448()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 512 as SQLINTEGER
                            {
                                _emalloc_512()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 640 as SQLINTEGER
                            {
                                _emalloc_640()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 768 as SQLINTEGER
                            {
                                _emalloc_768()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 896 as SQLINTEGER
                            {
                                _emalloc_896()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 1024 as SQLINTEGER
                            {
                                _emalloc_1024()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 1280 as SQLINTEGER
                            {
                                _emalloc_1280()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 1536 as SQLINTEGER
                            {
                                _emalloc_1536()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 1792 as SQLINTEGER
                            {
                                _emalloc_1792()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 2048 as SQLINTEGER
                            {
                                _emalloc_2048()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 2560 as SQLINTEGER
                            {
                                _emalloc_2560()
                            } else if (*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER <= 3072 as SQLINTEGER
                            {
                                _emalloc_3072()
                            } else if ((*P).len
                                + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                    2 as ::core::ffi::c_int
                                } else {
                                    1 as ::core::ffi::c_int
                                }) as SQLINTEGER) as size_t <= ZEND_MM_MAX_LARGE_SIZE
                            {
                                _emalloc_large(
                                    ((*P).len
                                        + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                            2 as ::core::ffi::c_int
                                        } else {
                                            1 as ::core::ffi::c_int
                                        }) as SQLINTEGER) as size_t,
                                )
                            } else {
                                _emalloc_huge(
                                    ((*P).len
                                        + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                            2 as ::core::ffi::c_int
                                        } else {
                                            1 as ::core::ffi::c_int
                                        }) as SQLINTEGER) as size_t,
                                )
                            }
                        } else {
                            _emalloc(
                                ((*P).len
                                    + (if php_zend_type_core::value_is_nonzero((*P).is_unicode() as ::core::ffi::c_int) {
                                        2 as ::core::ffi::c_int
                                    } else {
                                        1 as ::core::ffi::c_int
                                    }) as SQLINTEGER) as size_t,
                            )
                        }) as *mut ::core::ffi::c_char;
                        (*P).outbuflen = (*P).len;
                        if php_zend_type_core::ptr_is_absent((*S).out_buffers.is_null()) {
                            (*S).out_buffers = (if 0 != 0 {
                                if ::core::mem::size_of::<HashTable>() as usize
                                    <= 8 as usize
                                {
                                    _emalloc_8()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 16 as usize
                                {
                                    _emalloc_16()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 24 as usize
                                {
                                    _emalloc_24()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 32 as usize
                                {
                                    _emalloc_32()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 40 as usize
                                {
                                    _emalloc_40()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 48 as usize
                                {
                                    _emalloc_48()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 56 as usize
                                {
                                    _emalloc_56()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 64 as usize
                                {
                                    _emalloc_64()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 80 as usize
                                {
                                    _emalloc_80()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 96 as usize
                                {
                                    _emalloc_96()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 112 as usize
                                {
                                    _emalloc_112()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 128 as usize
                                {
                                    _emalloc_128()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 160 as usize
                                {
                                    _emalloc_160()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 192 as usize
                                {
                                    _emalloc_192()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 224 as usize
                                {
                                    _emalloc_224()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 256 as usize
                                {
                                    _emalloc_256()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 320 as usize
                                {
                                    _emalloc_320()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 384 as usize
                                {
                                    _emalloc_384()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 448 as usize
                                {
                                    _emalloc_448()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 512 as usize
                                {
                                    _emalloc_512()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 640 as usize
                                {
                                    _emalloc_640()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 768 as usize
                                {
                                    _emalloc_768()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 896 as usize
                                {
                                    _emalloc_896()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 1024 as usize
                                {
                                    _emalloc_1024()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 1280 as usize
                                {
                                    _emalloc_1280()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 1536 as usize
                                {
                                    _emalloc_1536()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 1792 as usize
                                {
                                    _emalloc_1792()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 2048 as usize
                                {
                                    _emalloc_2048()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 2560 as usize
                                {
                                    _emalloc_2560()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 3072 as usize
                                {
                                    _emalloc_3072()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= ZEND_MM_MAX_LARGE_SIZE
                                {
                                    _emalloc_large(
                                        ::core::mem::size_of::<HashTable>() as size_t,
                                    )
                                } else {
                                    _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
                                }
                            } else {
                                _emalloc(::core::mem::size_of::<HashTable>() as size_t)
                            }) as *mut HashTable;
                            _zend_hash_init(
                                (*S).out_buffers,
                                8 as uint32_t,
                                Some(
                                    odbc_free_out_buffer
                                        as unsafe extern "C" fn(*mut zval) -> (),
                                ),
                                0 as ::core::ffi::c_int != 0,
                            );
                        }
                        zend_hash_next_index_insert_ptr(
                            (*S).out_buffers,
                            (*P).outbuf as *mut ::core::ffi::c_void,
                        );
                    }
                }
                if (*param).param_type as ::core::ffi::c_uint & !PDO_PARAM_FLAGS
                    == PDO_PARAM_LOB as ::core::ffi::c_int as ::core::ffi::c_uint
                    && (*P).paramtype as ::core::ffi::c_int != SQL_PARAM_INPUT
                {
                    pdo_odbc_error(
                        (*stmt).dbh,
                        stmt,
                        ::core::ptr::null_mut::<::core::ffi::c_void>(),
                        b"Can't bind a lob for output\0" as *const u8
                            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                        b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_stmt.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        457 as ::core::ffi::c_int,
                    );
                    return 0 as ::core::ffi::c_int;
                }
                (*P).sqltype = sqltype;
                (*P).ctype = ctype;
                (*P).precision = precision;
                (*P).scale = scale;
                (*S)
                    .set_params_dirty(
                        true_0 as ::core::ffi::c_uint as ::core::ffi::c_uint,
                    );
                return 1 as ::core::ffi::c_int;
            }
            2 => {
                P = (*param).driver_data as *mut pdo_odbc_param;
                if !(zval_get_type(&raw mut (*param).parameter) as ::core::ffi::c_int
                    == IS_REFERENCE)
                {
                    parameter = &raw mut (*param).parameter;
                } else {
                    parameter = &raw mut (*(*param).parameter.value.ref_0).val
                        as *mut zval;
                }
                if (*param).param_type as ::core::ffi::c_uint & !PDO_PARAM_FLAGS
                    == PDO_PARAM_LOB as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    if zval_get_type(parameter) as ::core::ffi::c_int == IS_RESOURCE {
                        let mut stm: *mut php_stream = ::core::ptr::null_mut::<
                            php_stream,
                        >();
                        let mut sb: php_stream_statbuf = _php_stream_statbuf {
                            sb: stat {
                                st_dev: 0,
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
                            },
                        };
                        stm = zend_fetch_resource2_ex(
                            parameter,
                            b"stream\0" as *const u8 as *const ::core::ffi::c_char,
                            php_file_le_stream(),
                            php_file_le_pstream(),
                        ) as *mut php_stream;
                        if php_zend_type_core::ptr_is_absent(stm.is_null()) {
                            return 0 as ::core::ffi::c_int;
                        }
                        if 0 as ::core::ffi::c_int == _php_stream_stat(stm, &raw mut sb)
                        {
                            if php_zend_type_core::ptr_is_present((*P).outbuf.is_null()) {
                                let mut len: ::core::ffi::c_int = 0;
                                let mut amount: ::core::ffi::c_int = 0;
                                let mut ptr: *mut ::core::ffi::c_char = (*P).outbuf;
                                let mut end: *mut ::core::ffi::c_char = (*P)
                                    .outbuf
                                    .offset((*P).len as isize);
                                (*P).len = 0 as SQLINTEGER;
                                loop {
                                    amount = end.offset_from(ptr) as ::core::ffi::c_long
                                        as ::core::ffi::c_int;
                                    if amount == 0 as ::core::ffi::c_int {
                                        break;
                                    }
                                    if amount > 8192 as ::core::ffi::c_int {
                                        amount = 8192 as ::core::ffi::c_int;
                                    }
                                    len = _php_stream_read(stm, ptr, amount as size_t)
                                        as ::core::ffi::c_int;
                                    if len == 0 as ::core::ffi::c_int {
                                        break;
                                    }
                                    ptr = ptr.offset(len as isize);
                                    (*P).len += len as SQLINTEGER;
                                }
                            } else {
                                (*P).len = (-sb.sb.st_size
                                    + SQL_LEN_DATA_AT_EXEC_OFFSET as __off_t) as SQLINTEGER;
                            }
                        } else if php_zend_type_core::ptr_is_present((*P).outbuf.is_null()) {
                            (*P).len = 0 as SQLINTEGER;
                        } else {
                            (*P).len = (-(0 as ::core::ffi::c_int)
                                + SQL_LEN_DATA_AT_EXEC_OFFSET) as SQLINTEGER;
                        }
                    } else {
                        if zval_get_type(parameter) as ::core::ffi::c_int != IS_STRING {
                            _convert_to_string(parameter as *mut zval);
                        }
                        if php_zend_type_core::ptr_is_present((*P).outbuf.is_null()) {
                            (*P).len = (*(*parameter).value.str_0).len as SQLINTEGER;
                            memcpy(
                                (*P).outbuf as *mut ::core::ffi::c_void,
                                &raw mut (*(*parameter).value.str_0).val
                                    as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                                (*P).len as size_t,
                            );
                        } else {
                            (*P).len = (*(*parameter).value.str_0)
                                .len
                                .wrapping_neg()
                                .wrapping_add(SQL_LEN_DATA_AT_EXEC_OFFSET as size_t)
                                as SQLINTEGER;
                        }
                    }
                } else if zval_get_type(parameter) as ::core::ffi::c_int == IS_NULL
                    || (*param).param_type as ::core::ffi::c_uint & !PDO_PARAM_FLAGS
                        == PDO_PARAM_NULL as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    (*P).len = SQL_NULL_DATA as SQLINTEGER;
                } else {
                    if zval_get_type(parameter) as ::core::ffi::c_int != IS_STRING {
                        _convert_to_string(parameter as *mut zval);
                    }
                    if php_zend_type_core::ptr_is_present((*P).outbuf.is_null()) {
                        let mut ulen: zend_ulong = 0;
                        match pdo_odbc_utf82ucs2(
                            stmt,
                            (*P).is_unicode() as ::core::ffi::c_int,
                            &raw mut (*(*parameter).value.str_0).val
                                as *mut ::core::ffi::c_char,
                            (*(*parameter).value.str_0).len as zend_ulong,
                            &raw mut ulen,
                        ) {
                            2 | 0 => {
                                (*P).len = (*(*parameter).value.str_0).len as SQLINTEGER;
                                if (*P).len > (*P).outbuflen {
                                    (*P).len = (*P).outbuflen;
                                }
                                memcpy(
                                    (*P).outbuf as *mut ::core::ffi::c_void,
                                    &raw mut (*(*parameter).value.str_0).val
                                        as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                                    (*P).len as size_t,
                                );
                            }
                            1 => {
                                (*P).len = ulen as SQLINTEGER;
                                if (*P).len > (*P).outbuflen {
                                    (*P).len = (*P).outbuflen;
                                }
                                memcpy(
                                    (*P).outbuf as *mut ::core::ffi::c_void,
                                    (*S).convbuf as *const ::core::ffi::c_void,
                                    (*P).len as size_t,
                                );
                            }
                            _ => {}
                        }
                    } else {
                        let mut ulen_0: zend_ulong = 0;
                        if pdo_odbc_utf82ucs2(
                            stmt,
                            (*P).is_unicode() as ::core::ffi::c_int,
                            &raw mut (*(*parameter).value.str_0).val
                                as *mut ::core::ffi::c_char,
                            (*(*parameter).value.str_0).len as zend_ulong,
                            &raw mut ulen_0,
                        ) == PDO_ODBC_CONV_OK as ::core::ffi::c_int
                        {
                            (*P).len = ulen_0
                                .wrapping_neg()
                                .wrapping_add(SQL_LEN_DATA_AT_EXEC_OFFSET as zend_ulong)
                                as SQLINTEGER;
                        } else {
                            (*P).len = (*(*parameter).value.str_0)
                                .len
                                .wrapping_neg()
                                .wrapping_add(SQL_LEN_DATA_AT_EXEC_OFFSET as size_t)
                                as SQLINTEGER;
                        }
                    }
                }
                return 1 as ::core::ffi::c_int;
            }
            3 => {
                P = (*param).driver_data as *mut pdo_odbc_param;
                if php_zend_type_core::ptr_is_present((*P).outbuf.is_null()) {
                    if zval_get_type(&raw mut (*param).parameter) as ::core::ffi::c_int
                        == IS_REFERENCE
                    {
                        parameter = &raw mut (*(*param).parameter.value.ref_0).val
                            as *mut zval;
                    } else {
                        parameter = &raw mut (*param).parameter;
                    }
                    zval_ptr_dtor(parameter as *mut zval);
                    if php_zend_type_core::value_is_nonnegative((*P).len) {
                        if (*P).len > (*P).outbuflen {
                            (*P).len = (*P).outbuflen;
                        }
                        let mut __z: *mut zval = parameter;
                        let mut __s: *mut zend_string = zend_string_init(
                            (*P).outbuf,
                            (*P).len as size_t,
                            0 as ::core::ffi::c_int != 0,
                        ) as *mut zend_string;
                        (*__z).value.str_0 = __s as *mut zend_string;
                        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                        match pdo_odbc_ucs22utf8(
                            (*P).is_unicode() as ::core::ffi::c_int,
                            parameter,
                        ) {
                            2 | 0 | 1 | _ => {}
                        }
                    } else {
                        (*parameter).u1.type_info = IS_NULL as uint32_t;
                    }
                }
                return 1 as ::core::ffi::c_int;
            }
            4 | 5 | 6 | _ => {}
        }
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn odbc_stmt_fetch(
    mut stmt: *mut pdo_stmt_t,
    mut ori: pdo_fetch_orientation,
    mut offset: zend_long,
) -> ::core::ffi::c_int {
    let mut rc: RETCODE = 0;
    let mut odbcori: SQLSMALLINT = 0;
    let mut S: *mut pdo_odbc_stmt = (*stmt).driver_data as *mut pdo_odbc_stmt;
    match ori as ::core::ffi::c_uint {
        0 => {
            odbcori = SQL_FETCH_NEXT as SQLSMALLINT;
        }
        1 => {
            odbcori = SQL_FETCH_PRIOR as SQLSMALLINT;
        }
        2 => {
            odbcori = SQL_FETCH_FIRST as SQLSMALLINT;
        }
        3 => {
            odbcori = SQL_FETCH_LAST as SQLSMALLINT;
        }
        4 => {
            odbcori = SQL_FETCH_ABSOLUTE as SQLSMALLINT;
        }
        5 => {
            odbcori = SQL_FETCH_RELATIVE as SQLSMALLINT;
        }
        _ => {
            strcpy(
                &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
                b"HY106\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return 0 as ::core::ffi::c_int;
        }
    }
    rc = SQLFetchScroll((*S).stmt as SQLHSTMT, odbcori, offset as SQLINTEGER) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_SUCCESS {
        return 1 as ::core::ffi::c_int;
    }
    if rc as ::core::ffi::c_int == SQL_SUCCESS_WITH_INFO {
        pdo_odbc_error(
            (*stmt).dbh,
            stmt,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLFetchScroll\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_stmt.c\0" as *const u8
                as *const ::core::ffi::c_char,
            627 as ::core::ffi::c_int,
        );
        return 1 as ::core::ffi::c_int;
    }
    if rc as ::core::ffi::c_int == SQL_NO_DATA {
        return 0 as ::core::ffi::c_int;
    }
    pdo_odbc_error(
        (*stmt).dbh,
        stmt,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        b"SQLFetchScroll\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_stmt.c\0" as *const u8
            as *const ::core::ffi::c_char,
        636 as ::core::ffi::c_int,
    );
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn odbc_stmt_describe(
    mut stmt: *mut pdo_stmt_t,
    mut colno: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_odbc_stmt = (*stmt).driver_data as *mut pdo_odbc_stmt;
    let mut col: *mut pdo_column_data = (*stmt).columns.offset(colno as isize)
        as *mut pdo_column_data;
    let mut rc: RETCODE = 0;
    let mut colnamelen: SQLSMALLINT = 0;
    let mut colsize: SQLUINTEGER = 0;
    let mut displaysize: SQLINTEGER = 0 as SQLINTEGER;
    rc = SQLDescribeCol(
        (*S).stmt as SQLHSTMT,
        (colno + 1 as ::core::ffi::c_int) as SQLUSMALLINT,
        &raw mut (*(*S).cols.offset(colno as isize)).colname as *mut ::core::ffi::c_char
            as *mut SQLCHAR,
        (::core::mem::size_of::<[::core::ffi::c_char; 128]>() as usize)
            .wrapping_sub(1 as usize) as SQLSMALLINT,
        &raw mut colnamelen,
        &raw mut (*(*S).cols.offset(colno as isize)).coltype,
        &raw mut colsize,
        ::core::ptr::null_mut::<SQLSMALLINT>(),
        ::core::ptr::null_mut::<SQLSMALLINT>(),
    ) as RETCODE;
    if 0 as SQLUINTEGER == colsize
        && ((*(*S).cols.offset(colno as isize)).coltype as ::core::ffi::c_int
            == SQL_VARCHAR
            || (*(*S).cols.offset(colno as isize)).coltype as ::core::ffi::c_int
                == SQL_LONGVARCHAR
            || (*(*S).cols.offset(colno as isize)).coltype as ::core::ffi::c_int
                == SQL_WVARCHAR
            || (*(*S).cols.offset(colno as isize)).coltype as ::core::ffi::c_int
                == SQL_WLONGVARCHAR
            || (*(*S).cols.offset(colno as isize)).coltype as ::core::ffi::c_int
                == SQL_VARBINARY
            || (*(*S).cols.offset(colno as isize)).coltype as ::core::ffi::c_int
                == SQL_LONGVARBINARY)
    {
        (*S).set_going_long(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    }
    if rc as ::core::ffi::c_int != SQL_SUCCESS {
        pdo_odbc_error(
            (*stmt).dbh,
            stmt,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLDescribeCol\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_stmt.c\0" as *const u8
                as *const ::core::ffi::c_char,
            673 as ::core::ffi::c_int,
        );
        if rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO {
            return 0 as ::core::ffi::c_int;
        }
    }
    rc = SQLColAttribute(
        (*S).stmt as SQLHSTMT,
        (colno + 1 as ::core::ffi::c_int) as SQLUSMALLINT,
        SQL_DESC_DISPLAY_SIZE as SQLUSMALLINT,
        NULL_0,
        0 as SQLSMALLINT,
        ::core::ptr::null_mut::<SQLSMALLINT>(),
        &raw mut displaysize,
    ) as RETCODE;
    if rc as ::core::ffi::c_int != SQL_SUCCESS {
        pdo_odbc_error(
            (*stmt).dbh,
            stmt,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLColAttribute\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_stmt.c\0" as *const u8
                as *const ::core::ffi::c_char,
            684 as ::core::ffi::c_int,
        );
        if rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO {
            return 0 as ::core::ffi::c_int;
        }
    }
    colsize = displaysize as SQLUINTEGER;
    let ref mut fresh0 = (*(*S).cols.offset(colno as isize)).datalen;
    *fresh0 = colsize as zend_ulong;
    (*col).maxlen = *fresh0 as size_t;
    (*col).name = zend_string_init(
        &raw mut (*(*S).cols.offset(colno as isize)).colname as *mut ::core::ffi::c_char,
        colnamelen as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let ref mut fresh1 = *(*S).cols.offset(colno as isize);
    (*fresh1)
        .set_is_unicode(
            pdo_odbc_sqltype_is_unicode(S, (*(*S).cols.offset(colno as isize)).coltype)
                as ::core::ffi::c_uint as ::core::ffi::c_uint,
        );
    if colsize < LONG_COLUMN_BUFFER_SIZE as SQLUINTEGER && (*S).going_long() == 0 {
        let ref mut fresh2 = (*(*S).cols.offset(colno as isize)).data;
        *fresh2 = (if 0 != 0 {
            if colsize.wrapping_add(1 as SQLUINTEGER) <= 8 as SQLUINTEGER {
                _emalloc_8()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 16 as SQLUINTEGER {
                _emalloc_16()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 24 as SQLUINTEGER {
                _emalloc_24()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 32 as SQLUINTEGER {
                _emalloc_32()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 40 as SQLUINTEGER {
                _emalloc_40()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 48 as SQLUINTEGER {
                _emalloc_48()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 56 as SQLUINTEGER {
                _emalloc_56()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 64 as SQLUINTEGER {
                _emalloc_64()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 80 as SQLUINTEGER {
                _emalloc_80()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 96 as SQLUINTEGER {
                _emalloc_96()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 112 as SQLUINTEGER {
                _emalloc_112()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 128 as SQLUINTEGER {
                _emalloc_128()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 160 as SQLUINTEGER {
                _emalloc_160()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 192 as SQLUINTEGER {
                _emalloc_192()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 224 as SQLUINTEGER {
                _emalloc_224()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 256 as SQLUINTEGER {
                _emalloc_256()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 320 as SQLUINTEGER {
                _emalloc_320()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 384 as SQLUINTEGER {
                _emalloc_384()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 448 as SQLUINTEGER {
                _emalloc_448()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 512 as SQLUINTEGER {
                _emalloc_512()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 640 as SQLUINTEGER {
                _emalloc_640()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 768 as SQLUINTEGER {
                _emalloc_768()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 896 as SQLUINTEGER {
                _emalloc_896()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 1024 as SQLUINTEGER {
                _emalloc_1024()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 1280 as SQLUINTEGER {
                _emalloc_1280()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 1536 as SQLUINTEGER {
                _emalloc_1536()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 1792 as SQLUINTEGER {
                _emalloc_1792()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 2048 as SQLUINTEGER {
                _emalloc_2048()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 2560 as SQLUINTEGER {
                _emalloc_2560()
            } else if colsize.wrapping_add(1 as SQLUINTEGER) <= 3072 as SQLUINTEGER {
                _emalloc_3072()
            } else if (colsize as size_t).wrapping_add(1 as size_t)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large((colsize as size_t).wrapping_add(1 as size_t))
            } else {
                _emalloc_huge((colsize as size_t).wrapping_add(1 as size_t))
            }
        } else {
            _emalloc((colsize as size_t).wrapping_add(1 as size_t))
        }) as *mut ::core::ffi::c_char;
        (*(*S).cols.offset(colno as isize)).is_long = 0 as ::core::ffi::c_uint;
        rc = SQLBindCol(
            (*S).stmt as SQLHSTMT,
            (colno + 1 as ::core::ffi::c_int) as SQLUSMALLINT,
            (if (*(*S).cols.offset(colno as isize)).is_unicode() as ::core::ffi::c_int
                != 0
            {
                SQL_C_BINARY
            } else {
                SQL_C_CHAR
            }) as SQLSMALLINT,
            (*(*S).cols.offset(colno as isize)).data as SQLPOINTER,
            (*(*S).cols.offset(colno as isize)).datalen.wrapping_add(1 as zend_ulong)
                as SQLINTEGER,
            &raw mut (*(*S).cols.offset(colno as isize)).fetched_len,
        ) as RETCODE;
        if rc as ::core::ffi::c_int != SQL_SUCCESS {
            pdo_odbc_error(
                (*stmt).dbh,
                stmt,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                b"SQLBindCol\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_stmt.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                708 as ::core::ffi::c_int,
            );
            return 0 as ::core::ffi::c_int;
        }
    } else {
        let ref mut fresh3 = (*(*S).cols.offset(colno as isize)).data;
        *fresh3 = (if 0 != 0 {
            if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 8 as SQLINTEGER
            {
                _emalloc_8()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 16 as SQLINTEGER
            {
                _emalloc_16()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 24 as SQLINTEGER
            {
                _emalloc_24()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 32 as SQLINTEGER
            {
                _emalloc_32()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 40 as SQLINTEGER
            {
                _emalloc_40()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 48 as SQLINTEGER
            {
                _emalloc_48()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 56 as SQLINTEGER
            {
                _emalloc_56()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 64 as SQLINTEGER
            {
                _emalloc_64()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 80 as SQLINTEGER
            {
                _emalloc_80()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 96 as SQLINTEGER
            {
                _emalloc_96()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 112 as SQLINTEGER
            {
                _emalloc_112()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 128 as SQLINTEGER
            {
                _emalloc_128()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 160 as SQLINTEGER
            {
                _emalloc_160()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 192 as SQLINTEGER
            {
                _emalloc_192()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 224 as SQLINTEGER
            {
                _emalloc_224()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 256 as SQLINTEGER
            {
                _emalloc_256()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 320 as SQLINTEGER
            {
                _emalloc_320()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 384 as SQLINTEGER
            {
                _emalloc_384()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 448 as SQLINTEGER
            {
                _emalloc_448()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 512 as SQLINTEGER
            {
                _emalloc_512()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 640 as SQLINTEGER
            {
                _emalloc_640()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 768 as SQLINTEGER
            {
                _emalloc_768()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 896 as SQLINTEGER
            {
                _emalloc_896()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 1024 as SQLINTEGER
            {
                _emalloc_1024()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 1280 as SQLINTEGER
            {
                _emalloc_1280()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 1536 as SQLINTEGER
            {
                _emalloc_1536()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 1792 as SQLINTEGER
            {
                _emalloc_1792()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 2048 as SQLINTEGER
            {
                _emalloc_2048()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 2560 as SQLINTEGER
            {
                _emalloc_2560()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER <= 3072 as SQLINTEGER
            {
                _emalloc_3072()
            } else if ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                ) as SQLINTEGER as size_t <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                        .wrapping_sub(
                            (24 as size_t)
                                .wrapping_add(1 as size_t)
                                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                                .wrapping_sub(1 as size_t)
                                & !(8 as ::core::ffi::c_int as size_t)
                                    .wrapping_sub(1 as size_t),
                        ) as SQLINTEGER as size_t,
                )
            } else {
                _emalloc_huge(
                    ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                        .wrapping_sub(
                            (24 as size_t)
                                .wrapping_add(1 as size_t)
                                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                                .wrapping_sub(1 as size_t)
                                & !(8 as ::core::ffi::c_int as size_t)
                                    .wrapping_sub(1 as size_t),
                        ) as SQLINTEGER as size_t,
                )
            }
        } else {
            _emalloc(
                ((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                    .wrapping_sub(
                        (24 as size_t)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(8 as ::core::ffi::c_int as size_t)
                            .wrapping_sub(1 as size_t)
                            & !(8 as ::core::ffi::c_int as size_t)
                                .wrapping_sub(1 as size_t),
                    ) as SQLINTEGER as size_t,
            )
        }) as *mut ::core::ffi::c_char;
        (*S).set_going_long(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
        (*(*S).cols.offset(colno as isize)).is_long = 1 as ::core::ffi::c_uint;
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn odbc_stmt_get_column_meta(
    mut stmt: *mut pdo_stmt_t,
    mut colno: zend_long,
    mut return_value: *mut zval,
) -> ::core::ffi::c_int {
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
        b"pdo_type\0" as *const u8 as *const ::core::ffi::c_char,
        PDO_PARAM_STR as ::core::ffi::c_int as zend_long,
    );
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn odbc_stmt_get_col(
    mut stmt: *mut pdo_stmt_t,
    mut colno: ::core::ffi::c_int,
    mut result: *mut zval,
    mut type_0: *mut pdo_param_type,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut S: *mut pdo_odbc_stmt = (*stmt).driver_data as *mut pdo_odbc_stmt;
    let mut C: *mut pdo_odbc_column = (*S).cols.offset(colno as isize)
        as *mut pdo_odbc_column;
    if php_zend_type_core::value_is_nonzero((*C).is_long) {
        let mut orig_fetched_len: SQLINTEGER = SQL_NULL_DATA as SQLINTEGER;
        let mut rc: RETCODE = 0;
        rc = SQLGetData(
            (*S).stmt as SQLHSTMT,
            (colno + 1 as ::core::ffi::c_int) as SQLUSMALLINT,
            (if php_zend_type_core::value_is_nonzero((*C).is_unicode() as ::core::ffi::c_int) {
                SQL_C_BINARY
            } else {
                SQL_C_CHAR
            }) as SQLSMALLINT,
            (*C).data as SQLPOINTER,
            LONG_COLUMN_BUFFER_SIZE,
            &raw mut (*C).fetched_len,
        ) as RETCODE;
        orig_fetched_len = (*C).fetched_len;
        if rc as ::core::ffi::c_int == SQL_SUCCESS
            && (*C).fetched_len < LONG_COLUMN_BUFFER_SIZE
        {
            current_block = 672906888926799900;
        } else if php_zend_type_core::value_is_negative((*C).fetched_len)
            && (*C).fetched_len != SQL_NO_TOTAL as SQLINTEGER
        {
            current_block = 672906888926799900;
        } else {
            if rc as ::core::ffi::c_int == SQL_SUCCESS_WITH_INFO
                || rc as ::core::ffi::c_int == SQL_SUCCESS
            {
                let mut to_fetch_len: ssize_t = 0;
                if orig_fetched_len == SQL_NO_TOTAL as SQLINTEGER
                    && (*C).datalen
                        > (LONG_COLUMN_BUFFER_SIZE - 1 as SQLINTEGER) as zend_ulong
                {
                    to_fetch_len = (*C).datalen as ssize_t;
                } else if php_zend_type_core::value_is_positive(orig_fetched_len) {
                    to_fetch_len = orig_fetched_len as ssize_t;
                } else {
                    to_fetch_len = (LONG_COLUMN_BUFFER_SIZE - 1 as SQLINTEGER)
                        as ssize_t;
                }
                let mut to_fetch_byte: ssize_t = to_fetch_len + 1 as ssize_t;
                let mut buf2: *mut ::core::ffi::c_char = (if 0 != 0 {
                    if to_fetch_byte <= 8 as ssize_t {
                        _emalloc_8()
                    } else if to_fetch_byte <= 16 as ssize_t {
                        _emalloc_16()
                    } else if to_fetch_byte <= 24 as ssize_t {
                        _emalloc_24()
                    } else if to_fetch_byte <= 32 as ssize_t {
                        _emalloc_32()
                    } else if to_fetch_byte <= 40 as ssize_t {
                        _emalloc_40()
                    } else if to_fetch_byte <= 48 as ssize_t {
                        _emalloc_48()
                    } else if to_fetch_byte <= 56 as ssize_t {
                        _emalloc_56()
                    } else if to_fetch_byte <= 64 as ssize_t {
                        _emalloc_64()
                    } else if to_fetch_byte <= 80 as ssize_t {
                        _emalloc_80()
                    } else if to_fetch_byte <= 96 as ssize_t {
                        _emalloc_96()
                    } else if to_fetch_byte <= 112 as ssize_t {
                        _emalloc_112()
                    } else if to_fetch_byte <= 128 as ssize_t {
                        _emalloc_128()
                    } else if to_fetch_byte <= 160 as ssize_t {
                        _emalloc_160()
                    } else if to_fetch_byte <= 192 as ssize_t {
                        _emalloc_192()
                    } else if to_fetch_byte <= 224 as ssize_t {
                        _emalloc_224()
                    } else if to_fetch_byte <= 256 as ssize_t {
                        _emalloc_256()
                    } else if to_fetch_byte <= 320 as ssize_t {
                        _emalloc_320()
                    } else if to_fetch_byte <= 384 as ssize_t {
                        _emalloc_384()
                    } else if to_fetch_byte <= 448 as ssize_t {
                        _emalloc_448()
                    } else if to_fetch_byte <= 512 as ssize_t {
                        _emalloc_512()
                    } else if to_fetch_byte <= 640 as ssize_t {
                        _emalloc_640()
                    } else if to_fetch_byte <= 768 as ssize_t {
                        _emalloc_768()
                    } else if to_fetch_byte <= 896 as ssize_t {
                        _emalloc_896()
                    } else if to_fetch_byte <= 1024 as ssize_t {
                        _emalloc_1024()
                    } else if to_fetch_byte <= 1280 as ssize_t {
                        _emalloc_1280()
                    } else if to_fetch_byte <= 1536 as ssize_t {
                        _emalloc_1536()
                    } else if to_fetch_byte <= 1792 as ssize_t {
                        _emalloc_1792()
                    } else if to_fetch_byte <= 2048 as ssize_t {
                        _emalloc_2048()
                    } else if to_fetch_byte <= 2560 as ssize_t {
                        _emalloc_2560()
                    } else if to_fetch_byte <= 3072 as ssize_t {
                        _emalloc_3072()
                    } else if to_fetch_byte as size_t <= ZEND_MM_MAX_LARGE_SIZE {
                        _emalloc_large(to_fetch_byte as size_t)
                    } else {
                        _emalloc_huge(to_fetch_byte as size_t)
                    }
                } else {
                    _emalloc(to_fetch_byte as size_t)
                }) as *mut ::core::ffi::c_char;
                let mut seed_len: ssize_t = if to_fetch_len
                    > LONG_COLUMN_BUFFER_SIZE as ssize_t - 1 as ssize_t
                {
                    LONG_COLUMN_BUFFER_SIZE as ssize_t - 1 as ssize_t
                } else {
                    to_fetch_len
                };
                let mut str: *mut zend_string = zend_string_init(
                    (*C).data,
                    (seed_len + 1 as ssize_t) as size_t,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                let mut used: size_t = seed_len as size_t;
                loop {
                    (*C).fetched_len = 0 as SQLINTEGER;
                    rc = SQLGetData(
                        (*S).stmt as SQLHSTMT,
                        (colno + 1 as ::core::ffi::c_int) as SQLUSMALLINT,
                        (if php_zend_type_core::value_is_nonzero((*C).is_unicode() as ::core::ffi::c_int) {
                            SQL_C_BINARY
                        } else {
                            SQL_C_CHAR
                        }) as SQLSMALLINT,
                        buf2 as SQLPOINTER,
                        to_fetch_byte as SQLINTEGER,
                        &raw mut (*C).fetched_len,
                    ) as RETCODE;
                    if php_zend_type_core::value_is_nonnegative(orig_fetched_len)
                        && php_zend_type_core::value_is_nonnegative((*C).fetched_len)
                    {
                        let mut fixed_used: SQLINTEGER = orig_fetched_len
                            - (*C).fetched_len;
                        if fixed_used as size_t <= used.wrapping_add(1 as size_t) {
                            used = fixed_used as size_t;
                        }
                    }
                    if rc as ::core::ffi::c_int == SQL_SUCCESS_WITH_INFO
                        || rc as ::core::ffi::c_int == SQL_SUCCESS
                            && (*C).fetched_len as ssize_t > to_fetch_len
                    {
                        str = zend_string_realloc(
                            str as *mut zend_string,
                            used.wrapping_add(to_fetch_byte as size_t),
                            0 as ::core::ffi::c_int != 0,
                        ) as *mut zend_string;
                        memcpy(
                            (&raw mut (*str).val as *mut ::core::ffi::c_char)
                                .offset(used as isize) as *mut ::core::ffi::c_void,
                            buf2 as *const ::core::ffi::c_void,
                            to_fetch_byte as size_t,
                        );
                        used = used.wrapping_add(to_fetch_len as size_t);
                    } else {
                        if !(rc as ::core::ffi::c_int == SQL_SUCCESS
                            && php_zend_type_core::value_is_nonzero((*C).fetched_len))
                        {
                            break;
                        }
                        str = zend_string_realloc(
                            str as *mut zend_string,
                            used.wrapping_add((*C).fetched_len as size_t),
                            0 as ::core::ffi::c_int != 0,
                        ) as *mut zend_string;
                        memcpy(
                            (&raw mut (*str).val as *mut ::core::ffi::c_char)
                                .offset(used as isize) as *mut ::core::ffi::c_void,
                            buf2 as *const ::core::ffi::c_void,
                            (*C).fetched_len as size_t,
                        );
                        used = used.wrapping_add((*C).fetched_len as size_t);
                    }
                }
                _efree(buf2 as *mut ::core::ffi::c_void);
                *(&raw mut (*str).val as *mut ::core::ffi::c_char)
                    .offset(used as isize) = '\0' as i32 as ::core::ffi::c_char;
                let mut __z: *mut zval = result;
                let mut __s: *mut zend_string = str;
                (*__z).value.str_0 = __s as *mut zend_string;
                (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
                if !((*C).is_unicode() != 0) {
                    return 1 as ::core::ffi::c_int;
                }
            } else {
                return 1 as ::core::ffi::c_int
            }
            current_block = 17815110363011491236;
        }
    } else {
        current_block = 672906888926799900;
    }
    match current_block {
        672906888926799900 => {
            if (*C).fetched_len == SQL_NULL_DATA as SQLINTEGER {
                (*result).u1.type_info = IS_NULL as uint32_t;
                return 1 as ::core::ffi::c_int;
            } else if php_zend_type_core::value_is_nonnegative((*C).fetched_len) {
                let mut data_len: SQLINTEGER = (*C).fetched_len;
                if php_zend_type_core::value_is_zero((*C).is_long) {
                    let mut max_len: SQLINTEGER = if (*C).is_unicode()
                        as ::core::ffi::c_int != 0
                    {
                        (*C).datalen as SQLINTEGER + 1 as SQLINTEGER
                    } else {
                        (*C).datalen as SQLINTEGER
                    };
                    if data_len > max_len {
                        data_len = max_len;
                    }
                }
                let mut __z_0: *mut zval = result;
                let mut __s_0: *mut zend_string = zend_string_init_fast(
                    (*C).data,
                    data_len as size_t,
                ) as *mut zend_string;
                (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                (*__z_0).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
                if !((*C).is_unicode() != 0) {
                    return 1 as ::core::ffi::c_int;
                }
            } else {
                (*result).u1.type_info = IS_NULL as uint32_t;
                return 1 as ::core::ffi::c_int;
            }
        }
        _ => {}
    }
    match pdo_odbc_ucs22utf8((*C).is_unicode() as ::core::ffi::c_int, result) {
        2 | 0 => return 1 as ::core::ffi::c_int,
        1 => return 1 as ::core::ffi::c_int,
        _ => {}
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn odbc_stmt_set_param(
    mut stmt: *mut pdo_stmt_t,
    mut attr: zend_long,
    mut val: *mut zval,
) -> ::core::ffi::c_int {
    let mut rc: SQLRETURN = 0;
    let mut S: *mut pdo_odbc_stmt = (*stmt).driver_data as *mut pdo_odbc_stmt;
    match attr {
        9 => {
            if zval_get_type(val) as ::core::ffi::c_int != IS_STRING {
                _convert_to_string(val as *mut zval);
            }
            rc = SQLSetCursorName(
                (*S).stmt as SQLHSTMT,
                &raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char
                    as *mut SQLCHAR,
                (*(*val).value.str_0).len as SQLSMALLINT,
            );
            if rc as ::core::ffi::c_int == SQL_SUCCESS
                || rc as ::core::ffi::c_int == SQL_SUCCESS_WITH_INFO
            {
                return 1 as ::core::ffi::c_int;
            }
            pdo_odbc_error(
                (*stmt).dbh,
                stmt,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                b"SQLSetCursorName\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_stmt.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                895 as ::core::ffi::c_int,
            );
            return 0 as ::core::ffi::c_int;
        }
        1001 => {
            (*S)
                .set_assume_utf8(
                    zend_is_true(val) as ::core::ffi::c_uint as ::core::ffi::c_uint,
                );
            return 0 as ::core::ffi::c_int;
        }
        _ => {
            strcpy(
                &raw mut (*S).einfo.last_err_msg as *mut ::core::ffi::c_char,
                b"Unknown Attribute\0" as *const u8 as *const ::core::ffi::c_char,
            );
            (*S).einfo.what = b"setAttribute\0" as *const u8
                as *const ::core::ffi::c_char;
            strcpy(
                &raw mut (*S).einfo.last_state as *mut ::core::ffi::c_char,
                b"IM001\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
    };
}
unsafe extern "C" fn odbc_stmt_get_attr(
    mut stmt: *mut pdo_stmt_t,
    mut attr: zend_long,
    mut val: *mut zval,
) -> ::core::ffi::c_int {
    let mut rc: SQLRETURN = 0;
    let mut S: *mut pdo_odbc_stmt = (*stmt).driver_data as *mut pdo_odbc_stmt;
    match attr {
        9 => {
            let mut buf: [::core::ffi::c_char; 256] = [0; 256];
            let mut len: SQLSMALLINT = 0 as SQLSMALLINT;
            rc = SQLGetCursorName(
                (*S).stmt as SQLHSTMT,
                &raw mut buf as *mut ::core::ffi::c_char as *mut SQLCHAR,
                ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as SQLSMALLINT,
                &raw mut len,
            );
            if rc as ::core::ffi::c_int == SQL_SUCCESS
                || rc as ::core::ffi::c_int == SQL_SUCCESS_WITH_INFO
            {
                let mut __z: *mut zval = val;
                let mut __s: *mut zend_string = zend_string_init(
                    &raw mut buf as *mut ::core::ffi::c_char,
                    len as size_t,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z).value.str_0 = __s as *mut zend_string;
                (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                return 1 as ::core::ffi::c_int;
            }
            pdo_odbc_error(
                (*stmt).dbh,
                stmt,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                b"SQLGetCursorName\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_stmt.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                925 as ::core::ffi::c_int,
            );
            return 0 as ::core::ffi::c_int;
        }
        1001 => {
            (*val).u1.type_info = (if if php_zend_type_core::value_is_nonzero((*S).assume_utf8() as ::core::ffi::c_int) {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            } != 0
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return 0 as ::core::ffi::c_int;
        }
        _ => {
            strcpy(
                &raw mut (*S).einfo.last_err_msg as *mut ::core::ffi::c_char,
                b"Unknown Attribute\0" as *const u8 as *const ::core::ffi::c_char,
            );
            (*S).einfo.what = b"getAttribute\0" as *const u8
                as *const ::core::ffi::c_char;
            strcpy(
                &raw mut (*S).einfo.last_state as *mut ::core::ffi::c_char,
                b"IM001\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
    };
}
unsafe extern "C" fn odbc_stmt_next_rowset(
    mut stmt: *mut pdo_stmt_t,
) -> ::core::ffi::c_int {
    let mut rc: SQLRETURN = 0;
    let mut colcount: SQLSMALLINT = 0;
    let mut S: *mut pdo_odbc_stmt = (*stmt).driver_data as *mut pdo_odbc_stmt;
    rc = SQLMoreResults((*S).stmt as SQLHSTMT);
    if rc as ::core::ffi::c_int != SQL_SUCCESS
        && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
    {
        return 0 as ::core::ffi::c_int;
    }
    free_cols(stmt, S);
    SQLNumResultCols((*S).stmt as SQLHSTMT, &raw mut colcount);
    (*S).set_col_count(colcount as ::core::ffi::c_int as ::core::ffi::c_int);
    (*stmt).column_count = (*S).col_count() as int32_t;
    (*S).cols = _ecalloc(
        colcount as size_t,
        ::core::mem::size_of::<pdo_odbc_column>() as size_t,
    ) as *mut pdo_odbc_column;
    (*S).set_going_long(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn odbc_stmt_close_cursor(
    mut stmt: *mut pdo_stmt_t,
) -> ::core::ffi::c_int {
    let mut rc: SQLRETURN = 0;
    let mut S: *mut pdo_odbc_stmt = (*stmt).driver_data as *mut pdo_odbc_stmt;
    rc = SQLCloseCursor((*S).stmt as SQLHSTMT);
    if rc as ::core::ffi::c_int != SQL_SUCCESS
        && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
    {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub static mut odbc_stmt_methods: pdo_stmt_methods = unsafe {
    pdo_stmt_methods {
        dtor: Some(
            odbc_stmt_dtor as unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int,
        ),
        executer: Some(
            odbc_stmt_execute
                as unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int,
        ),
        fetcher: Some(
            odbc_stmt_fetch
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    pdo_fetch_orientation,
                    zend_long,
                ) -> ::core::ffi::c_int,
        ),
        describer: Some(
            odbc_stmt_describe
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        get_col: Some(
            odbc_stmt_get_col
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    ::core::ffi::c_int,
                    *mut zval,
                    *mut pdo_param_type,
                ) -> ::core::ffi::c_int,
        ),
        param_hook: Some(
            odbc_stmt_param_hook
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    *mut pdo_bound_param_data,
                    pdo_param_event,
                ) -> ::core::ffi::c_int,
        ),
        set_attribute: Some(
            odbc_stmt_set_param
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    zend_long,
                    *mut zval,
                ) -> ::core::ffi::c_int,
        ),
        get_attribute: Some(
            odbc_stmt_get_attr
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    zend_long,
                    *mut zval,
                ) -> ::core::ffi::c_int,
        ),
        get_column_meta: Some(
            odbc_stmt_get_column_meta
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    zend_long,
                    *mut zval,
                ) -> ::core::ffi::c_int,
        ),
        next_rowset: Some(
            odbc_stmt_next_rowset
                as unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int,
        ),
        cursor_closer: Some(
            odbc_stmt_close_cursor
                as unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int,
        ),
    }
};
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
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
