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
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> size_t;
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn add_next_index_long(arg: *mut zval, n: zend_long) -> zend_result;
    fn add_next_index_stringl(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
        length: size_t,
    ) -> zend_result;
    fn zend_strndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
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
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    static mut executor_globals: zend_executor_globals;
    fn ap_php_slprintf(
        buf: *mut ::core::ffi::c_char,
        len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
    fn php_pdo_parse_data_source(
        data_source: *const ::core::ffi::c_char,
        data_source_len: zend_ulong,
        parsed: *mut pdo_data_src_parser,
        nparams: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn php_pdo_get_exception() -> *mut zend_class_entry;
    fn pdo_raise_impl_error(
        dbh: *mut pdo_dbh_t,
        stmt: *mut pdo_stmt_t,
        sqlstate: *mut ::core::ffi::c_char,
        supp: *const ::core::ffi::c_char,
    );
    fn pdo_get_long_param(lval: *mut zend_long, value: *const zval) -> bool;
    fn pdo_get_bool_param(bval: *mut bool, value: *const zval) -> bool;
    fn pdo_throw_exception(
        driver_errcode: ::core::ffi::c_uint,
        driver_errmsg: *mut ::core::ffi::c_char,
        pdo_error: *mut pdo_error_type,
    );
    fn isc_attach_database(
        _: *mut ISC_STATUS,
        _: ::core::ffi::c_short,
        _: *const ISC_SCHAR,
        _: *mut isc_db_handle,
        _: ::core::ffi::c_short,
        _: *const ISC_SCHAR,
    ) -> ISC_STATUS;
    fn isc_commit_retaining(_: *mut ISC_STATUS, _: *mut isc_tr_handle) -> ISC_STATUS;
    fn isc_commit_transaction(_: *mut ISC_STATUS, _: *mut isc_tr_handle) -> ISC_STATUS;
    fn isc_detach_database(_: *mut ISC_STATUS, _: *mut isc_db_handle) -> ISC_STATUS;
    fn isc_dsql_allocate_statement(
        _: *mut ISC_STATUS,
        _: *mut isc_db_handle,
        _: *mut isc_stmt_handle,
    ) -> ISC_STATUS;
    fn isc_dsql_describe(
        _: *mut ISC_STATUS,
        _: *mut isc_stmt_handle,
        _: ::core::ffi::c_ushort,
        _: *mut XSQLDA,
    ) -> ISC_STATUS;
    fn isc_dsql_describe_bind(
        _: *mut ISC_STATUS,
        _: *mut isc_stmt_handle,
        _: ::core::ffi::c_ushort,
        _: *mut XSQLDA,
    ) -> ISC_STATUS;
    fn isc_dsql_execute2(
        _: *mut ISC_STATUS,
        _: *mut isc_tr_handle,
        _: *mut isc_stmt_handle,
        _: ::core::ffi::c_ushort,
        _: *const XSQLDA,
        _: *const XSQLDA,
    ) -> ISC_STATUS;
    fn isc_dsql_free_statement(
        _: *mut ISC_STATUS,
        _: *mut isc_stmt_handle,
        _: ::core::ffi::c_ushort,
    ) -> ISC_STATUS;
    fn isc_dsql_prepare(
        _: *mut ISC_STATUS,
        _: *mut isc_tr_handle,
        _: *mut isc_stmt_handle,
        _: ::core::ffi::c_ushort,
        _: *const ISC_SCHAR,
        _: ::core::ffi::c_ushort,
        _: *mut XSQLDA,
    ) -> ISC_STATUS;
    fn isc_dsql_sql_info(
        _: *mut ISC_STATUS,
        _: *mut isc_stmt_handle,
        _: ::core::ffi::c_short,
        _: *const ISC_SCHAR,
        _: ::core::ffi::c_short,
        _: *mut ISC_SCHAR,
    ) -> ISC_STATUS;
    fn fb_interpret(
        _: *mut ISC_SCHAR,
        _: ::core::ffi::c_uint,
        _: *mut *const ISC_STATUS,
    ) -> ISC_LONG;
    fn isc_rollback_transaction(_: *mut ISC_STATUS, _: *mut isc_tr_handle) -> ISC_STATUS;
    fn isc_start_transaction(
        _: *mut ISC_STATUS,
        _: *mut isc_tr_handle,
        _: ::core::ffi::c_short,
        ...
    ) -> ISC_STATUS;
    fn isc_sqlcode(_: *const ISC_STATUS) -> ISC_LONG;
    fn fb_sqlstate(_: *mut ::core::ffi::c_char, _: *const ISC_STATUS);
    fn isc_vax_integer(_: *const ISC_SCHAR, _: ::core::ffi::c_short) -> ISC_LONG;
    fn isc_version(
        _: *mut isc_db_handle,
        _: ISC_VERSION_CALLBACK,
        _: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn fb_ping(_: *mut ISC_STATUS, _: *mut isc_db_handle) -> ISC_STATUS;
    fn isc_get_client_version(_: *mut ISC_SCHAR);
    static firebird_stmt_methods: pdo_stmt_methods;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type ssize_t = isize;
pub type int32_t = __int32_t;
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
pub type pdo_case_conversion = ::core::ffi::c_uint;
pub const PDO_CASE_LOWER: pdo_case_conversion = 2;
pub const PDO_CASE_UPPER: pdo_case_conversion = 1;
pub const PDO_CASE_NATURAL: pdo_case_conversion = 0;
pub type pdo_placeholder_support = ::core::ffi::c_uint;
pub const PDO_PLACEHOLDER_POSITIONAL: pdo_placeholder_support = 2;
pub const PDO_PLACEHOLDER_NAMED: pdo_placeholder_support = 1;
pub const PDO_PLACEHOLDER_NONE: pdo_placeholder_support = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_data_src_parser {
    pub optname: *const ::core::ffi::c_char,
    pub optval: *mut ::core::ffi::c_char,
    pub freeme: ::core::ffi::c_int,
}
pub type FB_API_HANDLE = ::core::ffi::c_uint;
pub type ISC_STATUS = intptr_t;
pub type ISC_LONG = ::core::ffi::c_int;
pub type ISC_SHORT = ::core::ffi::c_short;
pub type ISC_SCHAR = ::core::ffi::c_char;
pub type isc_db_handle = FB_API_HANDLE;
pub type isc_stmt_handle = FB_API_HANDLE;
pub type isc_tr_handle = FB_API_HANDLE;
pub type ISC_VERSION_CALLBACK = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char) -> (),
>;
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
pub const PDO_FB_REPEATABLE_READ: C2RustUnnamed_18 = 1005;
pub const PDO_FB_SERIALIZABLE: C2RustUnnamed_18 = 1006;
pub const PDO_FB_READ_COMMITTED: C2RustUnnamed_18 = 1004;
pub const PDO_FB_WRITABLE_TRANSACTION: C2RustUnnamed_18 = 1007;
pub const PDO_FB_TRANSACTION_ISOLATION_LEVEL: C2RustUnnamed_18 = 1003;
pub const PDO_FB_ATTR_TIMESTAMP_FORMAT: C2RustUnnamed_18 = 1002;
pub const PDO_FB_ATTR_TIME_FORMAT: C2RustUnnamed_18 = 1001;
pub const PDO_FB_ATTR_DATE_FORMAT: C2RustUnnamed_18 = 1000;
pub const ttNone: FbTokenType = 0;
pub const ttBrokenComment: FbTokenType = 3;
pub const ttOther: FbTokenType = 7;
pub const ttString: FbTokenType = 4;
pub const ttComment: FbTokenType = 2;
pub const ttWhite: FbTokenType = 1;
pub const ttIdent: FbTokenType = 6;
pub type FbTokenType = ::core::ffi::c_uint;
pub const ttParamMark: FbTokenType = 5;
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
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
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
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
pub const PDO_DRIVER_API: ::core::ffi::c_int = 20240423 as ::core::ffi::c_int;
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
pub const DSQL_drop: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const isc_dpb_version1: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const isc_dpb_user_name: ::core::ffi::c_int = 28 as ::core::ffi::c_int;
pub const isc_dpb_password: ::core::ffi::c_int = 29 as ::core::ffi::c_int;
pub const isc_dpb_lc_ctype: ::core::ffi::c_int = 48 as ::core::ffi::c_int;
pub const isc_dpb_sql_role_name: ::core::ffi::c_int = 60 as ::core::ffi::c_int;
pub const isc_tpb_version3: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const isc_tpb_consistency: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const isc_tpb_concurrency: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const isc_tpb_read: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const isc_tpb_write: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const isc_tpb_read_committed: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
pub const isc_tpb_rec_version: ::core::ffi::c_int = 17 as ::core::ffi::c_int;
pub const isc_info_end: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const isc_info_req_select_count: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const isc_info_sql_stmt_type: ::core::ffi::c_int = 21 as ::core::ffi::c_int;
pub const isc_info_sql_records: ::core::ffi::c_int = 23 as ::core::ffi::c_int;
pub const PDO_FB_SQLDA_VERSION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PDO_FB_DIALECT: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const PDO_FIREBIRD_HANDLE_INITIALIZER: ::core::ffi::c_uint = 0
    as ::core::ffi::c_uint;
#[no_mangle]
pub static mut CHR_LETTER: ::core::ffi::c_char = 1 as ::core::ffi::c_char;
#[no_mangle]
pub static mut CHR_DIGIT: ::core::ffi::c_char = 2 as ::core::ffi::c_char;
#[no_mangle]
pub static mut CHR_IDENT: ::core::ffi::c_char = 4 as ::core::ffi::c_char;
#[no_mangle]
pub static mut CHR_QUOTE: ::core::ffi::c_char = 8 as ::core::ffi::c_char;
#[no_mangle]
pub static mut CHR_WHITE: ::core::ffi::c_char = 16 as ::core::ffi::c_char;
#[no_mangle]
pub static mut CHR_HEX: ::core::ffi::c_char = 32 as ::core::ffi::c_char;
#[no_mangle]
pub static mut CHR_INTRODUCER: ::core::ffi::c_char = 64 as ::core::ffi::c_char;
static mut classes_array: [::core::ffi::c_char; 128] = [
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    16 as ::core::ffi::c_int as ::core::ffi::c_char,
    16 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    16 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    16 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    8 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    4 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    8 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    38 as ::core::ffi::c_int as ::core::ffi::c_char,
    38 as ::core::ffi::c_int as ::core::ffi::c_char,
    38 as ::core::ffi::c_int as ::core::ffi::c_char,
    38 as ::core::ffi::c_int as ::core::ffi::c_char,
    38 as ::core::ffi::c_int as ::core::ffi::c_char,
    38 as ::core::ffi::c_int as ::core::ffi::c_char,
    38 as ::core::ffi::c_int as ::core::ffi::c_char,
    38 as ::core::ffi::c_int as ::core::ffi::c_char,
    38 as ::core::ffi::c_int as ::core::ffi::c_char,
    38 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    37 as ::core::ffi::c_int as ::core::ffi::c_char,
    37 as ::core::ffi::c_int as ::core::ffi::c_char,
    37 as ::core::ffi::c_int as ::core::ffi::c_char,
    37 as ::core::ffi::c_int as ::core::ffi::c_char,
    37 as ::core::ffi::c_int as ::core::ffi::c_char,
    37 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    68 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    37 as ::core::ffi::c_int as ::core::ffi::c_char,
    37 as ::core::ffi::c_int as ::core::ffi::c_char,
    37 as ::core::ffi::c_int as ::core::ffi::c_char,
    37 as ::core::ffi::c_int as ::core::ffi::c_char,
    37 as ::core::ffi::c_int as ::core::ffi::c_char,
    37 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
];
#[inline]
unsafe extern "C" fn php_firebird_classes(
    mut idx: ::core::ffi::c_char,
) -> ::core::ffi::c_char {
    let mut uidx: ::core::ffi::c_uchar = idx as ::core::ffi::c_uchar;
    if uidx as ::core::ffi::c_int > 127 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_char;
    }
    return classes_array[uidx as usize];
}
unsafe extern "C" fn php_firebird_get_token(
    mut begin: *mut *const ::core::ffi::c_char,
    mut end: *const ::core::ffi::c_char,
) -> FbTokenType {
    let mut ret: FbTokenType = ttNone;
    let mut p: *const ::core::ffi::c_char = *begin;
    let fresh6 = p;
    p = p.offset(1);
    let mut c: ::core::ffi::c_char = *fresh6;
    match c as ::core::ffi::c_int {
        58 | 63 => {
            ret = ttParamMark;
        }
        39 | 34 => {
            while p < end {
                let fresh7 = p;
                p = p.offset(1);
                if !(*fresh7 as ::core::ffi::c_int == c as ::core::ffi::c_int) {
                    continue;
                }
                ret = ttString;
                break;
            }
        }
        47 => {
            if p < end && *p as ::core::ffi::c_int == '*' as i32 {
                ret = ttBrokenComment;
                p = p.offset(1);
                while p < end {
                    let fresh8 = p;
                    p = p.offset(1);
                    if !(*fresh8 as ::core::ffi::c_int == '*' as i32 && p < end
                        && *p as ::core::ffi::c_int == '/' as i32)
                    {
                        continue;
                    }
                    p = p.offset(1);
                    ret = ttComment;
                    break;
                }
            } else {
                ret = ttOther;
            }
        }
        45 => {
            if p < end && *p as ::core::ffi::c_int == '-' as i32 {
                loop {
                    p = p.offset(1);
                    if !(p < end) {
                        break;
                    }
                    if *p as ::core::ffi::c_int == '\r' as i32 {
                        p = p.offset(1);
                        if p < end && *p as ::core::ffi::c_int == '\n' as i32 {
                            p = p.offset(1);
                        }
                        break;
                    } else if *p as ::core::ffi::c_int == '\n' as i32 {
                        break;
                    }
                }
                ret = ttComment;
            } else {
                ret = ttOther;
            }
        }
        _ => {
            if php_zend_type_core::flags_any_set(php_firebird_classes(c) as ::core::ffi::c_int, CHR_DIGIT as ::core::ffi::c_int)
            {
                while p < end
                    && php_zend_type_core::flags_any_set(php_firebird_classes(*p) as ::core::ffi::c_int, CHR_DIGIT as ::core::ffi::c_int)
                {
                    p = p.offset(1);
                }
                ret = ttOther;
            } else if php_zend_type_core::flags_any_set(php_firebird_classes(c) as ::core::ffi::c_int, CHR_IDENT as ::core::ffi::c_int)
            {
                while p < end
                    && php_zend_type_core::flags_any_set(php_firebird_classes(*p) as ::core::ffi::c_int, CHR_IDENT as ::core::ffi::c_int)
                {
                    p = p.offset(1);
                }
                ret = ttIdent;
            } else if php_zend_type_core::flags_any_set(php_firebird_classes(c) as ::core::ffi::c_int, CHR_WHITE as ::core::ffi::c_int)
            {
                while p < end
                    && php_zend_type_core::flags_any_set(php_firebird_classes(*p) as ::core::ffi::c_int, CHR_WHITE as ::core::ffi::c_int)
                {
                    p = p.offset(1);
                }
                ret = ttWhite;
            } else {
                while p < end
                    && php_firebird_classes(*p) as ::core::ffi::c_int
                        & (CHR_DIGIT as ::core::ffi::c_int
                            | CHR_IDENT as ::core::ffi::c_int
                            | CHR_WHITE as ::core::ffi::c_int) == 0
                    && *p as ::core::ffi::c_int != '/' as i32
                    && *p as ::core::ffi::c_int != '-' as i32
                    && *p as ::core::ffi::c_int != ':' as i32
                    && *p as ::core::ffi::c_int != '?' as i32
                    && *p as ::core::ffi::c_int != '\'' as i32
                    && *p as ::core::ffi::c_int != '"' as i32
                {
                    p = p.offset(1);
                }
                ret = ttOther;
            }
        }
    }
    *begin = p;
    return ret;
}
unsafe extern "C" fn php_firebird_preprocess(
    mut sql: *const zend_string,
    mut sql_out: *mut ::core::ffi::c_char,
    mut sql_out_len: *mut size_t,
    mut named_params: *mut HashTable,
) -> ::core::ffi::c_int {
    let mut passAsIs: bool = 1 as ::core::ffi::c_int != 0;
    let mut execBlock: bool = 0 as ::core::ffi::c_int != 0;
    let mut pindex: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    let mut pname: [::core::ffi::c_char; 254] = [0; 254];
    let mut ident: [::core::ffi::c_char; 253] = [0; 253];
    let mut ident2: [::core::ffi::c_char; 253] = [0; 253];
    let mut l: ::core::ffi::c_uint = 0;
    let mut p: *const ::core::ffi::c_char = &raw const (*sql).val
        as *const ::core::ffi::c_char;
    let mut end: *const ::core::ffi::c_char = (&raw const (*sql).val
        as *const ::core::ffi::c_char)
        .offset((*sql).len as isize);
    let mut start: *const ::core::ffi::c_char = p;
    let mut tok: FbTokenType = php_firebird_get_token(&raw mut p, end);
    let mut i: *const ::core::ffi::c_char = start;
    while p < end
        && (tok as ::core::ffi::c_uint
            == ttComment as ::core::ffi::c_int as ::core::ffi::c_uint
            || tok as ::core::ffi::c_uint
                == ttWhite as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        i = p;
        tok = php_firebird_get_token(&raw mut p, end);
    }
    if p >= end
        || tok as ::core::ffi::c_uint
            != ttIdent as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return 0 as ::core::ffi::c_int;
    }
    start = i;
    l = p.offset_from(i) as ::core::ffi::c_long as ::core::ffi::c_uint;
    if l > 252 as ::core::ffi::c_uint {
        return 0 as ::core::ffi::c_int;
    }
    memcpy(
        &raw mut ident as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        i as *const ::core::ffi::c_void,
        l as size_t,
    );
    ident[l as usize] = '\0' as i32 as ::core::ffi::c_char;
    if strcasecmp(
        &raw mut ident as *mut ::core::ffi::c_char,
        b"EXECUTE\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0
    {
        let mut i2: *const ::core::ffi::c_char = p;
        tok = php_firebird_get_token(&raw mut p, end);
        while p < end
            && (tok as ::core::ffi::c_uint
                == ttComment as ::core::ffi::c_int as ::core::ffi::c_uint
                || tok as ::core::ffi::c_uint
                    == ttWhite as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            i2 = p;
            tok = php_firebird_get_token(&raw mut p, end);
        }
        if p >= end
            || tok as ::core::ffi::c_uint
                != ttIdent as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return 0 as ::core::ffi::c_int;
        }
        l = p.offset_from(i2) as ::core::ffi::c_long as ::core::ffi::c_uint;
        if l > 252 as ::core::ffi::c_uint {
            return 0 as ::core::ffi::c_int;
        }
        memcpy(
            &raw mut ident2 as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            i2 as *const ::core::ffi::c_void,
            l as size_t,
        );
        ident2[l as usize] = '\0' as i32 as ::core::ffi::c_char;
        execBlock = strcasecmp(
            &raw mut ident2 as *mut ::core::ffi::c_char,
            b"BLOCK\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0;
        passAsIs = 0 as ::core::ffi::c_int != 0;
    } else {
        passAsIs = strcasecmp(
            &raw mut ident as *mut ::core::ffi::c_char,
            b"INSERT\0" as *const u8 as *const ::core::ffi::c_char,
        ) != 0
            && strcasecmp(
                &raw mut ident as *mut ::core::ffi::c_char,
                b"UPDATE\0" as *const u8 as *const ::core::ffi::c_char,
            ) != 0
            && strcasecmp(
                &raw mut ident as *mut ::core::ffi::c_char,
                b"DELETE\0" as *const u8 as *const ::core::ffi::c_char,
            ) != 0
            && strcasecmp(
                &raw mut ident as *mut ::core::ffi::c_char,
                b"MERGE\0" as *const u8 as *const ::core::ffi::c_char,
            ) != 0
            && strcasecmp(
                &raw mut ident as *mut ::core::ffi::c_char,
                b"SELECT\0" as *const u8 as *const ::core::ffi::c_char,
            ) != 0
            && strcasecmp(
                &raw mut ident as *mut ::core::ffi::c_char,
                b"WITH\0" as *const u8 as *const ::core::ffi::c_char,
            ) != 0;
    }
    if passAsIs {
        memcpy(
            sql_out as *mut ::core::ffi::c_void,
            &raw const (*sql).val as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            (*sql).len,
        );
        *sql_out.offset((*sql).len as isize) = '\0' as i32 as ::core::ffi::c_char;
        *sql_out_len = (*sql).len;
        return 1 as ::core::ffi::c_int;
    }
    let mut sql_out_p: *mut ::core::ffi::c_char = sql_out;
    memcpy(
        sql_out_p as *mut ::core::ffi::c_void,
        start as *const ::core::ffi::c_void,
        p.offset_from(start) as ::core::ffi::c_long as size_t,
    );
    sql_out_p = sql_out_p.offset(p.offset_from(start) as ::core::ffi::c_long as isize);
    while p < end {
        start = p;
        tok = php_firebird_get_token(&raw mut p, end);
        let mut current_block_90: u64;
        match tok as ::core::ffi::c_uint {
            5 => {
                let mut p_peek: *const ::core::ffi::c_char = p;
                tok = php_firebird_get_token(&raw mut p_peek, end);
                if tok as ::core::ffi::c_uint
                    == ttIdent as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    p = p_peek;
                    pindex += 1;
                    l = p.offset_from(start) as ::core::ffi::c_long
                        as ::core::ffi::c_uint;
                    if l > 253 as ::core::ffi::c_uint {
                        return 0 as ::core::ffi::c_int;
                    }
                    memcpy(
                        &raw mut pname as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        start as *const ::core::ffi::c_void,
                        l as size_t,
                    );
                    pname[l as usize] = '\0' as i32 as ::core::ffi::c_char;
                    if php_zend_type_core::ptr_is_present(named_params.is_null()) {
                        let mut tmp: zval = _zval_struct {
                            value: _zend_value { lval: 0 },
                            u1: C2RustUnnamed_0 { type_info: 0 },
                            u2: C2RustUnnamed { next: 0 },
                        };
                        let mut __z: *mut zval = &raw mut tmp;
                        (*__z).value.lval = pindex;
                        (*__z).u1.type_info = IS_LONG as uint32_t;
                        zend_hash_str_update(
                            named_params,
                            &raw mut pname as *mut ::core::ffi::c_char,
                            l as size_t,
                            &raw mut tmp,
                        );
                    }
                    let fresh5 = sql_out_p;
                    sql_out_p = sql_out_p.offset(1);
                    *fresh5 = '?' as i32 as ::core::ffi::c_char;
                } else {
                    if strncmp(
                        start,
                        b"?\0" as *const u8 as *const ::core::ffi::c_char,
                        1 as size_t,
                    ) != 0
                    {
                        return 0 as ::core::ffi::c_int;
                    }
                    pindex += 1;
                    memcpy(
                        sql_out_p as *mut ::core::ffi::c_void,
                        start as *const ::core::ffi::c_void,
                        p.offset_from(start) as ::core::ffi::c_long as size_t,
                    );
                    sql_out_p = sql_out_p
                        .offset(p.offset_from(start) as ::core::ffi::c_long as isize);
                }
                current_block_90 = 6367734732029634840;
            }
            6 => {
                if execBlock {
                    l = p.offset_from(start) as ::core::ffi::c_long
                        as ::core::ffi::c_uint;
                    if l > 252 as ::core::ffi::c_uint {
                        return 0 as ::core::ffi::c_int;
                    }
                    memcpy(
                        &raw mut ident as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        start as *const ::core::ffi::c_void,
                        l as size_t,
                    );
                    ident[l as usize] = '\0' as i32 as ::core::ffi::c_char;
                    if strcasecmp(
                        &raw mut ident as *mut ::core::ffi::c_char,
                        b"AS\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        memcpy(
                            sql_out_p as *mut ::core::ffi::c_void,
                            start as *const ::core::ffi::c_void,
                            end.offset_from(start) as ::core::ffi::c_long as size_t,
                        );
                        sql_out_p = sql_out_p
                            .offset(
                                end.offset_from(start) as ::core::ffi::c_long as isize,
                            );
                        *sql_out_p = '\0' as i32 as ::core::ffi::c_char;
                        *sql_out_len = sql_out_p.offset_from(sql_out)
                            as ::core::ffi::c_long as size_t;
                        return 1 as ::core::ffi::c_int;
                    }
                }
                current_block_90 = 4363297241019579754;
            }
            1 | 2 | 4 | 7 => {
                current_block_90 = 4363297241019579754;
            }
            3 => return 0 as ::core::ffi::c_int,
            0 => return 0 as ::core::ffi::c_int,
            _ => {
                current_block_90 = 6367734732029634840;
            }
        }
        match current_block_90 {
            4363297241019579754 => {
                memcpy(
                    sql_out_p as *mut ::core::ffi::c_void,
                    start as *const ::core::ffi::c_void,
                    p.offset_from(start) as ::core::ffi::c_long as size_t,
                );
                sql_out_p = sql_out_p
                    .offset(p.offset_from(start) as ::core::ffi::c_long as isize);
            }
            _ => {}
        }
    }
    *sql_out_p = '\0' as i32 as ::core::ffi::c_char;
    *sql_out_len = sql_out_p.offset_from(sql_out) as ::core::ffi::c_long as size_t;
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_firebird_set_error(
    mut dbh: *mut pdo_dbh_t,
    mut stmt: *mut pdo_stmt_t,
    mut state: *const ::core::ffi::c_char,
    state_len: size_t,
    mut msg: *const ::core::ffi::c_char,
    msg_len: size_t,
) {
    let mut current_block: u64;
    let error_code: *mut pdo_error_type = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        &raw mut (*stmt).error_code
    } else {
        &raw mut (*dbh).error_code
    };
    let mut H: *mut pdo_firebird_db_handle = (*dbh).driver_data
        as *mut pdo_firebird_db_handle;
    let mut einfo: *mut pdo_firebird_error_info = &raw mut (*H).einfo;
    let mut sqlcode: ::core::ffi::c_int = -(999 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_present((*einfo).errmsg.is_null()) {
        if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
            free((*einfo).errmsg as *mut ::core::ffi::c_void);
        } else {
            _efree((*einfo).errmsg as *mut ::core::ffi::c_void);
        };
        (*einfo).errmsg = ::core::ptr::null_mut::<::core::ffi::c_char>();
        (*einfo).errmsg_length = 0 as size_t;
    }
    if (*H).isc_status[0 as ::core::ffi::c_int as usize]
        == 1 as ::core::ffi::c_int as ISC_STATUS
        && (*H).isc_status[1 as ::core::ffi::c_int as usize] > 0 as ISC_STATUS
    {
        let mut buf: [::core::ffi::c_char; 512] = [0; 512];
        let mut buf_size: size_t = ::core::mem::size_of::<[::core::ffi::c_char; 512]>()
            as size_t;
        let mut read_len: size_t = 0 as size_t;
        let mut tmp_len: ssize_t = 0;
        let mut s: *const ISC_STATUS = &raw mut (*H).isc_status as *mut ISC_STATUS;
        sqlcode = isc_sqlcode(s) as ::core::ffi::c_int;
        while buf_size > read_len.wrapping_add(1 as size_t)
            && {
                tmp_len = fb_interpret(
                    (&raw mut buf as *mut ::core::ffi::c_char).offset(read_len as isize)
                        as *mut ISC_SCHAR,
                    buf_size.wrapping_sub(read_len).wrapping_sub(1 as size_t)
                        as ::core::ffi::c_uint,
                    &raw mut s,
                ) as ssize_t;
                php_zend_type_core::value_is_nonzero(tmp_len)
            } && php_zend_type_core::value_is_positive(tmp_len)
        {
            read_len = read_len.wrapping_add(tmp_len as size_t);
            let fresh0 = read_len;
            read_len = read_len.wrapping_add(1);
            buf[fresh0 as usize] = ' ' as i32 as ::core::ffi::c_char;
        }
        if php_zend_type_core::value_is_nonzero(read_len) {
            let fresh1 = read_len;
            read_len = read_len.wrapping_sub(1);
            buf[fresh1 as usize] = '\0' as i32 as ::core::ffi::c_char;
        }
        (*einfo).errmsg_length = read_len;
        (*einfo).errmsg = if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
            zend_strndup(&raw mut buf as *mut ::core::ffi::c_char, read_len)
        } else {
            _estrndup(&raw mut buf as *mut ::core::ffi::c_char, read_len)
        };
        let mut sqlstate: [::core::ffi::c_char; 6] = [0; 6];
        fb_sqlstate(
            &raw mut sqlstate as *mut ::core::ffi::c_char,
            &raw mut (*H).isc_status as *mut ISC_STATUS,
        );
        if strlen(&raw mut sqlstate as *mut ::core::ffi::c_char)
            < ::core::mem::size_of::<pdo_error_type>() as usize
        {
            strcpy(
                &raw mut *error_code as *mut ::core::ffi::c_char,
                &raw mut sqlstate as *mut ::core::ffi::c_char,
            );
            current_block = 171785358369293788;
        } else {
            current_block = 15089075282327824602;
        }
    } else {
        if php_zend_type_core::ptr_is_present(msg.is_null()) && php_zend_type_core::value_is_nonzero(msg_len) {
            (*einfo).errmsg_length = msg_len;
            (*einfo).errmsg = if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
                zend_strndup(msg, (*einfo).errmsg_length)
            } else {
                _estrndup(msg, (*einfo).errmsg_length)
            };
        }
        current_block = 15089075282327824602;
    }
    match current_block {
        15089075282327824602 => {
            if php_zend_type_core::ptr_is_present(state.is_null()) && php_zend_type_core::value_is_nonzero(state_len)
                && state_len < ::core::mem::size_of::<pdo_error_type>() as usize
            {
                memcpy(
                    &raw mut *error_code as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                    state as *const ::core::ffi::c_void,
                    state_len.wrapping_add(1 as size_t),
                );
            } else {
                memcpy(
                    &raw mut *error_code as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
                );
            }
        }
        _ => {}
    }
    (*einfo).sqlcode = sqlcode;
    if php_zend_type_core::ptr_is_absent((*dbh).methods.is_null()) {
        pdo_throw_exception(0 as ::core::ffi::c_uint, (*einfo).errmsg, error_code);
    }
}
unsafe extern "C" fn firebird_handle_closer(mut dbh: *mut pdo_dbh_t) {
    let mut H: *mut pdo_firebird_db_handle = (*dbh).driver_data
        as *mut pdo_firebird_db_handle;
    if php_zend_type_core::value_is_nonzero((*H).tr) {
        if (*dbh).auto_commit() {
            php_firebird_commit_transaction(dbh, false_0 != 0);
        } else {
            php_firebird_rollback_transaction(dbh);
        }
    }
    (*H).in_manually_txn = 0 as ::core::ffi::c_int != 0;
    if php_zend_type_core::value_is_nonzero((*H).db)
        && isc_detach_database(
            &raw mut (*H).isc_status as *mut ISC_STATUS,
            &raw mut (*H).db,
        ) != 0
    {
        php_firebird_set_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
    }
    if php_zend_type_core::ptr_is_present((*H).date_format.is_null()) {
        if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
            free((*H).date_format as *mut ::core::ffi::c_void);
        } else {
            _efree((*H).date_format as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::ptr_is_present((*H).time_format.is_null()) {
        if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
            free((*H).time_format as *mut ::core::ffi::c_void);
        } else {
            _efree((*H).time_format as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::ptr_is_present((*H).timestamp_format.is_null()) {
        if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
            free((*H).timestamp_format as *mut ::core::ffi::c_void);
        } else {
            _efree((*H).timestamp_format as *mut ::core::ffi::c_void);
        };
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
}
unsafe extern "C" fn firebird_handle_preparer(
    mut dbh: *mut pdo_dbh_t,
    mut sql: *mut zend_string,
    mut stmt: *mut pdo_stmt_t,
    mut driver_options: *mut zval,
) -> bool {
    let mut H: *mut pdo_firebird_db_handle = (*dbh).driver_data
        as *mut pdo_firebird_db_handle;
    let mut S: *mut pdo_firebird_stmt = ::core::ptr::null_mut::<pdo_firebird_stmt>();
    let mut np: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut current_block_22: u64;
    let mut s: isc_stmt_handle = PDO_FIREBIRD_HANDLE_INITIALIZER;
    let mut num_sqlda: XSQLDA = XSQLDA {
        version: 0,
        sqldaid: [0; 8],
        sqldabc: 0,
        sqln: 0,
        sqld: 0,
        sqlvar: [XSQLVAR {
            sqltype: 0,
            sqlscale: 0,
            sqlsubtype: 0,
            sqllen: 0,
            sqldata: ::core::ptr::null_mut::<ISC_SCHAR>(),
            sqlind: ::core::ptr::null_mut::<ISC_SHORT>(),
            sqlname_length: 0,
            sqlname: [0; 32],
            relname_length: 0,
            relname: [0; 32],
            ownname_length: 0,
            ownname: [0; 32],
            aliasname_length: 0,
            aliasname: [0; 32],
        }; 1],
    };
    static mut info: [::core::ffi::c_char; 1] = [
        isc_info_sql_stmt_type as ::core::ffi::c_char,
    ];
    let mut result: [::core::ffi::c_char; 8] = [0; 8];
    num_sqlda.version = PDO_FB_SQLDA_VERSION as ISC_SHORT;
    num_sqlda.sqln = 1 as ISC_SHORT;
    np = (if 0 != 0 {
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
    _zend_hash_init(np, 8 as uint32_t, None, 0 as ::core::ffi::c_int != 0);
    if !(php_firebird_alloc_prepare_stmt(dbh, sql, &raw mut num_sqlda, &raw mut s, np)
        == 0)
    {
        S = _ecalloc(
            1 as size_t,
            (::core::mem::size_of::<pdo_firebird_stmt>() as size_t)
                .wrapping_sub(::core::mem::size_of::<XSQLDA>() as size_t)
                .wrapping_add(
                    (::core::mem::size_of::<XSQLDA>() as size_t)
                        .wrapping_add(
                            ((num_sqlda.sqld as ::core::ffi::c_int
                                - 1 as ::core::ffi::c_int) as size_t)
                                .wrapping_mul(::core::mem::size_of::<XSQLVAR>() as size_t),
                        ),
                ),
        ) as *mut pdo_firebird_stmt;
        (*S).H = H;
        (*S).stmt = s;
        (*S).out_sqlda.version = PDO_FB_SQLDA_VERSION as ISC_SHORT;
        (*stmt).column_count = num_sqlda.sqld as int32_t;
        (*S).out_sqlda.sqln = (*stmt).column_count as ISC_SHORT;
        (*S).named_params = np;
        if !(isc_dsql_sql_info(
            &raw mut (*H).isc_status as *mut ISC_STATUS,
            &raw mut s,
            ::core::mem::size_of::<[::core::ffi::c_char; 1]>() as ::core::ffi::c_short,
            &raw const info as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as ::core::ffi::c_short,
            &raw mut result as *mut ISC_SCHAR,
        ) != 0)
        {
            (*S)
                .set_statement_type(
                    result[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_char,
                );
            if isc_dsql_describe(
                &raw mut (*H).isc_status as *mut ISC_STATUS,
                &raw mut s,
                PDO_FB_SQLDA_VERSION as ::core::ffi::c_ushort,
                &raw mut (*S).out_sqlda,
            ) != 0
            {
                php_firebird_set_error(
                    dbh,
                    ::core::ptr::null_mut::<pdo_stmt_t>(),
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    0 as size_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    0 as size_t,
                );
            } else if !(isc_dsql_describe_bind(
                &raw mut (*H).isc_status as *mut ISC_STATUS,
                &raw mut s,
                PDO_FB_SQLDA_VERSION as ::core::ffi::c_ushort,
                &raw mut num_sqlda,
            ) != 0)
            {
                if php_zend_type_core::value_is_nonzero(num_sqlda.sqld) {
                    (*S).in_sqlda = _ecalloc(
                        1 as size_t,
                        (::core::mem::size_of::<XSQLDA>() as size_t)
                            .wrapping_add(
                                ((num_sqlda.sqld as ::core::ffi::c_int
                                    - 1 as ::core::ffi::c_int) as size_t)
                                    .wrapping_mul(::core::mem::size_of::<XSQLVAR>() as size_t),
                            ),
                    ) as *mut XSQLDA;
                    (*(*S).in_sqlda).version = PDO_FB_SQLDA_VERSION as ISC_SHORT;
                    (*(*S).in_sqlda).sqln = num_sqlda.sqld;
                    if isc_dsql_describe_bind(
                        &raw mut (*H).isc_status as *mut ISC_STATUS,
                        &raw mut s,
                        PDO_FB_SQLDA_VERSION as ::core::ffi::c_ushort,
                        (*S).in_sqlda,
                    ) != 0
                    {
                        current_block_22 = 13550086250199790493;
                    } else {
                        let mut i: ::core::ffi::c_uint = 0;
                        let mut var: *mut XSQLVAR = ::core::ptr::null_mut::<XSQLVAR>();
                        i = 0 as ::core::ffi::c_uint;
                        var = &raw mut (*(*S).in_sqlda).sqlvar as *mut XSQLVAR;
                        while i < (*(*S).in_sqlda).sqld as ::core::ffi::c_uint {
                            (*var).sqltype = ((*var).sqltype as ::core::ffi::c_int
                                | 1 as ::core::ffi::c_int) as ISC_SHORT;
                            i = i.wrapping_add(1);
                            var = var.offset(1);
                        }
                        current_block_22 = 9828876828309294594;
                    }
                } else {
                    current_block_22 = 9828876828309294594;
                }
                match current_block_22 {
                    13550086250199790493 => {}
                    _ => {
                        (*stmt).driver_data = S as *mut ::core::ffi::c_void;
                        (*stmt).methods = &raw const firebird_stmt_methods;
                        (*stmt)
                            .set_supports_placeholders(
                                PDO_PLACEHOLDER_POSITIONAL as ::core::ffi::c_int as uint16_t
                                    as uint16_t,
                            );
                        return true_0 != 0;
                    }
                }
            }
        }
    }
    php_firebird_set_error(
        dbh,
        ::core::ptr::null_mut::<pdo_stmt_t>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as size_t,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as size_t,
    );
    zend_hash_destroy(np);
    if 0 != 0 {
        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
            _efree_8(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
            _efree_16(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
            _efree_24(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
            _efree_32(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
            _efree_40(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
            _efree_48(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
            _efree_56(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
            _efree_64(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
            _efree_80(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
            _efree_96(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
            _efree_112(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
            _efree_128(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
            _efree_160(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
            _efree_192(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
            _efree_224(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
            _efree_256(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
            _efree_320(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
            _efree_384(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
            _efree_448(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
            _efree_512(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
            _efree_640(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
            _efree_768(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
            _efree_896(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
            _efree_1024(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
            _efree_1280(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
            _efree_1536(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
            _efree_1792(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
            _efree_2048(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
            _efree_2560(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
            _efree_3072(np as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _efree_large(
                np as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<HashTable>() as size_t,
            );
        } else {
            _efree_huge(
                np as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<HashTable>() as size_t,
            );
        }
    } else {
        _efree(np as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(S.is_null()) {
        if php_zend_type_core::ptr_is_present((*S).in_sqlda.is_null()) {
            _efree((*S).in_sqlda as *mut ::core::ffi::c_void);
        }
        _efree(S as *mut ::core::ffi::c_void);
    }
    return false_0 != 0;
}
unsafe extern "C" fn firebird_handle_doer(
    mut dbh: *mut pdo_dbh_t,
    mut sql: *const zend_string,
) -> zend_long {
    let mut current_block: u64;
    let mut H: *mut pdo_firebird_db_handle = (*dbh).driver_data
        as *mut pdo_firebird_db_handle;
    let mut stmt: isc_stmt_handle = PDO_FIREBIRD_HANDLE_INITIALIZER;
    static mut info_count: [::core::ffi::c_char; 1] = [
        isc_info_sql_records as ::core::ffi::c_char,
    ];
    let mut result: [::core::ffi::c_char; 64] = [0; 64];
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut in_sqlda: XSQLDA = XSQLDA {
        version: 0,
        sqldaid: [0; 8],
        sqldabc: 0,
        sqln: 0,
        sqld: 0,
        sqlvar: [XSQLVAR {
            sqltype: 0,
            sqlscale: 0,
            sqlsubtype: 0,
            sqllen: 0,
            sqldata: ::core::ptr::null_mut::<ISC_SCHAR>(),
            sqlind: ::core::ptr::null_mut::<ISC_SHORT>(),
            sqlname_length: 0,
            sqlname: [0; 32],
            relname_length: 0,
            relname: [0; 32],
            ownname_length: 0,
            ownname: [0; 32],
            aliasname_length: 0,
            aliasname: [0; 32],
        }; 1],
    };
    let mut out_sqlda: XSQLDA = XSQLDA {
        version: 0,
        sqldaid: [0; 8],
        sqldabc: 0,
        sqln: 0,
        sqld: 0,
        sqlvar: [XSQLVAR {
            sqltype: 0,
            sqlscale: 0,
            sqlsubtype: 0,
            sqllen: 0,
            sqldata: ::core::ptr::null_mut::<ISC_SCHAR>(),
            sqlind: ::core::ptr::null_mut::<ISC_SHORT>(),
            sqlname_length: 0,
            sqlname: [0; 32],
            relname_length: 0,
            relname: [0; 32],
            ownname_length: 0,
            ownname: [0; 32],
            aliasname_length: 0,
            aliasname: [0; 32],
        }; 1],
    };
    out_sqlda.version = PDO_FB_SQLDA_VERSION as ISC_SHORT;
    in_sqlda.version = out_sqlda.version;
    out_sqlda.sqld = 0 as ISC_SHORT;
    in_sqlda.sqld = out_sqlda.sqld;
    out_sqlda.sqln = 1 as ISC_SHORT;
    if php_firebird_alloc_prepare_stmt(
        dbh,
        sql,
        &raw mut out_sqlda,
        &raw mut stmt,
        ::core::ptr::null_mut::<HashTable>(),
    ) == 0
    {
        return -(1 as ::core::ffi::c_int) as zend_long;
    }
    if isc_dsql_execute2(
        &raw mut (*H).isc_status as *mut ISC_STATUS,
        &raw mut (*H).tr,
        &raw mut stmt,
        PDO_FB_SQLDA_VERSION as ::core::ffi::c_ushort,
        &raw mut in_sqlda,
        &raw mut out_sqlda,
    ) != 0
    {
        php_firebird_set_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
        ret = -(1 as ::core::ffi::c_int);
    } else if isc_dsql_sql_info(
        &raw mut (*H).isc_status as *mut ISC_STATUS,
        &raw mut stmt,
        ::core::mem::size_of::<[::core::ffi::c_char; 1]>() as ::core::ffi::c_short,
        &raw const info_count as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 64]>() as ::core::ffi::c_short,
        &raw mut result as *mut ISC_SCHAR,
    ) != 0
    {
        php_firebird_set_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
        ret = -(1 as ::core::ffi::c_int);
    } else {
        if result[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
            == isc_info_sql_records
        {
            let mut i: ::core::ffi::c_uint = 3 as ::core::ffi::c_uint;
            let mut result_size: ::core::ffi::c_uint = isc_vax_integer(
                (&raw mut result as *mut ::core::ffi::c_char)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                2 as ::core::ffi::c_short,
            ) as ::core::ffi::c_uint;
            if result_size as usize
                > ::core::mem::size_of::<[::core::ffi::c_char; 64]>() as usize
            {
                ret = -(1 as ::core::ffi::c_int);
                current_block = 7385952533252498034;
            } else {
                loop {
                    if !(i < result_size
                        && result[i as usize] as ::core::ffi::c_int != isc_info_end)
                    {
                        current_block = 2668756484064249700;
                        break;
                    }
                    let mut len: ::core::ffi::c_short = isc_vax_integer(
                        (&raw mut result as *mut ::core::ffi::c_char)
                            .offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize)
                            as *mut ::core::ffi::c_char,
                        2 as ::core::ffi::c_short,
                    ) as ::core::ffi::c_short;
                    if php_zend_type_core::value_is_not_one(len as ::core::ffi::c_int)
                        && len as ::core::ffi::c_int != 2 as ::core::ffi::c_int
                        && len as ::core::ffi::c_int != 4 as ::core::ffi::c_int
                    {
                        ret = -(1 as ::core::ffi::c_int);
                        current_block = 7385952533252498034;
                        break;
                    } else {
                        if result[i as usize] as ::core::ffi::c_int
                            != isc_info_req_select_count
                        {
                            ret
                                += isc_vax_integer(
                                    (&raw mut result as *mut ::core::ffi::c_char)
                                        .offset(i.wrapping_add(3 as ::core::ffi::c_uint) as isize)
                                        as *mut ::core::ffi::c_char,
                                    len,
                                ) as ::core::ffi::c_int;
                        }
                        i = i
                            .wrapping_add(
                                (len as ::core::ffi::c_int + 3 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uint,
                            );
                    }
                }
            }
        } else {
            current_block = 2668756484064249700;
        }
        match current_block {
            7385952533252498034 => {}
            _ => {
                if php_zend_type_core::value_is_nonzero((*dbh).auto_commit() as ::core::ffi::c_int)
                    && !(*H).in_manually_txn
                {
                    if !php_firebird_commit_transaction(dbh, true_0 != 0) {
                        ret = -(1 as ::core::ffi::c_int);
                    }
                }
            }
        }
    }
    if isc_dsql_free_statement(
        &raw mut (*H).isc_status as *mut ISC_STATUS,
        &raw mut stmt,
        DSQL_drop as ::core::ffi::c_ushort,
    ) != 0
    {
        php_firebird_set_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
    }
    return ret as zend_long;
}
unsafe extern "C" fn firebird_handle_quoter(
    mut dbh: *mut pdo_dbh_t,
    mut unquoted: *const zend_string,
    mut paramtype: pdo_param_type,
) -> *mut zend_string {
    let mut qcount: size_t = 0 as size_t;
    let mut co: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut l: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut c: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut quotedlen: size_t = 0;
    let mut quoted_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::value_is_zero((*unquoted).len) {
        return zend_string_init(
            b"''\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"''\0" as *const u8 as *const ::core::ffi::c_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    }
    let end: *const ::core::ffi::c_char = (&raw const (*unquoted).val
        as *const ::core::ffi::c_char)
        .offset((*unquoted).len as isize);
    co = &raw const (*unquoted).val as *const ::core::ffi::c_char;
    while co < end {
        if *co as ::core::ffi::c_int == '\'' as i32 {
            qcount = qcount.wrapping_add(1);
        }
        co = co.offset(1);
    }
    if ((*unquoted).len.wrapping_add(2 as size_t)
        > (18446744073709551615 as size_t)
            .wrapping_sub(
                (24 as size_t)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
            .wrapping_sub(qcount)) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    quotedlen = (*unquoted).len.wrapping_add(qcount).wrapping_add(2 as size_t);
    quoted_str = zend_string_alloc(quotedlen, 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
    c = &raw mut (*quoted_str).val as *mut ::core::ffi::c_char;
    let fresh2 = c;
    c = c.offset(1);
    *fresh2 = '\'' as i32 as ::core::ffi::c_char;
    l = &raw const (*unquoted).val as *const ::core::ffi::c_char;
    while l < end {
        let fresh3 = c;
        c = c.offset(1);
        *fresh3 = *l;
        if *l as ::core::ffi::c_int == '\'' as i32 {
            let fresh4 = c;
            c = c.offset(1);
            *fresh4 = '\'' as i32 as ::core::ffi::c_char;
        }
        l = l.offset(1);
    }
    *(&raw mut (*quoted_str).val as *mut ::core::ffi::c_char)
        .offset(quotedlen.wrapping_sub(1 as size_t) as isize) = '\'' as i32
        as ::core::ffi::c_char;
    *(&raw mut (*quoted_str).val as *mut ::core::ffi::c_char)
        .offset(quotedlen as isize) = '\0' as i32 as ::core::ffi::c_char;
    return quoted_str;
}
unsafe extern "C" fn php_firebird_begin_transaction(
    mut dbh: *mut pdo_dbh_t,
    mut is_auto_commit_txn: bool,
) -> bool {
    let mut H: *mut pdo_firebird_db_handle = (*dbh).driver_data
        as *mut pdo_firebird_db_handle;
    let mut tpb: [::core::ffi::c_char; 4] = [
        isc_tpb_version3 as ::core::ffi::c_char,
        0,
        0,
        0,
    ];
    let mut tpb_size: size_t = 0;
    tpb[1 as ::core::ffi::c_int as usize] = (if (*H).is_writable_txn
        as ::core::ffi::c_int != 0
    {
        isc_tpb_write
    } else {
        isc_tpb_read
    }) as ::core::ffi::c_char;
    if is_auto_commit_txn {
        tpb[2 as ::core::ffi::c_int as usize] = isc_tpb_read_committed
            as ::core::ffi::c_char;
        tpb[3 as ::core::ffi::c_int as usize] = isc_tpb_rec_version
            as ::core::ffi::c_char;
        tpb_size = 4 as size_t;
    } else {
        match (*H).txn_isolation_level {
            1004 => {
                tpb[2 as ::core::ffi::c_int as usize] = isc_tpb_read_committed
                    as ::core::ffi::c_char;
                tpb[3 as ::core::ffi::c_int as usize] = isc_tpb_rec_version
                    as ::core::ffi::c_char;
                tpb_size = 4 as size_t;
            }
            1006 => {
                tpb[2 as ::core::ffi::c_int as usize] = isc_tpb_consistency
                    as ::core::ffi::c_char;
                tpb_size = 3 as size_t;
            }
            1005 | _ => {
                tpb[2 as ::core::ffi::c_int as usize] = isc_tpb_concurrency
                    as ::core::ffi::c_char;
                tpb_size = 3 as size_t;
            }
        }
    }
    if isc_start_transaction(
        &raw mut (*H).isc_status as *mut ISC_STATUS,
        &raw mut (*H).tr,
        1 as ::core::ffi::c_short,
        &raw mut (*H).db,
        tpb_size,
        &raw mut tpb as *mut ::core::ffi::c_char,
    ) != 0
    {
        php_firebird_set_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn firebird_handle_manually_begin(mut dbh: *mut pdo_dbh_t) -> bool {
    let mut H: *mut pdo_firebird_db_handle = (*dbh).driver_data
        as *mut pdo_firebird_db_handle;
    if php_zend_type_core::value_is_nonzero((*dbh).auto_commit() as ::core::ffi::c_int) && php_zend_type_core::value_is_nonzero((*H).tr) {
        if !php_firebird_commit_transaction(dbh, false_0 != 0) {
            return false_0 != 0;
        }
    }
    if !php_firebird_begin_transaction(dbh, false_0 != 0) {
        return false_0 != 0;
    }
    (*H).in_manually_txn = 1 as ::core::ffi::c_int != 0;
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_firebird_commit_transaction(
    mut dbh: *mut pdo_dbh_t,
    mut retain: bool,
) -> bool {
    let mut H: *mut pdo_firebird_db_handle = (*dbh).driver_data
        as *mut pdo_firebird_db_handle;
    if retain {
        if isc_commit_retaining(
            &raw mut (*H).isc_status as *mut ISC_STATUS,
            &raw mut (*H).tr,
        ) != 0
        {
            php_firebird_set_error(
                dbh,
                ::core::ptr::null_mut::<pdo_stmt_t>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                0 as size_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
                0 as size_t,
            );
            return false_0 != 0;
        }
    } else if isc_commit_transaction(
        &raw mut (*H).isc_status as *mut ISC_STATUS,
        &raw mut (*H).tr,
    ) != 0
    {
        php_firebird_set_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn firebird_handle_manually_commit(mut dbh: *mut pdo_dbh_t) -> bool {
    let mut H: *mut pdo_firebird_db_handle = (*dbh).driver_data
        as *mut pdo_firebird_db_handle;
    if !php_firebird_commit_transaction(dbh, false_0 != 0) {
        return false_0 != 0;
    }
    if (*dbh).auto_commit() {
        if !php_firebird_begin_transaction(dbh, true_0 != 0) {
            return false_0 != 0;
        }
    }
    (*H).in_manually_txn = 0 as ::core::ffi::c_int != 0;
    return true_0 != 0;
}
unsafe extern "C" fn php_firebird_rollback_transaction(mut dbh: *mut pdo_dbh_t) -> bool {
    let mut H: *mut pdo_firebird_db_handle = (*dbh).driver_data
        as *mut pdo_firebird_db_handle;
    if isc_rollback_transaction(
        &raw mut (*H).isc_status as *mut ISC_STATUS,
        &raw mut (*H).tr,
    ) != 0
    {
        php_firebird_set_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn firebird_handle_manually_rollback(mut dbh: *mut pdo_dbh_t) -> bool {
    let mut H: *mut pdo_firebird_db_handle = (*dbh).driver_data
        as *mut pdo_firebird_db_handle;
    if !php_firebird_rollback_transaction(dbh) {
        return false_0 != 0;
    }
    if (*dbh).auto_commit() {
        if !php_firebird_begin_transaction(dbh, true_0 != 0) {
            return false_0 != 0;
        }
    }
    (*H).in_manually_txn = 0 as ::core::ffi::c_int != 0;
    return true_0 != 0;
}
unsafe extern "C" fn php_firebird_alloc_prepare_stmt(
    mut dbh: *mut pdo_dbh_t,
    mut sql: *const zend_string,
    mut out_sqlda: *mut XSQLDA,
    mut s: *mut isc_stmt_handle,
    mut named_params: *mut HashTable,
) -> ::core::ffi::c_int {
    let mut H: *mut pdo_firebird_db_handle = (*dbh).driver_data
        as *mut pdo_firebird_db_handle;
    let mut new_sql: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut new_sql_len: size_t = 0;
    if isc_dsql_allocate_statement(
        &raw mut (*H).isc_status as *mut ISC_STATUS,
        &raw mut (*H).db,
        s,
    ) != 0
    {
        php_firebird_set_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
        return 0 as ::core::ffi::c_int;
    }
    new_sql = (if 0 != 0 {
        if (*sql).len.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if (*sql).len.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if (*sql).len.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large((*sql).len.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge((*sql).len.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc((*sql).len.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    *new_sql.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
        as ::core::ffi::c_char;
    if php_firebird_preprocess(sql, new_sql, &raw mut new_sql_len, named_params) == 0 {
        php_firebird_set_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            b"07000\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"07000\0" as *const u8 as *const ::core::ffi::c_char),
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
        _efree(new_sql as *mut ::core::ffi::c_void);
        return 0 as ::core::ffi::c_int;
    }
    if isc_dsql_prepare(
        &raw mut (*H).isc_status as *mut ISC_STATUS,
        &raw mut (*H).tr,
        s,
        new_sql_len as ::core::ffi::c_ushort,
        new_sql,
        (*H).sql_dialect() as ::core::ffi::c_ushort,
        out_sqlda,
    ) != 0
    {
        php_firebird_set_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
        _efree(new_sql as *mut ::core::ffi::c_void);
        return 0 as ::core::ffi::c_int;
    }
    _efree(new_sql as *mut ::core::ffi::c_void);
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_firebird_set_attribute(
    mut dbh: *mut pdo_dbh_t,
    mut attr: zend_long,
    mut val: *mut zval,
) -> bool {
    let mut H: *mut pdo_firebird_db_handle = (*dbh).driver_data
        as *mut pdo_firebird_db_handle;
    let mut bval: bool = false;
    let mut lval: zend_long = 0;
    match attr {
        0 => {
            if !pdo_get_bool_param(&raw mut bval, val) {
                return false_0 != 0;
            }
            if (*H).in_manually_txn {
                pdo_raise_impl_error(
                    dbh,
                    ::core::ptr::null_mut::<pdo_stmt_t>(),
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    b"Cannot change autocommit mode while a transaction is already open\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return false_0 != 0;
            }
            if (*dbh).auto_commit() as ::core::ffi::c_int ^ bval as ::core::ffi::c_int
                != 0
            {
                if bval {
                    if php_zend_type_core::value_is_zero((*H).tr) {
                        if !php_firebird_begin_transaction(dbh, true_0 != 0) {
                            return false_0 != 0;
                        }
                    }
                } else if php_zend_type_core::value_is_nonzero((*H).tr) {
                    if !php_firebird_commit_transaction(dbh, false_0 != 0) {
                        return false_0 != 0;
                    }
                }
                (*dbh).set_auto_commit(bval as bool);
            }
            return true_0 != 0;
        }
        14 => {
            if !pdo_get_bool_param(&raw mut bval, val) {
                return false_0 != 0;
            }
            (*H)
                .set_fetch_table_names(
                    bval as ::core::ffi::c_uint as ::core::ffi::c_uint,
                );
            return true_0 != 0;
        }
        1000 => {
            let mut str: *mut zend_string = zval_try_get_string(val as *mut zval);
            if php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                return false_0 != 0;
            }
            if php_zend_type_core::ptr_is_present((*H).date_format.is_null()) {
                if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
                    free((*H).date_format as *mut ::core::ffi::c_void);
                } else {
                    _efree((*H).date_format as *mut ::core::ffi::c_void);
                };
                (*H).date_format = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            (*H).date_format = if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
                zend_strndup(&raw mut (*str).val as *mut ::core::ffi::c_char, (*str).len)
            } else {
                _estrndup(&raw mut (*str).val as *mut ::core::ffi::c_char, (*str).len)
            };
            zend_string_release_ex(
                str as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            return true_0 != 0;
        }
        1001 => {
            let mut str_0: *mut zend_string = zval_try_get_string(val as *mut zval);
            if php_zend_type_core::ptr_is_absent(str_0.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                return false_0 != 0;
            }
            if php_zend_type_core::ptr_is_present((*H).time_format.is_null()) {
                if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
                    free((*H).time_format as *mut ::core::ffi::c_void);
                } else {
                    _efree((*H).time_format as *mut ::core::ffi::c_void);
                };
                (*H).time_format = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            (*H).time_format = if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
                zend_strndup(
                    &raw mut (*str_0).val as *mut ::core::ffi::c_char,
                    (*str_0).len,
                )
            } else {
                _estrndup(
                    &raw mut (*str_0).val as *mut ::core::ffi::c_char,
                    (*str_0).len,
                )
            };
            zend_string_release_ex(
                str_0 as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            return true_0 != 0;
        }
        1002 => {
            let mut str_1: *mut zend_string = zval_try_get_string(val as *mut zval);
            if php_zend_type_core::ptr_is_absent(str_1.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                return false_0 != 0;
            }
            if php_zend_type_core::ptr_is_present((*H).timestamp_format.is_null()) {
                if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
                    free((*H).timestamp_format as *mut ::core::ffi::c_void);
                } else {
                    _efree((*H).timestamp_format as *mut ::core::ffi::c_void);
                };
                (*H).timestamp_format = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            (*H).timestamp_format = if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int)
            {
                zend_strndup(
                    &raw mut (*str_1).val as *mut ::core::ffi::c_char,
                    (*str_1).len,
                )
            } else {
                _estrndup(
                    &raw mut (*str_1).val as *mut ::core::ffi::c_char,
                    (*str_1).len,
                )
            };
            zend_string_release_ex(
                str_1 as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            return true_0 != 0;
        }
        1003 => {
            if !pdo_get_long_param(&raw mut lval, val) {
                return false_0 != 0;
            }
            if (*H).in_manually_txn {
                pdo_raise_impl_error(
                    dbh,
                    ::core::ptr::null_mut::<pdo_stmt_t>(),
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    b"Cannot change transaction isolation level while a transaction is already open\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return false_0 != 0;
            }
            if (*H).txn_isolation_level != lval as zend_ulong {
                if lval == PDO_FB_READ_COMMITTED as ::core::ffi::c_int as zend_long
                    || lval == PDO_FB_REPEATABLE_READ as ::core::ffi::c_int as zend_long
                    || lval == PDO_FB_SERIALIZABLE as ::core::ffi::c_int as zend_long
                {
                    (*H).txn_isolation_level = lval as zend_ulong;
                } else {
                    zend_value_error(
                        b"Pdo\\Firebird::TRANSACTION_ISOLATION_LEVEL must be a valid transaction isolation level (Pdo\\Firebird::READ_COMMITTED, Pdo\\Firebird::REPEATABLE_READ, or Pdo\\Firebird::SERIALIZABLE)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return false_0 != 0;
                }
            }
            return true_0 != 0;
        }
        1007 => {
            if !pdo_get_bool_param(&raw mut bval, val) {
                return false_0 != 0;
            }
            if (*H).in_manually_txn {
                pdo_raise_impl_error(
                    dbh,
                    ::core::ptr::null_mut::<pdo_stmt_t>(),
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    b"Cannot change access mode while a transaction is already open\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return false_0 != 0;
            }
            if (*H).is_writable_txn as ::core::ffi::c_int != bval as ::core::ffi::c_int {
                (*H).is_writable_txn = bval;
                if (*dbh).auto_commit() {
                    if php_zend_type_core::value_is_nonzero((*H).tr) {
                        if !php_firebird_commit_transaction(dbh, false_0 != 0) {
                            (*H).is_writable_txn = !bval;
                            return false_0 != 0;
                        }
                    }
                    if !php_firebird_begin_transaction(dbh, true_0 != 0) {
                        (*H).is_writable_txn = !bval;
                        return false_0 != 0;
                    }
                }
            }
            return true_0 != 0;
        }
        _ => {}
    }
    return false_0 != 0;
}
pub const INFO_BUF_LEN: ::core::ffi::c_int = 512 as ::core::ffi::c_int;
unsafe extern "C" fn php_firebird_info_cb(
    mut arg: *mut ::core::ffi::c_void,
    mut s: *const ::core::ffi::c_char,
) {
    if php_zend_type_core::ptr_is_present(arg.is_null()) {
        if *(arg as *mut ::core::ffi::c_char) != 0 {
            strlcat(
                arg as *mut ::core::ffi::c_char,
                b" \0" as *const u8 as *const ::core::ffi::c_char,
                INFO_BUF_LEN as size_t,
            );
        }
        strlcat(arg as *mut ::core::ffi::c_char, s, INFO_BUF_LEN as size_t);
    }
}
unsafe extern "C" fn pdo_firebird_get_attribute(
    mut dbh: *mut pdo_dbh_t,
    mut attr: zend_long,
    mut val: *mut zval,
) -> ::core::ffi::c_int {
    let mut H: *mut pdo_firebird_db_handle = (*dbh).driver_data
        as *mut pdo_firebird_db_handle;
    let mut tmp: [::core::ffi::c_char; 512] = [0; 512];
    match attr {
        0 => {
            (*val).u1.type_info = (if php_zend_type_core::value_is_nonzero((*dbh).auto_commit() as ::core::ffi::c_int) {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return 1 as ::core::ffi::c_int;
        }
        7 => {
            (*val).u1.type_info = (if isc_version(
                &raw mut (*H).db,
                Some(
                    php_firebird_info_cb
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *const ::core::ffi::c_char,
                        ) -> (),
                ),
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
            ) == 0
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return 1 as ::core::ffi::c_int;
        }
        5 => {
            isc_get_client_version(&raw mut tmp as *mut ISC_SCHAR);
            let mut _s: *const ::core::ffi::c_char = &raw mut tmp
                as *mut ::core::ffi::c_char;
            let mut __z: *mut zval = val;
            let mut __s: *mut zend_string = zend_string_init(
                _s,
                strlen(_s),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            return 1 as ::core::ffi::c_int;
        }
        4 | 6 => {
            *(&raw mut tmp as *mut ::core::ffi::c_char) = 0 as ::core::ffi::c_char;
            if isc_version(
                &raw mut (*H).db,
                Some(
                    php_firebird_info_cb
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *const ::core::ffi::c_char,
                        ) -> (),
                ),
                &raw mut tmp as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            ) == 0
            {
                let mut _s_0: *const ::core::ffi::c_char = &raw mut tmp
                    as *mut ::core::ffi::c_char;
                let mut __z_0: *mut zval = val;
                let mut __s_0: *mut zend_string = zend_string_init(
                    _s_0,
                    strlen(_s_0),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
                return 1 as ::core::ffi::c_int;
            }
            return -(1 as ::core::ffi::c_int);
        }
        14 => {
            (*val).u1.type_info = (if php_zend_type_core::value_is_nonzero((*H).fetch_table_names() as ::core::ffi::c_int)
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return 1 as ::core::ffi::c_int;
        }
        1000 => {
            let mut _s_1: *const ::core::ffi::c_char = if php_zend_type_core::ptr_is_present((*H).date_format.is_null()) {
                (*H).date_format as *const ::core::ffi::c_char
            } else {
                b"%Y-%m-%d\0" as *const u8 as *const ::core::ffi::c_char
            };
            let mut __z_1: *mut zval = val;
            let mut __s_1: *mut zend_string = zend_string_init(
                _s_1,
                strlen(_s_1),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_1).value.str_0 = __s_1 as *mut zend_string;
            (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
            return 1 as ::core::ffi::c_int;
        }
        1001 => {
            let mut _s_2: *const ::core::ffi::c_char = if php_zend_type_core::ptr_is_present((*H).time_format.is_null()) {
                (*H).time_format as *const ::core::ffi::c_char
            } else {
                b"%H:%M:%S\0" as *const u8 as *const ::core::ffi::c_char
            };
            let mut __z_2: *mut zval = val;
            let mut __s_2: *mut zend_string = zend_string_init(
                _s_2,
                strlen(_s_2),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_2).value.str_0 = __s_2 as *mut zend_string;
            (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
            return 1 as ::core::ffi::c_int;
        }
        1002 => {
            let mut _s_3: *const ::core::ffi::c_char = if !(*H)
                .timestamp_format
                .is_null()
            {
                (*H).timestamp_format as *const ::core::ffi::c_char
            } else {
                b"%Y-%m-%d %H:%M:%S\0" as *const u8 as *const ::core::ffi::c_char
            };
            let mut __z_3: *mut zval = val;
            let mut __s_3: *mut zend_string = zend_string_init(
                _s_3,
                strlen(_s_3),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_3).value.str_0 = __s_3 as *mut zend_string;
            (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
            return 1 as ::core::ffi::c_int;
        }
        1003 => {
            let mut __z_4: *mut zval = val;
            (*__z_4).value.lval = (*H).txn_isolation_level as zend_long;
            (*__z_4).u1.type_info = IS_LONG as uint32_t;
            return 1 as ::core::ffi::c_int;
        }
        1007 => {
            (*val).u1.type_info = (if php_zend_type_core::value_is_nonzero((*H).is_writable_txn as ::core::ffi::c_int) {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return 1 as ::core::ffi::c_int;
        }
        _ => {}
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_firebird_check_liveness(
    mut dbh: *mut pdo_dbh_t,
) -> zend_result {
    let mut H: *mut pdo_firebird_db_handle = (*dbh).driver_data
        as *mut pdo_firebird_db_handle;
    return (if fb_ping(&raw mut (*H).isc_status as *mut ISC_STATUS, &raw mut (*H).db)
        != 0
    {
        FAILURE as ::core::ffi::c_int
    } else {
        SUCCESS as ::core::ffi::c_int
    }) as zend_result;
}
unsafe extern "C" fn pdo_firebird_fetch_error_func(
    mut dbh: *mut pdo_dbh_t,
    mut stmt: *mut pdo_stmt_t,
    mut info: *mut zval,
) {
    let mut H: *mut pdo_firebird_db_handle = (*dbh).driver_data
        as *mut pdo_firebird_db_handle;
    if (*H).einfo.sqlcode != IS_NULL {
        add_next_index_long(info, (*H).einfo.sqlcode as zend_long);
    }
    if php_zend_type_core::ptr_is_present((*H).einfo.errmsg.is_null()) && php_zend_type_core::value_is_nonzero((*H).einfo.errmsg_length) {
        add_next_index_stringl(info, (*H).einfo.errmsg, (*H).einfo.errmsg_length);
    }
}
unsafe extern "C" fn pdo_firebird_in_manually_transaction(
    mut dbh: *mut pdo_dbh_t,
) -> bool {
    let mut H: *mut pdo_firebird_db_handle = (*dbh).driver_data
        as *mut pdo_firebird_db_handle;
    return (*H).in_manually_txn;
}
static mut firebird_methods: pdo_dbh_methods = unsafe {
    pdo_dbh_methods {
        closer: Some(
            firebird_handle_closer as unsafe extern "C" fn(*mut pdo_dbh_t) -> (),
        ),
        preparer: Some(
            firebird_handle_preparer
                as unsafe extern "C" fn(
                    *mut pdo_dbh_t,
                    *mut zend_string,
                    *mut pdo_stmt_t,
                    *mut zval,
                ) -> bool,
        ),
        doer: Some(
            firebird_handle_doer
                as unsafe extern "C" fn(*mut pdo_dbh_t, *const zend_string) -> zend_long,
        ),
        quoter: Some(
            firebird_handle_quoter
                as unsafe extern "C" fn(
                    *mut pdo_dbh_t,
                    *const zend_string,
                    pdo_param_type,
                ) -> *mut zend_string,
        ),
        begin: Some(
            firebird_handle_manually_begin
                as unsafe extern "C" fn(*mut pdo_dbh_t) -> bool,
        ),
        commit: Some(
            firebird_handle_manually_commit
                as unsafe extern "C" fn(*mut pdo_dbh_t) -> bool,
        ),
        rollback: Some(
            firebird_handle_manually_rollback
                as unsafe extern "C" fn(*mut pdo_dbh_t) -> bool,
        ),
        set_attribute: Some(
            pdo_firebird_set_attribute
                as unsafe extern "C" fn(*mut pdo_dbh_t, zend_long, *mut zval) -> bool,
        ),
        last_id: None,
        fetch_err: Some(
            pdo_firebird_fetch_error_func
                as unsafe extern "C" fn(*mut pdo_dbh_t, *mut pdo_stmt_t, *mut zval) -> (),
        ),
        get_attribute: Some(
            pdo_firebird_get_attribute
                as unsafe extern "C" fn(
                    *mut pdo_dbh_t,
                    zend_long,
                    *mut zval,
                ) -> ::core::ffi::c_int,
        ),
        check_liveness: Some(
            pdo_firebird_check_liveness
                as unsafe extern "C" fn(*mut pdo_dbh_t) -> zend_result,
        ),
        get_driver_methods: None,
        persistent_shutdown: None,
        in_transaction: Some(
            pdo_firebird_in_manually_transaction
                as unsafe extern "C" fn(*mut pdo_dbh_t) -> bool,
        ),
        get_gc: None,
        scanner: None,
    }
};
unsafe extern "C" fn pdo_firebird_handle_factory(
    mut dbh: *mut pdo_dbh_t,
    mut driver_options: *mut zval,
) -> ::core::ffi::c_int {
    let mut vars: [pdo_data_src_parser; 6] = [
        pdo_data_src_parser {
            optname: b"dbname\0" as *const u8 as *const ::core::ffi::c_char,
            optval: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            freeme: 0 as ::core::ffi::c_int,
        },
        pdo_data_src_parser {
            optname: b"charset\0" as *const u8 as *const ::core::ffi::c_char,
            optval: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            freeme: 0 as ::core::ffi::c_int,
        },
        pdo_data_src_parser {
            optname: b"role\0" as *const u8 as *const ::core::ffi::c_char,
            optval: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            freeme: 0 as ::core::ffi::c_int,
        },
        pdo_data_src_parser {
            optname: b"dialect\0" as *const u8 as *const ::core::ffi::c_char,
            optval: b"3\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            freeme: 0 as ::core::ffi::c_int,
        },
        pdo_data_src_parser {
            optname: b"user\0" as *const u8 as *const ::core::ffi::c_char,
            optval: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            freeme: 0 as ::core::ffi::c_int,
        },
        pdo_data_src_parser {
            optname: b"password\0" as *const u8 as *const ::core::ffi::c_char,
            optval: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            freeme: 0 as ::core::ffi::c_int,
        },
    ];
    let mut i: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    (*dbh).driver_data = if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
        __zend_calloc(
            1 as size_t,
            ::core::mem::size_of::<pdo_firebird_db_handle>() as size_t,
        )
    } else {
        _ecalloc(1 as size_t, ::core::mem::size_of::<pdo_firebird_db_handle>() as size_t)
    };
    let mut H: *mut pdo_firebird_db_handle = (*dbh).driver_data
        as *mut pdo_firebird_db_handle;
    php_pdo_parse_data_source(
        (*dbh).data_source,
        (*dbh).data_source_len as zend_ulong,
        &raw mut vars as *mut pdo_data_src_parser,
        6 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent((*dbh).username.is_null())
        && !vars[4 as ::core::ffi::c_int as usize].optval.is_null()
    {
        (*dbh).username = if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
            __zend_strdup(vars[4 as ::core::ffi::c_int as usize].optval)
        } else {
            _estrdup(vars[4 as ::core::ffi::c_int as usize].optval)
        };
    }
    if php_zend_type_core::ptr_is_absent((*dbh).password.is_null())
        && !vars[5 as ::core::ffi::c_int as usize].optval.is_null()
    {
        (*dbh).password = if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
            __zend_strdup(vars[5 as ::core::ffi::c_int as usize].optval)
        } else {
            _estrdup(vars[5 as ::core::ffi::c_int as usize].optval)
        };
    }
    (*H).in_manually_txn = 0 as ::core::ffi::c_int != 0;
    (*H).is_writable_txn = pdo_attr_lval(
        driver_options,
        PDO_FB_WRITABLE_TRANSACTION as ::core::ffi::c_int as ::core::ffi::c_uint,
        1 as zend_long,
    ) != 0;
    let mut txn_isolation_level: zend_long = pdo_attr_lval(
        driver_options,
        PDO_FB_TRANSACTION_ISOLATION_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint,
        PDO_FB_REPEATABLE_READ as ::core::ffi::c_int as zend_long,
    );
    if txn_isolation_level == PDO_FB_READ_COMMITTED as ::core::ffi::c_int as zend_long
        || txn_isolation_level
            == PDO_FB_REPEATABLE_READ as ::core::ffi::c_int as zend_long
        || txn_isolation_level == PDO_FB_SERIALIZABLE as ::core::ffi::c_int as zend_long
    {
        (*H).txn_isolation_level = txn_isolation_level as zend_ulong;
    } else {
        zend_value_error(
            b"Pdo\\Firebird::TRANSACTION_ISOLATION_LEVEL must be a valid transaction isolation level (Pdo\\Firebird::READ_COMMITTED, Pdo\\Firebird::REPEATABLE_READ, or Pdo\\Firebird::SERIALIZABLE)\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ret = 0 as ::core::ffi::c_int;
    }
    static mut dpb_flags: [::core::ffi::c_char; 4] = [
        isc_dpb_user_name as ::core::ffi::c_char,
        isc_dpb_password as ::core::ffi::c_char,
        isc_dpb_lc_ctype as ::core::ffi::c_char,
        isc_dpb_sql_role_name as ::core::ffi::c_char,
    ];
    static mut dpb_names: [*const ::core::ffi::c_char; 4] = [
        b"user\0" as *const u8 as *const ::core::ffi::c_char,
        b"password\0" as *const u8 as *const ::core::ffi::c_char,
        b"charset\0" as *const u8 as *const ::core::ffi::c_char,
        b"role\0" as *const u8 as *const ::core::ffi::c_char,
    ];
    let mut dpb_values: [*const ::core::ffi::c_char; 4] = [
        (*dbh).username as *const ::core::ffi::c_char,
        (*dbh).password as *const ::core::ffi::c_char,
        vars[1 as ::core::ffi::c_int as usize].optval as *const ::core::ffi::c_char,
        vars[2 as ::core::ffi::c_int as usize].optval as *const ::core::ffi::c_char,
    ];
    let mut dpb_buffer: [::core::ffi::c_char; 256] = [
        isc_dpb_version1 as ::core::ffi::c_char,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let mut dpb: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut buf_len: size_t = (::core::mem::size_of::<[::core::ffi::c_char; 256]>()
        as size_t)
        .wrapping_sub(1 as size_t);
    let mut dpb_value_len: size_t = 0;
    let mut dpb_len: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
        dpb = (&raw mut dpb_buffer as *mut ::core::ffi::c_char)
            .offset(1 as ::core::ffi::c_int as isize);
        i = 0 as ::core::ffi::c_int;
        while (i as usize) < ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize
        {
            if !dpb_values[i as usize].is_null() {
                dpb_value_len = strlen(dpb_values[i as usize]);
                if dpb_value_len.wrapping_add(2 as size_t) >= buf_len {
                    zend_throw_exception_ex(
                        php_pdo_get_exception(),
                        0 as zend_long,
                        b"Firebird database parameter \"%s\" is too long\0" as *const u8
                            as *const ::core::ffi::c_char,
                        dpb_names[i as usize],
                    );
                    break;
                } else {
                    dpb_len = ap_php_slprintf(
                        dpb,
                        buf_len,
                        b"%c%c%s\0" as *const u8 as *const ::core::ffi::c_char,
                        dpb_flags[i as usize] as ::core::ffi::c_int,
                        dpb_value_len as ::core::ffi::c_uchar as ::core::ffi::c_int,
                        dpb_values[i as usize],
                    );
                    dpb = dpb.offset(dpb_len as isize);
                    buf_len = buf_len.wrapping_sub(dpb_len as size_t);
                }
            }
            i += 1;
        }
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            (*H)
                .set_sql_dialect(
                    PDO_FB_DIALECT as ::core::ffi::c_uint as ::core::ffi::c_uint,
                );
            if !vars[3 as ::core::ffi::c_int as usize].optval.is_null() {
                (*H)
                    .set_sql_dialect(
                        atoi(vars[3 as ::core::ffi::c_int as usize].optval)
                            as ::core::ffi::c_uint as ::core::ffi::c_uint,
                    );
            }
            if !(isc_attach_database(
                &raw mut (*H).isc_status as *mut ISC_STATUS,
                0 as ::core::ffi::c_short,
                vars[0 as ::core::ffi::c_int as usize].optval,
                &raw mut (*H).db,
                dpb.offset_from(&raw mut dpb_buffer as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as ::core::ffi::c_short,
                &raw mut dpb_buffer as *mut ::core::ffi::c_char,
            ) != 0)
            {
                (*dbh).methods = &raw const firebird_methods;
                (*dbh).native_case = PDO_CASE_UPPER as ::core::ffi::c_int as uint8_t;
                (*dbh).set_alloc_own_columns((1 as ::core::ffi::c_int != 0) as bool);
                ret = 1 as ::core::ffi::c_int;
            }
        }
    }
    i = 0 as ::core::ffi::c_int;
    while (i as usize)
        < (::core::mem::size_of::<[pdo_data_src_parser; 6]>() as usize)
            .wrapping_div(::core::mem::size_of::<pdo_data_src_parser>() as usize)
    {
        if vars[i as usize].freeme != 0 {
            _efree(vars[i as usize].optval as *mut ::core::ffi::c_void);
        }
        i += 1;
    }
    if php_zend_type_core::ptr_is_absent((*dbh).methods.is_null()) && php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
        let mut errmsg: [::core::ffi::c_char; 512] = [0; 512];
        let mut s: *const ISC_STATUS = &raw mut (*H).isc_status as *mut ISC_STATUS;
        fb_interpret(
            &raw mut errmsg as *mut ISC_SCHAR,
            ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as ::core::ffi::c_uint,
            &raw mut s,
        );
        zend_throw_exception_ex(
            php_pdo_get_exception(),
            // Round 538: C passes ISC_STATUS (intptr_t) where
            // zend_throw_exception_ex takes zend_long; implicit
            // conversion in C, explicit cast here.
            (*H).isc_status[1 as ::core::ffi::c_int as usize] as i64,
            b"SQLSTATE[%s] [%li] %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
            (*H).isc_status[1 as ::core::ffi::c_int as usize],
            &raw mut errmsg as *mut ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::value_is_nonzero(ret) && php_zend_type_core::value_is_nonzero((*dbh).auto_commit() as ::core::ffi::c_int) && php_zend_type_core::value_is_zero((*H).tr) {
        ret = php_firebird_begin_transaction(dbh, true_0 != 0) as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_zero(ret) {
        firebird_handle_closer(dbh);
    }
    return ret;
}
#[no_mangle]
pub static mut pdo_firebird_driver: pdo_driver_t = pdo_driver_t {
    driver_name: ::core::ptr::null::<::core::ffi::c_char>(),
    driver_name_len: 0,
    api_version: 0,
    db_handle_factory: None,
};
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
unsafe extern "C" fn run_static_initializers() {
    pdo_firebird_driver = pdo_driver_t {
        driver_name: b"firebird\0" as *const u8 as *const ::core::ffi::c_char,
        driver_name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        api_version: PDO_DRIVER_API as zend_ulong,
        db_handle_factory: Some(
            pdo_firebird_handle_factory
                as unsafe extern "C" fn(*mut pdo_dbh_t, *mut zval) -> ::core::ffi::c_int,
        ),
    };
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
