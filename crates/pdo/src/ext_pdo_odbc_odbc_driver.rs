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
extern "C" {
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
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn add_next_index_long(arg: *mut zval, n: zend_long) -> zend_result;
    fn add_next_index_str(arg: *mut zval, str: *mut zend_string) -> zend_result;
    fn add_next_index_string(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_calloc(nmemb: size_t, len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    static zend_tolower_map: [::core::ffi::c_uchar; 256];
    static zend_toupper_map: [::core::ffi::c_uchar; 256];
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn php_pdo_get_exception() -> *mut zend_class_entry;
    fn pdo_parse_params(
        stmt: *mut pdo_stmt_t,
        inquery: *mut zend_string,
        outquery: *mut *mut zend_string,
    ) -> ::core::ffi::c_int;
    fn pdo_raise_impl_error(
        dbh: *mut pdo_dbh_t,
        stmt: *mut pdo_stmt_t,
        sqlstate: *mut ::core::ffi::c_char,
        supp: *const ::core::ffi::c_char,
    );
    fn pdo_get_bool_param(bval: *mut bool, value: *const zval) -> bool;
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
    fn SQLAllocHandle(
        HandleType: SQLSMALLINT,
        InputHandle: SQLHANDLE,
        OutputHandle: *mut SQLHANDLE,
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
    fn SQLDisconnect(ConnectionHandle: SQLHDBC) -> SQLRETURN;
    fn SQLEndTran(
        HandleType: SQLSMALLINT,
        Handle: SQLHANDLE,
        CompletionType: SQLSMALLINT,
    ) -> SQLRETURN;
    fn SQLExecDirect(
        StatementHandle: SQLHSTMT,
        StatementText: *mut SQLCHAR,
        TextLength: SQLINTEGER,
    ) -> SQLRETURN;
    fn SQLFreeHandle(HandleType: SQLSMALLINT, Handle: SQLHANDLE) -> SQLRETURN;
    fn SQLGetConnectAttr(
        ConnectionHandle: SQLHDBC,
        Attribute: SQLINTEGER,
        Value: SQLPOINTER,
        BufferLength: SQLINTEGER,
        StringLength: *mut SQLINTEGER,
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
    fn SQLPrepare(
        StatementHandle: SQLHSTMT,
        StatementText: *mut SQLCHAR,
        TextLength: SQLINTEGER,
    ) -> SQLRETURN;
    fn SQLRowCount(StatementHandle: SQLHSTMT, RowCount: *mut SQLINTEGER) -> SQLRETURN;
    fn SQLSetConnectAttr(
        ConnectionHandle: SQLHDBC,
        Attribute: SQLINTEGER,
        Value: SQLPOINTER,
        StringLength: SQLINTEGER,
    ) -> SQLRETURN;
    fn SQLSetEnvAttr(
        EnvironmentHandle: SQLHENV,
        Attribute: SQLINTEGER,
        Value: SQLPOINTER,
        StringLength: SQLINTEGER,
    ) -> SQLRETURN;
    fn SQLSetStmtAttr(
        StatementHandle: SQLHSTMT,
        Attribute: SQLINTEGER,
        Value: SQLPOINTER,
        StringLength: SQLINTEGER,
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
    static odbc_stmt_methods: pdo_stmt_methods;
    static mut pdo_odbc_pool_on: zend_ulong;
    static mut pdo_odbc_pool_mode: zend_ulong;
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int32_t = __int32_t;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type intptr_t = isize;
pub type uintptr_t = usize;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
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
pub type pdo_cursor_type = ::core::ffi::c_uint;
pub const PDO_CURSOR_SCROLL: pdo_cursor_type = 1;
pub const PDO_CURSOR_FWDONLY: pdo_cursor_type = 0;
pub type pdo_placeholder_support = ::core::ffi::c_uint;
pub const PDO_PLACEHOLDER_POSITIONAL: pdo_placeholder_support = 2;
pub const PDO_PLACEHOLDER_NAMED: pdo_placeholder_support = 1;
pub const PDO_PLACEHOLDER_NONE: pdo_placeholder_support = 0;
pub type SQLCHAR = ::core::ffi::c_uchar;
pub type SQLINTEGER = ::core::ffi::c_long;
pub type SQLUINTEGER = ::core::ffi::c_ulong;
pub type SQLPOINTER = *mut ::core::ffi::c_void;
pub type SQLSMALLINT = ::core::ffi::c_short;
pub type SQLUSMALLINT = ::core::ffi::c_ushort;
pub type SQLRETURN = SQLSMALLINT;
pub type SQLHANDLE = *mut ::core::ffi::c_void;
pub type SQLHENV = SQLHANDLE;
pub type SQLHDBC = SQLHANDLE;
pub type SQLHSTMT = SQLHANDLE;
pub type HENV = SQLHANDLE;
pub type HDBC = SQLHANDLE;
pub type HSTMT = SQLHANDLE;
pub type UCHAR = ::core::ffi::c_uchar;
pub type RETCODE = ::core::ffi::c_short;
pub type SQLHWND = *mut ::core::ffi::c_void;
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
pub const PDO_ODBC_ATTR_ASSUME_UTF8: C2RustUnnamed_18 = 1001;
pub const PDO_ODBC_ATTR_USE_CURSOR_LIBRARY: C2RustUnnamed_18 = 1000;
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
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
pub const SQL_SUCCESS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SQL_SUCCESS_WITH_INFO: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SQL_NO_DATA: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
pub const SQL_ERROR: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SQL_INVALID_HANDLE: ::core::ffi::c_int = -(2 as ::core::ffi::c_int);
pub const SQL_NTS: ::core::ffi::c_int = -(3 as ::core::ffi::c_int);
pub const SQL_HANDLE_ENV: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SQL_HANDLE_DBC: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SQL_HANDLE_STMT: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const SQL_ATTR_CURSOR_SCROLLABLE: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SQL_SCROLLABLE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SQL_COMMIT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SQL_ROLLBACK: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SQL_NULL_HSTMT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SQL_NULL_HANDLE: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
pub const SQL_DBMS_NAME: ::core::ffi::c_int = 17 as ::core::ffi::c_int;
pub const SQL_DBMS_VER: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
pub const SQL_DATA_SOURCE_READ_ONLY: ::core::ffi::c_int = 25 as ::core::ffi::c_int;
pub const SQL_ATTR_ODBC_VERSION: ::core::ffi::c_int = 200 as ::core::ffi::c_int;
pub const SQL_ATTR_CP_MATCH: ::core::ffi::c_int = 202 as ::core::ffi::c_int;
pub const SQL_CP_OFF: ::core::ffi::c_ulong = 0 as ::core::ffi::c_ulong;
pub const SQL_OV_ODBC3: ::core::ffi::c_ulong = 3 as ::core::ffi::c_ulong;
pub const SQL_AUTOCOMMIT: ::core::ffi::c_int = 102 as ::core::ffi::c_int;
pub const SQL_ODBC_CURSORS: ::core::ffi::c_int = 110 as ::core::ffi::c_int;
pub const SQL_ATTR_AUTOCOMMIT: ::core::ffi::c_int = SQL_AUTOCOMMIT;
pub const SQL_ATTR_CONNECTION_DEAD: ::core::ffi::c_int = 1209 as ::core::ffi::c_int;
pub const SQL_AUTOCOMMIT_OFF: ::core::ffi::c_ulong = 0 as ::core::ffi::c_ulong;
pub const SQL_AUTOCOMMIT_ON: ::core::ffi::c_ulong = 1 as ::core::ffi::c_ulong;
pub const SQL_CUR_USE_IF_NEEDED: ::core::ffi::c_ulong = 0 as ::core::ffi::c_ulong;
pub const SQL_CD_TRUE: ::core::ffi::c_long = 1 as ::core::ffi::c_long;
pub const SQL_CD_FALSE: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
pub const SQL_IS_INTEGER: ::core::ffi::c_int = -(6 as ::core::ffi::c_int);
pub const SQL_DRIVER_NOPROMPT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn pdo_odbc_fetch_error_func(
    mut dbh: *mut pdo_dbh_t,
    mut stmt: *mut pdo_stmt_t,
    mut info: *mut zval,
) {
    let mut H: *mut pdo_odbc_db_handle = (*dbh).driver_data as *mut pdo_odbc_db_handle;
    let mut einfo: *mut pdo_odbc_errinfo = &raw mut (*H).einfo;
    let mut S: *mut pdo_odbc_stmt = ::core::ptr::null_mut::<pdo_odbc_stmt>();
    let mut message: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        S = (*stmt).driver_data as *mut pdo_odbc_stmt;
        einfo = &raw mut (*S).einfo;
    }
    if strlen(&raw mut (*einfo).last_err_msg as *mut ::core::ffi::c_char) == 0 as size_t
    {
        return;
    }
    message = zend_strpprintf(
        0 as size_t,
        b"%s (%s[%ld] at %s:%d)\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*einfo).last_err_msg as *mut ::core::ffi::c_char,
        (*einfo).what,
        (*einfo).last_error,
        (*einfo).file,
        (*einfo).line,
    );
    add_next_index_long(info, (*einfo).last_error as zend_long);
    add_next_index_str(info, message);
    add_next_index_string(
        info,
        &raw mut (*einfo).last_state as *mut ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn pdo_odbc_error(
    mut dbh: *mut pdo_dbh_t,
    mut stmt: *mut pdo_stmt_t,
    mut statement: HSTMT,
    mut what: *mut ::core::ffi::c_char,
    mut file: *const ::core::ffi::c_char,
    mut line: ::core::ffi::c_int,
) {
    let mut rc: SQLRETURN = 0;
    let mut errmsgsize: SQLSMALLINT = 0 as SQLSMALLINT;
    let mut eh: SQLHANDLE = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut htype: SQLSMALLINT = 0;
    let mut recno: SQLSMALLINT = 1 as SQLSMALLINT;
    let mut H: *mut pdo_odbc_db_handle = (*dbh).driver_data as *mut pdo_odbc_db_handle;
    let mut einfo: *mut pdo_odbc_errinfo = &raw mut (*H).einfo;
    let mut S: *mut pdo_odbc_stmt = ::core::ptr::null_mut::<pdo_odbc_stmt>();
    let mut pdo_err: *mut pdo_error_type = &raw mut (*dbh).error_code;
    if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        S = (*stmt).driver_data as *mut pdo_odbc_stmt;
        einfo = &raw mut (*S).einfo;
        pdo_err = &raw mut (*stmt).error_code;
    }
    if php_zend_type_core::ptr_is_absent(statement.is_null()) && php_zend_type_core::ptr_is_present(S.is_null()) {
        statement = (*S).stmt;
    }
    if php_zend_type_core::ptr_is_present(statement.is_null()) {
        htype = SQL_HANDLE_STMT as SQLSMALLINT;
        eh = statement as SQLHANDLE;
    } else if php_zend_type_core::ptr_is_present((*H).dbc.is_null()) {
        htype = SQL_HANDLE_DBC as SQLSMALLINT;
        eh = (*H).dbc as SQLHANDLE;
    } else {
        htype = SQL_HANDLE_ENV as SQLSMALLINT;
        eh = (*H).env as SQLHANDLE;
    }
    let fresh2 = recno;
    recno = recno + 1;
    rc = SQLGetDiagRec(
        htype,
        eh,
        fresh2,
        &raw mut (*einfo).last_state as *mut ::core::ffi::c_char as *mut SQLCHAR,
        &raw mut (*einfo).last_error,
        &raw mut (*einfo).last_err_msg as *mut ::core::ffi::c_char as *mut SQLCHAR,
        (::core::mem::size_of::<[::core::ffi::c_char; 512]>() as usize)
            .wrapping_sub(1 as usize) as SQLSMALLINT,
        &raw mut errmsgsize,
    );
    if rc as ::core::ffi::c_int != SQL_SUCCESS
        && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
    {
        errmsgsize = 0 as SQLSMALLINT;
    } else if errmsgsize as size_t
        >= ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as usize
    {
        errmsgsize = (::core::mem::size_of::<[::core::ffi::c_char; 512]>() as usize)
            .wrapping_sub(1 as usize) as SQLSMALLINT;
    }
    (*einfo).last_err_msg[errmsgsize as usize] = '\0' as i32 as ::core::ffi::c_char;
    (*einfo).file = file;
    (*einfo).line = line;
    (*einfo).what = what;
    strcpy(
        &raw mut *pdo_err as *mut ::core::ffi::c_char,
        &raw mut (*einfo).last_state as *mut ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent((*dbh).methods.is_null()) {
        zend_throw_exception_ex(
            php_pdo_get_exception(),
            (*einfo).last_error as zend_long,
            b"SQLSTATE[%s] %s: %d %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut *pdo_err as *mut ::core::ffi::c_char,
            what,
            (*einfo).last_error,
            &raw mut (*einfo).last_err_msg as *mut ::core::ffi::c_char,
        );
    }
    while rc as ::core::ffi::c_int == SQL_SUCCESS
        || rc as ::core::ffi::c_int == SQL_SUCCESS_WITH_INFO
    {
        let mut discard_state: [SQLCHAR; 6] = [0; 6];
        let mut discard_buf: [SQLCHAR; 1024] = [0; 1024];
        let mut code: SQLINTEGER = 0;
        let fresh3 = recno;
        recno = recno + 1;
        rc = SQLGetDiagRec(
            htype,
            eh,
            fresh3,
            &raw mut discard_state as *mut SQLCHAR,
            &raw mut code,
            &raw mut discard_buf as *mut SQLCHAR,
            (::core::mem::size_of::<[SQLCHAR; 1024]>() as usize).wrapping_sub(1 as usize)
                as SQLSMALLINT,
            &raw mut errmsgsize,
        );
    }
}
unsafe extern "C" fn odbc_handle_closer(mut dbh: *mut pdo_dbh_t) {
    let mut H: *mut pdo_odbc_db_handle = (*dbh).driver_data as *mut pdo_odbc_db_handle;
    if php_zend_type_core::ptr_is_present((*H).dbc.is_null()) {
        SQLEndTran(
            SQL_HANDLE_DBC as SQLSMALLINT,
            (*H).dbc as SQLHANDLE,
            SQL_ROLLBACK as SQLSMALLINT,
        );
        SQLDisconnect((*H).dbc as SQLHDBC);
        SQLFreeHandle(SQL_HANDLE_DBC as SQLSMALLINT, (*H).dbc as SQLHANDLE);
        (*H).dbc = NULL_0 as HDBC;
    }
    SQLFreeHandle(SQL_HANDLE_ENV as SQLSMALLINT, (*H).env as SQLHANDLE);
    (*H).env = NULL_0 as HENV;
    if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
        free(H as *mut ::core::ffi::c_void);
    } else {
        _efree(H as *mut ::core::ffi::c_void);
    };
    (*dbh).driver_data = NULL_0;
}
unsafe extern "C" fn odbc_handle_preparer(
    mut dbh: *mut pdo_dbh_t,
    mut sql: *mut zend_string,
    mut stmt: *mut pdo_stmt_t,
    mut driver_options: *mut zval,
) -> bool {
    let mut rc: RETCODE = 0;
    let mut H: *mut pdo_odbc_db_handle = (*dbh).driver_data as *mut pdo_odbc_db_handle;
    let mut S: *mut pdo_odbc_stmt = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<pdo_odbc_stmt>() as size_t,
    ) as *mut pdo_odbc_stmt;
    let mut cursor_type: pdo_cursor_type = PDO_CURSOR_FWDONLY;
    let mut ret: ::core::ffi::c_int = 0;
    let mut nsql: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    (*S).H = H;
    (*S).set_assume_utf8((*H).assume_utf8() as ::core::ffi::c_uint);
    (*stmt)
        .set_supports_placeholders(
            PDO_PLACEHOLDER_POSITIONAL as ::core::ffi::c_int as uint16_t as uint16_t,
        );
    ret = pdo_parse_params(stmt, sql, &raw mut nsql);
    if ret == 1 as ::core::ffi::c_int {
        sql = nsql;
    } else if ret == -(1 as ::core::ffi::c_int) {
        strcpy(
            &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
            &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
        );
        _efree(S as *mut ::core::ffi::c_void);
        return false_0 != 0;
    }
    rc = SQLAllocHandle(
        SQL_HANDLE_STMT as SQLSMALLINT,
        (*H).dbc as SQLHANDLE,
        &raw mut (*S).stmt,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_INVALID_HANDLE
        || rc as ::core::ffi::c_int == SQL_ERROR
    {
        _efree(S as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(nsql.is_null()) {
            zend_string_release(nsql as *mut zend_string);
        }
        pdo_odbc_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLAllocStmt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            180 as ::core::ffi::c_int,
        );
        return false_0 != 0;
    }
    (*stmt).driver_data = S as *mut ::core::ffi::c_void;
    cursor_type = pdo_attr_lval(
        driver_options,
        PDO_ATTR_CURSOR as ::core::ffi::c_int as ::core::ffi::c_uint,
        PDO_CURSOR_FWDONLY as ::core::ffi::c_int as zend_long,
    ) as pdo_cursor_type;
    if cursor_type as ::core::ffi::c_uint
        != PDO_CURSOR_FWDONLY as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        rc = SQLSetStmtAttr(
            (*S).stmt as SQLHSTMT,
            SQL_ATTR_CURSOR_SCROLLABLE as SQLINTEGER,
            SQL_SCROLLABLE as SQLPOINTER,
            0 as SQLINTEGER,
        ) as RETCODE;
        if rc as ::core::ffi::c_int != SQL_SUCCESS
            && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
        {
            pdo_odbc_error(
                (*stmt).dbh,
                stmt,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                b"SQLSetStmtAttr: SQL_ATTR_CURSOR_SCROLLABLE\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_driver.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                190 as ::core::ffi::c_int,
            );
            SQLFreeHandle(SQL_HANDLE_STMT as SQLSMALLINT, (*S).stmt as SQLHANDLE);
            if php_zend_type_core::ptr_is_present(nsql.is_null()) {
                zend_string_release(nsql as *mut zend_string);
            }
            return false_0 != 0;
        }
    }
    rc = SQLPrepare(
        (*S).stmt as SQLHSTMT,
        &raw mut (*sql).val as *mut ::core::ffi::c_char as *mut SQLCHAR,
        SQL_NTS as SQLINTEGER,
    ) as RETCODE;
    if php_zend_type_core::ptr_is_present(nsql.is_null()) {
        zend_string_release(nsql as *mut zend_string);
    }
    (*stmt).methods = &raw const odbc_stmt_methods;
    if rc as ::core::ffi::c_int != SQL_SUCCESS {
        pdo_odbc_error(
            (*stmt).dbh,
            stmt,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLPrepare\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            207 as ::core::ffi::c_int,
        );
        if rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO {
            strcpy(
                &raw mut (*H).einfo.last_err_msg as *mut ::core::ffi::c_char,
                &raw mut (*S).einfo.last_err_msg as *mut ::core::ffi::c_char,
            );
            (*H).einfo.file = (*S).einfo.file;
            (*H).einfo.line = (*S).einfo.line;
            (*H).einfo.what = (*S).einfo.what;
            strcpy(
                &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
                &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
            );
        }
    }
    if rc as ::core::ffi::c_int != SQL_SUCCESS
        && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
    {
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn odbc_handle_doer(
    mut dbh: *mut pdo_dbh_t,
    mut sql: *const zend_string,
) -> zend_long {
    let mut H: *mut pdo_odbc_db_handle = (*dbh).driver_data as *mut pdo_odbc_db_handle;
    let mut rc: RETCODE = 0;
    let mut row_count: SQLINTEGER = -(1 as ::core::ffi::c_int) as SQLINTEGER;
    let mut stmt: HSTMT = ::core::ptr::null_mut::<::core::ffi::c_void>();
    rc = SQLAllocHandle(
        SQL_HANDLE_STMT as SQLSMALLINT,
        (*H).dbc as SQLHANDLE,
        &raw mut stmt,
    ) as RETCODE;
    if rc as ::core::ffi::c_int != SQL_SUCCESS
        && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
    {
        pdo_odbc_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLAllocHandle: STMT\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            233 as ::core::ffi::c_int,
        );
        return -(1 as ::core::ffi::c_int) as zend_long;
    }
    rc = SQLExecDirect(
        stmt as SQLHSTMT,
        &raw const (*sql).val as *const ::core::ffi::c_char as *mut SQLCHAR,
        (*sql).len as SQLINTEGER,
    ) as RETCODE;
    if rc as ::core::ffi::c_int == SQL_NO_DATA {
        row_count = 0 as SQLINTEGER;
    } else if rc as ::core::ffi::c_int != SQL_SUCCESS
        && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
    {
        pdo_odbc_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            stmt,
            b"SQLExecDirect\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            248 as ::core::ffi::c_int,
        );
    } else {
        rc = SQLRowCount(stmt as SQLHSTMT, &raw mut row_count) as RETCODE;
        if rc as ::core::ffi::c_int != SQL_SUCCESS
            && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
        {
            pdo_odbc_error(
                dbh,
                ::core::ptr::null_mut::<pdo_stmt_t>(),
                stmt,
                b"SQLRowCount\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_driver.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                254 as ::core::ffi::c_int,
            );
        } else if row_count == -(1 as ::core::ffi::c_int) as SQLINTEGER {
            row_count = 0 as SQLINTEGER;
        }
    }
    SQLFreeHandle(SQL_HANDLE_STMT as SQLSMALLINT, stmt as SQLHANDLE);
    return row_count as zend_long;
}
unsafe extern "C" fn odbc_handle_begin(mut dbh: *mut pdo_dbh_t) -> bool {
    if (*dbh).auto_commit() {
        let mut rc: RETCODE = 0;
        let mut H: *mut pdo_odbc_db_handle = (*dbh).driver_data
            as *mut pdo_odbc_db_handle;
        rc = SQLSetConnectAttr(
            (*H).dbc as SQLHDBC,
            SQL_ATTR_AUTOCOMMIT as SQLINTEGER,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            SQL_IS_INTEGER as SQLINTEGER,
        ) as RETCODE;
        if rc as ::core::ffi::c_int != SQL_SUCCESS {
            pdo_odbc_error(
                dbh,
                ::core::ptr::null_mut::<pdo_stmt_t>(),
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                b"SQLSetConnectAttr AUTOCOMMIT = OFF\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_driver.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                283 as ::core::ffi::c_int,
            );
            return false_0 != 0;
        }
    }
    return true_0 != 0;
}
unsafe extern "C" fn odbc_handle_commit(mut dbh: *mut pdo_dbh_t) -> bool {
    let mut H: *mut pdo_odbc_db_handle = (*dbh).driver_data as *mut pdo_odbc_db_handle;
    let mut rc: RETCODE = 0;
    rc = SQLEndTran(
        SQL_HANDLE_DBC as SQLSMALLINT,
        (*H).dbc as SQLHANDLE,
        SQL_COMMIT as SQLSMALLINT,
    ) as RETCODE;
    if rc as ::core::ffi::c_int != SQL_SUCCESS {
        pdo_odbc_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLEndTran: Commit\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            298 as ::core::ffi::c_int,
        );
        if rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO {
            return false_0 != 0;
        }
    }
    if (*dbh).auto_commit() {
        rc = SQLSetConnectAttr(
            (*H).dbc as SQLHDBC,
            SQL_ATTR_AUTOCOMMIT as SQLINTEGER,
            SQL_AUTOCOMMIT_ON as SQLPOINTER,
            SQL_IS_INTEGER as SQLINTEGER,
        ) as RETCODE;
        if rc as ::core::ffi::c_int != SQL_SUCCESS {
            pdo_odbc_error(
                dbh,
                ::core::ptr::null_mut::<pdo_stmt_t>(),
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                b"SQLSetConnectAttr AUTOCOMMIT = ON\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_driver.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                309 as ::core::ffi::c_int,
            );
            return false_0 != 0;
        }
    }
    return true_0 != 0;
}
unsafe extern "C" fn odbc_handle_rollback(mut dbh: *mut pdo_dbh_t) -> bool {
    let mut H: *mut pdo_odbc_db_handle = (*dbh).driver_data as *mut pdo_odbc_db_handle;
    let mut rc: RETCODE = 0;
    rc = SQLEndTran(
        SQL_HANDLE_DBC as SQLSMALLINT,
        (*H).dbc as SQLHANDLE,
        SQL_ROLLBACK as SQLSMALLINT,
    ) as RETCODE;
    if rc as ::core::ffi::c_int != SQL_SUCCESS {
        pdo_odbc_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLEndTran: Rollback\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            324 as ::core::ffi::c_int,
        );
        if rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO {
            return false_0 != 0;
        }
    }
    if php_zend_type_core::value_is_nonzero((*dbh).auto_commit() as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present((*H).dbc.is_null()) {
        rc = SQLSetConnectAttr(
            (*H).dbc as SQLHDBC,
            SQL_ATTR_AUTOCOMMIT as SQLINTEGER,
            SQL_AUTOCOMMIT_ON as SQLPOINTER,
            SQL_IS_INTEGER as SQLINTEGER,
        ) as RETCODE;
        if rc as ::core::ffi::c_int != SQL_SUCCESS {
            pdo_odbc_error(
                dbh,
                ::core::ptr::null_mut::<pdo_stmt_t>(),
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                b"SQLSetConnectAttr AUTOCOMMIT = ON\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_driver.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                334 as ::core::ffi::c_int,
            );
            return false_0 != 0;
        }
    }
    return true_0 != 0;
}
unsafe extern "C" fn odbc_handle_set_attr(
    mut dbh: *mut pdo_dbh_t,
    mut attr: zend_long,
    mut val: *mut zval,
) -> bool {
    let mut H: *mut pdo_odbc_db_handle = (*dbh).driver_data as *mut pdo_odbc_db_handle;
    let mut bval: bool = false;
    match attr {
        1001 => {
            if !pdo_get_bool_param(&raw mut bval, val) {
                return false_0 != 0;
            }
            (*H).set_assume_utf8(bval as ::core::ffi::c_uint as ::core::ffi::c_uint);
            return true_0 != 0;
        }
        0 => {
            if !pdo_get_bool_param(&raw mut bval, val) {
                return false_0 != 0;
            }
            if (*dbh).in_txn() {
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
                (*dbh).set_auto_commit(bval as bool);
                let mut rc: RETCODE = SQLSetConnectAttr(
                    (*H).dbc as SQLHDBC,
                    SQL_ATTR_AUTOCOMMIT as SQLINTEGER,
                    if php_zend_type_core::value_is_nonzero((*dbh).auto_commit() as ::core::ffi::c_int) {
                        SQL_AUTOCOMMIT_ON as SQLPOINTER
                    } else {
                        ::core::ptr::null_mut::<::core::ffi::c_void>()
                    },
                    SQL_IS_INTEGER as SQLINTEGER,
                ) as RETCODE;
                if rc as ::core::ffi::c_int != SQL_SUCCESS {
                    pdo_odbc_error(
                        dbh,
                        ::core::ptr::null_mut::<pdo_stmt_t>(),
                        ::core::ptr::null_mut::<::core::ffi::c_void>(),
                        (if php_zend_type_core::value_is_nonzero((*dbh).auto_commit() as ::core::ffi::c_int) {
                            b"SQLSetConnectAttr AUTOCOMMIT = ON\0" as *const u8
                                as *const ::core::ffi::c_char
                        } else {
                            b"SQLSetConnectAttr AUTOCOMMIT = OFF\0" as *const u8
                                as *const ::core::ffi::c_char
                        }) as *mut ::core::ffi::c_char,
                        b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_driver.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        373 as ::core::ffi::c_int,
                    );
                    return false_0 != 0;
                }
            }
            return true_0 != 0;
        }
        _ => {
            strcpy(
                &raw mut (*H).einfo.last_err_msg as *mut ::core::ffi::c_char,
                b"Unknown Attribute\0" as *const u8 as *const ::core::ffi::c_char,
            );
            (*H).einfo.what = b"setAttribute\0" as *const u8
                as *const ::core::ffi::c_char;
            strcpy(
                &raw mut (*H).einfo.last_state as *mut ::core::ffi::c_char,
                b"IM001\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return false_0 != 0;
        }
    };
}
unsafe extern "C" fn pdo_odbc_get_info_string(
    mut dbh: *mut pdo_dbh_t,
    mut type_0: SQLUSMALLINT,
    mut val: *mut zval,
) -> ::core::ffi::c_int {
    let mut rc: RETCODE = 0;
    let mut out_len: SQLSMALLINT = 0;
    let mut buf: [::core::ffi::c_char; 256] = [0; 256];
    let mut H: *mut pdo_odbc_db_handle = (*dbh).driver_data as *mut pdo_odbc_db_handle;
    rc = SQLGetInfo(
        (*H).dbc as SQLHDBC,
        type_0,
        &raw mut buf as *mut ::core::ffi::c_char as SQLPOINTER,
        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as SQLSMALLINT,
        &raw mut out_len,
    ) as RETCODE;
    if rc as ::core::ffi::c_int != SQL_SUCCESS
        && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
    {
        return -(1 as ::core::ffi::c_int);
    }
    let mut __z: *mut zval = val;
    let mut __s: *mut zend_string = zend_string_init(
        &raw mut buf as *mut ::core::ffi::c_char,
        out_len as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn odbc_handle_get_attr(
    mut dbh: *mut pdo_dbh_t,
    mut attr: zend_long,
    mut val: *mut zval,
) -> ::core::ffi::c_int {
    let mut H: *mut pdo_odbc_db_handle = (*dbh).driver_data as *mut pdo_odbc_db_handle;
    match attr {
        5 => {
            let mut _s: *const ::core::ffi::c_char = b"ODBC-unixODBC\0" as *const u8
                as *const ::core::ffi::c_char;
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
        4 => return pdo_odbc_get_info_string(dbh, SQL_DBMS_VER as SQLUSMALLINT, val),
        6 => return pdo_odbc_get_info_string(dbh, SQL_DBMS_NAME as SQLUSMALLINT, val),
        1001 => {
            (*val).u1.type_info = (if php_zend_type_core::value_is_nonzero((*H).assume_utf8() as ::core::ffi::c_int) {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return 1 as ::core::ffi::c_int;
        }
        0 => {
            (*val).u1.type_info = (if php_zend_type_core::value_is_nonzero((*dbh).auto_commit() as ::core::ffi::c_int) {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return 1 as ::core::ffi::c_int;
        }
        1 | 2 | 7 | _ => {}
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn odbc_handle_check_liveness(mut dbh: *mut pdo_dbh_t) -> zend_result {
    let mut ret: RETCODE = 0;
    let mut d_name: [UCHAR; 32] = [0; 32];
    let mut len: SQLSMALLINT = 0;
    let mut dead: SQLUINTEGER = SQL_CD_FALSE as SQLUINTEGER;
    let mut H: *mut pdo_odbc_db_handle = (*dbh).driver_data as *mut pdo_odbc_db_handle;
    ret = SQLGetConnectAttr(
        (*H).dbc as SQLHDBC,
        SQL_ATTR_CONNECTION_DEAD as SQLINTEGER,
        &raw mut dead as SQLPOINTER,
        0 as SQLINTEGER,
        ::core::ptr::null_mut::<SQLINTEGER>(),
    ) as RETCODE;
    if ret as ::core::ffi::c_int == SQL_SUCCESS && dead == SQL_CD_TRUE as SQLUINTEGER {
        return FAILURE;
    }
    ret = SQLGetInfo(
        (*H).dbc as SQLHDBC,
        SQL_DATA_SOURCE_READ_ONLY as SQLUSMALLINT,
        &raw mut d_name as *mut UCHAR as SQLPOINTER,
        ::core::mem::size_of::<[UCHAR; 32]>() as SQLSMALLINT,
        &raw mut len,
    ) as RETCODE;
    if ret as ::core::ffi::c_int != SQL_SUCCESS
        || php_zend_type_core::value_is_zero(len as ::core::ffi::c_int)
    {
        return FAILURE;
    }
    return SUCCESS;
}
static mut odbc_methods: pdo_dbh_methods = unsafe {
    pdo_dbh_methods {
        closer: Some(odbc_handle_closer as unsafe extern "C" fn(*mut pdo_dbh_t) -> ()),
        preparer: Some(
            odbc_handle_preparer
                as unsafe extern "C" fn(
                    *mut pdo_dbh_t,
                    *mut zend_string,
                    *mut pdo_stmt_t,
                    *mut zval,
                ) -> bool,
        ),
        doer: Some(
            odbc_handle_doer
                as unsafe extern "C" fn(*mut pdo_dbh_t, *const zend_string) -> zend_long,
        ),
        quoter: None,
        begin: Some(odbc_handle_begin as unsafe extern "C" fn(*mut pdo_dbh_t) -> bool),
        commit: Some(odbc_handle_commit as unsafe extern "C" fn(*mut pdo_dbh_t) -> bool),
        rollback: Some(
            odbc_handle_rollback as unsafe extern "C" fn(*mut pdo_dbh_t) -> bool,
        ),
        set_attribute: Some(
            odbc_handle_set_attr
                as unsafe extern "C" fn(*mut pdo_dbh_t, zend_long, *mut zval) -> bool,
        ),
        last_id: None,
        fetch_err: Some(
            pdo_odbc_fetch_error_func
                as unsafe extern "C" fn(*mut pdo_dbh_t, *mut pdo_stmt_t, *mut zval) -> (),
        ),
        get_attribute: Some(
            odbc_handle_get_attr
                as unsafe extern "C" fn(
                    *mut pdo_dbh_t,
                    zend_long,
                    *mut zval,
                ) -> ::core::ffi::c_int,
        ),
        check_liveness: Some(
            odbc_handle_check_liveness
                as unsafe extern "C" fn(*mut pdo_dbh_t) -> zend_result,
        ),
        get_driver_methods: None,
        persistent_shutdown: None,
        in_transaction: None,
        get_gc: None,
        scanner: None,
    }
};
unsafe extern "C" fn pdo_odbc_handle_factory(
    mut dbh: *mut pdo_dbh_t,
    mut driver_options: *mut zval,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut H: *mut pdo_odbc_db_handle = ::core::ptr::null_mut::<pdo_odbc_db_handle>();
    let mut rc: RETCODE = 0;
    let mut use_direct: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut cursor_lib: zend_ulong = 0;
    H = (if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
        __zend_calloc(
            1 as size_t,
            ::core::mem::size_of::<pdo_odbc_db_handle>() as size_t,
        )
    } else {
        _ecalloc(1 as size_t, ::core::mem::size_of::<pdo_odbc_db_handle>() as size_t)
    }) as *mut pdo_odbc_db_handle;
    (*dbh).driver_data = H as *mut ::core::ffi::c_void;
    rc = SQLAllocHandle(
        SQL_HANDLE_ENV as SQLSMALLINT,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        &raw mut (*H).env,
    ) as RETCODE;
    if rc as ::core::ffi::c_int != SQL_SUCCESS
        && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
    {
        pdo_odbc_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            b"SQLAllocHandle: ENV\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            488 as ::core::ffi::c_int,
        );
    } else {
        rc = SQLSetEnvAttr(
            (*H).env as SQLHENV,
            SQL_ATTR_ODBC_VERSION as SQLINTEGER,
            SQL_OV_ODBC3 as SQLPOINTER,
            0 as SQLINTEGER,
        ) as RETCODE;
        if rc as ::core::ffi::c_int != SQL_SUCCESS
            && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
        {
            pdo_odbc_error(
                dbh,
                ::core::ptr::null_mut::<pdo_stmt_t>(),
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                b"SQLSetEnvAttr: ODBC3\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_driver.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                495 as ::core::ffi::c_int,
            );
        } else {
            if pdo_odbc_pool_on != SQL_CP_OFF as zend_ulong {
                rc = SQLSetEnvAttr(
                    (*H).env as SQLHENV,
                    SQL_ATTR_CP_MATCH as SQLINTEGER,
                    pdo_odbc_pool_mode as SQLPOINTER,
                    0 as SQLINTEGER,
                ) as RETCODE;
                if rc as ::core::ffi::c_int != SQL_SUCCESS {
                    pdo_odbc_error(
                        dbh,
                        ::core::ptr::null_mut::<pdo_stmt_t>(),
                        ::core::ptr::null_mut::<::core::ffi::c_void>(),
                        b"SQLSetEnvAttr: SQL_ATTR_CP_MATCH\0" as *const u8
                            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                        b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_driver.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        503 as ::core::ffi::c_int,
                    );
                    current_block = 10718697588836884536;
                } else {
                    current_block = 12209867499936983673;
                }
            } else {
                current_block = 12209867499936983673;
            }
            match current_block {
                10718697588836884536 => {}
                _ => {
                    rc = SQLAllocHandle(
                        SQL_HANDLE_DBC as SQLSMALLINT,
                        (*H).env as SQLHANDLE,
                        &raw mut (*H).dbc,
                    ) as RETCODE;
                    if rc as ::core::ffi::c_int != SQL_SUCCESS
                        && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
                    {
                        pdo_odbc_error(
                            dbh,
                            ::core::ptr::null_mut::<pdo_stmt_t>(),
                            ::core::ptr::null_mut::<::core::ffi::c_void>(),
                            b"SQLAllocHandle: DBC\0" as *const u8
                                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                            b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_driver.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            511 as ::core::ffi::c_int,
                        );
                    } else {
                        rc = SQLSetConnectAttr(
                            (*H).dbc as SQLHDBC,
                            SQL_ATTR_AUTOCOMMIT as SQLINTEGER,
                            (if php_zend_type_core::value_is_nonzero((*dbh).auto_commit() as ::core::ffi::c_int) {
                                SQL_AUTOCOMMIT_ON
                            } else {
                                SQL_AUTOCOMMIT_OFF
                            }) as intptr_t as SQLPOINTER,
                            SQL_IS_INTEGER as SQLINTEGER,
                        ) as RETCODE;
                        if rc as ::core::ffi::c_int != SQL_SUCCESS {
                            pdo_odbc_error(
                                dbh,
                                ::core::ptr::null_mut::<pdo_stmt_t>(),
                                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                                b"SQLSetConnectAttr AUTOCOMMIT\0" as *const u8
                                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                                b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_driver.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                518 as ::core::ffi::c_int,
                            );
                        } else {
                            cursor_lib = pdo_attr_lval(
                                driver_options,
                                PDO_ODBC_ATTR_USE_CURSOR_LIBRARY as ::core::ffi::c_int
                                    as ::core::ffi::c_uint,
                                SQL_CUR_USE_IF_NEEDED as zend_long,
                            ) as zend_ulong;
                            rc = SQLSetConnectAttr(
                                (*H).dbc as SQLHDBC,
                                SQL_ODBC_CURSORS as SQLINTEGER,
                                cursor_lib as SQLPOINTER,
                                SQL_IS_INTEGER as SQLINTEGER,
                            ) as RETCODE;
                            if rc as ::core::ffi::c_int != SQL_SUCCESS
                                && cursor_lib != SQL_CUR_USE_IF_NEEDED as zend_ulong
                            {
                                pdo_odbc_error(
                                    dbh,
                                    ::core::ptr::null_mut::<pdo_stmt_t>(),
                                    ::core::ptr::null_mut::<::core::ffi::c_void>(),
                                    b"SQLSetConnectAttr SQL_ODBC_CURSORS\0" as *const u8
                                        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                                    b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_driver.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    526 as ::core::ffi::c_int,
                                );
                            } else {
                                if !strchr((*dbh).data_source, '=' as i32).is_null() {
                                    let mut dsnbuf: [SQLCHAR; 1024] = [0; 1024];
                                    let mut dsnbuflen: SQLSMALLINT = 0;
                                    use_direct = 1 as ::core::ffi::c_int;
                                    let mut use_uid_arg: bool = php_zend_type_core::ptr_is_present((*dbh).username.is_null())
                                        && zend_memnistr(
                                                (*dbh).data_source,
                                                b"uid=\0" as *const u8 as *const ::core::ffi::c_char,
                                                strlen(
                                                    b"uid=\0" as *const u8 as *const ::core::ffi::c_char,
                                                ),
                                                (*dbh).data_source.offset((*dbh).data_source_len as isize),
                                            )
                                            .is_null();
                                    let mut use_pwd_arg: bool = php_zend_type_core::ptr_is_present((*dbh).password.is_null())
                                        && zend_memnistr(
                                                (*dbh).data_source,
                                                b"pwd=\0" as *const u8 as *const ::core::ffi::c_char,
                                                strlen(
                                                    b"pwd=\0" as *const u8 as *const ::core::ffi::c_char,
                                                ),
                                                (*dbh).data_source.offset((*dbh).data_source_len as isize),
                                            )
                                            .is_null();
                                    if php_zend_type_core::value_is_nonzero(use_uid_arg as ::core::ffi::c_int)
                                        || php_zend_type_core::value_is_nonzero(use_pwd_arg as ::core::ffi::c_int)
                                    {
                                        let mut db: *mut ::core::ffi::c_char = _estrndup(
                                            (*dbh).data_source,
                                            (*dbh).data_source_len,
                                        );
                                        let mut db_end: *mut ::core::ffi::c_char = db
                                            .offset((*dbh).data_source_len as isize);
                                        db_end = db_end.offset(-1);
                                        if *db_end as ::core::ffi::c_uchar as ::core::ffi::c_int
                                            == ';' as i32
                                        {
                                            *db_end = '\0' as i32 as ::core::ffi::c_char;
                                        }
                                        let mut uid: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                            ::core::ffi::c_char,
                                        >();
                                        let mut pwd: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                            ::core::ffi::c_char,
                                        >();
                                        let mut dsn: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                            ::core::ffi::c_char,
                                        >();
                                        let mut should_quote_uid: bool = false;
                                        let mut should_quote_pwd: bool = false;
                                        let mut new_dsn_size: size_t = 0;
                                        if use_uid_arg {
                                            should_quote_uid = !php_odbc_connstr_is_quoted(
                                                (*dbh).username,
                                            )
                                                && php_odbc_connstr_should_quote((*dbh).username)
                                                    as ::core::ffi::c_int != 0;
                                            if should_quote_uid {
                                                let mut estimated_length: size_t = php_odbc_connstr_estimate_quote_length(
                                                    (*dbh).username,
                                                );
                                                uid = (if 0 != 0 {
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
                                                php_odbc_connstr_quote(
                                                    uid,
                                                    (*dbh).username,
                                                    estimated_length,
                                                );
                                            } else {
                                                uid = (*dbh).username;
                                            }
                                            if !use_pwd_arg {
                                                new_dsn_size = strlen(db)
                                                    .wrapping_add(strlen(uid))
                                                    .wrapping_add(
                                                        strlen(
                                                            b";UID=;\0" as *const u8 as *const ::core::ffi::c_char,
                                                        ),
                                                    )
                                                    .wrapping_add(1 as size_t);
                                                dsn = (if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int)
                                                {
                                                    __zend_malloc(new_dsn_size)
                                                } else if 0 != 0 {
                                                    if new_dsn_size <= 8 as size_t {
                                                        _emalloc_8()
                                                    } else if new_dsn_size <= 16 as size_t {
                                                        _emalloc_16()
                                                    } else if new_dsn_size <= 24 as size_t {
                                                        _emalloc_24()
                                                    } else if new_dsn_size <= 32 as size_t {
                                                        _emalloc_32()
                                                    } else if new_dsn_size <= 40 as size_t {
                                                        _emalloc_40()
                                                    } else if new_dsn_size <= 48 as size_t {
                                                        _emalloc_48()
                                                    } else if new_dsn_size <= 56 as size_t {
                                                        _emalloc_56()
                                                    } else if new_dsn_size <= 64 as size_t {
                                                        _emalloc_64()
                                                    } else if new_dsn_size <= 80 as size_t {
                                                        _emalloc_80()
                                                    } else if new_dsn_size <= 96 as size_t {
                                                        _emalloc_96()
                                                    } else if new_dsn_size <= 112 as size_t {
                                                        _emalloc_112()
                                                    } else if new_dsn_size <= 128 as size_t {
                                                        _emalloc_128()
                                                    } else if new_dsn_size <= 160 as size_t {
                                                        _emalloc_160()
                                                    } else if new_dsn_size <= 192 as size_t {
                                                        _emalloc_192()
                                                    } else if new_dsn_size <= 224 as size_t {
                                                        _emalloc_224()
                                                    } else if new_dsn_size <= 256 as size_t {
                                                        _emalloc_256()
                                                    } else if new_dsn_size <= 320 as size_t {
                                                        _emalloc_320()
                                                    } else if new_dsn_size <= 384 as size_t {
                                                        _emalloc_384()
                                                    } else if new_dsn_size <= 448 as size_t {
                                                        _emalloc_448()
                                                    } else if new_dsn_size <= 512 as size_t {
                                                        _emalloc_512()
                                                    } else if new_dsn_size <= 640 as size_t {
                                                        _emalloc_640()
                                                    } else if new_dsn_size <= 768 as size_t {
                                                        _emalloc_768()
                                                    } else if new_dsn_size <= 896 as size_t {
                                                        _emalloc_896()
                                                    } else if new_dsn_size <= 1024 as size_t {
                                                        _emalloc_1024()
                                                    } else if new_dsn_size <= 1280 as size_t {
                                                        _emalloc_1280()
                                                    } else if new_dsn_size <= 1536 as size_t {
                                                        _emalloc_1536()
                                                    } else if new_dsn_size <= 1792 as size_t {
                                                        _emalloc_1792()
                                                    } else if new_dsn_size <= 2048 as size_t {
                                                        _emalloc_2048()
                                                    } else if new_dsn_size <= 2560 as size_t {
                                                        _emalloc_2560()
                                                    } else if new_dsn_size <= 3072 as size_t {
                                                        _emalloc_3072()
                                                    } else if new_dsn_size <= ZEND_MM_MAX_LARGE_SIZE {
                                                        _emalloc_large(new_dsn_size)
                                                    } else {
                                                        _emalloc_huge(new_dsn_size)
                                                    }
                                                } else {
                                                    _emalloc(new_dsn_size)
                                                }) as *mut ::core::ffi::c_char;
                                                ap_php_snprintf(
                                                    dsn,
                                                    new_dsn_size,
                                                    b"%s;UID=%s;\0" as *const u8 as *const ::core::ffi::c_char,
                                                    db,
                                                    uid,
                                                );
                                            }
                                        }
                                        if use_pwd_arg {
                                            should_quote_pwd = !php_odbc_connstr_is_quoted(
                                                (*dbh).password,
                                            )
                                                && php_odbc_connstr_should_quote((*dbh).password)
                                                    as ::core::ffi::c_int != 0;
                                            if should_quote_pwd {
                                                let mut estimated_length_0: size_t = php_odbc_connstr_estimate_quote_length(
                                                    (*dbh).password,
                                                );
                                                pwd = (if 0 != 0 {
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
                                                php_odbc_connstr_quote(
                                                    pwd,
                                                    (*dbh).password,
                                                    estimated_length_0,
                                                );
                                            } else {
                                                pwd = (*dbh).password;
                                            }
                                            if !use_uid_arg {
                                                new_dsn_size = strlen(db)
                                                    .wrapping_add(strlen(pwd))
                                                    .wrapping_add(
                                                        strlen(
                                                            b";PWD=;\0" as *const u8 as *const ::core::ffi::c_char,
                                                        ),
                                                    )
                                                    .wrapping_add(1 as size_t);
                                                dsn = (if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int)
                                                {
                                                    __zend_malloc(new_dsn_size)
                                                } else if 0 != 0 {
                                                    if new_dsn_size <= 8 as size_t {
                                                        _emalloc_8()
                                                    } else if new_dsn_size <= 16 as size_t {
                                                        _emalloc_16()
                                                    } else if new_dsn_size <= 24 as size_t {
                                                        _emalloc_24()
                                                    } else if new_dsn_size <= 32 as size_t {
                                                        _emalloc_32()
                                                    } else if new_dsn_size <= 40 as size_t {
                                                        _emalloc_40()
                                                    } else if new_dsn_size <= 48 as size_t {
                                                        _emalloc_48()
                                                    } else if new_dsn_size <= 56 as size_t {
                                                        _emalloc_56()
                                                    } else if new_dsn_size <= 64 as size_t {
                                                        _emalloc_64()
                                                    } else if new_dsn_size <= 80 as size_t {
                                                        _emalloc_80()
                                                    } else if new_dsn_size <= 96 as size_t {
                                                        _emalloc_96()
                                                    } else if new_dsn_size <= 112 as size_t {
                                                        _emalloc_112()
                                                    } else if new_dsn_size <= 128 as size_t {
                                                        _emalloc_128()
                                                    } else if new_dsn_size <= 160 as size_t {
                                                        _emalloc_160()
                                                    } else if new_dsn_size <= 192 as size_t {
                                                        _emalloc_192()
                                                    } else if new_dsn_size <= 224 as size_t {
                                                        _emalloc_224()
                                                    } else if new_dsn_size <= 256 as size_t {
                                                        _emalloc_256()
                                                    } else if new_dsn_size <= 320 as size_t {
                                                        _emalloc_320()
                                                    } else if new_dsn_size <= 384 as size_t {
                                                        _emalloc_384()
                                                    } else if new_dsn_size <= 448 as size_t {
                                                        _emalloc_448()
                                                    } else if new_dsn_size <= 512 as size_t {
                                                        _emalloc_512()
                                                    } else if new_dsn_size <= 640 as size_t {
                                                        _emalloc_640()
                                                    } else if new_dsn_size <= 768 as size_t {
                                                        _emalloc_768()
                                                    } else if new_dsn_size <= 896 as size_t {
                                                        _emalloc_896()
                                                    } else if new_dsn_size <= 1024 as size_t {
                                                        _emalloc_1024()
                                                    } else if new_dsn_size <= 1280 as size_t {
                                                        _emalloc_1280()
                                                    } else if new_dsn_size <= 1536 as size_t {
                                                        _emalloc_1536()
                                                    } else if new_dsn_size <= 1792 as size_t {
                                                        _emalloc_1792()
                                                    } else if new_dsn_size <= 2048 as size_t {
                                                        _emalloc_2048()
                                                    } else if new_dsn_size <= 2560 as size_t {
                                                        _emalloc_2560()
                                                    } else if new_dsn_size <= 3072 as size_t {
                                                        _emalloc_3072()
                                                    } else if new_dsn_size <= ZEND_MM_MAX_LARGE_SIZE {
                                                        _emalloc_large(new_dsn_size)
                                                    } else {
                                                        _emalloc_huge(new_dsn_size)
                                                    }
                                                } else {
                                                    _emalloc(new_dsn_size)
                                                }) as *mut ::core::ffi::c_char;
                                                ap_php_snprintf(
                                                    dsn,
                                                    new_dsn_size,
                                                    b"%s;PWD=%s;\0" as *const u8 as *const ::core::ffi::c_char,
                                                    db,
                                                    pwd,
                                                );
                                            }
                                        }
                                        if php_zend_type_core::value_is_nonzero(use_uid_arg as ::core::ffi::c_int)
                                            && php_zend_type_core::value_is_nonzero(use_pwd_arg as ::core::ffi::c_int)
                                        {
                                            new_dsn_size = strlen(db)
                                                .wrapping_add(strlen(uid))
                                                .wrapping_add(strlen(pwd))
                                                .wrapping_add(
                                                    strlen(
                                                        b";UID=;PWD=;\0" as *const u8 as *const ::core::ffi::c_char,
                                                    ),
                                                )
                                                .wrapping_add(1 as size_t);
                                            dsn = (if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int)
                                            {
                                                __zend_malloc(new_dsn_size)
                                            } else if 0 != 0 {
                                                if new_dsn_size <= 8 as size_t {
                                                    _emalloc_8()
                                                } else if new_dsn_size <= 16 as size_t {
                                                    _emalloc_16()
                                                } else if new_dsn_size <= 24 as size_t {
                                                    _emalloc_24()
                                                } else if new_dsn_size <= 32 as size_t {
                                                    _emalloc_32()
                                                } else if new_dsn_size <= 40 as size_t {
                                                    _emalloc_40()
                                                } else if new_dsn_size <= 48 as size_t {
                                                    _emalloc_48()
                                                } else if new_dsn_size <= 56 as size_t {
                                                    _emalloc_56()
                                                } else if new_dsn_size <= 64 as size_t {
                                                    _emalloc_64()
                                                } else if new_dsn_size <= 80 as size_t {
                                                    _emalloc_80()
                                                } else if new_dsn_size <= 96 as size_t {
                                                    _emalloc_96()
                                                } else if new_dsn_size <= 112 as size_t {
                                                    _emalloc_112()
                                                } else if new_dsn_size <= 128 as size_t {
                                                    _emalloc_128()
                                                } else if new_dsn_size <= 160 as size_t {
                                                    _emalloc_160()
                                                } else if new_dsn_size <= 192 as size_t {
                                                    _emalloc_192()
                                                } else if new_dsn_size <= 224 as size_t {
                                                    _emalloc_224()
                                                } else if new_dsn_size <= 256 as size_t {
                                                    _emalloc_256()
                                                } else if new_dsn_size <= 320 as size_t {
                                                    _emalloc_320()
                                                } else if new_dsn_size <= 384 as size_t {
                                                    _emalloc_384()
                                                } else if new_dsn_size <= 448 as size_t {
                                                    _emalloc_448()
                                                } else if new_dsn_size <= 512 as size_t {
                                                    _emalloc_512()
                                                } else if new_dsn_size <= 640 as size_t {
                                                    _emalloc_640()
                                                } else if new_dsn_size <= 768 as size_t {
                                                    _emalloc_768()
                                                } else if new_dsn_size <= 896 as size_t {
                                                    _emalloc_896()
                                                } else if new_dsn_size <= 1024 as size_t {
                                                    _emalloc_1024()
                                                } else if new_dsn_size <= 1280 as size_t {
                                                    _emalloc_1280()
                                                } else if new_dsn_size <= 1536 as size_t {
                                                    _emalloc_1536()
                                                } else if new_dsn_size <= 1792 as size_t {
                                                    _emalloc_1792()
                                                } else if new_dsn_size <= 2048 as size_t {
                                                    _emalloc_2048()
                                                } else if new_dsn_size <= 2560 as size_t {
                                                    _emalloc_2560()
                                                } else if new_dsn_size <= 3072 as size_t {
                                                    _emalloc_3072()
                                                } else if new_dsn_size <= ZEND_MM_MAX_LARGE_SIZE {
                                                    _emalloc_large(new_dsn_size)
                                                } else {
                                                    _emalloc_huge(new_dsn_size)
                                                }
                                            } else {
                                                _emalloc(new_dsn_size)
                                            }) as *mut ::core::ffi::c_char;
                                            ap_php_snprintf(
                                                dsn,
                                                new_dsn_size,
                                                b"%s;UID=%s;PWD=%s;\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                db,
                                                uid,
                                                pwd,
                                            );
                                        }
                                        if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
                                            free(
                                                (*dbh).data_source as *mut ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        } else {
                                            _efree(
                                                (*dbh).data_source as *mut ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        };
                                        (*dbh).data_source = dsn;
                                        (*dbh).data_source_len = strlen(dsn);
                                        if php_zend_type_core::ptr_is_present(uid.is_null())
                                            && php_zend_type_core::value_is_nonzero(should_quote_uid as ::core::ffi::c_int)
                                        {
                                            _efree(uid as *mut ::core::ffi::c_void);
                                        }
                                        if php_zend_type_core::ptr_is_present(pwd.is_null())
                                            && php_zend_type_core::value_is_nonzero(should_quote_pwd as ::core::ffi::c_int)
                                        {
                                            _efree(pwd as *mut ::core::ffi::c_void);
                                        }
                                        _efree(db as *mut ::core::ffi::c_void);
                                    }
                                    rc = SQLDriverConnect(
                                        (*H).dbc as SQLHDBC,
                                        NULL_0,
                                        (*dbh).data_source as *mut SQLCHAR,
                                        (*dbh).data_source_len as SQLSMALLINT,
                                        &raw mut dsnbuf as *mut SQLCHAR,
                                        (::core::mem::size_of::<[SQLCHAR; 1024]>() as usize)
                                            .wrapping_sub(1 as usize) as SQLSMALLINT,
                                        &raw mut dsnbuflen,
                                        SQL_DRIVER_NOPROMPT as SQLUSMALLINT,
                                    ) as RETCODE;
                                }
                                if php_zend_type_core::value_is_zero(use_direct) {
                                    rc = SQLConnect(
                                        (*H).dbc as SQLHDBC,
                                        (*dbh).data_source as *mut SQLCHAR,
                                        SQL_NTS as SQLSMALLINT,
                                        (if php_zend_type_core::ptr_is_present((*dbh).username.is_null()) {
                                            (*dbh).username as *const ::core::ffi::c_char
                                        } else {
                                            b"\0" as *const u8 as *const ::core::ffi::c_char
                                        }) as *mut SQLCHAR,
                                        SQL_NTS as SQLSMALLINT,
                                        (if php_zend_type_core::ptr_is_present((*dbh).password.is_null()) {
                                            (*dbh).password as *const ::core::ffi::c_char
                                        } else {
                                            b"\0" as *const u8 as *const ::core::ffi::c_char
                                        }) as *mut SQLCHAR,
                                        SQL_NTS as SQLSMALLINT,
                                    ) as RETCODE;
                                }
                                if rc as ::core::ffi::c_int != SQL_SUCCESS
                                    && rc as ::core::ffi::c_int != SQL_SUCCESS_WITH_INFO
                                {
                                    pdo_odbc_error(
                                        dbh,
                                        ::core::ptr::null_mut::<pdo_stmt_t>(),
                                        ::core::ptr::null_mut::<::core::ffi::c_void>(),
                                        (if php_zend_type_core::value_is_nonzero(use_direct) {
                                            b"SQLDriverConnect\0" as *const u8
                                                as *const ::core::ffi::c_char
                                        } else {
                                            b"SQLConnect\0" as *const u8 as *const ::core::ffi::c_char
                                        }) as *mut ::core::ffi::c_char,
                                        b"/home/hatch/workspace/php-src/ext/pdo_odbc/odbc_driver.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        618 as ::core::ffi::c_int,
                                    );
                                } else {
                                    (*dbh).methods = &raw const odbc_methods;
                                    (*dbh)
                                        .set_alloc_own_columns(
                                            (1 as ::core::ffi::c_int != 0) as bool,
                                        );
                                    return 1 as ::core::ffi::c_int;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    (*dbh).methods = &raw const odbc_methods;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub static mut pdo_odbc_driver: pdo_driver_t = pdo_driver_t {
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
    pdo_odbc_driver = pdo_driver_t {
        driver_name: b"odbc\0" as *const u8 as *const ::core::ffi::c_char,
        driver_name_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        api_version: PDO_DRIVER_API as zend_ulong,
        db_handle_factory: Some(
            pdo_odbc_handle_factory
                as unsafe extern "C" fn(*mut pdo_dbh_t, *mut zval) -> ::core::ffi::c_int,
        ),
    };
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
