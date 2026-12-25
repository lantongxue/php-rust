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
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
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
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_str_toupper(str: *mut ::core::ffi::c_char, length: size_t);
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn pdo_raise_impl_error(
        dbh: *mut pdo_dbh_t,
        stmt: *mut pdo_stmt_t,
        sqlstate: *mut ::core::ffi::c_char,
        supp: *const ::core::ffi::c_char,
    );
    fn dbcancel(dbproc: *mut DBPROCESS) -> RETCODE;
    fn dbcmd(dbproc: *mut DBPROCESS, cmdstring: *const ::core::ffi::c_char) -> RETCODE;
    fn dbcollen(dbproc: *mut DBPROCESS, column: ::core::ffi::c_int) -> DBINT;
    fn dbcolname(
        dbproc: *mut DBPROCESS,
        column: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn dbcolsource(
        dbproc: *mut DBPROCESS,
        colnum: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn dbcoltype(
        dbproc: *mut DBPROCESS,
        column: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn dbcoltypeinfo(
        dbproc: *mut DBPROCESS,
        column: ::core::ffi::c_int,
    ) -> *mut DBTYPEINFO;
    fn dbcolutype(dbprocess: *mut DBPROCESS, column: ::core::ffi::c_int) -> DBINT;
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
    fn dbdatecrack(
        dbproc: *mut DBPROCESS,
        di: *mut DBDATEREC,
        dt: *mut DBDATETIME,
    ) -> RETCODE;
    fn dbdatlen(dbproc: *mut DBPROCESS, column: ::core::ffi::c_int) -> DBINT;
    fn dbnextrow(dbproc: *mut DBPROCESS) -> STATUS;
    fn dbnumcols(dbproc: *mut DBPROCESS) -> ::core::ffi::c_int;
    fn dbresults(dbproc: *mut DBPROCESS) -> RETCODE;
    fn dbsetuserdata(dbproc: *mut DBPROCESS, ptr: *mut BYTE);
    fn dbsqlexec(dbproc: *mut DBPROCESS) -> RETCODE;
    fn dbwillconvert(
        srctype: ::core::ffi::c_int,
        desttype: ::core::ffi::c_int,
    ) -> DBBOOL;
    fn pdo_dblib_err_dtor(err: *mut pdo_dblib_err);
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __int16_t = i16;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int16_t = __int16_t;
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
pub type DBBOOL = ::core::ffi::c_uchar;
pub type DBCHAR = ::core::ffi::c_char;
pub type DBTINYINT = ::core::ffi::c_uchar;
pub type DBSMALLINT = int16_t;
pub type DBINT = int32_t;
pub type DBBIGINT = int64_t;
pub type DBFLT8 = ::core::ffi::c_double;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct DBDATETIME {
    pub dtdays: DBINT,
    pub dttime: DBINT,
}
pub type LOGINREC = tds_dblib_loginrec;
pub type BYTE = ::core::ffi::c_uchar;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dbtypeinfo {
    pub precision: DBINT,
    pub scale: DBINT,
}
pub type DBTYPEINFO = dbtypeinfo;
pub type DBPROCESS = tds_dblib_dbprocess;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tds_sybase_dbdaterec {
    pub dateyear: DBINT,
    pub quarter: DBINT,
    pub datemonth: DBINT,
    pub datedmonth: DBINT,
    pub datedyear: DBINT,
    pub week: DBINT,
    pub datedweek: DBINT,
    pub datehour: DBINT,
    pub dateminute: DBINT,
    pub datesecond: DBINT,
    pub datemsecond: DBINT,
    pub datetzone: DBINT,
}
pub type DBDATEREC = tds_sybase_dbdaterec;
pub type LPBYTE = *mut ::core::ffi::c_uchar;
pub type DBFLT4 = ::core::ffi::c_float;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_dblib_stmt {
    pub H: *mut pdo_dblib_db_handle,
    pub err: pdo_dblib_err,
    pub computed_column_name_count: ::core::ffi::c_uint,
}
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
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
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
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
pub const SYBVARCHAR_0: ::core::ffi::c_int = 39;
pub const SYBINT1_0: ::core::ffi::c_int = 48;
pub const SYBINT2_0: ::core::ffi::c_int = 52;
pub const SYBINT4_0: ::core::ffi::c_int = 56;
pub const SYBINT8_0: ::core::ffi::c_int = 127;
pub const SYBBIT_0: ::core::ffi::c_int = 50;
pub const SYBTEXT_0: ::core::ffi::c_int = 35;
pub const SYBIMAGE_0: ::core::ffi::c_int = 34;
pub const SYBMONEY4_0: ::core::ffi::c_int = 122;
pub const SYBMONEY_0: ::core::ffi::c_int = 60;
pub const SYBDATETIME4_0: ::core::ffi::c_int = 58;
pub const SYBREAL_0: ::core::ffi::c_int = 59;
pub const SYBBINARY_0: ::core::ffi::c_int = 45;
pub const SYBVARBINARY_0: ::core::ffi::c_int = 37;
pub const SYBNUMERIC_0: ::core::ffi::c_int = 108;
pub const SYBDECIMAL_0: ::core::ffi::c_int = 106;
pub const SYBMONEYN_0: ::core::ffi::c_int = 110;
pub const SYBMSDATETIME2_0: ::core::ffi::c_int = 42;
pub const NO_MORE_ROWS: ::core::ffi::c_int = -(2 as ::core::ffi::c_int);
pub const NO_MORE_RESULTS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SUCCEED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const FAIL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SQLTEXT: ::core::ffi::c_int = SYBTEXT_0;
pub const SQLVARCHAR: ::core::ffi::c_int = SYBVARCHAR_0;
pub const SQLINT1: ::core::ffi::c_int = SYBINT1_0;
pub const SQLINT2: ::core::ffi::c_int = SYBINT2_0;
pub const SQLINT4: ::core::ffi::c_int = SYBINT4_0;
pub const SQLINT8: ::core::ffi::c_int = SYBINT8_0;
pub const SQLBIT: ::core::ffi::c_int = SYBBIT_0;
pub const SQLFLT4: ::core::ffi::c_int = SYBREAL_0;
pub const SQLDECIMAL: ::core::ffi::c_int = SYBDECIMAL_0;
pub const SQLNUMERIC: ::core::ffi::c_int = SYBNUMERIC_0;
pub const SQLDATETIM4: ::core::ffi::c_int = SYBDATETIME4_0;
pub const SQLMSDATETIME2: ::core::ffi::c_int = SYBMSDATETIME2_0;
pub const SQLMONEY: ::core::ffi::c_int = SYBMONEY_0;
pub const SQLMONEY4: ::core::ffi::c_int = SYBMONEY4_0;
pub const SQLMONEYN: ::core::ffi::c_int = SYBMONEYN_0;
pub const SQLIMAGE: ::core::ffi::c_int = SYBIMAGE_0;
pub const SQLBINARY: ::core::ffi::c_int = SYBBINARY_0;
pub const SQLVARBINARY: ::core::ffi::c_int = SYBVARBINARY_0;
pub const SQLUNIQUE: ::core::ffi::c_int = 36 as ::core::ffi::c_int;
pub const DATETIME_MAX_LEN: ::core::ffi::c_int = 63 as ::core::ffi::c_int;
unsafe extern "C" fn pdo_dblib_get_field_name(
    mut type_0: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    match type_0 {
        31 => {
            return b"nvarchar\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        34 => {
            return b"image\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        35 => {
            return b"text\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        36 => {
            return b"uniqueidentifier\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        37 => {
            return b"varbinary\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        38 => {
            return b"bigint\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        39 => {
            return b"varchar\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        40 => {
            return b"date\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        41 => {
            return b"time\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        42 => {
            return b"datetime2\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        43 => {
            return b"datetimeoffset\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        45 => {
            return b"binary\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        47 => {
            return b"char\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        48 => {
            return b"tinyint\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        50 => {
            return b"bit\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        52 => {
            return b"smallint\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        55 => {
            return b"decimal\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        56 => {
            return b"int\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        58 => {
            return b"smalldatetime\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        59 => {
            return b"real\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        60 => {
            return b"money\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        61 => {
            return b"datetime\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        62 => {
            return b"float\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        63 => {
            return b"numeric\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        98 => {
            return b"sql_variant\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        99 => {
            return b"ntext\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        104 => {
            return b"bit\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        106 => {
            return b"decimal\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        108 => {
            return b"numeric\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        122 => {
            return b"smallmoney\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        127 => {
            return b"bigint\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        165 => {
            return b"varbinary\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        167 => {
            return b"varchar\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        173 => {
            return b"binary\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        175 => {
            return b"char\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        189 => {
            return b"timestamp\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        231 => {
            return b"nvarchar\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        239 => {
            return b"nchar\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        240 => {
            return b"geometry\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        241 => {
            return b"xml\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        _ => {
            return b"unknown\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
    };
}
unsafe extern "C" fn pdo_dblib_stmt_cursor_closer(
    mut stmt: *mut pdo_stmt_t,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_dblib_stmt = (*stmt).driver_data as *mut pdo_dblib_stmt;
    let mut H: *mut pdo_dblib_db_handle = (*S).H;
    dbsetuserdata((*H).link, &raw mut (*S).err as *mut BYTE);
    dbcancel((*H).link);
    pdo_dblib_err_dtor(&raw mut (*H).err);
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_dblib_stmt_dtor(
    mut stmt: *mut pdo_stmt_t,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_dblib_stmt = (*stmt).driver_data as *mut pdo_dblib_stmt;
    pdo_dblib_err_dtor(&raw mut (*S).err);
    _efree(S as *mut ::core::ffi::c_void);
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_dblib_stmt_next_rowset_no_cancel(
    mut stmt: *mut pdo_stmt_t,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_dblib_stmt = (*stmt).driver_data as *mut pdo_dblib_stmt;
    let mut H: *mut pdo_dblib_db_handle = (*S).H;
    let mut ret: RETCODE = 0;
    let mut num_fields: ::core::ffi::c_int = 0;
    loop {
        ret = dbresults((*H).link);
        num_fields = dbnumcols((*H).link);
        if !(php_zend_type_core::value_is_nonzero((*H).skip_empty_rowsets() as ::core::ffi::c_int)
            && num_fields <= 0 as ::core::ffi::c_int && ret == SUCCEED)
        {
            break;
        }
    }
    if FAIL == ret {
        pdo_raise_impl_error(
            (*stmt).dbh,
            stmt,
            b"HY000\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            b"PDO_DBLIB: dbresults() returned FAIL\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int;
    }
    if NO_MORE_RESULTS == ret {
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero((*H).skip_empty_rowsets() as ::core::ffi::c_int)
        && num_fields <= 0 as ::core::ffi::c_int
    {
        return 0 as ::core::ffi::c_int;
    }
    (*stmt).row_count = dbcount((*H).link) as zend_long;
    (*stmt).column_count = num_fields as int32_t;
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_dblib_stmt_next_rowset(
    mut stmt: *mut pdo_stmt_t,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_dblib_stmt = (*stmt).driver_data as *mut pdo_dblib_stmt;
    let mut H: *mut pdo_dblib_db_handle = (*S).H;
    let mut ret: RETCODE = SUCCESS as ::core::ffi::c_int as RETCODE;
    dbsetuserdata((*H).link, &raw mut (*S).err as *mut BYTE);
    while NO_MORE_ROWS != ret {
        ret = dbnextrow((*H).link) as RETCODE;
        if FAIL == ret {
            pdo_raise_impl_error(
                (*stmt).dbh,
                stmt,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                b"PDO_DBLIB: dbnextrow() returned FAIL\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 0 as ::core::ffi::c_int;
        }
    }
    return pdo_dblib_stmt_next_rowset_no_cancel(stmt);
}
unsafe extern "C" fn pdo_dblib_stmt_execute(
    mut stmt: *mut pdo_stmt_t,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_dblib_stmt = (*stmt).driver_data as *mut pdo_dblib_stmt;
    let mut H: *mut pdo_dblib_db_handle = (*S).H;
    dbsetuserdata((*H).link, &raw mut (*S).err as *mut BYTE);
    pdo_dblib_stmt_cursor_closer(stmt);
    if FAIL
        == dbcmd(
            (*H).link,
            &raw mut (*(*stmt).active_query_string).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_char,
        )
    {
        return 0 as ::core::ffi::c_int;
    }
    if FAIL == dbsqlexec((*H).link) {
        return 0 as ::core::ffi::c_int;
    }
    pdo_dblib_stmt_next_rowset_no_cancel(stmt);
    (*stmt).row_count = dbcount((*H).link) as zend_long;
    (*stmt).column_count = dbnumcols((*H).link) as int32_t;
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_dblib_stmt_fetch(
    mut stmt: *mut pdo_stmt_t,
    mut ori: pdo_fetch_orientation,
    mut offset: zend_long,
) -> ::core::ffi::c_int {
    let mut ret: RETCODE = 0;
    let mut S: *mut pdo_dblib_stmt = (*stmt).driver_data as *mut pdo_dblib_stmt;
    let mut H: *mut pdo_dblib_db_handle = (*S).H;
    dbsetuserdata((*H).link, &raw mut (*S).err as *mut BYTE);
    ret = dbnextrow((*H).link) as RETCODE;
    if FAIL == ret {
        pdo_raise_impl_error(
            (*stmt).dbh,
            stmt,
            b"HY000\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            b"PDO_DBLIB: dbnextrow() returned FAIL\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int;
    }
    if NO_MORE_ROWS == ret {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_dblib_stmt_describe(
    mut stmt: *mut pdo_stmt_t,
    mut colno: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_dblib_stmt = (*stmt).driver_data as *mut pdo_dblib_stmt;
    let mut H: *mut pdo_dblib_db_handle = (*S).H;
    let mut col: *mut pdo_column_data = ::core::ptr::null_mut::<pdo_column_data>();
    let mut fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if colno as int32_t >= (*stmt).column_count || colno < 0 as ::core::ffi::c_int {
        return FAILURE as ::core::ffi::c_int;
    }
    dbsetuserdata((*H).link, &raw mut (*S).err as *mut BYTE);
    if colno == 0 as ::core::ffi::c_int {
        (*S).computed_column_name_count = 0 as ::core::ffi::c_uint;
    }
    col = (*stmt).columns.offset(colno as isize) as *mut pdo_column_data;
    fname = dbcolname((*H).link, colno + 1 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_present(fname.is_null()) && php_zend_type_core::value_is_nonzero(*fname as ::core::ffi::c_int) {
        (*col).name = zend_string_init(
            fname,
            strlen(fname),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    } else {
        if (*S).computed_column_name_count > 0 as ::core::ffi::c_uint {
            let mut buf: [::core::ffi::c_char; 16] = [0; 16];
            let mut len: ::core::ffi::c_int = 0;
            len = ap_php_snprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t,
                b"computed%d\0" as *const u8 as *const ::core::ffi::c_char,
                (*S).computed_column_name_count,
            );
            (*col).name = zend_string_init(
                &raw mut buf as *mut ::core::ffi::c_char,
                len as size_t,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
        } else {
            (*col).name = zend_string_init(
                b"computed\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"computed\0" as *const u8 as *const ::core::ffi::c_char),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
        }
        (*S).computed_column_name_count = (*S)
            .computed_column_name_count
            .wrapping_add(1);
    }
    (*col).maxlen = dbcollen((*H).link, colno + 1 as ::core::ffi::c_int) as size_t;
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_dblib_stmt_should_stringify_col(
    mut stmt: *mut pdo_stmt_t,
    mut coltype: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_dblib_stmt = (*stmt).driver_data as *mut pdo_dblib_stmt;
    let mut H: *mut pdo_dblib_db_handle = (*S).H;
    match coltype {
        SQLDECIMAL
        | SQLNUMERIC
        | SQLMONEY
        | SQLMONEY4
        | SQLMONEYN
        | SQLFLT4
        | 62
        | SQLINT4
        | SQLINT2
        | SQLINT1
        | SQLBIT => {
            if (*(*stmt).dbh).stringify() {
                return 1 as ::core::ffi::c_int;
            }
        }
        SQLINT8 => {
            if (*(*stmt).dbh).stringify() {
                return 1 as ::core::ffi::c_int;
            }
            if (::core::mem::size_of::<zend_long>() as usize)
                < ::core::mem::size_of::<DBBIGINT>() as usize
            {
                return 1 as ::core::ffi::c_int;
            }
        }
        SQLMSDATETIME2 | 61 | SQLDATETIM4 => {
            if (*H).datetime_convert() != 0 {
                return 1 as ::core::ffi::c_int;
            }
        }
        _ => {}
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_dblib_stmt_stringify_col(
    mut coltype: ::core::ffi::c_int,
    mut data: LPBYTE,
    mut data_len: DBINT,
    mut zv: *mut zval,
) {
    let mut tmp_data: *mut DBCHAR = ::core::ptr::null_mut::<DBCHAR>();
    let mut tmp_data_len: DBINT = 32 as DBINT + 2 as DBINT * data_len;
    match coltype {
        61 | SQLDATETIM4 => {
            if tmp_data_len < DATETIME_MAX_LEN as DBINT {
                tmp_data_len = DATETIME_MAX_LEN as DBINT;
            }
        }
        _ => {}
    }
    tmp_data = (if 0 != 0 {
        if tmp_data_len <= 8 as DBINT {
            _emalloc_8()
        } else if tmp_data_len <= 16 as DBINT {
            _emalloc_16()
        } else if tmp_data_len <= 24 as DBINT {
            _emalloc_24()
        } else if tmp_data_len <= 32 as DBINT {
            _emalloc_32()
        } else if tmp_data_len <= 40 as DBINT {
            _emalloc_40()
        } else if tmp_data_len <= 48 as DBINT {
            _emalloc_48()
        } else if tmp_data_len <= 56 as DBINT {
            _emalloc_56()
        } else if tmp_data_len <= 64 as DBINT {
            _emalloc_64()
        } else if tmp_data_len <= 80 as DBINT {
            _emalloc_80()
        } else if tmp_data_len <= 96 as DBINT {
            _emalloc_96()
        } else if tmp_data_len <= 112 as DBINT {
            _emalloc_112()
        } else if tmp_data_len <= 128 as DBINT {
            _emalloc_128()
        } else if tmp_data_len <= 160 as DBINT {
            _emalloc_160()
        } else if tmp_data_len <= 192 as DBINT {
            _emalloc_192()
        } else if tmp_data_len <= 224 as DBINT {
            _emalloc_224()
        } else if tmp_data_len <= 256 as DBINT {
            _emalloc_256()
        } else if tmp_data_len <= 320 as DBINT {
            _emalloc_320()
        } else if tmp_data_len <= 384 as DBINT {
            _emalloc_384()
        } else if tmp_data_len <= 448 as DBINT {
            _emalloc_448()
        } else if tmp_data_len <= 512 as DBINT {
            _emalloc_512()
        } else if tmp_data_len <= 640 as DBINT {
            _emalloc_640()
        } else if tmp_data_len <= 768 as DBINT {
            _emalloc_768()
        } else if tmp_data_len <= 896 as DBINT {
            _emalloc_896()
        } else if tmp_data_len <= 1024 as DBINT {
            _emalloc_1024()
        } else if tmp_data_len <= 1280 as DBINT {
            _emalloc_1280()
        } else if tmp_data_len <= 1536 as DBINT {
            _emalloc_1536()
        } else if tmp_data_len <= 1792 as DBINT {
            _emalloc_1792()
        } else if tmp_data_len <= 2048 as DBINT {
            _emalloc_2048()
        } else if tmp_data_len <= 2560 as DBINT {
            _emalloc_2560()
        } else if tmp_data_len <= 3072 as DBINT {
            _emalloc_3072()
        } else if tmp_data_len as size_t <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(tmp_data_len as size_t)
        } else {
            _emalloc_huge(tmp_data_len as size_t)
        }
    } else {
        _emalloc(tmp_data_len as size_t)
    }) as *mut DBCHAR;
    data_len = dbconvert(
        ::core::ptr::null_mut::<DBPROCESS>(),
        coltype,
        data as *const BYTE,
        data_len,
        SYBCHAR as ::core::ffi::c_int,
        tmp_data as *mut BYTE,
        tmp_data_len,
    );
    if php_zend_type_core::value_is_positive(data_len) {
        while php_zend_type_core::value_is_positive(data_len)
            && *tmp_data.offset((data_len - 1 as DBINT) as isize) as ::core::ffi::c_int
                == ' ' as i32
        {
            data_len -= 1;
        }
        let mut __z: *mut zval = zv;
        let mut __s: *mut zend_string = zend_string_init(
            tmp_data,
            data_len as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        let mut __z_0: *mut zval = zv;
        let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    }
    _efree(tmp_data as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn pdo_dblib_stmt_get_col(
    mut stmt: *mut pdo_stmt_t,
    mut colno: ::core::ffi::c_int,
    mut zv: *mut zval,
    mut type_0: *mut pdo_param_type,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_dblib_stmt = (*stmt).driver_data as *mut pdo_dblib_stmt;
    let mut H: *mut pdo_dblib_db_handle = (*S).H;
    let mut coltype: ::core::ffi::c_int = 0;
    let mut data: LPBYTE = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut tmp_data: *mut DBCHAR = ::core::ptr::null_mut::<DBCHAR>();
    let mut data_len: DBINT = 0;
    let mut tmp_data_len: DBINT = 0;
    dbsetuserdata((*H).link, &raw mut (*S).err as *mut BYTE);
    coltype = dbcoltype((*H).link, colno + 1 as ::core::ffi::c_int);
    data = dbdata((*H).link, colno + 1 as ::core::ffi::c_int) as LPBYTE;
    data_len = dbdatlen((*H).link, colno + 1 as ::core::ffi::c_int);
    if php_zend_type_core::value_is_nonzero(data_len) || php_zend_type_core::ptr_is_present(data.is_null()) {
        if pdo_dblib_stmt_should_stringify_col(stmt, coltype) != 0
            && dbwillconvert(coltype, SYBCHAR as ::core::ffi::c_int)
                as ::core::ffi::c_int != 0
        {
            pdo_dblib_stmt_stringify_col(coltype, data, data_len, zv);
        } else {
            match coltype {
                47 | SQLVARCHAR | SQLTEXT | SQLVARBINARY | SQLBINARY | SQLIMAGE => {
                    let mut __z: *mut zval = zv;
                    let mut __s: *mut zend_string = zend_string_init(
                        data as *mut DBCHAR,
                        data_len as size_t,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z).value.str_0 = __s as *mut zend_string;
                    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                }
                SQLMSDATETIME2 | 61 | SQLDATETIM4 => {
                    let mut dl: size_t = 0;
                    let mut di: DBDATEREC = tds_sybase_dbdaterec {
                        dateyear: 0,
                        quarter: 0,
                        datemonth: 0,
                        datedmonth: 0,
                        datedyear: 0,
                        week: 0,
                        datedweek: 0,
                        datehour: 0,
                        dateminute: 0,
                        datesecond: 0,
                        datemsecond: 0,
                        datetzone: 0,
                    };
                    let mut dt: DBDATEREC = tds_sybase_dbdaterec {
                        dateyear: 0,
                        quarter: 0,
                        datemonth: 0,
                        datedmonth: 0,
                        datedyear: 0,
                        week: 0,
                        datedweek: 0,
                        datehour: 0,
                        dateminute: 0,
                        datesecond: 0,
                        datemsecond: 0,
                        datetzone: 0,
                    };
                    dbconvert(
                        (*H).link,
                        coltype,
                        data as *const BYTE,
                        -(1 as DBINT),
                        SYBDATETIME as ::core::ffi::c_int,
                        &raw mut dt as *mut BYTE,
                        -(1 as DBINT),
                    );
                    dbdatecrack((*H).link, &raw mut di, &raw mut dt as *mut DBDATETIME);
                    dl = zend_spprintf(
                        &raw mut tmp_data,
                        20 as size_t,
                        b"%04d-%02d-%02d %02d:%02d:%02d\0" as *const u8
                            as *const ::core::ffi::c_char,
                        di.dateyear,
                        di.datemonth + 1 as DBINT,
                        di.datedmonth,
                        di.datehour,
                        di.dateminute,
                        di.datesecond,
                    );
                    let mut __z_0: *mut zval = zv;
                    let mut __s_0: *mut zend_string = zend_string_init(
                        tmp_data,
                        dl,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
                    _efree(tmp_data as *mut ::core::ffi::c_void);
                }
                SQLFLT4 => {
                    let mut __z_1: *mut zval = zv;
                    (*__z_1).value.dval = *(data as *mut DBFLT4)
                        as ::core::ffi::c_double;
                    (*__z_1).u1.type_info = IS_DOUBLE as uint32_t;
                }
                62 => {
                    let mut __z_2: *mut zval = zv;
                    (*__z_2).value.dval = *(data as *mut DBFLT8)
                        as ::core::ffi::c_double;
                    (*__z_2).u1.type_info = IS_DOUBLE as uint32_t;
                }
                SQLINT8 => {
                    let mut __z_3: *mut zval = zv;
                    (*__z_3).value.lval = *(data as *mut DBBIGINT) as zend_long;
                    (*__z_3).u1.type_info = IS_LONG as uint32_t;
                }
                SQLINT4 => {
                    let mut __z_4: *mut zval = zv;
                    (*__z_4).value.lval = *(data as *mut DBINT) as zend_long;
                    (*__z_4).u1.type_info = IS_LONG as uint32_t;
                }
                SQLINT2 => {
                    let mut __z_5: *mut zval = zv;
                    (*__z_5).value.lval = *(data as *mut DBSMALLINT) as zend_long;
                    (*__z_5).u1.type_info = IS_LONG as uint32_t;
                }
                SQLINT1 | SQLBIT => {
                    let mut __z_6: *mut zval = zv;
                    (*__z_6).value.lval = *(data as *mut DBTINYINT) as zend_long;
                    (*__z_6).u1.type_info = IS_LONG as uint32_t;
                }
                SQLDECIMAL | SQLNUMERIC | SQLMONEY | SQLMONEY4 | SQLMONEYN => {
                    let mut float_value: DBFLT8 = 0.;
                    dbconvert(
                        ::core::ptr::null_mut::<DBPROCESS>(),
                        coltype,
                        data as *const BYTE,
                        8 as DBINT,
                        SYBFLT8 as ::core::ffi::c_int,
                        &raw mut float_value as *mut BYTE,
                        -(1 as DBINT),
                    );
                    let mut __z_7: *mut zval = zv;
                    (*__z_7).value.dval = float_value as ::core::ffi::c_double;
                    (*__z_7).u1.type_info = IS_DOUBLE as uint32_t;
                }
                SQLUNIQUE => {
                    if (*H).stringify_uniqueidentifier() != 0 {
                        tmp_data_len = 36 as ::core::ffi::c_int as DBINT;
                        tmp_data = _safe_emalloc(
                            tmp_data_len as size_t,
                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                            1 as size_t,
                        ) as *mut DBCHAR;
                        data_len = dbconvert(
                            ::core::ptr::null_mut::<DBPROCESS>(),
                            SQLUNIQUE,
                            data as *const BYTE,
                            data_len,
                            SYBCHAR as ::core::ffi::c_int,
                            tmp_data as *mut BYTE,
                            tmp_data_len,
                        );
                        zend_str_toupper(
                            tmp_data as *mut ::core::ffi::c_char,
                            data_len as size_t,
                        );
                        let mut __z_8: *mut zval = zv;
                        let mut __s_1: *mut zend_string = zend_string_init(
                            tmp_data,
                            data_len as size_t,
                            0 as ::core::ffi::c_int != 0,
                        ) as *mut zend_string;
                        (*__z_8).value.str_0 = __s_1 as *mut zend_string;
                        (*__z_8).u1.type_info = IS_STRING_EX as uint32_t;
                        _efree(tmp_data as *mut ::core::ffi::c_void);
                    } else {
                        let mut __z_9: *mut zval = zv;
                        let mut __s_2: *mut zend_string = zend_string_init(
                            data as *mut DBCHAR,
                            16 as size_t,
                            0 as ::core::ffi::c_int != 0,
                        ) as *mut zend_string;
                        (*__z_9).value.str_0 = __s_2 as *mut zend_string;
                        (*__z_9).u1.type_info = IS_STRING_EX as uint32_t;
                    }
                }
                _ => {
                    if dbwillconvert(coltype, SYBCHAR as ::core::ffi::c_int) != 0 {
                        pdo_dblib_stmt_stringify_col(coltype, data, data_len, zv);
                    }
                }
            }
        }
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_dblib_stmt_get_column_meta(
    mut stmt: *mut pdo_stmt_t,
    mut colno: zend_long,
    mut return_value: *mut zval,
) -> ::core::ffi::c_int {
    let mut S: *mut pdo_dblib_stmt = (*stmt).driver_data as *mut pdo_dblib_stmt;
    let mut H: *mut pdo_dblib_db_handle = (*S).H;
    let mut dbtypeinfo: *mut DBTYPEINFO = ::core::ptr::null_mut::<DBTYPEINFO>();
    let mut coltype: ::core::ffi::c_int = 0;
    if colno >= (*stmt).column_count as zend_long || php_zend_type_core::value_is_negative(colno) {
        return FAILURE as ::core::ffi::c_int;
    }
    dbsetuserdata((*H).link, &raw mut (*S).err as *mut BYTE);
    dbtypeinfo = dbcoltypeinfo(
        (*H).link,
        (colno + 1 as zend_long) as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(dbtypeinfo.is_null()) {
        return FAILURE as ::core::ffi::c_int;
    }
    coltype = dbcoltype((*H).link, (colno + 1 as zend_long) as ::core::ffi::c_int);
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
        b"max_length\0" as *const u8 as *const ::core::ffi::c_char,
        dbcollen((*H).link, (colno + 1 as zend_long) as ::core::ffi::c_int) as zend_long,
    );
    add_assoc_long(
        return_value,
        b"precision\0" as *const u8 as *const ::core::ffi::c_char,
        (*dbtypeinfo).precision as ::core::ffi::c_int as zend_long,
    );
    add_assoc_long(
        return_value,
        b"scale\0" as *const u8 as *const ::core::ffi::c_char,
        (*dbtypeinfo).scale as ::core::ffi::c_int as zend_long,
    );
    add_assoc_string(
        return_value,
        b"column_source\0" as *const u8 as *const ::core::ffi::c_char,
        dbcolsource((*H).link, (colno + 1 as zend_long) as ::core::ffi::c_int),
    );
    add_assoc_string(
        return_value,
        b"native_type\0" as *const u8 as *const ::core::ffi::c_char,
        pdo_dblib_get_field_name(coltype),
    );
    add_assoc_long(
        return_value,
        b"native_type_id\0" as *const u8 as *const ::core::ffi::c_char,
        coltype as zend_long,
    );
    add_assoc_long(
        return_value,
        b"native_usertype_id\0" as *const u8 as *const ::core::ffi::c_char,
        dbcolutype((*H).link, (colno + 1 as zend_long) as ::core::ffi::c_int)
            as zend_long,
    );
    match coltype {
        SQLBIT | SQLINT1 | SQLINT2 | SQLINT4 => {
            add_assoc_long(
                return_value,
                b"pdo_type\0" as *const u8 as *const ::core::ffi::c_char,
                PDO_PARAM_INT as ::core::ffi::c_int as zend_long,
            );
        }
        _ => {
            add_assoc_long(
                return_value,
                b"pdo_type\0" as *const u8 as *const ::core::ffi::c_char,
                PDO_PARAM_STR as ::core::ffi::c_int as zend_long,
            );
        }
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub static mut dblib_stmt_methods: pdo_stmt_methods = unsafe {
    pdo_stmt_methods {
        dtor: Some(
            pdo_dblib_stmt_dtor
                as unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int,
        ),
        executer: Some(
            pdo_dblib_stmt_execute
                as unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int,
        ),
        fetcher: Some(
            pdo_dblib_stmt_fetch
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    pdo_fetch_orientation,
                    zend_long,
                ) -> ::core::ffi::c_int,
        ),
        describer: Some(
            pdo_dblib_stmt_describe
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        get_col: Some(
            pdo_dblib_stmt_get_col
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    ::core::ffi::c_int,
                    *mut zval,
                    *mut pdo_param_type,
                ) -> ::core::ffi::c_int,
        ),
        param_hook: None,
        set_attribute: None,
        get_attribute: None,
        get_column_meta: Some(
            pdo_dblib_stmt_get_column_meta
                as unsafe extern "C" fn(
                    *mut pdo_stmt_t,
                    zend_long,
                    *mut zval,
                ) -> ::core::ffi::c_int,
        ),
        next_rowset: Some(
            pdo_dblib_stmt_next_rowset
                as unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int,
        ),
        cursor_closer: Some(
            pdo_dblib_stmt_cursor_closer
                as unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int,
        ),
    }
};
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
