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
pub struct tds_dblib_loginrec {
    _private: [u8; 0],
}
#[repr(C)]
pub struct tds_dblib_dbprocess {
    _private: [u8; 0],
}
extern "C" {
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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn add_next_index_long(arg: *mut zval, n: zend_long) -> zend_result;
    fn add_next_index_string(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_calloc(nmemb: size_t, len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_strdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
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
    fn dbcancel(dbproc: *mut DBPROCESS) -> RETCODE;
    fn dbcanquery(dbproc: *mut DBPROCESS) -> RETCODE;
    fn dbclose(dbproc: *mut DBPROCESS);
    fn dbcmd(dbproc: *mut DBPROCESS, cmdstring: *const ::core::ffi::c_char) -> RETCODE;
    fn dbcoltype(
        dbproc: *mut DBPROCESS,
        column: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn dbconvert(
        dbproc: *mut DBPROCESS,
        srctype: ::core::ffi::c_int,
        src: *const BYTE,
        srclen: DBINT,
        desttype: ::core::ffi::c_int,
        dest: *mut BYTE,
        destlen: DBINT,
    ) -> DBINT;
    fn dbcount(dbproc: *mut DBPROCESS) -> DBINT;
    fn dbdata(dbproc: *mut DBPROCESS, column: ::core::ffi::c_int) -> *mut BYTE;
    fn dbdatlen(dbproc: *mut DBPROCESS, column: ::core::ffi::c_int) -> DBINT;
    fn dberrhandle(handler: EHANDLEFUNC) -> EHANDLEFUNC;
    fn dblogin() -> *mut LOGINREC;
    fn dbloginfree(login: *mut LOGINREC);
    fn dbmsghandle(handler: MHANDLEFUNC) -> MHANDLEFUNC;
    fn dbnextrow(dbproc: *mut DBPROCESS) -> STATUS;
    fn dbnumcols(dbproc: *mut DBPROCESS) -> ::core::ffi::c_int;
    fn tdsdbopen(
        login: *mut LOGINREC,
        server: *const ::core::ffi::c_char,
        msdblib: ::core::ffi::c_int,
    ) -> *mut DBPROCESS;
    fn dbresults(dbproc: *mut DBPROCESS) -> RETCODE;
    fn dbsetlogintime(seconds: ::core::ffi::c_int) -> RETCODE;
    fn dbsetopt(
        dbproc: *mut DBPROCESS,
        option: ::core::ffi::c_int,
        char_param: *const ::core::ffi::c_char,
        int_param: ::core::ffi::c_int,
    ) -> RETCODE;
    fn dbsettime(seconds: ::core::ffi::c_int) -> RETCODE;
    fn dbsetuserdata(dbproc: *mut DBPROCESS, ptr: *mut BYTE);
    fn dbsqlexec(dbproc: *mut DBPROCESS) -> RETCODE;
    fn dbtds(dbprocess: *mut DBPROCESS) -> ::core::ffi::c_int;
    fn dbversion() -> *const ::core::ffi::c_char;
    fn dbsetlname(
        login: *mut LOGINREC,
        value: *const ::core::ffi::c_char,
        which: ::core::ffi::c_int,
    ) -> RETCODE;
    fn dbsetlversion(login: *mut LOGINREC, version: BYTE) -> RETCODE;
    fn pdo_dblib_error_handler(
        dbproc: *mut DBPROCESS,
        severity: ::core::ffi::c_int,
        dberr: ::core::ffi::c_int,
        oserr: ::core::ffi::c_int,
        dberrstr: *mut ::core::ffi::c_char,
        oserrstr: *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn pdo_dblib_msg_handler(
        dbproc: *mut DBPROCESS,
        msgno: DBINT,
        msgstate: ::core::ffi::c_int,
        severity: ::core::ffi::c_int,
        msgtext: *mut ::core::ffi::c_char,
        srvname: *mut ::core::ffi::c_char,
        procname: *mut ::core::ffi::c_char,
        line: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static dblib_stmt_methods: pdo_stmt_methods;
    fn pdo_dblib_err_dtor(err: *mut pdo_dblib_err);
    static mut dblib_globals: zend_dblib_globals;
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
// Hand-written bitfield accessors (round 541, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
// Hand-written bitfield accessors (round 541, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
pub type RETCODE = ::core::ffi::c_int;
pub type STATUS = ::core::ffi::c_int;
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
pub const SYBMSDATETIMEOFFSET: C2RustUnnamed_18 = 43;
pub const SYBMSDATETIME2: C2RustUnnamed_18 = 42;
pub const SYBMSTIME: C2RustUnnamed_18 = 41;
pub const SYBMSDATE: C2RustUnnamed_18 = 40;
pub const SYBBIGTIME: C2RustUnnamed_18 = 188;
pub const SYBBIGDATETIME: C2RustUnnamed_18 = 187;
pub const SYBTIME: C2RustUnnamed_18 = 51;
pub const SYBDATE: C2RustUnnamed_18 = 49;
pub const SYBNVARCHAR: C2RustUnnamed_18 = 103;
pub const SYBDATETIMN: C2RustUnnamed_18 = 111;
pub const SYBMONEYN: C2RustUnnamed_18 = 110;
pub const SYBFLTN: C2RustUnnamed_18 = 109;
pub const SYBDECIMAL: C2RustUnnamed_18 = 106;
pub const SYBNUMERIC: C2RustUnnamed_18 = 108;
pub const SYBVARBINARY: C2RustUnnamed_18 = 37;
pub const SYBVOID: C2RustUnnamed_18 = 31;
pub const SYBBINARY: C2RustUnnamed_18 = 45;
pub const SYBREAL: C2RustUnnamed_18 = 59;
pub const SYBDATETIME4: C2RustUnnamed_18 = 58;
pub const SYBMONEY: C2RustUnnamed_18 = 60;
pub const SYBMONEY4: C2RustUnnamed_18 = 122;
pub const SYBIMAGE: C2RustUnnamed_18 = 34;
pub const SYBNTEXT: C2RustUnnamed_18 = 99;
pub const SYBTEXT: C2RustUnnamed_18 = 35;
pub const SYBBITN: C2RustUnnamed_18 = 104;
pub const SYBBIT: C2RustUnnamed_18 = 50;
pub const SYBDATETIME: C2RustUnnamed_18 = 61;
pub const SYBFLT8: C2RustUnnamed_18 = 62;
pub const SYBINT8: C2RustUnnamed_18 = 127;
pub const SYBINT4: C2RustUnnamed_18 = 56;
pub const SYBINT2: C2RustUnnamed_18 = 52;
pub const SYBINT1: C2RustUnnamed_18 = 48;
pub const SYBINTN: C2RustUnnamed_18 = 38;
pub const SYBVARCHAR: C2RustUnnamed_18 = 39;
pub const SYBCHAR: C2RustUnnamed_18 = 47;
pub type DBINT = int32_t;
pub type LOGINREC = tds_dblib_loginrec;
pub type BYTE = ::core::ffi::c_uchar;
pub type DBPROCESS = tds_dblib_dbprocess;
pub type EHANDLEFUNC = Option<
    unsafe extern "C" fn(
        *mut DBPROCESS,
        ::core::ffi::c_int,
        ::core::ffi::c_int,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_char,
        *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int,
>;
pub type MHANDLEFUNC = Option<
    unsafe extern "C" fn(
        *mut DBPROCESS,
        DBINT,
        ::core::ffi::c_int,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_char,
        *mut ::core::ffi::c_char,
        *mut ::core::ffi::c_char,
        ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_dblib_err {
    pub severity: ::core::ffi::c_int,
    pub oserr: ::core::ffi::c_int,
    pub dberr: ::core::ffi::c_int,
    pub oserrstr: *mut ::core::ffi::c_char,
    pub dberrstr: *mut ::core::ffi::c_char,
    pub sqlstate: *mut ::core::ffi::c_char,
    pub lastmsg: *mut ::core::ffi::c_char,
}
pub type zend_dblib_globals = _zend_dblib_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_dblib_globals {
    pub err: pdo_dblib_err,
    pub sqlstate: [::core::ffi::c_char; 6],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_dblib_db_handle {
    pub login: *mut LOGINREC,
    pub link: *mut DBPROCESS,
    pub err: pdo_dblib_err,
    pub assume_national_character_set_strings_stringify_uniqueidentifier_skip_empty_rowsets_datetime_convert: [u8; 1],
    pub c2rust_padding: [u8; 7],
}
// Hand-written bitfield accessors (round 541, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
impl pdo_dblib_db_handle {
    pub fn assume_national_character_set_strings(&self) -> u32 {
        ((u8::from_le_bytes(self.assume_national_character_set_strings_stringify_uniqueidentifier_skip_empty_rowsets_datetime_convert) >> 0) & 1) as u32
    }
    pub fn set_assume_national_character_set_strings(&mut self, value: u32) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.assume_national_character_set_strings_stringify_uniqueidentifier_skip_empty_rowsets_datetime_convert);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.assume_national_character_set_strings_stringify_uniqueidentifier_skip_empty_rowsets_datetime_convert = bits.to_le_bytes();
    }
    pub fn stringify_uniqueidentifier(&self) -> u32 {
        ((u8::from_le_bytes(self.assume_national_character_set_strings_stringify_uniqueidentifier_skip_empty_rowsets_datetime_convert) >> 1) & 1) as u32
    }
    pub fn set_stringify_uniqueidentifier(&mut self, value: u32) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.assume_national_character_set_strings_stringify_uniqueidentifier_skip_empty_rowsets_datetime_convert);
        bits = (bits & !(1 << 1)) | ((value & 1) << 1);
        self.assume_national_character_set_strings_stringify_uniqueidentifier_skip_empty_rowsets_datetime_convert = bits.to_le_bytes();
    }
    pub fn skip_empty_rowsets(&self) -> u32 {
        ((u8::from_le_bytes(self.assume_national_character_set_strings_stringify_uniqueidentifier_skip_empty_rowsets_datetime_convert) >> 2) & 1) as u32
    }
    pub fn set_skip_empty_rowsets(&mut self, value: u32) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.assume_national_character_set_strings_stringify_uniqueidentifier_skip_empty_rowsets_datetime_convert);
        bits = (bits & !(1 << 2)) | ((value & 1) << 2);
        self.assume_national_character_set_strings_stringify_uniqueidentifier_skip_empty_rowsets_datetime_convert = bits.to_le_bytes();
    }
    pub fn datetime_convert(&self) -> u32 {
        ((u8::from_le_bytes(self.assume_national_character_set_strings_stringify_uniqueidentifier_skip_empty_rowsets_datetime_convert) >> 3) & 1) as u32
    }
    pub fn set_datetime_convert(&mut self, value: u32) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.assume_national_character_set_strings_stringify_uniqueidentifier_skip_empty_rowsets_datetime_convert);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.assume_national_character_set_strings_stringify_uniqueidentifier_skip_empty_rowsets_datetime_convert = bits.to_le_bytes();
    }
}
pub const PDO_DBLIB_ATTR_DATETIME_CONVERT: C2RustUnnamed_19 = 1006;
pub const PDO_DBLIB_ATTR_SKIP_EMPTY_ROWSETS: C2RustUnnamed_19 = 1005;
pub const PDO_DBLIB_ATTR_TDS_VERSION: C2RustUnnamed_19 = 1004;
pub const PDO_DBLIB_ATTR_VERSION: C2RustUnnamed_19 = 1003;
pub const PDO_DBLIB_ATTR_STRINGIFY_UNIQUEIDENTIFIER: C2RustUnnamed_19 = 1002;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_dblib_stmt {
    pub H: *mut pdo_dblib_db_handle,
    pub err: pdo_dblib_err,
    pub computed_column_name_count: ::core::ffi::c_uint,
}
pub const PDO_DBLIB_ATTR_QUERY_TIMEOUT: C2RustUnnamed_19 = 1001;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_dblib_keyval {
    pub key: *const ::core::ffi::c_char,
    pub value: ::core::ffi::c_int,
}
pub const PDO_DBLIB_ATTR_CONNECTION_TIMEOUT: C2RustUnnamed_19 = 1000;
pub type C2RustUnnamed_19 = ::core::ffi::c_uint;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zval_get_long(mut op: *const zval) -> zend_long {
    return if (zval_get_type(op) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*op).value.lval
    } else {
        zval_get_long_func(op, false_0 != 0)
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
pub const DBVERSION_46: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const DBVERSION_100: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const DBVERSION_42: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const DBVERSION_70: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const DBVERSION_71: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const DBVERSION_72: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const DBVERSION_73: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const DBVERSION_74: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const DBTDS_2_0: ::core::ffi::c_int = 1;
pub const DBTDS_3_4: ::core::ffi::c_int = 2;
pub const DBTDS_4_0: ::core::ffi::c_int = 3;
pub const DBTDS_4_2: ::core::ffi::c_int = 4;
pub const DBTDS_4_6: ::core::ffi::c_int = 5;
pub const DBTDS_4_9_5: ::core::ffi::c_int = 6;
pub const DBTDS_5_0: ::core::ffi::c_int = 7;
pub const DBTDS_7_0: ::core::ffi::c_int = 8;
pub const DBTDS_7_1: ::core::ffi::c_int = 9;
pub const DBTDS_7_2: ::core::ffi::c_int = 10;
pub const DBTDS_7_3: ::core::ffi::c_int = 11;
pub const DBTDS_7_4: ::core::ffi::c_int = 12;
pub const NO_MORE_ROWS: ::core::ffi::c_int = -(2 as ::core::ffi::c_int);
pub const NO_MORE_RESULTS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SUCCEED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const FAIL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const DBSETUSER: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const DBSETPWD: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const DBSETAPP: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const DBSETCHARSET: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const DBSETDBNAME: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
#[no_mangle]
pub static mut pdo_dblib_datatypes: *mut zval = ::core::ptr::null::<zval>() as *mut zval;
unsafe extern "C" fn dblib_fetch_error(
    mut dbh: *mut pdo_dbh_t,
    mut stmt: *mut pdo_stmt_t,
    mut info: *mut zval,
) {
    let mut H: *mut pdo_dblib_db_handle = (*dbh).driver_data as *mut pdo_dblib_db_handle;
    let mut einfo: *mut pdo_dblib_err = &raw mut (*H).err;
    let mut S: *mut pdo_dblib_stmt = ::core::ptr::null_mut::<pdo_dblib_stmt>();
    let mut message: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        S = (*stmt).driver_data as *mut pdo_dblib_stmt;
        einfo = &raw mut (*S).err;
    }
    if php_zend_type_core::ptr_is_present((*einfo).lastmsg.is_null()) {
        msg = (*einfo).lastmsg;
    } else if php_zend_type_core::ptr_is_present(dblib_globals.err.lastmsg.is_null()) {
        msg = dblib_globals.err.lastmsg;
        dblib_globals.err.lastmsg = ::core::ptr::null_mut::<::core::ffi::c_char>();
    } else {
        msg = (*einfo).dberrstr;
    }
    if php_zend_type_core::ptr_is_absent(msg.is_null()) && (*einfo).dberr == 0 as ::core::ffi::c_int
        && (*einfo).oserr == 0 as ::core::ffi::c_int
        && (*einfo).severity == 0 as ::core::ffi::c_int
    {
        return;
    }
    zend_spprintf(
        &raw mut message,
        0 as size_t,
        b"%s [%d] (severity %d) [%s]\0" as *const u8 as *const ::core::ffi::c_char,
        msg,
        (*einfo).dberr,
        (*einfo).severity,
        if php_zend_type_core::ptr_is_present(stmt.is_null()) {
            &raw mut (*(*stmt).active_query_string).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    add_next_index_long(info, (*einfo).dberr as zend_long);
    add_next_index_string(info, message);
    _efree(message as *mut ::core::ffi::c_void);
    add_next_index_long(info, (*einfo).oserr as zend_long);
    add_next_index_long(info, (*einfo).severity as zend_long);
    if php_zend_type_core::ptr_is_present((*einfo).oserrstr.is_null()) {
        add_next_index_string(info, (*einfo).oserrstr);
    }
}
unsafe extern "C" fn dblib_handle_closer(mut dbh: *mut pdo_dbh_t) {
    let mut H: *mut pdo_dblib_db_handle = (*dbh).driver_data as *mut pdo_dblib_db_handle;
    if php_zend_type_core::ptr_is_present(H.is_null()) {
        if php_zend_type_core::ptr_is_present((*H).link.is_null()) {
            dbsetuserdata((*H).link, &raw mut (*H).err as *mut BYTE);
            dbclose((*H).link);
            (*H).link = ::core::ptr::null_mut::<DBPROCESS>();
        }
        pdo_dblib_err_dtor(&raw mut (*H).err);
        if php_zend_type_core::ptr_is_present((*H).login.is_null()) {
            dbloginfree((*H).login);
            (*H).login = ::core::ptr::null_mut::<LOGINREC>();
        }
        if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
            free(H as *mut ::core::ffi::c_void);
        } else {
            _efree(H as *mut ::core::ffi::c_void);
        };
        (*dbh).driver_data = NULL;
    }
}
unsafe extern "C" fn dblib_handle_request_shutdown(mut dbh: *mut pdo_dbh_t) {
    let mut H: *mut pdo_dblib_db_handle = (*dbh).driver_data as *mut pdo_dblib_db_handle;
    if php_zend_type_core::ptr_is_present(H.is_null()) && (*dbh).refcount <= 2 as uint32_t {
        pdo_dblib_err_dtor(&raw mut (*H).err);
    }
}
unsafe extern "C" fn dblib_handle_preparer(
    mut dbh: *mut pdo_dbh_t,
    mut sql: *mut zend_string,
    mut stmt: *mut pdo_stmt_t,
    mut driver_options: *mut zval,
) -> bool {
    let mut H: *mut pdo_dblib_db_handle = (*dbh).driver_data as *mut pdo_dblib_db_handle;
    let mut S: *mut pdo_dblib_stmt = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<pdo_dblib_stmt>() as size_t,
    ) as *mut pdo_dblib_stmt;
    (*S).H = H;
    (*stmt).driver_data = S as *mut ::core::ffi::c_void;
    (*stmt).methods = &raw const dblib_stmt_methods;
    (*stmt)
        .set_supports_placeholders(
            PDO_PLACEHOLDER_NONE as ::core::ffi::c_int as uint16_t as uint16_t,
        );
    (*S).computed_column_name_count = 0 as ::core::ffi::c_uint;
    (*S).err.sqlstate = &raw mut (*stmt).error_code as *mut ::core::ffi::c_char;
    return true_0 != 0;
}
unsafe extern "C" fn dblib_handle_doer(
    mut dbh: *mut pdo_dbh_t,
    mut sql: *const zend_string,
) -> zend_long {
    let mut H: *mut pdo_dblib_db_handle = (*dbh).driver_data as *mut pdo_dblib_db_handle;
    let mut ret: RETCODE = 0;
    let mut resret: RETCODE = 0;
    dbsetuserdata((*H).link, &raw mut (*H).err as *mut BYTE);
    if FAIL == dbcmd((*H).link, &raw const (*sql).val as *const ::core::ffi::c_char) {
        return -(1 as ::core::ffi::c_int) as zend_long;
    }
    if FAIL == dbsqlexec((*H).link) {
        return -(1 as ::core::ffi::c_int) as zend_long;
    }
    resret = dbresults((*H).link);
    if resret == FAIL {
        return -(1 as ::core::ffi::c_int) as zend_long;
    }
    ret = dbnextrow((*H).link) as RETCODE;
    if ret == FAIL {
        return -(1 as ::core::ffi::c_int) as zend_long;
    }
    if dbnumcols((*H).link) <= 0 as ::core::ffi::c_int {
        return dbcount((*H).link) as zend_long;
    }
    dbcanquery((*H).link);
    return dbcount((*H).link) as zend_long;
}
unsafe extern "C" fn dblib_handle_quoter(
    mut dbh: *mut pdo_dbh_t,
    mut unquoted: *const zend_string,
    mut paramtype: pdo_param_type,
) -> *mut zend_string {
    let mut H: *mut pdo_dblib_db_handle = (*dbh).driver_data as *mut pdo_dblib_db_handle;
    let mut use_national_character_set: bool = 0 as ::core::ffi::c_int != 0;
    let mut i: size_t = 0;
    let mut q: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut quotedlen: size_t = 0 as size_t;
    let mut extralen: size_t = 0 as size_t;
    let mut quoted_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if (*H).assume_national_character_set_strings() != 0 {
        use_national_character_set = 1 as ::core::ffi::c_int != 0;
    }
    if paramtype as ::core::ffi::c_uint
        & PDO_PARAM_STR_NATL as ::core::ffi::c_int as ::core::ffi::c_uint
        == PDO_PARAM_STR_NATL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        use_national_character_set = 1 as ::core::ffi::c_int != 0;
    }
    if paramtype as ::core::ffi::c_uint
        & PDO_PARAM_STR_CHAR as ::core::ffi::c_int as ::core::ffi::c_uint
        == PDO_PARAM_STR_CHAR as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        use_national_character_set = 0 as ::core::ffi::c_int != 0;
    }
    i = 0 as size_t;
    while i < (*unquoted).len {
        if *(&raw const (*unquoted).val as *const ::core::ffi::c_char).offset(i as isize)
            as ::core::ffi::c_int == '\'' as i32
        {
            extralen = extralen.wrapping_add(1);
        }
        quotedlen = quotedlen.wrapping_add(1);
        i = i.wrapping_add(1);
    }
    quotedlen = quotedlen.wrapping_add(2 as size_t);
    if use_national_character_set {
        quotedlen = quotedlen.wrapping_add(1);
    }
    if (quotedlen
        > (18446744073709551615 as size_t)
            .wrapping_sub(
                (24 as size_t)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
            .wrapping_sub(extralen)) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    quotedlen = quotedlen.wrapping_add(extralen);
    quoted_str = zend_string_alloc(quotedlen, 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
    q = &raw mut (*quoted_str).val as *mut ::core::ffi::c_char;
    if use_national_character_set {
        let fresh0 = q;
        q = q.offset(1);
        *fresh0 = 'N' as i32 as ::core::ffi::c_char;
    }
    let fresh1 = q;
    q = q.offset(1);
    *fresh1 = '\'' as i32 as ::core::ffi::c_char;
    i = 0 as size_t;
    while i < (*unquoted).len {
        if *(&raw const (*unquoted).val as *const ::core::ffi::c_char).offset(i as isize)
            as ::core::ffi::c_int == '\'' as i32
        {
            let fresh2 = q;
            q = q.offset(1);
            *fresh2 = '\'' as i32 as ::core::ffi::c_char;
            let fresh3 = q;
            q = q.offset(1);
            *fresh3 = '\'' as i32 as ::core::ffi::c_char;
        } else {
            let fresh4 = q;
            q = q.offset(1);
            *fresh4 = *(&raw const (*unquoted).val as *const ::core::ffi::c_char)
                .offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
    let fresh5 = q;
    q = q.offset(1);
    *fresh5 = '\'' as i32 as ::core::ffi::c_char;
    *q = '\0' as i32 as ::core::ffi::c_char;
    return quoted_str;
}
unsafe extern "C" fn pdo_dblib_transaction_cmd(
    mut cmd: *const ::core::ffi::c_char,
    mut dbh: *mut pdo_dbh_t,
) -> bool {
    let mut H: *mut pdo_dblib_db_handle = (*dbh).driver_data as *mut pdo_dblib_db_handle;
    dbsetuserdata((*H).link, &raw mut (*H).err as *mut BYTE);
    if FAIL == dbcmd((*H).link, cmd as *const ::core::ffi::c_char) {
        return false_0 != 0;
    }
    if FAIL == dbsqlexec((*H).link) {
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn dblib_handle_begin(mut dbh: *mut pdo_dbh_t) -> bool {
    return pdo_dblib_transaction_cmd(
        b"BEGIN TRANSACTION\0" as *const u8 as *const ::core::ffi::c_char,
        dbh,
    );
}
unsafe extern "C" fn dblib_handle_commit(mut dbh: *mut pdo_dbh_t) -> bool {
    return pdo_dblib_transaction_cmd(
        b"COMMIT TRANSACTION\0" as *const u8 as *const ::core::ffi::c_char,
        dbh,
    );
}
unsafe extern "C" fn dblib_handle_rollback(mut dbh: *mut pdo_dbh_t) -> bool {
    return pdo_dblib_transaction_cmd(
        b"ROLLBACK TRANSACTION\0" as *const u8 as *const ::core::ffi::c_char,
        dbh,
    );
}
#[no_mangle]
pub unsafe extern "C" fn dblib_handle_last_id(
    mut dbh: *mut pdo_dbh_t,
    mut name: *const zend_string,
) -> *mut zend_string {
    let mut H: *mut pdo_dblib_db_handle = (*dbh).driver_data as *mut pdo_dblib_db_handle;
    let mut ret: RETCODE = 0;
    let mut id: [BYTE; 40] = [0; 40];
    let mut len: DBINT = 0;
    dbsetuserdata((*H).link, &raw mut (*H).err as *mut BYTE);
    if FAIL
        == dbcmd(
            (*H).link,
            b"SELECT @@IDENTITY\0" as *const u8 as *const ::core::ffi::c_char,
        )
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    if FAIL == dbsqlexec((*H).link) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    ret = dbresults((*H).link);
    if ret == FAIL || ret == NO_MORE_RESULTS {
        dbcancel((*H).link);
        return ::core::ptr::null_mut::<zend_string>();
    }
    ret = dbnextrow((*H).link) as RETCODE;
    if ret == FAIL || ret == NO_MORE_ROWS {
        dbcancel((*H).link);
        return ::core::ptr::null_mut::<zend_string>();
    }
    if dbdatlen((*H).link, 1 as ::core::ffi::c_int) == 0 as DBINT {
        dbcancel((*H).link);
        return ::core::ptr::null_mut::<zend_string>();
    }
    len = dbconvert(
        ::core::ptr::null_mut::<DBPROCESS>(),
        dbcoltype((*H).link, 1 as ::core::ffi::c_int),
        dbdata((*H).link, 1 as ::core::ffi::c_int),
        dbdatlen((*H).link, 1 as ::core::ffi::c_int),
        SYBCHAR as ::core::ffi::c_int,
        &raw mut id as *mut BYTE,
        ::core::mem::size_of::<[BYTE; 40]>() as DBINT,
    );
    dbcancel((*H).link);
    if php_zend_type_core::value_is_negative(len) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    return zend_string_init(
        &raw mut id as *mut BYTE as *const ::core::ffi::c_char,
        len as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
}
unsafe extern "C" fn dblib_set_attr(
    mut dbh: *mut pdo_dbh_t,
    mut attr: zend_long,
    mut val: *mut zval,
) -> bool {
    let mut H: *mut pdo_dblib_db_handle = (*dbh).driver_data as *mut pdo_dblib_db_handle;
    let mut lval: zend_long = 0;
    let mut bval: bool = false;
    match attr {
        21 => {
            if !pdo_get_long_param(&raw mut lval, val) {
                return false_0 != 0;
            }
            (*H)
                .set_assume_national_character_set_strings(
                    (if lval == PDO_PARAM_STR_NATL as ::core::ffi::c_int as zend_long {
                        1 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    }) as ::core::ffi::c_uint as ::core::ffi::c_uint,
                );
            return true_0 != 0;
        }
        2 | 1001 => {
            if !pdo_get_long_param(&raw mut lval, val) {
                return false_0 != 0;
            }
            return SUCCEED == dbsettime(lval as ::core::ffi::c_int);
        }
        1002 => {
            if !pdo_get_bool_param(&raw mut bval, val) {
                return false_0 != 0;
            }
            (*H)
                .set_stringify_uniqueidentifier(
                    bval as ::core::ffi::c_uint as ::core::ffi::c_uint,
                );
            return true_0 != 0;
        }
        1005 => {
            if !pdo_get_bool_param(&raw mut bval, val) {
                return false_0 != 0;
            }
            (*H)
                .set_skip_empty_rowsets(
                    bval as ::core::ffi::c_uint as ::core::ffi::c_uint,
                );
            return true_0 != 0;
        }
        1006 => {
            if !pdo_get_bool_param(&raw mut bval, val) {
                return false_0 != 0;
            }
            (*H)
                .set_datetime_convert(
                    bval as ::core::ffi::c_uint as ::core::ffi::c_uint,
                );
            return true_0 != 0;
        }
        _ => return false_0 != 0,
    };
}
unsafe extern "C" fn dblib_get_tds_version(
    mut return_value: *mut zval,
    mut tds: ::core::ffi::c_int,
) {
    match tds {
        DBTDS_2_0 => {
            let mut _s: *const ::core::ffi::c_char = b"2.0\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut __z: *mut zval = return_value;
            let mut __s: *mut zend_string = zend_string_init(
                _s,
                strlen(_s),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        }
        DBTDS_3_4 => {
            let mut _s_0: *const ::core::ffi::c_char = b"3.4\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut __z_0: *mut zval = return_value;
            let mut __s_0: *mut zend_string = zend_string_init(
                _s_0,
                strlen(_s_0),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        }
        DBTDS_4_0 => {
            let mut _s_1: *const ::core::ffi::c_char = b"4.0\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut __z_1: *mut zval = return_value;
            let mut __s_1: *mut zend_string = zend_string_init(
                _s_1,
                strlen(_s_1),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_1).value.str_0 = __s_1 as *mut zend_string;
            (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        }
        DBTDS_4_2 => {
            let mut _s_2: *const ::core::ffi::c_char = b"4.2\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut __z_2: *mut zval = return_value;
            let mut __s_2: *mut zend_string = zend_string_init(
                _s_2,
                strlen(_s_2),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_2).value.str_0 = __s_2 as *mut zend_string;
            (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
        }
        DBTDS_4_6 => {
            let mut _s_3: *const ::core::ffi::c_char = b"4.6\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut __z_3: *mut zval = return_value;
            let mut __s_3: *mut zend_string = zend_string_init(
                _s_3,
                strlen(_s_3),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_3).value.str_0 = __s_3 as *mut zend_string;
            (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
        }
        DBTDS_4_9_5 => {
            let mut _s_4: *const ::core::ffi::c_char = b"4.9.5\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut __z_4: *mut zval = return_value;
            let mut __s_4: *mut zend_string = zend_string_init(
                _s_4,
                strlen(_s_4),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_4).value.str_0 = __s_4 as *mut zend_string;
            (*__z_4).u1.type_info = IS_STRING_EX as uint32_t;
        }
        DBTDS_5_0 => {
            let mut _s_5: *const ::core::ffi::c_char = b"5.0\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut __z_5: *mut zval = return_value;
            let mut __s_5: *mut zend_string = zend_string_init(
                _s_5,
                strlen(_s_5),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_5).value.str_0 = __s_5 as *mut zend_string;
            (*__z_5).u1.type_info = IS_STRING_EX as uint32_t;
        }
        DBTDS_7_0 => {
            let mut _s_6: *const ::core::ffi::c_char = b"7.0\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut __z_6: *mut zval = return_value;
            let mut __s_6: *mut zend_string = zend_string_init(
                _s_6,
                strlen(_s_6),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_6).value.str_0 = __s_6 as *mut zend_string;
            (*__z_6).u1.type_info = IS_STRING_EX as uint32_t;
        }
        DBTDS_7_1 => {
            let mut _s_7: *const ::core::ffi::c_char = b"7.1\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut __z_7: *mut zval = return_value;
            let mut __s_7: *mut zend_string = zend_string_init(
                _s_7,
                strlen(_s_7),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_7).value.str_0 = __s_7 as *mut zend_string;
            (*__z_7).u1.type_info = IS_STRING_EX as uint32_t;
        }
        DBTDS_7_2 => {
            let mut _s_8: *const ::core::ffi::c_char = b"7.2\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut __z_8: *mut zval = return_value;
            let mut __s_8: *mut zend_string = zend_string_init(
                _s_8,
                strlen(_s_8),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_8).value.str_0 = __s_8 as *mut zend_string;
            (*__z_8).u1.type_info = IS_STRING_EX as uint32_t;
        }
        DBTDS_7_3 => {
            let mut _s_9: *const ::core::ffi::c_char = b"7.3\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut __z_9: *mut zval = return_value;
            let mut __s_9: *mut zend_string = zend_string_init(
                _s_9,
                strlen(_s_9),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_9).value.str_0 = __s_9 as *mut zend_string;
            (*__z_9).u1.type_info = IS_STRING_EX as uint32_t;
        }
        DBTDS_7_4 => {
            let mut _s_10: *const ::core::ffi::c_char = b"7.4\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut __z_10: *mut zval = return_value;
            let mut __s_10: *mut zend_string = zend_string_init(
                _s_10,
                strlen(_s_10),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_10).value.str_0 = __s_10 as *mut zend_string;
            (*__z_10).u1.type_info = IS_STRING_EX as uint32_t;
        }
        _ => {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        }
    };
}
unsafe extern "C" fn dblib_get_attribute(
    mut dbh: *mut pdo_dbh_t,
    mut attr: zend_long,
    mut return_value: *mut zval,
) -> ::core::ffi::c_int {
    let mut H: *mut pdo_dblib_db_handle = (*dbh).driver_data as *mut pdo_dblib_db_handle;
    match attr {
        21 => {
            let mut __z: *mut zval = return_value;
            (*__z).value.lval = (if (*H).assume_national_character_set_strings()
                as ::core::ffi::c_int != 0
            {
                PDO_PARAM_STR_NATL as ::core::ffi::c_int
            } else {
                PDO_PARAM_STR_CHAR as ::core::ffi::c_int
            }) as zend_long;
            (*__z).u1.type_info = IS_LONG as uint32_t;
        }
        20 => {
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
        }
        1002 => {
            (*return_value).u1.type_info = (if (*H).stringify_uniqueidentifier()
                as ::core::ffi::c_int != 0
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
        }
        1003 => {
            let mut _s: *const ::core::ffi::c_char = dbversion();
            let mut __z_0: *mut zval = return_value;
            let mut __s: *mut zend_string = zend_string_init(
                _s,
                strlen(_s),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_0).value.str_0 = __s as *mut zend_string;
            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        }
        1004 => {
            dblib_get_tds_version(return_value, dbtds((*H).link));
        }
        1005 => {
            (*return_value).u1.type_info = (if (*H).skip_empty_rowsets()
                as ::core::ffi::c_int != 0
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
        }
        1006 => {
            (*return_value).u1.type_info = (if (*H).datetime_convert()
                as ::core::ffi::c_int != 0
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
        }
        _ => return 0 as ::core::ffi::c_int,
    }
    return 1 as ::core::ffi::c_int;
}
static mut dblib_methods: pdo_dbh_methods = unsafe {
    pdo_dbh_methods {
        closer: Some(dblib_handle_closer as unsafe extern "C" fn(*mut pdo_dbh_t) -> ()),
        preparer: Some(
            dblib_handle_preparer
                as unsafe extern "C" fn(
                    *mut pdo_dbh_t,
                    *mut zend_string,
                    *mut pdo_stmt_t,
                    *mut zval,
                ) -> bool,
        ),
        doer: Some(
            dblib_handle_doer
                as unsafe extern "C" fn(*mut pdo_dbh_t, *const zend_string) -> zend_long,
        ),
        quoter: Some(
            dblib_handle_quoter
                as unsafe extern "C" fn(
                    *mut pdo_dbh_t,
                    *const zend_string,
                    pdo_param_type,
                ) -> *mut zend_string,
        ),
        begin: Some(dblib_handle_begin as unsafe extern "C" fn(*mut pdo_dbh_t) -> bool),
        commit: Some(
            dblib_handle_commit as unsafe extern "C" fn(*mut pdo_dbh_t) -> bool,
        ),
        rollback: Some(
            dblib_handle_rollback as unsafe extern "C" fn(*mut pdo_dbh_t) -> bool,
        ),
        set_attribute: Some(
            dblib_set_attr
                as unsafe extern "C" fn(*mut pdo_dbh_t, zend_long, *mut zval) -> bool,
        ),
        last_id: Some(
            dblib_handle_last_id
                as unsafe extern "C" fn(
                    *mut pdo_dbh_t,
                    *const zend_string,
                ) -> *mut zend_string,
        ),
        fetch_err: Some(
            dblib_fetch_error
                as unsafe extern "C" fn(*mut pdo_dbh_t, *mut pdo_stmt_t, *mut zval) -> (),
        ),
        get_attribute: Some(
            dblib_get_attribute
                as unsafe extern "C" fn(
                    *mut pdo_dbh_t,
                    zend_long,
                    *mut zval,
                ) -> ::core::ffi::c_int,
        ),
        check_liveness: None,
        get_driver_methods: None,
        persistent_shutdown: Some(
            dblib_handle_request_shutdown as unsafe extern "C" fn(*mut pdo_dbh_t) -> (),
        ),
        in_transaction: None,
        get_gc: None,
        scanner: None,
    }
};
unsafe extern "C" fn pdo_dblib_handle_factory(
    mut dbh: *mut pdo_dbh_t,
    mut driver_options: *mut zval,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut H: *mut pdo_dblib_db_handle = ::core::ptr::null_mut::<pdo_dblib_db_handle>();
    let mut i: ::core::ffi::c_int = 0;
    let mut nvars: ::core::ffi::c_int = 0;
    let mut nvers: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let tdsver: [pdo_dblib_keyval; 12] = [
        pdo_dblib_keyval {
            key: b"4.2\0" as *const u8 as *const ::core::ffi::c_char,
            value: DBVERSION_42,
        },
        pdo_dblib_keyval {
            key: b"4.6\0" as *const u8 as *const ::core::ffi::c_char,
            value: DBVERSION_46,
        },
        pdo_dblib_keyval {
            key: b"5.0\0" as *const u8 as *const ::core::ffi::c_char,
            value: DBVERSION_70,
        },
        pdo_dblib_keyval {
            key: b"6.0\0" as *const u8 as *const ::core::ffi::c_char,
            value: DBVERSION_70,
        },
        pdo_dblib_keyval {
            key: b"7.0\0" as *const u8 as *const ::core::ffi::c_char,
            value: DBVERSION_70,
        },
        pdo_dblib_keyval {
            key: b"7.1\0" as *const u8 as *const ::core::ffi::c_char,
            value: DBVERSION_71,
        },
        pdo_dblib_keyval {
            key: b"7.2\0" as *const u8 as *const ::core::ffi::c_char,
            value: DBVERSION_72,
        },
        pdo_dblib_keyval {
            key: b"8.0\0" as *const u8 as *const ::core::ffi::c_char,
            value: DBVERSION_72,
        },
        pdo_dblib_keyval {
            key: b"7.3\0" as *const u8 as *const ::core::ffi::c_char,
            value: DBVERSION_73,
        },
        pdo_dblib_keyval {
            key: b"7.4\0" as *const u8 as *const ::core::ffi::c_char,
            value: DBVERSION_74,
        },
        pdo_dblib_keyval {
            key: b"10.0\0" as *const u8 as *const ::core::ffi::c_char,
            value: DBVERSION_100,
        },
        pdo_dblib_keyval {
            key: b"auto\0" as *const u8 as *const ::core::ffi::c_char,
            value: 0 as ::core::ffi::c_int,
        },
    ];
    let mut vars: [pdo_data_src_parser; 8] = [
        pdo_data_src_parser {
            optname: b"charset\0" as *const u8 as *const ::core::ffi::c_char,
            optval: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            freeme: 0 as ::core::ffi::c_int,
        },
        pdo_data_src_parser {
            optname: b"appname\0" as *const u8 as *const ::core::ffi::c_char,
            optval: b"PHP freetds\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            freeme: 0 as ::core::ffi::c_int,
        },
        pdo_data_src_parser {
            optname: b"host\0" as *const u8 as *const ::core::ffi::c_char,
            optval: b"127.0.0.1\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            freeme: 0 as ::core::ffi::c_int,
        },
        pdo_data_src_parser {
            optname: b"dbname\0" as *const u8 as *const ::core::ffi::c_char,
            optval: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            freeme: 0 as ::core::ffi::c_int,
        },
        pdo_data_src_parser {
            optname: b"secure\0" as *const u8 as *const ::core::ffi::c_char,
            optval: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            freeme: 0 as ::core::ffi::c_int,
        },
        pdo_data_src_parser {
            optname: b"version\0" as *const u8 as *const ::core::ffi::c_char,
            optval: ::core::ptr::null_mut::<::core::ffi::c_char>(),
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
    nvars = (::core::mem::size_of::<[pdo_data_src_parser; 8]>() as usize)
        .wrapping_div(::core::mem::size_of::<pdo_data_src_parser>() as usize)
        as ::core::ffi::c_int;
    nvers = (::core::mem::size_of::<[pdo_dblib_keyval; 12]>() as usize)
        .wrapping_div(::core::mem::size_of::<pdo_dblib_keyval>() as usize)
        as ::core::ffi::c_int;
    php_pdo_parse_data_source(
        (*dbh).data_source,
        (*dbh).data_source_len as zend_ulong,
        &raw mut vars as *mut pdo_data_src_parser,
        nvars,
    );
    H = (if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
        __zend_calloc(
            1 as size_t,
            ::core::mem::size_of::<pdo_dblib_db_handle>() as size_t,
        )
    } else {
        _ecalloc(1 as size_t, ::core::mem::size_of::<pdo_dblib_db_handle>() as size_t)
    }) as *mut pdo_dblib_db_handle;
    (*H).login = dblogin();
    (*H).err.sqlstate = &raw mut (*dbh).error_code as *mut ::core::ffi::c_char;
    (*H)
        .set_assume_national_character_set_strings(
            0 as ::core::ffi::c_uint as ::core::ffi::c_uint,
        );
    (*H).set_stringify_uniqueidentifier(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    (*H).set_skip_empty_rowsets(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    (*H).set_datetime_convert(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    if php_zend_type_core::ptr_is_present((*H).login.is_null()) {
        if php_zend_type_core::ptr_is_present(driver_options.is_null()) {
            let mut connect_timeout: ::core::ffi::c_int = pdo_attr_lval(
                driver_options,
                PDO_DBLIB_ATTR_CONNECTION_TIMEOUT as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                -(1 as ::core::ffi::c_int) as zend_long,
            ) as ::core::ffi::c_int;
            let mut query_timeout: ::core::ffi::c_int = pdo_attr_lval(
                driver_options,
                PDO_DBLIB_ATTR_QUERY_TIMEOUT as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                -(1 as ::core::ffi::c_int) as zend_long,
            ) as ::core::ffi::c_int;
            let mut timeout: ::core::ffi::c_int = pdo_attr_lval(
                driver_options,
                PDO_ATTR_TIMEOUT as ::core::ffi::c_int as ::core::ffi::c_uint,
                30 as zend_long,
            ) as ::core::ffi::c_int;
            if connect_timeout == -(1 as ::core::ffi::c_int) {
                connect_timeout = timeout;
            }
            if query_timeout == -(1 as ::core::ffi::c_int) {
                query_timeout = timeout;
            }
            dbsetlogintime(connect_timeout);
            dbsettime(query_timeout);
            (*H)
                .set_assume_national_character_set_strings(
                    (if pdo_attr_lval(
                        driver_options,
                        PDO_ATTR_DEFAULT_STR_PARAM as ::core::ffi::c_int
                            as ::core::ffi::c_uint,
                        0 as zend_long,
                    ) == PDO_PARAM_STR_NATL as ::core::ffi::c_int as zend_long
                    {
                        1 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    }) as ::core::ffi::c_uint as ::core::ffi::c_uint,
                );
            (*H)
                .set_stringify_uniqueidentifier(
                    pdo_attr_lval(
                        driver_options,
                        PDO_DBLIB_ATTR_STRINGIFY_UNIQUEIDENTIFIER as ::core::ffi::c_int
                            as ::core::ffi::c_uint,
                        0 as zend_long,
                    ) as ::core::ffi::c_uint as ::core::ffi::c_uint,
                );
            (*H)
                .set_skip_empty_rowsets(
                    pdo_attr_lval(
                        driver_options,
                        PDO_DBLIB_ATTR_SKIP_EMPTY_ROWSETS as ::core::ffi::c_int
                            as ::core::ffi::c_uint,
                        0 as zend_long,
                    ) as ::core::ffi::c_uint as ::core::ffi::c_uint,
                );
            (*H)
                .set_datetime_convert(
                    pdo_attr_lval(
                        driver_options,
                        PDO_DBLIB_ATTR_DATETIME_CONVERT as ::core::ffi::c_int
                            as ::core::ffi::c_uint,
                        0 as zend_long,
                    ) as ::core::ffi::c_uint as ::core::ffi::c_uint,
                );
        }
        dberrhandle(
            ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut DBPROCESS,
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                        *mut ::core::ffi::c_char,
                        *mut ::core::ffi::c_char,
                    ) -> ::core::ffi::c_int,
                >,
                EHANDLEFUNC,
            >(
                Some(
                    pdo_dblib_error_handler
                        as unsafe extern "C" fn(
                            *mut DBPROCESS,
                            ::core::ffi::c_int,
                            ::core::ffi::c_int,
                            ::core::ffi::c_int,
                            *mut ::core::ffi::c_char,
                            *mut ::core::ffi::c_char,
                        ) -> ::core::ffi::c_int,
                ),
            ),
        );
        dbmsghandle(
            ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut DBPROCESS,
                        DBINT,
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                        *mut ::core::ffi::c_char,
                        *mut ::core::ffi::c_char,
                        *mut ::core::ffi::c_char,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
                >,
                MHANDLEFUNC,
            >(
                Some(
                    pdo_dblib_msg_handler
                        as unsafe extern "C" fn(
                            *mut DBPROCESS,
                            DBINT,
                            ::core::ffi::c_int,
                            ::core::ffi::c_int,
                            *mut ::core::ffi::c_char,
                            *mut ::core::ffi::c_char,
                            *mut ::core::ffi::c_char,
                            ::core::ffi::c_int,
                        ) -> ::core::ffi::c_int,
                ),
            ),
        );
        if !vars[5 as ::core::ffi::c_int as usize].optval.is_null() {
            i = 0 as ::core::ffi::c_int;
            loop {
                if !(i < nvers) {
                    current_block = 15345278821338558188;
                    break;
                }
                if strcmp(
                    vars[5 as ::core::ffi::c_int as usize].optval,
                    tdsver[i as usize].key,
                ) == 0 as ::core::ffi::c_int
                {
                    if !(FAIL
                        == dbsetlversion((*H).login, tdsver[i as usize].value as BYTE))
                    {
                        current_block = 15345278821338558188;
                        break;
                    }
                    pdo_raise_impl_error(
                        dbh,
                        ::core::ptr::null_mut::<pdo_stmt_t>(),
                        b"HY000\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        b"PDO_DBLIB: Failed to set version specified in connection string.\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    current_block = 9147909877082658458;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block {
                9147909877082658458 => {}
                _ => {
                    if i == nvers {
                        pdo_raise_impl_error(
                            dbh,
                            ::core::ptr::null_mut::<pdo_stmt_t>(),
                            b"HY000\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            b"PDO_DBLIB: Invalid version specified in connection string.\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        current_block = 9147909877082658458;
                    } else {
                        current_block = 11459959175219260272;
                    }
                }
            }
        } else {
            current_block = 11459959175219260272;
        }
        match current_block {
            9147909877082658458 => {}
            _ => {
                if php_zend_type_core::ptr_is_absent((*dbh).username.is_null())
                    && !vars[6 as ::core::ffi::c_int as usize].optval.is_null()
                {
                    (*dbh).username = if (*dbh).is_persistent() as ::core::ffi::c_int
                        != 0
                    {
                        __zend_strdup(vars[6 as ::core::ffi::c_int as usize].optval)
                    } else {
                        _estrdup(vars[6 as ::core::ffi::c_int as usize].optval)
                    };
                }
                if php_zend_type_core::ptr_is_present((*dbh).username.is_null()) {
                    if FAIL == dbsetlname((*H).login, (*dbh).username, DBSETUSER) {
                        current_block = 9147909877082658458;
                    } else {
                        current_block = 2604890879466389055;
                    }
                } else {
                    current_block = 2604890879466389055;
                }
                match current_block {
                    9147909877082658458 => {}
                    _ => {
                        if php_zend_type_core::ptr_is_absent((*dbh).password.is_null())
                            && !vars[7 as ::core::ffi::c_int as usize].optval.is_null()
                        {
                            (*dbh).password = if (*dbh).is_persistent()
                                as ::core::ffi::c_int != 0
                            {
                                __zend_strdup(vars[7 as ::core::ffi::c_int as usize].optval)
                            } else {
                                _estrdup(vars[7 as ::core::ffi::c_int as usize].optval)
                            };
                        }
                        if php_zend_type_core::ptr_is_present((*dbh).password.is_null()) {
                            if FAIL == dbsetlname((*H).login, (*dbh).password, DBSETPWD)
                            {
                                current_block = 9147909877082658458;
                            } else {
                                current_block = 572715077006366937;
                            }
                        } else {
                            current_block = 572715077006366937;
                        }
                        match current_block {
                            9147909877082658458 => {}
                            _ => {
                                if !vars[0 as ::core::ffi::c_int as usize].optval.is_null()
                                {
                                    dbsetlname(
                                        (*H).login,
                                        vars[0 as ::core::ffi::c_int as usize].optval,
                                        DBSETCHARSET,
                                    );
                                }
                                dbsetlname(
                                    (*H).login,
                                    vars[1 as ::core::ffi::c_int as usize].optval,
                                    DBSETAPP,
                                );
                                if !vars[3 as ::core::ffi::c_int as usize].optval.is_null()
                                {
                                    if FAIL
                                        == dbsetlname(
                                            (*H).login,
                                            vars[3 as ::core::ffi::c_int as usize].optval,
                                            DBSETDBNAME,
                                        )
                                    {
                                        current_block = 9147909877082658458;
                                    } else {
                                        current_block = 1345366029464561491;
                                    }
                                } else {
                                    current_block = 1345366029464561491;
                                }
                                match current_block {
                                    9147909877082658458 => {}
                                    _ => {
                                        (*H).link = tdsdbopen(
                                            (*H).login,
                                            vars[2 as ::core::ffi::c_int as usize].optval,
                                            0 as ::core::ffi::c_int,
                                        );
                                        if php_zend_type_core::ptr_is_present((*H).link.is_null()) {
                                            dbsetopt(
                                                (*H).link,
                                                17 as ::core::ffi::c_int,
                                                b"2147483647\0" as *const u8 as *const ::core::ffi::c_char,
                                                -(1 as ::core::ffi::c_int),
                                            );
                                            dbsetopt(
                                                (*H).link,
                                                35 as ::core::ffi::c_int,
                                                b"1\0" as *const u8 as *const ::core::ffi::c_char,
                                                -(1 as ::core::ffi::c_int),
                                            );
                                            ret = 1 as ::core::ffi::c_int;
                                            (*dbh).max_escaped_char_length = 2 as uint8_t;
                                            (*dbh)
                                                .set_alloc_own_columns(
                                                    (1 as ::core::ffi::c_int != 0) as bool,
                                                );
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
    i = 0 as ::core::ffi::c_int;
    while i < nvars {
        if vars[i as usize].freeme != 0 {
            _efree(vars[i as usize].optval as *mut ::core::ffi::c_void);
        }
        i += 1;
    }
    (*dbh).methods = &raw const dblib_methods;
    (*dbh).driver_data = H as *mut ::core::ffi::c_void;
    if php_zend_type_core::value_is_zero(ret) {
        zend_throw_exception_ex(
            php_pdo_get_exception(),
            dblib_globals.err.dberr as zend_long,
            b"SQLSTATE[%s] %s (severity %d)\0" as *const u8
                as *const ::core::ffi::c_char,
            dblib_globals.err.sqlstate,
            dblib_globals.err.dberrstr,
            dblib_globals.err.severity,
        );
    }
    return ret;
}
#[no_mangle]
pub static mut pdo_dblib_driver: pdo_driver_t = pdo_driver_t {
    driver_name: ::core::ptr::null::<::core::ffi::c_char>(),
    driver_name_len: 0,
    api_version: 0,
    db_handle_factory: None,
};
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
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
    pdo_dblib_driver = pdo_driver_t {
        driver_name: b"dblib\0" as *const u8 as *const ::core::ffi::c_char,
        driver_name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
        api_version: PDO_DRIVER_API as zend_ulong,
        db_handle_factory: Some(
            pdo_dblib_handle_factory
                as unsafe extern "C" fn(*mut pdo_dbh_t, *mut zval) -> ::core::ffi::c_int,
        ),
    };
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
