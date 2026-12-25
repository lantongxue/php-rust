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
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memmove(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn zend_strpprintf_unchecked(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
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
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_one_char_string: [*mut zend_string; 256];
    static zend_empty_array: HashTable;
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn _is_numeric_string_ex(
        str: *const ::core::ffi::c_char,
        length: size_t,
        lval: *mut zend_long,
        dval: *mut ::core::ffi::c_double,
        allow_errors: bool,
        oflow_info: *mut ::core::ffi::c_int,
        trailing_data: *mut bool,
    ) -> uint8_t;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_binary_strncasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
        length: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_fetch_resource2_ex(
        res: *mut zval,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
        resource_type2: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn php_file_le_stream() -> ::core::ffi::c_int;
    fn php_file_le_pstream() -> ::core::ffi::c_int;
    fn _php_stream_copy_to_mem(
        src: *mut php_stream,
        maxlen: size_t,
        persistent: bool,
    ) -> *mut zend_string;
    fn pdo_raise_impl_error(
        dbh: *mut pdo_dbh_t,
        stmt: *mut pdo_stmt_t,
        sqlstate: *mut ::core::ffi::c_char,
        supp: *const ::core::ffi::c_char,
    );
    fn php_pdo_stmt_valid_db_obj_handle(stmt: *const pdo_stmt_t) -> bool;
    fn isc_blob_info(
        _: *mut ISC_STATUS,
        _: *mut isc_blob_handle,
        _: ::core::ffi::c_short,
        _: *const ISC_SCHAR,
        _: ::core::ffi::c_short,
        _: *mut ISC_SCHAR,
    ) -> ISC_STATUS;
    fn isc_close_blob(_: *mut ISC_STATUS, _: *mut isc_blob_handle) -> ISC_STATUS;
    fn isc_create_blob(
        _: *mut ISC_STATUS,
        _: *mut isc_db_handle,
        _: *mut isc_tr_handle,
        _: *mut isc_blob_handle,
        _: *mut ISC_QUAD,
    ) -> ISC_STATUS;
    fn isc_decode_sql_date(_: *const ISC_DATE, _: *mut ::core::ffi::c_void);
    fn isc_decode_sql_time(_: *const ISC_TIME, _: *mut ::core::ffi::c_void);
    fn isc_decode_timestamp(_: *const ISC_TIMESTAMP, _: *mut ::core::ffi::c_void);
    fn isc_dsql_execute(
        _: *mut ISC_STATUS,
        _: *mut isc_tr_handle,
        _: *mut isc_stmt_handle,
        _: ::core::ffi::c_ushort,
        _: *const XSQLDA,
    ) -> ISC_STATUS;
    fn isc_dsql_execute2(
        _: *mut ISC_STATUS,
        _: *mut isc_tr_handle,
        _: *mut isc_stmt_handle,
        _: ::core::ffi::c_ushort,
        _: *const XSQLDA,
        _: *const XSQLDA,
    ) -> ISC_STATUS;
    fn isc_dsql_fetch(
        _: *mut ISC_STATUS,
        _: *mut isc_stmt_handle,
        _: ::core::ffi::c_ushort,
        _: *const XSQLDA,
    ) -> ISC_STATUS;
    fn isc_dsql_free_statement(
        _: *mut ISC_STATUS,
        _: *mut isc_stmt_handle,
        _: ::core::ffi::c_ushort,
    ) -> ISC_STATUS;
    fn isc_dsql_set_cursor_name(
        _: *mut ISC_STATUS,
        _: *mut isc_stmt_handle,
        _: *const ISC_SCHAR,
        _: ::core::ffi::c_ushort,
    ) -> ISC_STATUS;
    fn isc_dsql_sql_info(
        _: *mut ISC_STATUS,
        _: *mut isc_stmt_handle,
        _: ::core::ffi::c_short,
        _: *const ISC_SCHAR,
        _: ::core::ffi::c_short,
        _: *mut ISC_SCHAR,
    ) -> ISC_STATUS;
    fn isc_get_segment(
        _: *mut ISC_STATUS,
        _: *mut isc_blob_handle,
        _: *mut ::core::ffi::c_ushort,
        _: ::core::ffi::c_ushort,
        _: *mut ISC_SCHAR,
    ) -> ISC_STATUS;
    fn isc_open_blob(
        _: *mut ISC_STATUS,
        _: *mut isc_db_handle,
        _: *mut isc_tr_handle,
        _: *mut isc_blob_handle,
        _: *mut ISC_QUAD,
    ) -> ISC_STATUS;
    fn isc_put_segment(
        _: *mut ISC_STATUS,
        _: *mut isc_blob_handle,
        _: ::core::ffi::c_ushort,
        _: *const ISC_SCHAR,
    ) -> ISC_STATUS;
    fn isc_vax_integer(_: *const ISC_SCHAR, _: ::core::ffi::c_short) -> ISC_LONG;
    fn php_firebird_set_error(
        dbh: *mut pdo_dbh_t,
        stmt: *mut pdo_stmt_t,
        state: *const ::core::ffi::c_char,
        state_len: size_t,
        msg: *const ::core::ffi::c_char,
        msg_len: size_t,
    );
    fn php_firebird_commit_transaction(dbh: *mut pdo_dbh_t, retain: bool) -> bool;
    fn strftime(
        __s: *mut ::core::ffi::c_char,
        __maxsize: size_t,
        __format: *const ::core::ffi::c_char,
        __tp: *const tm,
    ) -> size_t;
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
pub type intptr_t = isize;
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
// Hand-written bitfield accessors (round 538, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
// Hand-written bitfield accessors (round 538, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
// Hand-written bitfield accessors (round 538, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
pub type FB_API_HANDLE = ::core::ffi::c_uint;
pub type ISC_STATUS = intptr_t;
pub type ISC_LONG = ::core::ffi::c_int;
pub type ISC_ULONG = ::core::ffi::c_uint;
pub type ISC_SHORT = ::core::ffi::c_short;
pub type ISC_UCHAR = ::core::ffi::c_uchar;
pub type ISC_SCHAR = ::core::ffi::c_char;
pub type FB_BOOLEAN = ISC_UCHAR;
pub type ISC_INT64 = ::core::ffi::c_longlong;
pub type ISC_DATE = ::core::ffi::c_int;
pub type ISC_TIME = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ISC_TIMESTAMP {
    pub timestamp_date: ISC_DATE,
    pub timestamp_time: ISC_TIME,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct GDS_QUAD_t {
    pub gds_quad_high: ISC_LONG,
    pub gds_quad_low: ISC_ULONG,
}
pub type ISC_QUAD = GDS_QUAD_t;
pub type isc_blob_handle = FB_API_HANDLE;
pub type isc_db_handle = FB_API_HANDLE;
pub type isc_stmt_handle = FB_API_HANDLE;
pub type isc_tr_handle = FB_API_HANDLE;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XSQLVAR {
    pub sqltype: ISC_SHORT,
    pub sqlscale: ISC_SHORT,
    pub sqlsubtype: ISC_SHORT,
    pub sqllen: ISC_SHORT,
    pub sqldata: *mut ISC_SCHAR,
    pub sqlind: *mut ISC_SHORT,
    pub sqlname_length: ISC_SHORT,
    pub sqlname: [ISC_SCHAR; 32],
    pub relname_length: ISC_SHORT,
    pub relname: [ISC_SCHAR; 32],
    pub ownname_length: ISC_SHORT,
    pub ownname: [ISC_SCHAR; 32],
    pub aliasname_length: ISC_SHORT,
    pub aliasname: [ISC_SCHAR; 32],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XSQLDA {
    pub version: ISC_SHORT,
    pub sqldaid: [ISC_SCHAR; 8],
    pub sqldabc: ISC_LONG,
    pub sqln: ISC_SHORT,
    pub sqld: ISC_SHORT,
    pub sqlvar: [XSQLVAR; 1],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_firebird_error_info {
    pub sqlcode: ::core::ffi::c_int,
    pub errmsg: *mut ::core::ffi::c_char,
    pub errmsg_length: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_firebird_db_handle {
    pub isc_status: [ISC_STATUS; 20],
    pub db: isc_db_handle,
    pub tr: isc_tr_handle,
    pub in_manually_txn: bool,
    pub is_writable_txn: bool,
    pub txn_isolation_level: zend_ulong,
    pub date_format: *mut ::core::ffi::c_char,
    pub time_format: *mut ::core::ffi::c_char,
    pub timestamp_format: *mut ::core::ffi::c_char,
    pub sql_dialect_fetch_table_names__reserved: [u8; 4],
    pub c2rust_padding: [u8; 4],
    pub einfo: pdo_firebird_error_info,
}
// Hand-written bitfield accessors (round 538, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
impl pdo_firebird_db_handle {
    pub fn sql_dialect(&self) -> u32 {
        ((u32::from_le_bytes(self.sql_dialect_fetch_table_names__reserved) >> 0) & 3) as u32
    }
    pub fn set_sql_dialect(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.sql_dialect_fetch_table_names__reserved);
        bits = (bits & !(3 << 0)) | ((value & 3) << 0);
        self.sql_dialect_fetch_table_names__reserved = bits.to_le_bytes();
    }
    pub fn fetch_table_names(&self) -> u32 {
        ((u32::from_le_bytes(self.sql_dialect_fetch_table_names__reserved) >> 2) & 1) as u32
    }
    pub fn set_fetch_table_names(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.sql_dialect_fetch_table_names__reserved);
        bits = (bits & !(1 << 2)) | ((value & 1) << 2);
        self.sql_dialect_fetch_table_names__reserved = bits.to_le_bytes();
    }
    pub fn _reserved(&self) -> u32 {
        ((u32::from_le_bytes(self.sql_dialect_fetch_table_names__reserved) >> 3) & 536870911) as u32
    }
    pub fn set__reserved(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.sql_dialect_fetch_table_names__reserved);
        bits = (bits & !(536870911 << 3)) | ((value & 536870911) << 3);
        self.sql_dialect_fetch_table_names__reserved = bits.to_le_bytes();
    }
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_firebird_stmt {
    pub H: *mut pdo_firebird_db_handle,
    pub stmt: isc_stmt_handle,
    pub name: [::core::ffi::c_char; 32],
    pub statement_type_exhausted_cursor_open__reserved: [u8; 4],
    pub named_params: *mut HashTable,
    pub in_sqlda: *mut XSQLDA,
    pub out_sqlda: XSQLDA,
}
// Hand-written bitfield accessors (round 538, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
impl pdo_firebird_stmt {
    pub fn statement_type(&self) -> ::core::ffi::c_char {
        ((u32::from_le_bytes(self.statement_type_exhausted_cursor_open__reserved) >> 0) & 255) as ::core::ffi::c_char
    }
    pub fn set_statement_type(&mut self, value: ::core::ffi::c_char) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.statement_type_exhausted_cursor_open__reserved);
        bits = (bits & !(255 << 0)) | ((value & 255) << 0);
        self.statement_type_exhausted_cursor_open__reserved = bits.to_le_bytes();
    }
    pub fn exhausted(&self) -> u32 {
        ((u32::from_le_bytes(self.statement_type_exhausted_cursor_open__reserved) >> 8) & 1) as u32
    }
    pub fn set_exhausted(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.statement_type_exhausted_cursor_open__reserved);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.statement_type_exhausted_cursor_open__reserved = bits.to_le_bytes();
    }
    pub fn cursor_open(&self) -> u32 {
        ((u32::from_le_bytes(self.statement_type_exhausted_cursor_open__reserved) >> 9) & 1) as u32
    }
    pub fn set_cursor_open(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.statement_type_exhausted_cursor_open__reserved);
        bits = (bits & !(1 << 9)) | ((value & 1) << 9);
        self.statement_type_exhausted_cursor_open__reserved = bits.to_le_bytes();
    }
    pub fn _reserved(&self) -> u32 {
        ((u32::from_le_bytes(self.statement_type_exhausted_cursor_open__reserved) >> 10) & 4194303) as u32
    }
    pub fn set__reserved(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.statement_type_exhausted_cursor_open__reserved);
        bits = (bits & !(4194303 << 10)) | ((value & 4194303) << 10);
        self.statement_type_exhausted_cursor_open__reserved = bits.to_le_bytes();
    }
}
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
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
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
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
pub const ZSTR_MAX_LEN: size_t = (SIZE_MAX as size_t).wrapping_sub(ZSTR_MAX_OVERHEAD);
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
unsafe extern "C" fn zval_ptr_dtor_str(mut zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        _efree((*zval_ptr).value.str_0 as *mut ::core::ffi::c_void);
    }
}
#[inline(always)]
unsafe extern "C" fn is_numeric_string_ex(
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
    mut lval: *mut zend_long,
    mut dval: *mut ::core::ffi::c_double,
    mut allow_errors: bool,
    mut oflow_info: *mut ::core::ffi::c_int,
    mut trailing_data: *mut bool,
) -> uint8_t {
    if *str as ::core::ffi::c_int > '9' as i32 {
        return 0 as uint8_t;
    }
    return _is_numeric_string_ex(
        str,
        length,
        lval,
        dval,
        allow_errors,
        oflow_info,
        trailing_data,
    );
}
#[inline(always)]
unsafe extern "C" fn is_numeric_string(
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
    mut lval: *mut zend_long,
    mut dval: *mut ::core::ffi::c_double,
    mut allow_errors: bool,
) -> uint8_t {
    return is_numeric_string_ex(
        str,
        length,
        lval,
        dval,
        allow_errors,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ::core::ptr::null_mut::<bool>(),
    );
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
pub const FB_FALSE: ::core::ffi::c_int = '\0' as i32;
pub const FB_TRUE: ::core::ffi::c_int = '\u{1}' as i32;
pub const DSQL_close: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const DSQL_drop: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SQL_TEXT: ::core::ffi::c_int = 452;
pub const SQL_VARYING: ::core::ffi::c_int = 448;
pub const SQL_SHORT: ::core::ffi::c_int = 500;
pub const SQL_LONG: ::core::ffi::c_int = 496;
pub const SQL_FLOAT: ::core::ffi::c_int = 482;
pub const SQL_DOUBLE: ::core::ffi::c_int = 480;
pub const SQL_TIMESTAMP: ::core::ffi::c_int = 510;
pub const SQL_BLOB: ::core::ffi::c_int = 520;
pub const SQL_ARRAY: ::core::ffi::c_int = 540;
pub const SQL_TYPE_TIME: ::core::ffi::c_int = 560;
pub const SQL_TYPE_DATE: ::core::ffi::c_int = 570;
pub const SQL_INT64: ::core::ffi::c_int = 580;
pub const SQL_BOOLEAN: ::core::ffi::c_int = 32764;
pub const isc_info_end: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const isc_info_truncated: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const isc_info_error: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const isc_info_req_select_count: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const isc_info_blob_total_length: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const isc_info_sql_records: ::core::ffi::c_int = 23 as ::core::ffi::c_int;
pub const isc_info_sql_stmt_insert: ::core::ffi::c_int = 2;
pub const isc_info_sql_stmt_update: ::core::ffi::c_int = 3;
pub const isc_info_sql_stmt_delete: ::core::ffi::c_int = 4;
pub const isc_info_sql_stmt_exec_procedure: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const isc_segment: ::core::ffi::c_long = 335544366 as ::core::ffi::c_long;
pub const isc_segstr_eof: ::core::ffi::c_long = 335544367 as ::core::ffi::c_long;
pub const PDO_FB_SQLDA_VERSION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PDO_FB_DEF_DATE_FMT: [::core::ffi::c_char; 9] = unsafe {
    ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"%Y-%m-%d\0")
};
pub const PDO_FB_DEF_TIME_FMT: [::core::ffi::c_char; 9] = unsafe {
    ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"%H:%M:%S\0")
};
pub const PDO_FIREBIRD_HANDLE_INITIALIZER: ::core::ffi::c_uint = 0
    as ::core::ffi::c_uint;
#[inline(always)]
unsafe extern "C" fn php_get_isc_int64_from_sqldata(
    mut sqldata: *const ISC_SCHAR,
) -> ISC_INT64 {
    let mut ret: ISC_INT64 = 0;
    memcpy(
        &raw mut ret as *mut ::core::ffi::c_void,
        sqldata as *const ::core::ffi::c_void,
        ::core::mem::size_of::<ISC_INT64>() as size_t,
    );
    return ret;
}
#[inline(always)]
unsafe extern "C" fn php_get_isc_long_from_sqldata(
    mut sqldata: *const ISC_SCHAR,
) -> ISC_LONG {
    let mut ret: ISC_LONG = 0;
    memcpy(
        &raw mut ret as *mut ::core::ffi::c_void,
        sqldata as *const ::core::ffi::c_void,
        ::core::mem::size_of::<ISC_LONG>() as size_t,
    );
    return ret;
}
#[inline(always)]
unsafe extern "C" fn php_get_double_from_sqldata(
    mut sqldata: *const ISC_SCHAR,
) -> ::core::ffi::c_double {
    let mut ret: ::core::ffi::c_double = 0.;
    memcpy(
        &raw mut ret as *mut ::core::ffi::c_void,
        sqldata as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
    );
    return ret;
}
#[inline(always)]
unsafe extern "C" fn php_get_float_from_sqldata(
    mut sqldata: *const ISC_SCHAR,
) -> ::core::ffi::c_float {
    let mut ret: ::core::ffi::c_float = 0.;
    memcpy(
        &raw mut ret as *mut ::core::ffi::c_void,
        sqldata as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_float>() as size_t,
    );
    return ret;
}
#[inline(always)]
unsafe extern "C" fn php_get_isc_timestamp_from_sqldata(
    mut sqldata: *const ISC_SCHAR,
) -> ISC_TIMESTAMP {
    let mut ret: ISC_TIMESTAMP = ISC_TIMESTAMP {
        timestamp_date: 0,
        timestamp_time: 0,
    };
    memcpy(
        &raw mut ret as *mut ::core::ffi::c_void,
        sqldata as *const ::core::ffi::c_void,
        ::core::mem::size_of::<ISC_TIMESTAMP>() as size_t,
    );
    return ret;
}
#[inline(always)]
unsafe extern "C" fn php_get_isc_quad_from_sqldata(
    mut sqldata: *const ISC_SCHAR,
) -> ISC_QUAD {
    let mut ret: ISC_QUAD = GDS_QUAD_t {
        gds_quad_high: 0,
        gds_quad_low: 0,
    };
    memcpy(
        &raw mut ret as *mut ::core::ffi::c_void,
        sqldata as *const ::core::ffi::c_void,
        ::core::mem::size_of::<ISC_QUAD>() as size_t,
    );
    return ret;
}
unsafe extern "C" fn php_firebird_free_sqlda(mut sqlda: *const XSQLDA) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < (*sqlda).sqld as ::core::ffi::c_int {
        let mut var: *const XSQLVAR = (&raw const (*sqlda).sqlvar as *const XSQLVAR)
            .offset(i as isize) as *const XSQLVAR;
        if php_zend_type_core::ptr_is_present((*var).sqlind.is_null()) {
            _efree((*var).sqlind as *mut ::core::ffi::c_void);
        }
        i += 1;
    }
}
unsafe extern "C" fn pdo_firebird_stmt_dtor(
    mut stmt: *mut pdo_stmt_t,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_firebird_stmt = (*stmt).driver_data as *mut pdo_firebird_stmt;
    let mut result: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    if php_zend_type_core::value_is_nonzero(php_pdo_stmt_valid_db_obj_handle(stmt) as ::core::ffi::c_int)
        && isc_dsql_free_statement(
            &raw mut (*(*S).H).isc_status as *mut ISC_STATUS,
            &raw mut (*S).stmt,
            DSQL_drop as ::core::ffi::c_ushort,
        ) != 0
    {
        php_firebird_set_error(
            (*stmt).dbh,
            stmt,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
        result = 0 as ::core::ffi::c_int;
    }
    zend_hash_destroy((*S).named_params);
    if 0 != 0 {
        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
            _efree_8((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
            _efree_16((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
            _efree_24((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
            _efree_32((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
            _efree_40((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
            _efree_48((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
            _efree_56((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
            _efree_64((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
            _efree_80((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
            _efree_96((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
            _efree_112((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
            _efree_128((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
            _efree_160((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
            _efree_192((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
            _efree_224((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
            _efree_256((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
            _efree_320((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
            _efree_384((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
            _efree_448((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
            _efree_512((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
            _efree_640((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
            _efree_768((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
            _efree_896((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
            _efree_1024((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
            _efree_1280((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
            _efree_1536((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
            _efree_1792((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
            _efree_2048((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
            _efree_2560((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
            _efree_3072((*S).named_params as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _efree_large(
                (*S).named_params as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<HashTable>() as size_t,
            );
        } else {
            _efree_huge(
                (*S).named_params as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<HashTable>() as size_t,
            );
        }
    } else {
        _efree((*S).named_params as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*S).in_sqlda.is_null()) {
        php_firebird_free_sqlda((*S).in_sqlda);
        _efree((*S).in_sqlda as *mut ::core::ffi::c_void);
    }
    php_firebird_free_sqlda(&raw mut (*S).out_sqlda);
    _efree(S as *mut ::core::ffi::c_void);
    return result;
}
unsafe extern "C" fn pdo_firebird_stmt_execute(
    mut stmt: *mut pdo_stmt_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut S: *mut pdo_firebird_stmt = (*stmt).driver_data as *mut pdo_firebird_stmt;
    let mut H: *mut pdo_firebird_db_handle = (*S).H;
    let mut affected_rows: zend_ulong = 0 as zend_ulong;
    static mut info_count: [::core::ffi::c_char; 1] = [
        isc_info_sql_records as ::core::ffi::c_char,
    ];
    let mut result: [::core::ffi::c_char; 64] = [0; 64];
    if !((*(&raw mut (*S).name as *mut ::core::ffi::c_char) as ::core::ffi::c_int != 0
        || php_zend_type_core::value_is_nonzero((*S).cursor_open() as ::core::ffi::c_int))
        && isc_dsql_free_statement(
            &raw mut (*H).isc_status as *mut ISC_STATUS,
            &raw mut (*S).stmt,
            DSQL_close as ::core::ffi::c_ushort,
        ) != 0)
    {
        (*S).set_cursor_open(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
        if php_zend_type_core::value_is_nonzero((*S).out_sqlda.sqld) {
            let mut i: ::core::ffi::c_uint = 0;
            i = 0 as ::core::ffi::c_uint;
            while i < (*S).out_sqlda.sqld as ::core::ffi::c_uint {
                let mut var: *mut XSQLVAR = (&raw mut (*S).out_sqlda.sqlvar
                    as *mut XSQLVAR)
                    .offset(i as isize) as *mut XSQLVAR;
                if php_zend_type_core::ptr_is_present((*var).sqlind.is_null()) {
                    _efree((*var).sqlind as *mut ::core::ffi::c_void);
                }
                (*var).sqlind = _ecalloc(
                    1 as size_t,
                    ((*var).sqllen as size_t)
                        .wrapping_add(
                            (2 as size_t)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as size_t,
                                ),
                        ),
                ) as *mut ISC_SHORT;
                (*var).sqldata = ((*var).sqlind as *mut ::core::ffi::c_char)
                    .offset(::core::mem::size_of::<::core::ffi::c_short>() as isize)
                    as *mut ::core::ffi::c_char as *mut ISC_SCHAR;
                i = i.wrapping_add(1);
            }
        }
        if (*S).statement_type() as ::core::ffi::c_int
            == isc_info_sql_stmt_exec_procedure
        {
            if isc_dsql_execute2(
                &raw mut (*H).isc_status as *mut ISC_STATUS,
                &raw mut (*H).tr,
                &raw mut (*S).stmt,
                PDO_FB_SQLDA_VERSION as ::core::ffi::c_ushort,
                (*S).in_sqlda,
                &raw mut (*S).out_sqlda,
            ) != 0
            {
                current_block = 15082785149925826392;
            } else {
                current_block = 5689001924483802034;
            }
        } else if isc_dsql_execute(
            &raw mut (*H).isc_status as *mut ISC_STATUS,
            &raw mut (*H).tr,
            &raw mut (*S).stmt,
            PDO_FB_SQLDA_VERSION as ::core::ffi::c_ushort,
            (*S).in_sqlda,
        ) != 0
        {
            current_block = 15082785149925826392;
        } else {
            current_block = 5689001924483802034;
        }
        match current_block {
            15082785149925826392 => {}
            _ => {
                (*stmt).row_count = affected_rows as zend_long;
                match (*S).statement_type() as ::core::ffi::c_int {
                    isc_info_sql_stmt_insert
                    | isc_info_sql_stmt_update
                    | isc_info_sql_stmt_delete
                    | isc_info_sql_stmt_exec_procedure => {
                        if isc_dsql_sql_info(
                            &raw mut (*H).isc_status as *mut ISC_STATUS,
                            &raw mut (*S).stmt,
                            ::core::mem::size_of::<[::core::ffi::c_char; 1]>()
                                as ::core::ffi::c_short,
                            &raw mut info_count as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 64]>()
                                as ::core::ffi::c_short,
                            &raw mut result as *mut ISC_SCHAR,
                        ) != 0
                        {
                            current_block = 9853141518545631134;
                        } else if result[0 as ::core::ffi::c_int as usize]
                            as ::core::ffi::c_int == isc_info_sql_records
                        {
                            let mut i_0: ::core::ffi::c_uint = 3 as ::core::ffi::c_uint;
                            let mut result_size: ::core::ffi::c_uint = isc_vax_integer(
                                (&raw mut result as *mut ::core::ffi::c_char)
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_char,
                                2 as ::core::ffi::c_short,
                            ) as ::core::ffi::c_uint;
                            if result_size as usize
                                > ::core::mem::size_of::<[::core::ffi::c_char; 64]>()
                                    as usize
                            {
                                current_block = 15082785149925826392;
                            } else {
                                loop {
                                    if !(i_0 < result_size
                                        && result[i_0 as usize] as ::core::ffi::c_int
                                            != isc_info_end)
                                    {
                                        current_block = 2569451025026770673;
                                        break;
                                    }
                                    let mut len: ::core::ffi::c_short = isc_vax_integer(
                                        (&raw mut result as *mut ::core::ffi::c_char)
                                            .offset(i_0.wrapping_add(1 as ::core::ffi::c_uint) as isize)
                                            as *mut ::core::ffi::c_char,
                                        2 as ::core::ffi::c_short,
                                    ) as ::core::ffi::c_short;
                                    if php_zend_type_core::value_is_not_one(len as ::core::ffi::c_int)
                                        && len as ::core::ffi::c_int != 2 as ::core::ffi::c_int
                                        && len as ::core::ffi::c_int != 4 as ::core::ffi::c_int
                                    {
                                        current_block = 15082785149925826392;
                                        break;
                                    }
                                    if result[i_0 as usize] as ::core::ffi::c_int
                                        != isc_info_req_select_count
                                    {
                                        affected_rows = affected_rows
                                            .wrapping_add(
                                                isc_vax_integer(
                                                    (&raw mut result as *mut ::core::ffi::c_char)
                                                        .offset(i_0.wrapping_add(3 as ::core::ffi::c_uint) as isize)
                                                        as *mut ::core::ffi::c_char,
                                                    len,
                                                ) as zend_ulong,
                                            );
                                    }
                                    i_0 = i_0
                                        .wrapping_add(
                                            (len as ::core::ffi::c_int + 3 as ::core::ffi::c_int)
                                                as ::core::ffi::c_uint,
                                        );
                                }
                                match current_block {
                                    15082785149925826392 => {}
                                    _ => {
                                        (*stmt).row_count = affected_rows as zend_long;
                                        current_block = 9853141518545631134;
                                    }
                                }
                            }
                        } else {
                            current_block = 9853141518545631134;
                        }
                    }
                    _ => {
                        current_block = 9853141518545631134;
                    }
                }
                match current_block {
                    15082785149925826392 => {}
                    _ => {
                        if !((*(*stmt).dbh).auto_commit() as ::core::ffi::c_int != 0
                            && !(*(*S).H).in_manually_txn
                            && !php_firebird_commit_transaction(
                                (*stmt).dbh,
                                true_0 != 0,
                            ))
                        {
                            *(&raw mut (*S).name as *mut ::core::ffi::c_char) = 0
                                as ::core::ffi::c_char;
                            (*S)
                                .set_cursor_open(
                                    (php_zend_type_core::value_is_nonzero((*S).out_sqlda.sqln as ::core::ffi::c_int)
                                        && (*S).statement_type() as ::core::ffi::c_int
                                            != isc_info_sql_stmt_exec_procedure) as ::core::ffi::c_int
                                        as ::core::ffi::c_uint as ::core::ffi::c_uint,
                                );
                            (*S)
                                .set_exhausted(
                                    (php_zend_type_core::value_is_zero((*S).out_sqlda.sqln)) as ::core::ffi::c_int
                                        as ::core::ffi::c_uint as ::core::ffi::c_uint,
                                );
                            return 1 as ::core::ffi::c_int;
                        }
                    }
                }
            }
        }
    }
    php_firebird_set_error(
        (*stmt).dbh,
        stmt,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as size_t,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as size_t,
    );
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_firebird_stmt_fetch(
    mut stmt: *mut pdo_stmt_t,
    mut ori: pdo_fetch_orientation,
    mut offset: zend_long,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_firebird_stmt = (*stmt).driver_data as *mut pdo_firebird_stmt;
    let mut H: *mut pdo_firebird_db_handle = (*S).H;
    if (*stmt).executed() == 0 {
        let mut msg: *const ::core::ffi::c_char = b"Cannot fetch from a closed cursor\0"
            as *const u8 as *const ::core::ffi::c_char;
        php_firebird_set_error(
            (*stmt).dbh,
            stmt,
            b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"HY000\0" as *const u8 as *const ::core::ffi::c_char),
            msg,
            strlen(msg),
        );
    } else if (*S).exhausted() == 0 {
        if (*S).statement_type() as ::core::ffi::c_int
            == isc_info_sql_stmt_exec_procedure
        {
            (*stmt).row_count = 1 as zend_long;
            (*S).set_exhausted(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
            return 1 as ::core::ffi::c_int;
        }
        if isc_dsql_fetch(
            &raw mut (*H).isc_status as *mut ISC_STATUS,
            &raw mut (*S).stmt,
            PDO_FB_SQLDA_VERSION as ::core::ffi::c_ushort,
            &raw mut (*S).out_sqlda,
        ) != 0
        {
            if (*H).isc_status[0 as ::core::ffi::c_int as usize] != 0
                && (*H).isc_status[1 as ::core::ffi::c_int as usize] != 0
            {
                php_firebird_set_error(
                    (*stmt).dbh,
                    stmt,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    0 as size_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    0 as size_t,
                );
            }
            (*S).set_exhausted(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
            return 0 as ::core::ffi::c_int;
        }
        (*stmt).row_count += 1;
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_firebird_stmt_describe(
    mut stmt: *mut pdo_stmt_t,
    mut colno: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_firebird_stmt = (*stmt).driver_data as *mut pdo_firebird_stmt;
    let mut col: *mut pdo_column_data = (*stmt).columns.offset(colno as isize)
        as *mut pdo_column_data;
    let mut var: *mut XSQLVAR = (&raw mut (*S).out_sqlda.sqlvar as *mut XSQLVAR)
        .offset(colno as isize) as *mut XSQLVAR;
    let mut colname_len: ::core::ffi::c_int = 0;
    let mut cp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (*var).sqltype as ::core::ffi::c_int & !(1 as ::core::ffi::c_int) == SQL_TEXT {
        (*var).sqltype = (SQL_VARYING
            | (*var).sqltype as ::core::ffi::c_int & 1 as ::core::ffi::c_int)
            as ISC_SHORT;
    }
    colname_len = if (*(*S).H).fetch_table_names() as ::core::ffi::c_int != 0
        && php_zend_type_core::value_is_nonzero((*var).relname_length as ::core::ffi::c_int)
    {
        (*var).aliasname_length as ::core::ffi::c_int
            + (*var).relname_length as ::core::ffi::c_int + 1 as ::core::ffi::c_int
    } else {
        (*var).aliasname_length as ::core::ffi::c_int
    };
    (*col).precision = -((*var).sqlscale as ::core::ffi::c_int) as zend_ulong;
    (*col).maxlen = (*var).sqllen as size_t;
    (*col).name = zend_string_alloc(colname_len as size_t, 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
    cp = &raw mut (*(*col).name).val as *mut ::core::ffi::c_char;
    if colname_len > (*var).aliasname_length as ::core::ffi::c_int {
        memmove(
            cp as *mut ::core::ffi::c_void,
            &raw mut (*var).relname as *mut ISC_SCHAR as *const ::core::ffi::c_void,
            (*var).relname_length as size_t,
        );
        cp = cp.offset((*var).relname_length as ::core::ffi::c_int as isize);
        let fresh1 = cp;
        cp = cp.offset(1);
        *fresh1 = '.' as i32 as ::core::ffi::c_char;
    }
    memmove(
        cp as *mut ::core::ffi::c_void,
        &raw mut (*var).aliasname as *mut ISC_SCHAR as *const ::core::ffi::c_void,
        (*var).aliasname_length as size_t,
    );
    *cp.offset((*var).aliasname_length as ::core::ffi::c_int as isize) = '\0' as i32
        as ::core::ffi::c_char;
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_firebird_stmt_get_column_meta(
    mut stmt: *mut pdo_stmt_t,
    mut colno: zend_long,
    mut return_value: *mut zval,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_firebird_stmt = (*stmt).driver_data as *mut pdo_firebird_stmt;
    let mut var: *mut XSQLVAR = ::core::ptr::null_mut::<XSQLVAR>();
    let mut param_type: pdo_param_type = PDO_PARAM_NULL;
    if colno >= (*stmt).column_count as zend_long {
        let mut __z: *mut zval = return_value;
        (*__z).value.arr = &raw const zend_empty_array as *mut zend_array
            as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY as uint32_t;
        return 1 as ::core::ffi::c_int;
    }
    var = (&raw mut (*S).out_sqlda.sqlvar as *mut XSQLVAR).offset(colno as isize)
        as *mut XSQLVAR;
    if ((*var).sqlscale as ::core::ffi::c_int) < 0 as ::core::ffi::c_int {
        param_type = PDO_PARAM_STR;
    } else {
        match (*var).sqltype as ::core::ffi::c_int & !(1 as ::core::ffi::c_int) {
            SQL_SHORT | SQL_LONG | SQL_INT64 => {
                param_type = PDO_PARAM_INT;
            }
            SQL_BOOLEAN => {
                param_type = PDO_PARAM_BOOL;
            }
            _ => {
                param_type = PDO_PARAM_STR;
            }
        }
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
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.arr = __arr as *mut zend_array;
    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_long(
        return_value,
        b"pdo_type\0" as *const u8 as *const ::core::ffi::c_char,
        param_type as zend_long,
    );
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_firebird_fetch_blob(
    mut stmt: *mut pdo_stmt_t,
    mut colno: ::core::ffi::c_int,
    mut result: *mut zval,
    mut blob_id: *mut ISC_QUAD,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut S: *mut pdo_firebird_stmt = (*stmt).driver_data as *mut pdo_firebird_stmt;
    let mut H: *mut pdo_firebird_db_handle = (*S).H;
    let mut blobh: isc_blob_handle = PDO_FIREBIRD_HANDLE_INITIALIZER;
    let bl_item: ::core::ffi::c_char = isc_info_blob_total_length as ::core::ffi::c_char;
    let mut bl_info: [::core::ffi::c_char; 20] = [0; 20];
    let mut i: ::core::ffi::c_ushort = 0;
    let mut retval: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut len: size_t = 0 as size_t;
    if isc_open_blob(
        &raw mut (*H).isc_status as *mut ISC_STATUS,
        &raw mut (*H).db,
        &raw mut (*H).tr,
        &raw mut blobh,
        blob_id,
    ) != 0
    {
        php_firebird_set_error(
            (*stmt).dbh,
            stmt,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
        return 0 as ::core::ffi::c_int;
    }
    if isc_blob_info(
        &raw mut (*H).isc_status as *mut ISC_STATUS,
        &raw mut blobh,
        1 as ::core::ffi::c_short,
        &raw const bl_item as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as ::core::ffi::c_short,
        &raw mut bl_info as *mut ISC_SCHAR,
    ) != 0
    {
        php_firebird_set_error(
            (*stmt).dbh,
            stmt,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
    } else {
        i = 0 as ::core::ffi::c_ushort;
        loop {
            if !((i as usize)
                < ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
            {
                current_block = 7149356873433890176;
                break;
            }
            let mut item_len: ::core::ffi::c_ushort = 0;
            let fresh0 = i;
            i = i.wrapping_add(1);
            let mut item: ::core::ffi::c_char = bl_info[fresh0 as usize];
            if item as ::core::ffi::c_int == isc_info_end
                || item as ::core::ffi::c_int == isc_info_truncated
                || item as ::core::ffi::c_int == isc_info_error
                || i as usize
                    >= ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize
            {
                let mut msg: *const ::core::ffi::c_char = b"Couldn't determine BLOB size\0"
                    as *const u8 as *const ::core::ffi::c_char;
                php_firebird_set_error(
                    (*stmt).dbh,
                    stmt,
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"HY000\0" as *const u8 as *const ::core::ffi::c_char),
                    msg,
                    strlen(msg),
                );
                current_block = 8135934515610815237;
                break;
            } else {
                item_len = isc_vax_integer(
                    (&raw mut bl_info as *mut ::core::ffi::c_char).offset(i as isize)
                        as *mut ::core::ffi::c_char,
                    2 as ::core::ffi::c_short,
                ) as ::core::ffi::c_ushort;
                if item as ::core::ffi::c_int == isc_info_blob_total_length {
                    len = isc_vax_integer(
                        (&raw mut bl_info as *mut ::core::ffi::c_char)
                            .offset(
                                (i as ::core::ffi::c_int + 2 as ::core::ffi::c_int) as isize,
                            ) as *mut ::core::ffi::c_char,
                        item_len as ::core::ffi::c_short,
                    ) as size_t;
                    current_block = 7149356873433890176;
                    break;
                } else {
                    i = (i as ::core::ffi::c_int
                        + (item_len as ::core::ffi::c_int + 2 as ::core::ffi::c_int))
                        as ::core::ffi::c_ushort;
                }
            }
        }
        match current_block {
            8135934515610815237 => {}
            _ => {
                if php_zend_type_core::value_is_nonzero(len) {
                    let mut cur_len: zend_ulong = 0;
                    let mut seg_len: ::core::ffi::c_ushort = 0;
                    let mut stat: ISC_STATUS = 0;
                    let mut str: *mut zend_string = ::core::ptr::null_mut::<
                        zend_string,
                    >();
                    if len > ZSTR_MAX_LEN {
                        result = ::core::ptr::null_mut::<zval>();
                        current_block = 8135934515610815237;
                    } else {
                        str = zend_string_alloc(len, 0 as ::core::ffi::c_int != 0)
                            as *mut zend_string;
                        stat = 0 as ISC_STATUS;
                        cur_len = stat as zend_ulong;
                        while (php_zend_type_core::value_is_zero(stat) || stat == isc_segment as ISC_STATUS)
                            && cur_len < len as zend_ulong
                        {
                            let mut chunk_size: ::core::ffi::c_ushort = (if len
                                .wrapping_sub(cur_len as size_t) > USHRT_MAX as size_t
                            {
                                USHRT_MAX
                            } else {
                                len.wrapping_sub(cur_len as size_t) as ::core::ffi::c_ushort
                                    as ::core::ffi::c_int
                            }) as ::core::ffi::c_ushort;
                            stat = isc_get_segment(
                                &raw mut (*H).isc_status as *mut ISC_STATUS,
                                &raw mut blobh,
                                &raw mut seg_len,
                                chunk_size,
                                (&raw mut (*str).val as *mut ::core::ffi::c_char)
                                    .offset(cur_len as isize),
                            );
                            cur_len = cur_len.wrapping_add(seg_len as zend_ulong);
                        }
                        *(&raw mut (*str).val as *mut ::core::ffi::c_char)
                            .offset(len as isize) = '\0' as i32 as ::core::ffi::c_char;
                        let mut __z: *mut zval = result;
                        let mut __s: *mut zend_string = str;
                        (*__z).value.str_0 = __s as *mut zend_string;
                        (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                        {
                            IS_INTERNED_STRING_EX
                        } else {
                            IS_STRING_EX
                        }) as uint32_t;
                        if (*H).isc_status[0 as ::core::ffi::c_int as usize]
                            == 1 as ::core::ffi::c_int as ISC_STATUS
                            && (php_zend_type_core::value_is_nonzero(stat)
                                && stat != isc_segstr_eof as ISC_STATUS
                                && stat != isc_segment as ISC_STATUS)
                        {
                            let mut msg_0: *const ::core::ffi::c_char = b"Error reading from BLOB\0"
                                as *const u8 as *const ::core::ffi::c_char;
                            php_firebird_set_error(
                                (*stmt).dbh,
                                stmt,
                                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(
                                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                                ),
                                msg_0,
                                strlen(msg_0),
                            );
                            current_block = 8135934515610815237;
                        } else {
                            current_block = 6450597802325118133;
                        }
                    }
                } else {
                    let mut __z_0: *mut zval = result;
                    let mut __s_0: *mut zend_string = zend_empty_string
                        as *mut zend_string;
                    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                    current_block = 6450597802325118133;
                }
                match current_block {
                    8135934515610815237 => {}
                    _ => {
                        retval = 1 as ::core::ffi::c_int;
                    }
                }
            }
        }
    }
    if isc_close_blob(&raw mut (*H).isc_status as *mut ISC_STATUS, &raw mut blobh) != 0 {
        php_firebird_set_error(
            (*stmt).dbh,
            stmt,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
        return 0 as ::core::ffi::c_int;
    }
    return retval;
}
unsafe extern "C" fn pdo_firebird_stmt_get_col(
    mut stmt: *mut pdo_stmt_t,
    mut colno: ::core::ffi::c_int,
    mut result: *mut zval,
    mut type_0: *mut pdo_param_type,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_firebird_stmt = (*stmt).driver_data as *mut pdo_firebird_stmt;
    let mut var: *const XSQLVAR = (&raw mut (*S).out_sqlda.sqlvar as *mut XSQLVAR)
        .offset(colno as isize) as *mut XSQLVAR;
    if *(*var).sqlind as ::core::ffi::c_int == -(1 as ::core::ffi::c_int) {
        (*result).u1.type_info = IS_NULL as uint32_t;
    } else if ((*var).sqlscale as ::core::ffi::c_int) < 0 as ::core::ffi::c_int {
        static mut scales: [ISC_INT64; 19] = [
            1 as ::core::ffi::c_int as ISC_INT64,
            10 as ::core::ffi::c_int as ISC_INT64,
            100 as ::core::ffi::c_int as ISC_INT64,
            1000 as ::core::ffi::c_int as ISC_INT64,
            10000 as ::core::ffi::c_int as ISC_INT64,
            100000 as ::core::ffi::c_int as ISC_INT64,
            1000000 as ::core::ffi::c_int as ISC_INT64,
            10000000 as ::core::ffi::c_int as ISC_INT64,
            100000000 as ::core::ffi::c_int as ISC_INT64,
            1000000000 as ::core::ffi::c_int as ISC_INT64,
            10000000000 as ::core::ffi::c_long as ISC_INT64,
            100000000000 as ::core::ffi::c_long as ISC_INT64,
            1000000000000 as ::core::ffi::c_long as ISC_INT64,
            10000000000000 as ::core::ffi::c_long as ISC_INT64,
            100000000000000 as ::core::ffi::c_long as ISC_INT64,
            1000000000000000 as ::core::ffi::c_long as ISC_INT64,
            10000000000000000 as ::core::ffi::c_long as ISC_INT64,
            100000000000000000 as ::core::ffi::c_long as ISC_INT64,
            1000000000000000000 as ::core::ffi::c_long as ISC_INT64,
        ];
        let mut n: ISC_INT64 = 0;
        let mut f: ISC_INT64 = scales[-((*var).sqlscale as ::core::ffi::c_int) as usize];
        let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        match (*var).sqltype as ::core::ffi::c_int & !(1 as ::core::ffi::c_int) {
            SQL_SHORT => {
                n = *((*var).sqldata as *mut ::core::ffi::c_short) as ISC_INT64;
            }
            SQL_LONG => {
                n = php_get_isc_long_from_sqldata((*var).sqldata) as ISC_INT64;
            }
            SQL_INT64 => {
                n = php_get_isc_int64_from_sqldata((*var).sqldata);
            }
            SQL_DOUBLE => {}
            _ => {
                unreachable!();
            }
        }
        if (*var).sqltype as ::core::ffi::c_int & !(1 as ::core::ffi::c_int)
            == SQL_DOUBLE
        {
            str = zend_strpprintf(
                0 as size_t,
                b"%.*F\0" as *const u8 as *const ::core::ffi::c_char,
                -((*var).sqlscale as ::core::ffi::c_int),
                php_get_double_from_sqldata((*var).sqldata),
            );
        } else if php_zend_type_core::value_is_nonnegative(n) {
            str = zend_strpprintf(
                0 as size_t,
                b"%lld.%0*lld\0" as *const u8 as *const ::core::ffi::c_char,
                n / f,
                -((*var).sqlscale as ::core::ffi::c_int),
                n % f,
            );
        } else if n <= -f {
            str = zend_strpprintf(
                0 as size_t,
                b"%lld.%0*lld\0" as *const u8 as *const ::core::ffi::c_char,
                n / f,
                -((*var).sqlscale as ::core::ffi::c_int),
                -n % f,
            );
        } else {
            str = zend_strpprintf(
                0 as size_t,
                b"-0.%0*lld\0" as *const u8 as *const ::core::ffi::c_char,
                -((*var).sqlscale as ::core::ffi::c_int),
                -n % f,
            );
        }
        let mut __z: *mut zval = result;
        let mut __s: *mut zend_string = str;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    } else {
        let mut t: tm = tm {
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
        let mut fmt: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut buf: [::core::ffi::c_char; 80] = [0; 80];
        let mut len: size_t = 0;
        let mut current_block_74: u64;
        match (*var).sqltype as ::core::ffi::c_int & !(1 as ::core::ffi::c_int) {
            SQL_VARYING => {
                let mut __z_0: *mut zval = result;
                let mut __s_0: *mut zend_string = zend_string_init_fast(
                    (*var).sqldata.offset(2 as ::core::ffi::c_int as isize)
                        as *mut ISC_SCHAR,
                    *((*var).sqldata as *mut ::core::ffi::c_short) as size_t,
                ) as *mut zend_string;
                (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                (*__z_0).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
                current_block_74 = 15864857819291709765;
            }
            SQL_TEXT => {
                let mut __z_1: *mut zval = result;
                let mut __s_1: *mut zend_string = zend_string_init_fast(
                    (*var).sqldata,
                    (*var).sqllen as size_t,
                ) as *mut zend_string;
                (*__z_1).value.str_0 = __s_1 as *mut zend_string;
                (*__z_1).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_1).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
                current_block_74 = 15864857819291709765;
            }
            SQL_SHORT => {
                let mut __z_2: *mut zval = result;
                (*__z_2).value.lval = *((*var).sqldata as *mut ::core::ffi::c_short)
                    as zend_long;
                (*__z_2).u1.type_info = IS_LONG as uint32_t;
                current_block_74 = 15864857819291709765;
            }
            SQL_LONG => {
                let mut __z_3: *mut zval = result;
                (*__z_3).value.lval = php_get_isc_long_from_sqldata((*var).sqldata)
                    as zend_long;
                (*__z_3).u1.type_info = IS_LONG as uint32_t;
                current_block_74 = 15864857819291709765;
            }
            SQL_INT64 => {
                let mut __z_4: *mut zval = result;
                (*__z_4).value.lval = php_get_isc_int64_from_sqldata((*var).sqldata)
                    as zend_long;
                (*__z_4).u1.type_info = IS_LONG as uint32_t;
                current_block_74 = 15864857819291709765;
            }
            SQL_FLOAT => {
                let mut __z_5: *mut zval = result;
                let mut __s_2: *mut zend_string = zend_strpprintf_unchecked(
                    0 as size_t,
                    b"%.8H\0" as *const u8 as *const ::core::ffi::c_char,
                    php_get_float_from_sqldata((*var).sqldata) as ::core::ffi::c_double,
                );
                (*__z_5).value.str_0 = __s_2 as *mut zend_string;
                (*__z_5).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_2).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
                current_block_74 = 15864857819291709765;
            }
            SQL_DOUBLE => {
                let mut __z_6: *mut zval = result;
                let mut __s_3: *mut zend_string = zend_strpprintf_unchecked(
                    0 as size_t,
                    b"%.16H\0" as *const u8 as *const ::core::ffi::c_char,
                    php_get_double_from_sqldata((*var).sqldata),
                );
                (*__z_6).value.str_0 = __s_3 as *mut zend_string;
                (*__z_6).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_3).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
                current_block_74 = 15864857819291709765;
            }
            SQL_BOOLEAN => {
                (*result).u1.type_info = (if *((*var).sqldata as *mut FB_BOOLEAN)
                    as ::core::ffi::c_int != 0
                {
                    IS_TRUE
                } else {
                    IS_FALSE
                }) as uint32_t;
                current_block_74 = 15864857819291709765;
            }
            SQL_TYPE_DATE => {
                isc_decode_sql_date(
                    (*var).sqldata as *mut ISC_DATE,
                    &raw mut t as *mut ::core::ffi::c_void,
                );
                fmt = (if !(*(*S).H).date_format.is_null() {
                    (*(*S).H).date_format as *const ::core::ffi::c_char
                } else {
                    PDO_FB_DEF_DATE_FMT.as_ptr()
                }) as *mut ::core::ffi::c_char;
                current_block_74 = 479107131381816815;
            }
            SQL_TYPE_TIME => {
                isc_decode_sql_time(
                    (*var).sqldata as *mut ISC_TIME,
                    &raw mut t as *mut ::core::ffi::c_void,
                );
                fmt = (if !(*(*S).H).time_format.is_null() {
                    (*(*S).H).time_format as *const ::core::ffi::c_char
                } else {
                    PDO_FB_DEF_TIME_FMT.as_ptr()
                }) as *mut ::core::ffi::c_char;
                current_block_74 = 479107131381816815;
            }
            SQL_TIMESTAMP => {
                let mut timestamp: ISC_TIMESTAMP = php_get_isc_timestamp_from_sqldata(
                    (*var).sqldata,
                );
                isc_decode_timestamp(
                    &raw mut timestamp,
                    &raw mut t as *mut ::core::ffi::c_void,
                );
                fmt = (if !(*(*S).H).timestamp_format.is_null() {
                    (*(*S).H).timestamp_format as *const ::core::ffi::c_char
                } else {
                    b"%Y-%m-%d %H:%M:%S\0" as *const u8 as *const ::core::ffi::c_char
                }) as *mut ::core::ffi::c_char;
                current_block_74 = 479107131381816815;
            }
            SQL_BLOB => {
                let mut quad: ISC_QUAD = php_get_isc_quad_from_sqldata((*var).sqldata);
                return php_firebird_fetch_blob(stmt, colno, result, &raw mut quad);
            }
            _ => {
                current_block_74 = 15864857819291709765;
            }
        }
        match current_block_74 {
            479107131381816815 => {
                buf = [0; 80];
                len = strftime(
                    &raw mut buf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 80]>() as size_t,
                    fmt,
                    &raw mut t,
                );
                let mut __z_7: *mut zval = result;
                let mut __s_4: *mut zend_string = zend_string_init(
                    &raw mut buf as *mut ::core::ffi::c_char,
                    len,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_7).value.str_0 = __s_4 as *mut zend_string;
                (*__z_7).u1.type_info = IS_STRING_EX as uint32_t;
            }
            _ => {}
        }
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_firebird_bind_blob(
    mut stmt: *mut pdo_stmt_t,
    mut blob_id: *mut ISC_QUAD,
    mut param: *mut zval,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_firebird_stmt = (*stmt).driver_data as *mut pdo_firebird_stmt;
    let mut H: *mut pdo_firebird_db_handle = (*S).H;
    let mut h: isc_blob_handle = PDO_FIREBIRD_HANDLE_INITIALIZER;
    let mut data: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut put_cnt: zend_ulong = 0 as zend_ulong;
    let mut rem_cnt: zend_ulong = 0;
    let mut chunk_size: ::core::ffi::c_ushort = 0;
    let mut result: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    if isc_create_blob(
        &raw mut (*H).isc_status as *mut ISC_STATUS,
        &raw mut (*H).db,
        &raw mut (*H).tr,
        &raw mut h,
        blob_id,
    ) != 0
    {
        php_firebird_set_error(
            (*stmt).dbh,
            stmt,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
        return 0 as ::core::ffi::c_int;
    }
    if zval_get_type(param) as ::core::ffi::c_int != IS_STRING {
        let mut __z: *mut zval = &raw mut data;
        let mut __s: *mut zend_string = zval_get_string_func(param as *mut zval);
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    } else {
        let mut _z1: *mut zval = &raw mut data;
        let mut _z2: *const zval = param;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    }
    rem_cnt = (*data.value.str_0).len as zend_ulong;
    while php_zend_type_core::value_is_positive(rem_cnt) {
        chunk_size = (if rem_cnt > USHRT_MAX as zend_ulong {
            USHRT_MAX
        } else {
            rem_cnt as ::core::ffi::c_ushort as ::core::ffi::c_int
        }) as ::core::ffi::c_ushort;
        if isc_put_segment(
            &raw mut (*H).isc_status as *mut ISC_STATUS,
            &raw mut h,
            chunk_size,
            (&raw mut (*data.value.str_0).val as *mut ::core::ffi::c_char)
                .offset(put_cnt as isize) as *mut ::core::ffi::c_char,
        ) != 0
        {
            php_firebird_set_error(
                (*stmt).dbh,
                stmt,
                ::core::ptr::null::<::core::ffi::c_char>(),
                0 as size_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
                0 as size_t,
            );
            result = 0 as ::core::ffi::c_int;
            break;
        } else {
            put_cnt = put_cnt.wrapping_add(chunk_size as zend_ulong);
            rem_cnt = rem_cnt.wrapping_sub(chunk_size as zend_ulong);
        }
    }
    if zval_get_type(param) as ::core::ffi::c_int != IS_STRING {
        zval_ptr_dtor_str(&raw mut data);
    }
    if isc_close_blob(&raw mut (*H).isc_status as *mut ISC_STATUS, &raw mut h) != 0 {
        php_firebird_set_error(
            (*stmt).dbh,
            stmt,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
        return 0 as ::core::ffi::c_int;
    }
    return result;
}
unsafe extern "C" fn pdo_firebird_stmt_param_hook(
    mut stmt: *mut pdo_stmt_t,
    mut param: *mut pdo_bound_param_data,
    mut event_type: pdo_param_event,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_firebird_stmt = (*stmt).driver_data as *mut pdo_firebird_stmt;
    let mut sqlda: *mut XSQLDA = if php_zend_type_core::value_is_nonzero((*param).is_param) {
        (*S).in_sqlda
    } else {
        &raw mut (*S).out_sqlda
    };
    let mut var: *mut XSQLVAR = ::core::ptr::null_mut::<XSQLVAR>();
    if event_type as ::core::ffi::c_uint
        == PDO_PARAM_EVT_FREE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return 1 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_absent(sqlda.is_null()) || (*param).paramno >= (*sqlda).sqld as zend_long {
        let mut msg: *const ::core::ffi::c_char = b"Invalid parameter index\0"
            as *const u8 as *const ::core::ffi::c_char;
        php_firebird_set_error(
            (*stmt).dbh,
            stmt,
            b"HY093\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"HY093\0" as *const u8 as *const ::core::ffi::c_char),
            msg,
            strlen(msg),
        );
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero((*param).is_param)
        && (*param).paramno == -(1 as ::core::ffi::c_int) as zend_long
    {
        let mut index: *mut zval = ::core::ptr::null_mut::<zval>();
        index = zend_hash_find((*S).named_params, (*param).name as *mut zend_string)
            as *mut zval;
        if php_zend_type_core::ptr_is_present(index.is_null()) {
            (*param).paramno = (*index).value.lval;
        } else {
            let mut i: ::core::ffi::c_int = 0;
            i = 0 as ::core::ffi::c_int;
            while i < (*sqlda).sqld as ::core::ffi::c_int {
                let mut var_0: *mut XSQLVAR = (&raw mut (*sqlda).sqlvar as *mut XSQLVAR)
                    .offset(i as isize) as *mut XSQLVAR;
                if php_zend_type_core::value_is_nonzero((*var_0).aliasname_length as ::core::ffi::c_int)
                    && strncasecmp(
                        &raw mut (*(*param).name).val as *mut ::core::ffi::c_char,
                        &raw mut (*var_0).aliasname as *mut ISC_SCHAR,
                        (if (*(*param).name).len < (*var_0).aliasname_length as size_t {
                            (*(*param).name).len
                        } else {
                            (*var_0).aliasname_length as size_t
                        }),
                    ) == 0
                    || php_zend_type_core::value_is_nonzero((*var_0).sqlname_length as ::core::ffi::c_int)
                        && strncasecmp(
                            &raw mut (*(*param).name).val as *mut ::core::ffi::c_char,
                            &raw mut (*var_0).sqlname as *mut ISC_SCHAR,
                            (if (*(*param).name).len < (*var_0).sqlname_length as size_t
                            {
                                (*(*param).name).len
                            } else {
                                (*var_0).sqlname_length as size_t
                            }),
                        ) == 0
                {
                    (*param).paramno = i as zend_long;
                    break;
                } else {
                    i += 1;
                }
            }
            if i >= (*sqlda).sqld as ::core::ffi::c_int {
                let mut msg_0: *const ::core::ffi::c_char = b"Invalid parameter name\0"
                    as *const u8 as *const ::core::ffi::c_char;
                php_firebird_set_error(
                    (*stmt).dbh,
                    stmt,
                    b"HY093\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"HY093\0" as *const u8 as *const ::core::ffi::c_char),
                    msg_0,
                    strlen(msg_0),
                );
                return 0 as ::core::ffi::c_int;
            }
        }
    }
    var = (&raw mut (*sqlda).sqlvar as *mut XSQLVAR).offset((*param).paramno as isize)
        as *mut XSQLVAR;
    let mut parameter: *mut zval = ::core::ptr::null_mut::<zval>();
    match event_type as ::core::ffi::c_uint {
        0 => {
            if php_zend_type_core::value_is_nonzero((*param).is_param) {
                if php_zend_type_core::ptr_is_present((*var).sqlind.is_null()) {
                    _efree((*var).sqlind as *mut ::core::ffi::c_void);
                }
                (*var).sqlind = (if 0 != 0 {
                    if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 8 as usize
                    {
                        _emalloc_8()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= 3072 as usize
                    {
                        _emalloc_3072()
                    } else if ((*var).sqllen as usize)
                        .wrapping_add(
                            (2 as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_short>() as usize,
                                ),
                        ) <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(
                            ((*var).sqllen as size_t)
                                .wrapping_add(
                                    (2 as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<::core::ffi::c_short>() as size_t,
                                        ),
                                ),
                        )
                    } else {
                        _emalloc_huge(
                            ((*var).sqllen as size_t)
                                .wrapping_add(
                                    (2 as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<::core::ffi::c_short>() as size_t,
                                        ),
                                ),
                        )
                    }
                } else {
                    _emalloc(
                        ((*var).sqllen as size_t)
                            .wrapping_add(
                                (2 as size_t)
                                    .wrapping_mul(
                                        ::core::mem::size_of::<::core::ffi::c_short>() as size_t,
                                    ),
                            ),
                    )
                }) as *mut ISC_SHORT;
                (*var).sqldata = ((*var).sqlind as *mut ::core::ffi::c_char)
                    .offset(::core::mem::size_of::<::core::ffi::c_short>() as isize)
                    as *mut ::core::ffi::c_char as *mut ISC_SCHAR;
            }
        }
        2 => {
            if !(php_zend_type_core::value_is_zero((*param).is_param)) {
                *(*var).sqlind = 0 as ISC_SHORT;
                if zval_get_type(&raw mut (*param).parameter) as ::core::ffi::c_int
                    == IS_REFERENCE
                {
                    parameter = &raw mut (*(*param).parameter.value.ref_0).val
                        as *mut zval;
                } else {
                    parameter = &raw mut (*param).parameter;
                }
                if zval_get_type(parameter) as ::core::ffi::c_int == IS_RESOURCE {
                    let mut stm: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
                    stm = zend_fetch_resource2_ex(
                        parameter,
                        b"stream\0" as *const u8 as *const ::core::ffi::c_char,
                        php_file_le_stream(),
                        php_file_le_pstream(),
                    ) as *mut php_stream;
                    if php_zend_type_core::ptr_is_present(stm.is_null()) {
                        let mut mem: *mut zend_string = _php_stream_copy_to_mem(
                            stm,
                            -(1 as ::core::ffi::c_int) as size_t,
                            0 as ::core::ffi::c_int != 0,
                        );
                        zval_ptr_dtor(parameter as *mut zval);
                        let mut __z: *mut zval = parameter;
                        let mut __s: *mut zend_string = if php_zend_type_core::ptr_is_present(mem.is_null()) {
                            mem
                        } else {
                            zend_empty_string as *mut zend_string
                        };
                        (*__z).value.str_0 = __s as *mut zend_string;
                        (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                        {
                            IS_INTERNED_STRING_EX
                        } else {
                            IS_STRING_EX
                        }) as uint32_t;
                    } else {
                        pdo_raise_impl_error(
                            (*stmt).dbh,
                            stmt,
                            b"HY105\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            b"Expected a stream resource\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        return 0 as ::core::ffi::c_int;
                    }
                }
                match (*var).sqltype as ::core::ffi::c_int & !(1 as ::core::ffi::c_int) {
                    SQL_ARRAY => {
                        let mut msg_1: *const ::core::ffi::c_char = b"Cannot bind to array field\0"
                            as *const u8 as *const ::core::ffi::c_char;
                        php_firebird_set_error(
                            (*stmt).dbh,
                            stmt,
                            b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                            strlen(
                                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                            ),
                            msg_1,
                            strlen(msg_1),
                        );
                        return 0 as ::core::ffi::c_int;
                    }
                    SQL_BLOB => {
                        if zval_get_type(parameter) as ::core::ffi::c_int == IS_NULL {
                            if !((*var).sqltype as ::core::ffi::c_int)
                                & 1 as ::core::ffi::c_int != 0
                            {
                                let mut msg_2: *const ::core::ffi::c_char = b"Parameter requires non-null value\0"
                                    as *const u8 as *const ::core::ffi::c_char;
                                php_firebird_set_error(
                                    (*stmt).dbh,
                                    stmt,
                                    b"HY105\0" as *const u8 as *const ::core::ffi::c_char,
                                    strlen(
                                        b"HY105\0" as *const u8 as *const ::core::ffi::c_char,
                                    ),
                                    msg_2,
                                    strlen(msg_2),
                                );
                                return 0 as ::core::ffi::c_int;
                            }
                            *(*var).sqlind = -(1 as ::core::ffi::c_int) as ISC_SHORT;
                            return 1 as ::core::ffi::c_int;
                        }
                        let mut quad: ISC_QUAD = php_get_isc_quad_from_sqldata(
                            (*var).sqldata,
                        );
                        if php_firebird_bind_blob(stmt, &raw mut quad, parameter)
                            != 0 as ::core::ffi::c_int
                        {
                            memcpy(
                                (*var).sqldata as *mut ::core::ffi::c_void,
                                &raw mut quad as *const ::core::ffi::c_void,
                                ::core::mem::size_of::<ISC_QUAD>() as size_t,
                            );
                            return 1 as ::core::ffi::c_int;
                        }
                        return 0 as ::core::ffi::c_int;
                    }
                    _ => {}
                }
                if (*var).sqltype as ::core::ffi::c_int & !(1 as ::core::ffi::c_int)
                    == SQL_BOOLEAN
                {
                    match zval_get_type(parameter) as ::core::ffi::c_int {
                        IS_LONG | IS_DOUBLE | IS_TRUE | IS_FALSE => {
                            *((*var).sqldata as *mut FB_BOOLEAN) = (if zend_is_true(
                                parameter,
                            ) as ::core::ffi::c_int != 0
                            {
                                FB_TRUE
                            } else {
                                FB_FALSE
                            }) as FB_BOOLEAN;
                        }
                        IS_STRING => {
                            let mut lval: zend_long = 0;
                            let mut dval: ::core::ffi::c_double = 0.;
                            if (*(*parameter).value.str_0).len == 0 as size_t {
                                *((*var).sqldata as *mut FB_BOOLEAN) = FB_FALSE
                                    as FB_BOOLEAN;
                            } else {
                                match is_numeric_string(
                                    &raw mut (*(*parameter).value.str_0).val
                                        as *mut ::core::ffi::c_char,
                                    (*(*parameter).value.str_0).len,
                                    &raw mut lval,
                                    &raw mut dval,
                                    0 as ::core::ffi::c_int != 0,
                                ) as ::core::ffi::c_int
                                {
                                    IS_LONG => {
                                        *((*var).sqldata as *mut FB_BOOLEAN) = (if lval
                                            != 0 as zend_long
                                        {
                                            FB_TRUE
                                        } else {
                                            FB_FALSE
                                        }) as FB_BOOLEAN;
                                    }
                                    IS_DOUBLE => {
                                        *((*var).sqldata as *mut FB_BOOLEAN) = (if dval
                                            != 0 as ::core::ffi::c_int as ::core::ffi::c_double
                                        {
                                            FB_TRUE
                                        } else {
                                            FB_FALSE
                                        }) as FB_BOOLEAN;
                                    }
                                    _ => {
                                        if zend_binary_strncasecmp(
                                            &raw mut (*(*parameter).value.str_0).val
                                                as *mut ::core::ffi::c_char,
                                            (*(*parameter).value.str_0).len,
                                            b"true\0" as *const u8 as *const ::core::ffi::c_char,
                                            4 as size_t,
                                            4 as size_t,
                                        ) == 0
                                        {
                                            *((*var).sqldata as *mut FB_BOOLEAN) = FB_TRUE
                                                as FB_BOOLEAN;
                                        } else if zend_binary_strncasecmp(
                                            &raw mut (*(*parameter).value.str_0).val
                                                as *mut ::core::ffi::c_char,
                                            (*(*parameter).value.str_0).len,
                                            b"false\0" as *const u8 as *const ::core::ffi::c_char,
                                            5 as size_t,
                                            5 as size_t,
                                        ) == 0
                                        {
                                            *((*var).sqldata as *mut FB_BOOLEAN) = FB_FALSE
                                                as FB_BOOLEAN;
                                        } else {
                                            let mut msg_3: *const ::core::ffi::c_char = b"Cannot convert string to boolean\0"
                                                as *const u8 as *const ::core::ffi::c_char;
                                            php_firebird_set_error(
                                                (*stmt).dbh,
                                                stmt,
                                                b"HY105\0" as *const u8 as *const ::core::ffi::c_char,
                                                strlen(
                                                    b"HY105\0" as *const u8 as *const ::core::ffi::c_char,
                                                ),
                                                msg_3,
                                                strlen(msg_3),
                                            );
                                            return 0 as ::core::ffi::c_int;
                                        }
                                    }
                                }
                            }
                        }
                        IS_NULL => {
                            *(*var).sqlind = -(1 as ::core::ffi::c_int) as ISC_SHORT;
                        }
                        _ => {
                            let mut msg_4: *const ::core::ffi::c_char = b"Binding arrays/objects is not supported\0"
                                as *const u8 as *const ::core::ffi::c_char;
                            php_firebird_set_error(
                                (*stmt).dbh,
                                stmt,
                                b"HY105\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(
                                    b"HY105\0" as *const u8 as *const ::core::ffi::c_char,
                                ),
                                msg_4,
                                strlen(msg_4),
                            );
                            return 0 as ::core::ffi::c_int;
                        }
                    }
                } else {
                    let mut force_null: ::core::ffi::c_int = 0;
                    let mut current_block_104: u64;
                    match zval_get_type(parameter) as ::core::ffi::c_int {
                        IS_LONG => {
                            (*var).sqltype = ((if ::core::mem::size_of::<zend_long>()
                                as usize == 8 as usize
                            {
                                SQL_INT64
                            } else {
                                SQL_LONG
                            })
                                | (*var).sqltype as ::core::ffi::c_int
                                    & 1 as ::core::ffi::c_int) as ISC_SHORT;
                            (*var).sqldata = &raw mut (*parameter).value.lval
                                as *mut ::core::ffi::c_void as *mut ISC_SCHAR;
                            (*var).sqllen = ::core::mem::size_of::<zend_long>()
                                as ISC_SHORT;
                            current_block_104 = 3575278370434307847;
                        }
                        IS_DOUBLE => {
                            (*var).sqltype = (SQL_DOUBLE
                                | (*var).sqltype as ::core::ffi::c_int
                                    & 1 as ::core::ffi::c_int) as ISC_SHORT;
                            (*var).sqldata = &raw mut (*parameter).value.dval
                                as *mut ::core::ffi::c_void as *mut ISC_SCHAR;
                            (*var).sqllen = ::core::mem::size_of::<
                                ::core::ffi::c_double,
                            >() as ISC_SHORT;
                            current_block_104 = 3575278370434307847;
                        }
                        IS_STRING => {
                            force_null = 0 as ::core::ffi::c_int;
                            match (*var).sqltype as ::core::ffi::c_int
                                & !(1 as ::core::ffi::c_int)
                            {
                                SQL_SHORT
                                | SQL_LONG
                                | SQL_INT64
                                | SQL_FLOAT
                                | SQL_DOUBLE
                                | SQL_TIMESTAMP
                                | SQL_TYPE_DATE
                                | SQL_TYPE_TIME => {
                                    force_null = ((*(*parameter).value.str_0).len
                                        == 0 as size_t) as ::core::ffi::c_int;
                                }
                                _ => {}
                            }
                            if php_zend_type_core::value_is_zero(force_null) {
                                (*var).sqltype = (SQL_TEXT
                                    | (*var).sqltype as ::core::ffi::c_int
                                        & 1 as ::core::ffi::c_int) as ISC_SHORT;
                                (*var).sqldata = &raw mut (*(*parameter).value.str_0).val
                                    as *mut ::core::ffi::c_char as *mut ISC_SCHAR;
                                (*var).sqllen = (*(*parameter).value.str_0).len
                                    as ISC_SHORT;
                                current_block_104 = 3575278370434307847;
                            } else {
                                current_block_104 = 132455797256353158;
                            }
                        }
                        IS_NULL => {
                            current_block_104 = 132455797256353158;
                        }
                        _ => {
                            let mut msg_6: *const ::core::ffi::c_char = b"Binding arrays/objects is not supported\0"
                                as *const u8 as *const ::core::ffi::c_char;
                            php_firebird_set_error(
                                (*stmt).dbh,
                                stmt,
                                b"HY105\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(
                                    b"HY105\0" as *const u8 as *const ::core::ffi::c_char,
                                ),
                                msg_6,
                                strlen(msg_6),
                            );
                            return 0 as ::core::ffi::c_int;
                        }
                    }
                    match current_block_104 {
                        132455797256353158 => {
                            if !((*var).sqltype as ::core::ffi::c_int)
                                & 1 as ::core::ffi::c_int != 0
                            {
                                let mut msg_5: *const ::core::ffi::c_char = b"Parameter requires non-null value\0"
                                    as *const u8 as *const ::core::ffi::c_char;
                                php_firebird_set_error(
                                    (*stmt).dbh,
                                    stmt,
                                    b"HY105\0" as *const u8 as *const ::core::ffi::c_char,
                                    strlen(
                                        b"HY105\0" as *const u8 as *const ::core::ffi::c_char,
                                    ),
                                    msg_5,
                                    strlen(msg_5),
                                );
                                return 0 as ::core::ffi::c_int;
                            }
                            *(*var).sqlind = -(1 as ::core::ffi::c_int) as ISC_SHORT;
                        }
                        _ => {}
                    }
                }
            }
        }
        5 => {
            if (*param).paramno == -(1 as ::core::ffi::c_int) as zend_long {
                return 0 as ::core::ffi::c_int;
            }
            if !(php_zend_type_core::value_is_nonzero((*param).is_param)) {
                if zval_get_type(&raw mut (*param).parameter) as ::core::ffi::c_int
                    == IS_REFERENCE
                {
                    parameter = &raw mut (*(*param).parameter.value.ref_0).val
                        as *mut zval;
                } else {
                    parameter = &raw mut (*param).parameter;
                }
                zval_ptr_dtor(parameter as *mut zval);
                (*parameter).u1.type_info = IS_NULL as uint32_t;
                return pdo_firebird_stmt_get_col(
                    stmt,
                    (*param).paramno as ::core::ffi::c_int,
                    parameter,
                    ::core::ptr::null_mut::<pdo_param_type>(),
                );
            }
        }
        _ => {}
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_firebird_stmt_set_attribute(
    mut stmt: *mut pdo_stmt_t,
    mut attr: zend_long,
    mut val: *mut zval,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_firebird_stmt = (*stmt).driver_data as *mut pdo_firebird_stmt;
    match attr {
        9 => {
            let mut str_val: *mut zend_string = zval_try_get_string(val as *mut zval);
            if php_zend_type_core::ptr_is_absent(str_val.is_null()) {
                return 0 as ::core::ffi::c_int;
            }
            if (*str_val).len
                >= ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize
            {
                zend_value_error(
                    b"Cursor name must not be longer than %zu bytes\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize)
                        .wrapping_sub(1 as usize),
                );
                zend_string_release(str_val as *mut zend_string);
                return 0 as ::core::ffi::c_int;
            }
            if isc_dsql_set_cursor_name(
                &raw mut (*(*S).H).isc_status as *mut ISC_STATUS,
                &raw mut (*S).stmt,
                &raw mut (*str_val).val as *mut ::core::ffi::c_char,
                0 as ::core::ffi::c_ushort,
            ) != 0
            {
                php_firebird_set_error(
                    (*stmt).dbh,
                    stmt,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    0 as size_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    0 as size_t,
                );
                zend_string_release(str_val as *mut zend_string);
                return 0 as ::core::ffi::c_int;
            }
            memcpy(
                &raw mut (*S).name as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                &raw mut (*str_val).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (*str_val).len.wrapping_add(1 as size_t),
            );
            zend_string_release(str_val as *mut zend_string);
        }
        _ => return 0 as ::core::ffi::c_int,
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_firebird_stmt_get_attribute(
    mut stmt: *mut pdo_stmt_t,
    mut attr: zend_long,
    mut val: *mut zval,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_firebird_stmt = (*stmt).driver_data as *mut pdo_firebird_stmt;
    match attr {
        9 => {
            if *(&raw mut (*S).name as *mut ::core::ffi::c_char) != 0 {
                let mut _s: *const ::core::ffi::c_char = &raw mut (*S).name
                    as *mut ::core::ffi::c_char;
                let mut __z: *mut zval = val;
                let mut __s: *mut zend_string = zend_string_init(
                    _s,
                    strlen(_s),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z).value.str_0 = __s as *mut zend_string;
                (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            } else {
                (*val).u1.type_info = IS_NULL as uint32_t;
            }
        }
        _ => return 0 as ::core::ffi::c_int,
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_firebird_stmt_cursor_closer(
    mut stmt: *mut pdo_stmt_t,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_firebird_stmt = (*stmt).driver_data as *mut pdo_firebird_stmt;
    if (*(&raw mut (*S).name as *mut ::core::ffi::c_char) as ::core::ffi::c_int != 0
        || php_zend_type_core::value_is_nonzero((*S).cursor_open() as ::core::ffi::c_int))
        && isc_dsql_free_statement(
            &raw mut (*(*S).H).isc_status as *mut ISC_STATUS,
            &raw mut (*S).stmt,
            DSQL_close as ::core::ffi::c_ushort,
        ) != 0
    {
        php_firebird_set_error(
            (*stmt).dbh,
            stmt,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
        return 0 as ::core::ffi::c_int;
    }
    *(&raw mut (*S).name as *mut ::core::ffi::c_char) = 0 as ::core::ffi::c_char;
    (*S).set_cursor_open(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub static mut firebird_stmt_methods: pdo_stmt_methods = unsafe {
    pdo_stmt_methods {
        dtor: Some(
            pdo_firebird_stmt_dtor
                as unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int,
        ),
        executer: Some(
            pdo_firebird_stmt_execute
                as unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int,
        ),
        fetcher: Some(
            pdo_firebird_stmt_fetch
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    pdo_fetch_orientation,
                    zend_long,
                ) -> ::core::ffi::c_int,
        ),
        describer: Some(
            pdo_firebird_stmt_describe
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        get_col: Some(
            pdo_firebird_stmt_get_col
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    ::core::ffi::c_int,
                    *mut zval,
                    *mut pdo_param_type,
                ) -> ::core::ffi::c_int,
        ),
        param_hook: Some(
            pdo_firebird_stmt_param_hook
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    *mut pdo_bound_param_data,
                    pdo_param_event,
                ) -> ::core::ffi::c_int,
        ),
        set_attribute: Some(
            pdo_firebird_stmt_set_attribute
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    zend_long,
                    *mut zval,
                ) -> ::core::ffi::c_int,
        ),
        get_attribute: Some(
            pdo_firebird_stmt_get_attribute
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    zend_long,
                    *mut zval,
                ) -> ::core::ffi::c_int,
        ),
        get_column_meta: Some(
            pdo_firebird_stmt_get_column_meta
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    zend_long,
                    *mut zval,
                ) -> ::core::ffi::c_int,
        ),
        next_rowset: None,
        cursor_closer: Some(
            pdo_firebird_stmt_cursor_closer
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
pub const USHRT_MAX: ::core::ffi::c_int = __SHRT_MAX__ * 2 as ::core::ffi::c_int
    + 1 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __SHRT_MAX__: ::core::ffi::c_int = 32767 as ::core::ffi::c_int;
