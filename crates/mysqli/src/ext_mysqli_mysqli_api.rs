extern "C" {
























    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_count_error(format: *const ::core::ffi::c_char, ...);
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_parse_method_parameters(
        num_args: uint32_t,
        this_ptr: *mut zval,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn object_init(arg: *mut zval);
    fn add_index_long(arg: *mut zval, index: zend_ulong, n: zend_long);
    fn add_property_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        l: zend_long,
    );
    fn add_property_str_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *mut zend_string,
    );
    fn add_property_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
    fn add_property_stringl_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
        length: size_t,
    );
    fn zend_wrong_parameters_none_error();
    fn zend_argument_value_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
    fn zend_argument_must_not_be_empty_error(arg_num: uint32_t);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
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
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_llist_clean(l: *mut zend_llist);
    fn convert_to_long(op: *mut zval);
    fn _try_convert_to_string(op: *mut zval) -> bool;
    static mut executor_globals: zend_executor_globals;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn mysqlnd_connection_init(
        client_flags: size_t,
        persistent: bool,
        object_factory: *mut st_mysqlnd_object_factory_methods,
    ) -> *mut MYSQLND;
    fn mysqlnd_debug(mode: *const ::core::ffi::c_char);
    fn mysqlnd_get_client_info() -> *const ::core::ffi::c_char;
    fn mysqlnd_get_client_version() -> ::core::ffi::c_ulong;
    static mut mysqli_link_class_entry: *mut zend_class_entry;
    static mut mysqli_stmt_class_entry: *mut zend_class_entry;
    static mut mysqli_result_class_entry: *mut zend_class_entry;
    fn php_le_pmysqli() -> ::core::ffi::c_int;
    static mut mysqli_globals: zend_mysqli_globals;
    fn php_mysqli_fetch_into_hash(
        execute_data: *mut zend_execute_data,
        return_value: *mut zval,
        override_flag: ::core::ffi::c_int,
        into_object: ::core::ffi::c_int,
    );
    fn php_clear_stmt_bind(stmt: *mut MY_STMT);
    fn php_clear_mysql(_: *mut MY_MYSQL);
    fn php_mysqli_report_error(
        sqlstate: *const ::core::ffi::c_char,
        errorno: ::core::ffi::c_int,
        error: *const ::core::ffi::c_char,
    );
    fn php_mysqli_report_index(query: *const ::core::ffi::c_char, status: ::core::ffi::c_uint);
    fn mysqli_objects_new(_: *mut zend_class_entry) -> *mut zend_object;
    fn mysqli_common_connect(
        execute_data: *mut zend_execute_data,
        return_value: *mut zval,
        is_real_connect: bool,
        in_ctor: bool,
    );
    fn zend_hash_index_update(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
}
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
pub type __ssize_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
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
pub type size_t = usize;
pub type ssize_t = __ssize_t;
pub type int64_t = __int64_t;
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
pub type zend_arena = _zend_arena;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arena {
    pub ptr: *mut ::core::ffi::c_char,
    pub end: *mut ::core::ffi::c_char,
    pub prev: *mut zend_arena,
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
pub type zend_ptr_stack = _zend_ptr_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ptr_stack {
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut *mut ::core::ffi::c_void,
    pub top_element: *mut *mut ::core::ffi::c_void,
    pub persistent: bool,
}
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
pub type func_status = ::core::ffi::c_uint;
pub const FAIL: func_status = 1;
pub const PASS: func_status = 0;
pub type enum_func_status = func_status;
pub type mysqlnd_query_type = ::core::ffi::c_uint;
pub const QUERY_LOAD_LOCAL: mysqlnd_query_type = 2;
pub const QUERY_SELECT: mysqlnd_query_type = 1;
pub const QUERY_UPSERT: mysqlnd_query_type = 0;
pub type enum_mysqlnd_query_type = mysqlnd_query_type;
pub type mysqlnd_res_type = ::core::ffi::c_uint;
pub const MYSQLND_RES_PS_UNBUF: mysqlnd_res_type = 3;
pub const MYSQLND_RES_PS_BUF: mysqlnd_res_type = 2;
pub const MYSQLND_RES_NORMAL: mysqlnd_res_type = 1;
pub type enum_mysqlnd_res_type = mysqlnd_res_type;
pub type mysqlnd_send_execute_type = ::core::ffi::c_uint;
pub const MYSQLND_SEND_EXECUTE_EXPLICIT: mysqlnd_send_execute_type = 1;
pub const MYSQLND_SEND_EXECUTE_IMPLICIT: mysqlnd_send_execute_type = 0;
pub type enum_mysqlnd_send_execute_type = mysqlnd_send_execute_type;
pub type mysqlnd_parse_exec_response_type = ::core::ffi::c_uint;
pub const MYSQLND_PARSE_EXEC_RESPONSE_EXPLICIT: mysqlnd_parse_exec_response_type = 3;
pub const MYSQLND_PARSE_EXEC_RESPONSE_IMPLICIT_OUT_VARIABLES: mysqlnd_parse_exec_response_type = 2;
pub const MYSQLND_PARSE_EXEC_RESPONSE_IMPLICIT_NEXT_RESULT: mysqlnd_parse_exec_response_type = 1;
pub const MYSQLND_PARSE_EXEC_RESPONSE_IMPLICIT: mysqlnd_parse_exec_response_type = 0;
pub type enum_mysqlnd_parse_exec_response_type = mysqlnd_parse_exec_response_type;
pub type mysqlnd_client_option = ::core::ffi::c_uint;
pub const MYSQLND_OPT_AUTH_PROTOCOL: mysqlnd_client_option = 211;
pub const MYSQLND_OPT_MAX_ALLOWED_PACKET: mysqlnd_client_option = 210;
pub const MYSQLND_OPT_SSL_PASSPHRASE: mysqlnd_client_option = 209;
pub const MYSQLND_OPT_SSL_CIPHER: mysqlnd_client_option = 208;
pub const MYSQLND_OPT_SSL_CAPATH: mysqlnd_client_option = 207;
pub const MYSQLND_OPT_SSL_CA: mysqlnd_client_option = 206;
pub const MYSQLND_OPT_SSL_CERT: mysqlnd_client_option = 205;
pub const MYSQLND_OPT_SSL_KEY: mysqlnd_client_option = 204;
pub const MYSQLND_OPT_NET_READ_BUFFER_SIZE: mysqlnd_client_option = 203;
pub const MYSQLND_OPT_NET_CMD_BUFFER_SIZE: mysqlnd_client_option = 202;
pub const MYSQLND_OPT_INT_AND_FLOAT_NATIVE: mysqlnd_client_option = 201;
pub const MYSQLND_DEPRECATED_ENUM1: mysqlnd_client_option = 200;
pub const MYSQL_OPT_LOAD_DATA_LOCAL_DIR: mysqlnd_client_option = 43;
pub const MYSQL_OPT_SSL_MODE: mysqlnd_client_option = 42;
pub const MYSQL_OPT_TLS_VERSION: mysqlnd_client_option = 41;
pub const MYSQL_OPT_NET_BUFFER_LENGTH: mysqlnd_client_option = 40;
pub const MYSQL_OPT_MAX_ALLOWED_PACKET: mysqlnd_client_option = 39;
pub const MYSQL_OPT_SSL_ENFORCE: mysqlnd_client_option = 38;
pub const MYSQL_OPT_CAN_HANDLE_EXPIRED_PASSWORDS: mysqlnd_client_option = 37;
pub const MYSQL_ENABLE_CLEARTEXT_PLUGIN: mysqlnd_client_option = 36;
pub const MYSQL_SERVER_PUBLIC_KEY: mysqlnd_client_option = 35;
pub const MYSQL_OPT_CONNECT_ATTR_DELETE: mysqlnd_client_option = 34;
pub const MYSQL_OPT_CONNECT_ATTR_ADD: mysqlnd_client_option = 33;
pub const MYSQL_OPT_CONNECT_ATTR_RESET: mysqlnd_client_option = 32;
pub const MYSQL_OPT_SSL_CRLPATH: mysqlnd_client_option = 31;
pub const MYSQL_OPT_SSL_CRL: mysqlnd_client_option = 30;
pub const MYSQL_OPT_SSL_CIPHER: mysqlnd_client_option = 29;
pub const MYSQL_OPT_SSL_CAPATH: mysqlnd_client_option = 28;
pub const MYSQL_OPT_SSL_CA: mysqlnd_client_option = 27;
pub const MYSQL_OPT_SSL_CERT: mysqlnd_client_option = 26;
pub const MYSQL_OPT_SSL_KEY: mysqlnd_client_option = 25;
pub const MYSQL_OPT_BIND: mysqlnd_client_option = 24;
pub const MYSQL_DEFAULT_AUTH: mysqlnd_client_option = 23;
pub const MYSQL_PLUGIN_DIR: mysqlnd_client_option = 22;
pub const MYSQL_OPT_SSL_VERIFY_SERVER_CERT: mysqlnd_client_option = 21;
pub const MYSQL_OPT_RECONNECT: mysqlnd_client_option = 20;
pub const MYSQL_REPORT_DATA_TRUNCATION: mysqlnd_client_option = 19;
pub const MYSQL_SECURE_AUTH: mysqlnd_client_option = 18;
pub const MYSQL_SET_CLIENT_IP: mysqlnd_client_option = 17;
pub const MYSQL_OPT_GUESS_CONNECTION: mysqlnd_client_option = 16;
pub const MYSQL_OPT_USE_EMBEDDED_CONNECTION: mysqlnd_client_option = 15;
pub const MYSQL_OPT_USE_REMOTE_CONNECTION: mysqlnd_client_option = 14;
pub const MYSQL_OPT_USE_RESULT: mysqlnd_client_option = 13;
pub const MYSQL_OPT_WRITE_TIMEOUT: mysqlnd_client_option = 12;
pub const MYSQL_OPT_READ_TIMEOUT: mysqlnd_client_option = 11;
pub const MYSQL_SHARED_MEMORY_BASE_NAME: mysqlnd_client_option = 10;
pub const MYSQL_OPT_PROTOCOL: mysqlnd_client_option = 9;
pub const MYSQL_OPT_LOCAL_INFILE: mysqlnd_client_option = 8;
pub const MYSQL_SET_CHARSET_NAME: mysqlnd_client_option = 7;
pub const MYSQL_SET_CHARSET_DIR: mysqlnd_client_option = 6;
pub const MYSQL_READ_DEFAULT_GROUP: mysqlnd_client_option = 5;
pub const MYSQL_READ_DEFAULT_FILE: mysqlnd_client_option = 4;
pub const MYSQL_INIT_COMMAND: mysqlnd_client_option = 3;
pub const MYSQL_OPT_NAMED_PIPE: mysqlnd_client_option = 2;
pub const MYSQL_OPT_COMPRESS: mysqlnd_client_option = 1;
pub const MYSQL_OPT_CONNECT_TIMEOUT: mysqlnd_client_option = 0;
pub type enum_mysqlnd_client_option = mysqlnd_client_option;
pub type mysqlnd_session_protocol_type = ::core::ffi::c_uint;
pub const MYSQL_PROTOCOL_LAST: mysqlnd_session_protocol_type = 5;
pub const MYSQL_PROTOCOL_MEMORY: mysqlnd_session_protocol_type = 4;
pub const MYSQL_PROTOCOL_PIPE: mysqlnd_session_protocol_type = 3;
pub const MYSQL_PROTOCOL_SOCKET: mysqlnd_session_protocol_type = 2;
pub const MYSQL_PROTOCOL_TCP: mysqlnd_session_protocol_type = 1;
pub const MYSQL_PROTOCOL_DEFAULT: mysqlnd_session_protocol_type = 0;
pub type enum_mysqlnd_session_protocol_type = mysqlnd_session_protocol_type;
pub type mysqlnd_field_types = ::core::ffi::c_uint;
pub const MYSQL_TYPE_GEOMETRY: mysqlnd_field_types = 255;
pub const MYSQL_TYPE_STRING: mysqlnd_field_types = 254;
pub const MYSQL_TYPE_VAR_STRING: mysqlnd_field_types = 253;
pub const MYSQL_TYPE_BLOB: mysqlnd_field_types = 252;
pub const MYSQL_TYPE_LONG_BLOB: mysqlnd_field_types = 251;
pub const MYSQL_TYPE_MEDIUM_BLOB: mysqlnd_field_types = 250;
pub const MYSQL_TYPE_TINY_BLOB: mysqlnd_field_types = 249;
pub const MYSQL_TYPE_SET: mysqlnd_field_types = 248;
pub const MYSQL_TYPE_ENUM: mysqlnd_field_types = 247;
pub const MYSQL_TYPE_NEWDECIMAL: mysqlnd_field_types = 246;
pub const MYSQL_TYPE_JSON: mysqlnd_field_types = 245;
pub const MYSQL_TYPE_VECTOR: mysqlnd_field_types = 242;
pub const MYSQL_TYPE_BIT: mysqlnd_field_types = 16;
pub const MYSQL_TYPE_VARCHAR: mysqlnd_field_types = 15;
pub const MYSQL_TYPE_NEWDATE: mysqlnd_field_types = 14;
pub const MYSQL_TYPE_YEAR: mysqlnd_field_types = 13;
pub const MYSQL_TYPE_DATETIME: mysqlnd_field_types = 12;
pub const MYSQL_TYPE_TIME: mysqlnd_field_types = 11;
pub const MYSQL_TYPE_DATE: mysqlnd_field_types = 10;
pub const MYSQL_TYPE_INT24: mysqlnd_field_types = 9;
pub const MYSQL_TYPE_LONGLONG: mysqlnd_field_types = 8;
pub const MYSQL_TYPE_TIMESTAMP: mysqlnd_field_types = 7;
pub const MYSQL_TYPE_NULL: mysqlnd_field_types = 6;
pub const MYSQL_TYPE_DOUBLE: mysqlnd_field_types = 5;
pub const MYSQL_TYPE_FLOAT: mysqlnd_field_types = 4;
pub const MYSQL_TYPE_LONG: mysqlnd_field_types = 3;
pub const MYSQL_TYPE_SHORT: mysqlnd_field_types = 2;
pub const MYSQL_TYPE_TINY: mysqlnd_field_types = 1;
pub const MYSQL_TYPE_DECIMAL: mysqlnd_field_types = 0;
pub type mysqlnd_server_option = ::core::ffi::c_uint;
pub const MYSQL_OPTION_MULTI_STATEMENTS_OFF: mysqlnd_server_option = 1;
pub const MYSQL_OPTION_MULTI_STATEMENTS_ON: mysqlnd_server_option = 0;
pub type enum_mysqlnd_server_option = mysqlnd_server_option;
pub type mysqlnd_connection_state = ::core::ffi::c_uint;
pub const CONN_QUIT_SENT: mysqlnd_connection_state = 6;
pub const CONN_NEXT_RESULT_PENDING: mysqlnd_connection_state = 5;
pub const CONN_FETCHING_DATA: mysqlnd_connection_state = 4;
pub const CONN_SENDING_LOAD_DATA: mysqlnd_connection_state = 3;
pub const CONN_QUERY_SENT: mysqlnd_connection_state = 2;
pub const CONN_READY: mysqlnd_connection_state = 1;
pub const CONN_ALLOCED: mysqlnd_connection_state = 0;
pub type mysqlnd_stmt_state = ::core::ffi::c_uint;
pub const MYSQLND_STMT_USER_FETCHING: mysqlnd_stmt_state = 5;
pub const MYSQLND_STMT_USE_OR_STORE_CALLED: mysqlnd_stmt_state = 4;
pub const MYSQLND_STMT_WAITING_USE_OR_STORE: mysqlnd_stmt_state = 3;
pub const MYSQLND_STMT_EXECUTED: mysqlnd_stmt_state = 2;
pub const MYSQLND_STMT_PREPARED: mysqlnd_stmt_state = 1;
pub const MYSQLND_STMT_INITTED: mysqlnd_stmt_state = 0;
pub type enum_mysqlnd_stmt_state = mysqlnd_stmt_state;
pub type param_bind_flags = ::core::ffi::c_uint;
pub const MYSQLND_PARAM_BIND_BLOB_USED: param_bind_flags = 1;
pub type enum_param_bind_flags = param_bind_flags;
pub type mysqlnd_stmt_attr = ::core::ffi::c_uint;
pub const STMT_ATTR_CURSOR_TYPE: mysqlnd_stmt_attr = 1;
pub const STMT_ATTR_UPDATE_MAX_LENGTH: mysqlnd_stmt_attr = 0;
pub type myslqnd_cursor_type = ::core::ffi::c_uint;
pub const CURSOR_TYPE_READ_ONLY: myslqnd_cursor_type = 1;
pub const CURSOR_TYPE_NO_CURSOR: myslqnd_cursor_type = 0;
pub type mysqlnd_connection_close_type = ::core::ffi::c_uint;
pub const MYSQLND_CLOSE_LAST: mysqlnd_connection_close_type = 3;
pub const MYSQLND_CLOSE_DISCONNECTED: mysqlnd_connection_close_type = 2;
pub const MYSQLND_CLOSE_IMPLICIT: mysqlnd_connection_close_type = 1;
pub const MYSQLND_CLOSE_EXPLICIT: mysqlnd_connection_close_type = 0;
pub type enum_connection_close_type = mysqlnd_connection_close_type;
pub type mysqlnd_packet_type = ::core::ffi::c_uint;
pub const PROT_LAST: mysqlnd_packet_type = 16;
pub const PROT_CACHED_SHA2_RESULT_PACKET: mysqlnd_packet_type = 15;
pub const PROT_SHA256_PK_REQUEST_RESPONSE_PACKET: mysqlnd_packet_type = 14;
pub const PROT_SHA256_PK_REQUEST_PACKET: mysqlnd_packet_type = 13;
pub const PROT_CHG_USER_RESP_PACKET: mysqlnd_packet_type = 12;
pub const PROT_PREPARE_RESP_PACKET: mysqlnd_packet_type = 11;
pub const PROT_STATS_PACKET: mysqlnd_packet_type = 10;
pub const PROT_ROW_PACKET: mysqlnd_packet_type = 9;
pub const PROT_RSET_FLD_PACKET: mysqlnd_packet_type = 8;
pub const PROT_RSET_HEADER_PACKET: mysqlnd_packet_type = 7;
pub const PROT_CMD_PACKET: mysqlnd_packet_type = 6;
pub const PROT_EOF_PACKET: mysqlnd_packet_type = 5;
pub const PROT_OK_PACKET: mysqlnd_packet_type = 4;
pub const PROT_CHANGE_AUTH_RESP_PACKET: mysqlnd_packet_type = 3;
pub const PROT_AUTH_RESP_PACKET: mysqlnd_packet_type = 2;
pub const PROT_AUTH_PACKET: mysqlnd_packet_type = 1;
pub const PROT_GREET_PACKET: mysqlnd_packet_type = 0;
pub type php_mysqlnd_server_command = ::core::ffi::c_uint;
pub const COM_HANDSHAKE: php_mysqlnd_server_command = 242;
pub const COM_ENABLE_SSL: php_mysqlnd_server_command = 241;
pub const COM_REAP_RESULT: php_mysqlnd_server_command = 240;
pub const COM_END: php_mysqlnd_server_command = 33;
pub const COM_STMT_EXECUTE_BATCH: php_mysqlnd_server_command = 32;
pub const COM_RESET_CONNECTION: php_mysqlnd_server_command = 31;
pub const COM_BINLOG_DUMP_GTID: php_mysqlnd_server_command = 30;
pub const COM_DAEMON: php_mysqlnd_server_command = 29;
pub const COM_STMT_FETCH: php_mysqlnd_server_command = 28;
pub const COM_SET_OPTION: php_mysqlnd_server_command = 27;
pub const COM_STMT_RESET: php_mysqlnd_server_command = 26;
pub const COM_STMT_CLOSE: php_mysqlnd_server_command = 25;
pub const COM_STMT_SEND_LONG_DATA: php_mysqlnd_server_command = 24;
pub const COM_STMT_EXECUTE: php_mysqlnd_server_command = 23;
pub const COM_STMT_PREPARE: php_mysqlnd_server_command = 22;
pub const COM_REGISTER_SLAVE: php_mysqlnd_server_command = 21;
pub const COM_CONNECT_OUT: php_mysqlnd_server_command = 20;
pub const COM_TABLE_DUMP: php_mysqlnd_server_command = 19;
pub const COM_BINLOG_DUMP: php_mysqlnd_server_command = 18;
pub const COM_CHANGE_USER: php_mysqlnd_server_command = 17;
pub const COM_DELAYED_INSERT: php_mysqlnd_server_command = 16;
pub const COM_TIME: php_mysqlnd_server_command = 15;
pub const COM_PING: php_mysqlnd_server_command = 14;
pub const COM_DEBUG: php_mysqlnd_server_command = 13;
pub const COM_PROCESS_KILL: php_mysqlnd_server_command = 12;
pub const COM_CONNECT: php_mysqlnd_server_command = 11;
pub const COM_PROCESS_INFO: php_mysqlnd_server_command = 10;
pub const COM_STATISTICS: php_mysqlnd_server_command = 9;
pub const COM_SHUTDOWN: php_mysqlnd_server_command = 8;
pub const COM_REFRESH: php_mysqlnd_server_command = 7;
pub const COM_DROP_DB: php_mysqlnd_server_command = 6;
pub const COM_CREATE_DB: php_mysqlnd_server_command = 5;
pub const COM_FIELD_LIST: php_mysqlnd_server_command = 4;
pub const COM_QUERY: php_mysqlnd_server_command = 3;
pub const COM_INIT_DB: php_mysqlnd_server_command = 2;
pub const COM_QUIT: php_mysqlnd_server_command = 1;
pub const COM_SLEEP: php_mysqlnd_server_command = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_string {
    pub s: *mut ::core::ffi::c_char,
    pub l: size_t,
}
pub type MYSQLND_STRING = st_mysqlnd_string;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_const_string {
    pub s: *const ::core::ffi::c_char,
    pub l: size_t,
}
pub type MYSQLND_CSTRING = st_mysqlnd_const_string;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_memory_pool {
    pub arena: *mut zend_arena,
    pub checkpoint: *mut ::core::ffi::c_void,
    pub get_chunk:
        Option<unsafe extern "C" fn(*mut MYSQLND_MEMORY_POOL, size_t) -> *mut ::core::ffi::c_void>,
}
pub type MYSQLND_MEMORY_POOL = st_mysqlnd_memory_pool;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_row_buffer {
    pub ptr: *mut ::core::ffi::c_void,
    pub size: size_t,
}
pub type MYSQLND_ROW_BUFFER = st_mysqlnd_row_buffer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_cmd_buffer {
    pub buffer: *mut zend_uchar,
    pub length: size_t,
}
pub type MYSQLND_CMD_BUFFER = st_mysqlnd_cmd_buffer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_field {
    pub sname: *mut zend_string,
    pub is_numeric: bool,
    pub num_key: zend_ulong,
    pub name: *const ::core::ffi::c_char,
    pub org_name: *const ::core::ffi::c_char,
    pub table: *const ::core::ffi::c_char,
    pub org_table: *const ::core::ffi::c_char,
    pub db: *const ::core::ffi::c_char,
    pub catalog: *const ::core::ffi::c_char,
    pub def: *mut ::core::ffi::c_char,
    pub length: zend_ulong,
    pub name_length: ::core::ffi::c_uint,
    pub org_name_length: ::core::ffi::c_uint,
    pub table_length: ::core::ffi::c_uint,
    pub org_table_length: ::core::ffi::c_uint,
    pub db_length: ::core::ffi::c_uint,
    pub catalog_length: ::core::ffi::c_uint,
    pub def_length: ::core::ffi::c_uint,
    pub flags: ::core::ffi::c_uint,
    pub decimals: ::core::ffi::c_uint,
    pub charsetnr: ::core::ffi::c_uint,
    pub type_0: mysqlnd_field_types,
    pub root: *mut ::core::ffi::c_char,
    pub root_len: size_t,
}
pub type MYSQLND_FIELD = st_mysqlnd_field;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_upsert_status {
    pub warning_count: ::core::ffi::c_uint,
    pub server_status: ::core::ffi::c_uint,
    pub affected_rows: uint64_t,
    pub last_insert_id: uint64_t,
    pub m: *mut st_mysqlnd_upsert_status_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_upsert_status_methods {
    pub reset: func_mysqlnd_upsert_status__reset,
    pub set_affected_rows_to_error: func_mysqlnd_upsert_status__set_affected_rows_to_error,
}
pub type func_mysqlnd_upsert_status__set_affected_rows_to_error =
    Option<unsafe extern "C" fn(*mut MYSQLND_UPSERT_STATUS) -> ()>;
pub type MYSQLND_UPSERT_STATUS = st_mysqlnd_upsert_status;
pub type func_mysqlnd_upsert_status__reset =
    Option<unsafe extern "C" fn(*mut MYSQLND_UPSERT_STATUS) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_error_info {
    pub error: [::core::ffi::c_char; 513],
    pub sqlstate: [::core::ffi::c_char; 6],
    pub error_no: ::core::ffi::c_uint,
    pub error_list: zend_llist,
    pub persistent: bool,
    pub m: *mut st_mysqlnd_error_info_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_error_info_methods {
    pub reset: func_mysqlnd_error_info__reset,
    pub set_client_error: func_mysqlnd_error_info__set_client_error,
}
pub type func_mysqlnd_error_info__set_client_error = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_ERROR_INFO,
        ::core::ffi::c_uint,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
    ) -> (),
>;
pub type MYSQLND_ERROR_INFO = st_mysqlnd_error_info;
pub type func_mysqlnd_error_info__reset =
    Option<unsafe extern "C" fn(*mut MYSQLND_ERROR_INFO) -> ()>;
pub type func_mysqlnd_local_infile__init = Option<
    unsafe extern "C" fn(
        *mut *mut ::core::ffi::c_void,
        *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int,
>;
pub type func_mysqlnd_local_infile__read = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut zend_uchar,
        ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int,
>;
pub type func_mysqlnd_local_infile__error = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_char,
        ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int,
>;
pub type func_mysqlnd_local_infile__end =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_charset {
    pub nr: ::core::ffi::c_uint,
    pub name: *const ::core::ffi::c_char,
    pub collation: *const ::core::ffi::c_char,
    pub char_minlen: ::core::ffi::c_uint,
    pub char_maxlen: ::core::ffi::c_uint,
    pub comment: *const ::core::ffi::c_char,
    pub mb_charlen: ::core::ffi::c_short,
    pub mb_valid: ::core::ffi::c_short,
    pub lowest_mb_byte: ::core::ffi::c_uint,
}
pub type MYSQLND_CHARSET = st_mysqlnd_charset;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_infile {
    pub local_infile_init: func_mysqlnd_local_infile__init,
    pub local_infile_read: func_mysqlnd_local_infile__read,
    pub local_infile_error: func_mysqlnd_local_infile__error,
    pub local_infile_end: func_mysqlnd_local_infile__end,
}
pub type MYSQLND_INFILE = st_mysqlnd_infile;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_session_options {
    pub flags: ::core::ffi::c_uint,
    pub num_commands: ::core::ffi::c_uint,
    pub init_commands: *mut *mut ::core::ffi::c_char,
    pub cfg_file: *mut ::core::ffi::c_char,
    pub cfg_section: *mut ::core::ffi::c_char,
    pub auth_protocol: *mut ::core::ffi::c_char,
    pub connect_attr: *mut HashTable,
    pub unused1: *mut ::core::ffi::c_char,
    pub unused2: *mut ::core::ffi::c_char,
    pub unused3: *mut ::core::ffi::c_char,
    pub protocol: enum_mysqlnd_session_protocol_type,
    pub charset_name: *mut ::core::ffi::c_char,
    pub max_allowed_packet: ::core::ffi::c_uint,
    pub int_and_float_native: bool,
    pub local_infile_directory: *mut ::core::ffi::c_char,
}
pub type MYSQLND_SESSION_OPTIONS = st_mysqlnd_session_options;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_vio_options {
    pub timeout_connect: ::core::ffi::c_uint,
    pub timeout_read: ::core::ffi::c_uint,
    pub timeout_write: ::core::ffi::c_uint,
    pub net_read_buffer_size: size_t,
    pub ssl_key: *mut ::core::ffi::c_char,
    pub ssl_cert: *mut ::core::ffi::c_char,
    pub ssl_ca: *mut ::core::ffi::c_char,
    pub ssl_capath: *mut ::core::ffi::c_char,
    pub ssl_cipher: *mut ::core::ffi::c_char,
    pub ssl_passphrase: *mut ::core::ffi::c_char,
    pub ssl_verify_peer: mysqlnd_ssl_peer,
}
pub type mysqlnd_ssl_peer = ::core::ffi::c_uint;
pub const MYSQLND_SSL_PEER_DONT_VERIFY: mysqlnd_ssl_peer = 2;
pub const MYSQLND_SSL_PEER_VERIFY: mysqlnd_ssl_peer = 1;
pub const MYSQLND_SSL_PEER_DEFAULT: mysqlnd_ssl_peer = 0;
pub type MYSQLND_VIO_OPTIONS = st_mysqlnd_vio_options;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_connection {
    pub data: *mut MYSQLND_CONN_DATA,
    pub persistent: bool,
    pub m: *mut st_mysqlnd_conn_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_conn_methods {
    pub connect: func_mysqlnd_data__connect,
    pub clone_object: func_mysqlnd_conn__clone_object,
    pub dtor: func_mysqlnd_conn__dtor,
    pub close: func_mysqlnd_conn__close,
}
pub type func_mysqlnd_conn__close =
    Option<unsafe extern "C" fn(*mut MYSQLND, enum_connection_close_type) -> enum_func_status>;
pub type MYSQLND = st_mysqlnd_connection;
pub type func_mysqlnd_conn__dtor = Option<unsafe extern "C" fn(*mut MYSQLND) -> ()>;
pub type func_mysqlnd_conn__clone_object =
    Option<unsafe extern "C" fn(*mut MYSQLND) -> *mut MYSQLND>;
pub type func_mysqlnd_data__connect = Option<
    unsafe extern "C" fn(
        *mut MYSQLND,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        ::core::ffi::c_uint,
        MYSQLND_CSTRING,
        ::core::ffi::c_uint,
    ) -> enum_func_status,
>;
pub type MYSQLND_CONN_DATA = st_mysqlnd_connection_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_connection_data {
    pub protocol_frame_codec: *mut MYSQLND_PFC,
    pub vio: *mut MYSQLND_VIO,
    pub payload_decoder_factory: *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
    pub scheme: MYSQLND_STRING,
    pub thread_id: uint64_t,
    pub server_version: *mut ::core::ffi::c_char,
    pub host_info: *mut ::core::ffi::c_char,
    pub authentication_plugin_data: MYSQLND_STRING,
    pub charset: *const MYSQLND_CHARSET,
    pub greet_charset: *const MYSQLND_CHARSET,
    pub infile: MYSQLND_INFILE,
    pub protocol_version: ::core::ffi::c_uint,
    pub port: ::core::ffi::c_uint,
    pub server_capabilities: zend_ulong,
    pub upsert_status: *mut MYSQLND_UPSERT_STATUS,
    pub upsert_status_impl: MYSQLND_UPSERT_STATUS,
    pub last_message: MYSQLND_STRING,
    pub error_info: *mut MYSQLND_ERROR_INFO,
    pub error_info_impl: MYSQLND_ERROR_INFO,
    pub state: MYSQLND_CONNECTION_STATE,
    pub last_query_type: enum_mysqlnd_query_type,
    pub current_result: *mut MYSQLND_RES,
    pub refcount: ::core::ffi::c_uint,
    pub field_count: ::core::ffi::c_uint,
    pub options: *mut MYSQLND_SESSION_OPTIONS,
    pub options_impl: MYSQLND_SESSION_OPTIONS,
    pub stats: *mut MYSQLND_STATS,
    pub client_api_capabilities: size_t,
    pub async_read_cb: zval,
    pub async_err_cb: zval,
    pub in_async_read_cb: bool,
    pub in_async_err_cb: bool,
    pub object_factory: st_mysqlnd_object_factory_methods,
    pub command: *mut st_mysqlnd_command_methods,
    pub m: *mut st_mysqlnd_conn_data_methods,
    pub persistent: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_conn_data_methods {
    pub connect: func_mysqlnd_conn_data__connect,
    pub escape_string: func_mysqlnd_conn_data__escape_string,
    pub set_charset: func_mysqlnd_conn_data__set_charset,
    pub query: func_mysqlnd_conn_data__query,
    pub send_query: func_mysqlnd_conn_data__send_query,
    pub reap_query: func_mysqlnd_conn_data__reap_query,
    pub use_result: func_mysqlnd_conn_data__use_result,
    pub store_result: func_mysqlnd_conn_data__store_result,
    pub next_result: func_mysqlnd_conn_data__next_result,
    pub more_results: func_mysqlnd_conn_data__more_results,
    pub stmt_init: func_mysqlnd_conn_data__stmt_init,
    pub refresh_server: func_mysqlnd_conn_data__refresh_server,
    pub ping: func_mysqlnd_conn_data__ping,
    pub kill_connection: func_mysqlnd_conn_data__kill_connection,
    pub select_db: func_mysqlnd_conn_data__select_db,
    pub server_dump_debug_information: func_mysqlnd_conn_data__server_dump_debug_information,
    pub change_user: func_mysqlnd_conn_data__change_user,
    pub get_error_no: func_mysqlnd_conn_data__get_error_no,
    pub get_error_str: func_mysqlnd_conn_data__get_error_str,
    pub get_sqlstate: func_mysqlnd_conn_data__get_sqlstate,
    pub get_thread_id: func_mysqlnd_conn_data__get_thread_id,
    pub get_statistics: func_mysqlnd_conn_data__get_statistics,
    pub get_server_version: func_mysqlnd_conn_data__get_server_version,
    pub get_server_information: func_mysqlnd_conn_data__get_server_information,
    pub get_server_statistics: func_mysqlnd_conn_data__get_server_statistics,
    pub get_host_information: func_mysqlnd_conn_data__get_host_information,
    pub get_protocol_information: func_mysqlnd_conn_data__get_protocol_information,
    pub get_last_message: func_mysqlnd_conn_data__get_last_message,
    pub charset_name: func_mysqlnd_conn_data__charset_name,
    pub list_method: func_mysqlnd_conn_data__list_method,
    pub get_last_insert_id: func_mysqlnd_conn_data__get_last_insert_id,
    pub get_affected_rows: func_mysqlnd_conn_data__get_affected_rows,
    pub get_warning_count: func_mysqlnd_conn_data__get_warning_count,
    pub get_field_count: func_mysqlnd_conn_data__get_field_count,
    pub get_server_status: func_mysqlnd_conn_data__get_server_status,
    pub set_server_option: func_mysqlnd_conn_data__set_server_option,
    pub set_client_option: func_mysqlnd_conn_data__set_client_option,
    pub free_contents: func_mysqlnd_conn_data__free_contents,
    pub free_options: func_mysqlnd_conn_data__free_options,
    pub dtor: func_mysqlnd_conn_data__dtor,
    pub query_read_result_set_header: func_mysqlnd_conn_data__query_read_result_set_header,
    pub get_reference: func_mysqlnd_conn_data__get_reference,
    pub free_reference: func_mysqlnd_conn_data__free_reference,
    pub restart_psession: func_mysqlnd_conn_data__restart_psession,
    pub end_psession: func_mysqlnd_conn_data__end_psession,
    pub send_close: func_mysqlnd_conn_data__send_close,
    pub ssl_set: func_mysqlnd_conn_data__ssl_set,
    pub result_init: func_mysqlnd_conn_data__result_init,
    pub set_autocommit: func_mysqlnd_conn_data__set_autocommit,
    pub tx_commit: func_mysqlnd_conn_data__tx_commit,
    pub tx_rollback: func_mysqlnd_conn_data__tx_rollback,
    pub tx_begin: func_mysqlnd_conn_data__tx_begin,
    pub tx_commit_or_rollback: func_mysqlnd_conn_data__tx_commit_or_rollback,
    pub tx_cor_options_to_string: func_mysqlnd_conn_data__tx_cor_options_to_string,
    pub tx_savepoint: func_mysqlnd_conn_data__tx_savepoint,
    pub tx_savepoint_release: func_mysqlnd_conn_data__tx_savepoint_release,
    pub execute_init_commands: func_mysqlnd_conn_data__execute_init_commands,
    pub get_updated_connect_flags: func_mysqlnd_conn_data__get_updated_connect_flags,
    pub connect_handshake: func_mysqlnd_conn_data__connect_handshake,
    pub fetch_auth_plugin_by_name: func_mysqlnd_conn_data__fetch_auth_plugin_by_name,
    pub set_client_option_2d: func_mysqlnd_conn_data__set_client_option_2d,
    pub negotiate_client_api_capabilities:
        func_mysqlnd_conn_data__negotiate_client_api_capabilities,
    pub get_client_api_capabilities: func_mysqlnd_conn_data__get_client_api_capabilities,
    pub get_scheme: func_mysqlnd_conn_data__get_scheme,
}
pub type func_mysqlnd_conn_data__get_scheme = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        MYSQLND_CSTRING,
        *mut MYSQLND_CSTRING,
        ::core::ffi::c_uint,
        *mut bool,
        *mut bool,
    ) -> MYSQLND_STRING,
>;
pub type func_mysqlnd_conn_data__get_client_api_capabilities =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> size_t>;
pub type func_mysqlnd_conn_data__negotiate_client_api_capabilities =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, size_t) -> size_t>;
pub type func_mysqlnd_conn_data__set_client_option_2d = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        enum_mysqlnd_client_option,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__fetch_auth_plugin_by_name = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char) -> *mut st_mysqlnd_authentication_plugin,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_authentication_plugin {
    pub plugin_header: st_mysqlnd_plugin_header,
    pub methods: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub get_auth_data: func_auth_plugin__get_auth_data,
    pub handle_server_response: func_auth_plugin__handle_server_response,
}
pub type func_auth_plugin__handle_server_response = Option<
    unsafe extern "C" fn(
        *mut st_mysqlnd_authentication_plugin,
        *mut MYSQLND_CONN_DATA,
        *const zend_uchar,
        size_t,
        *const ::core::ffi::c_char,
        size_t,
        *mut *mut ::core::ffi::c_char,
        *mut size_t,
        *mut *mut zend_uchar,
        *mut size_t,
    ) -> enum_func_status,
>;
pub type func_auth_plugin__get_auth_data = Option<
    unsafe extern "C" fn(
        *mut st_mysqlnd_authentication_plugin,
        *mut size_t,
        *mut MYSQLND_CONN_DATA,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        size_t,
        *mut zend_uchar,
        size_t,
        *const MYSQLND_SESSION_OPTIONS,
        *const MYSQLND_PFC_DATA,
        zend_ulong,
    ) -> *mut zend_uchar,
>;
pub type MYSQLND_PFC_DATA = st_mysqlnd_protocol_frame_codec_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_protocol_frame_codec_data {
    pub stream: *mut php_stream,
    pub compressed: bool,
    pub ssl: bool,
    pub flags: uint64_t,
    pub sha256_server_public_key: *mut ::core::ffi::c_char,
    pub uncompressed_data: *mut MYSQLND_READ_BUFFER,
    pub packet_no: zend_uchar,
    pub compressed_envelope_packet_no: zend_uchar,
    pub persistent: bool,
    pub m: st_mysqlnd_protocol_packet_frame_codec_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_protocol_packet_frame_codec_methods {
    pub init: func_mysqlnd_pfc__init,
    pub dtor: func_mysqlnd_pfc__dtor,
    pub reset: func_mysqlnd_pfc__reset,
    pub set_client_option: func_mysqlnd_pfc__set_client_option,
    pub decode: func_mysqlnd_pfc__decode,
    pub encode: func_mysqlnd_pfc__encode,
    pub send: func_mysqlnd_pfc__send,
    pub receive: func_mysqlnd_pfc__receive,
    pub read_compressed_packet_from_stream_and_fill_read_buffer:
        func_mysqlnd_pfc__read_compressed_packet_from_stream_and_fill_read_buffer,
    pub free_contents: func_mysqlnd_pfc__free_contents,
}
pub type func_mysqlnd_pfc__free_contents = Option<unsafe extern "C" fn(*mut MYSQLND_PFC) -> ()>;
pub type MYSQLND_PFC = st_mysqlnd_protocol_frame_codec;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_protocol_frame_codec {
    pub cmd_buffer: MYSQLND_CMD_BUFFER,
    pub data: *mut st_mysqlnd_protocol_frame_codec_data,
    pub persistent: bool,
}
pub type func_mysqlnd_pfc__read_compressed_packet_from_stream_and_fill_read_buffer = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PFC,
        *mut MYSQLND_VIO,
        size_t,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> enum_func_status,
>;
pub type MYSQLND_STATS = st_mysqlnd_stats;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_stats {
    pub count: size_t,
    pub values: [uint64_t; 0],
}
pub type MYSQLND_VIO = st_mysqlnd_vio;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_vio {
    pub data: *mut st_mysqlnd_vio_data,
    pub persistent: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_vio_data {
    pub stream: *mut php_stream,
    pub ssl: bool,
    pub options: MYSQLND_VIO_OPTIONS,
    pub unused_pad1: zend_uchar,
    pub persistent: bool,
    pub m: st_mysqlnd_vio_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_vio_methods {
    pub init: func_mysqlnd_vio__init,
    pub dtor: func_mysqlnd_vio__dtor,
    pub connect: func_mysqlnd_vio__connect,
    pub close_stream: func_mysqlnd_vio__close_stream,
    pub open_pipe: func_mysqlnd_vio__open_stream,
    pub open_tcp_or_unix: func_mysqlnd_vio__open_stream,
    pub get_stream: func_mysqlnd_vio__get_stream,
    pub set_stream: func_mysqlnd_vio__set_stream,
    pub has_valid_stream: func_mysqlnd_vio__has_valid_stream,
    pub get_open_stream: func_mysqlnd_vio__get_open_stream,
    pub set_client_option: func_mysqlnd_vio__set_client_option,
    pub post_connect_set_opt: func_mysqlnd_vio__post_connect_set_opt,
    pub enable_ssl: func_mysqlnd_vio__enable_ssl,
    pub disable_ssl: func_mysqlnd_vio__disable_ssl,
    pub network_read: func_mysqlnd_vio__network_read,
    pub network_write: func_mysqlnd_vio__network_write,
    pub consume_uneaten_data: func_mysqlnd_vio__consume_uneaten_data,
    pub free_contents: func_mysqlnd_vio__free_contents,
}
pub type func_mysqlnd_vio__free_contents = Option<unsafe extern "C" fn(*mut MYSQLND_VIO) -> ()>;
pub type func_mysqlnd_vio__consume_uneaten_data =
    Option<unsafe extern "C" fn(*mut MYSQLND_VIO, php_mysqlnd_server_command) -> size_t>;
pub type func_mysqlnd_vio__network_write = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_VIO,
        *const zend_uchar,
        size_t,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> ssize_t,
>;
pub type func_mysqlnd_vio__network_read = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_VIO,
        *mut zend_uchar,
        size_t,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_vio__disable_ssl =
    Option<unsafe extern "C" fn(*mut MYSQLND_VIO) -> enum_func_status>;
pub type func_mysqlnd_vio__enable_ssl =
    Option<unsafe extern "C" fn(*mut MYSQLND_VIO) -> enum_func_status>;
pub type func_mysqlnd_vio__post_connect_set_opt = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_VIO,
        MYSQLND_CSTRING,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> (),
>;
pub type func_mysqlnd_vio__set_client_option = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_VIO,
        enum_mysqlnd_client_option,
        *const ::core::ffi::c_char,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_vio__get_open_stream = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_VIO,
        MYSQLND_CSTRING,
        *mut MYSQLND_ERROR_INFO,
    ) -> func_mysqlnd_vio__open_stream,
>;
pub type func_mysqlnd_vio__open_stream = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_VIO,
        MYSQLND_CSTRING,
        bool,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> *mut php_stream,
>;
pub type func_mysqlnd_vio__has_valid_stream =
    Option<unsafe extern "C" fn(*const MYSQLND_VIO) -> bool>;
pub type func_mysqlnd_vio__set_stream =
    Option<unsafe extern "C" fn(*mut MYSQLND_VIO, *mut php_stream) -> enum_func_status>;
pub type func_mysqlnd_vio__get_stream =
    Option<unsafe extern "C" fn(*const MYSQLND_VIO) -> *mut php_stream>;
pub type func_mysqlnd_vio__close_stream = Option<
    unsafe extern "C" fn(*mut MYSQLND_VIO, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> (),
>;
pub type func_mysqlnd_vio__connect = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_VIO,
        MYSQLND_CSTRING,
        bool,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_vio__dtor = Option<
    unsafe extern "C" fn(*mut MYSQLND_VIO, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> (),
>;
pub type func_mysqlnd_vio__init = Option<
    unsafe extern "C" fn(*mut MYSQLND_VIO, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> (),
>;
pub type func_mysqlnd_pfc__receive = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PFC,
        *mut MYSQLND_VIO,
        *mut zend_uchar,
        size_t,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_pfc__send = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PFC,
        *mut MYSQLND_VIO,
        *mut zend_uchar,
        size_t,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> size_t,
>;
pub type func_mysqlnd_pfc__encode = Option<
    unsafe extern "C" fn(
        *mut zend_uchar,
        *mut size_t,
        *const zend_uchar,
        size_t,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_pfc__decode = Option<
    unsafe extern "C" fn(*mut zend_uchar, size_t, *const zend_uchar, size_t) -> enum_func_status,
>;
pub type func_mysqlnd_pfc__set_client_option = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PFC,
        enum_mysqlnd_client_option,
        *const ::core::ffi::c_char,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_pfc__reset = Option<
    unsafe extern "C" fn(*mut MYSQLND_PFC, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> (),
>;
pub type func_mysqlnd_pfc__dtor = Option<
    unsafe extern "C" fn(*mut MYSQLND_PFC, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> (),
>;
pub type func_mysqlnd_pfc__init = Option<
    unsafe extern "C" fn(*mut MYSQLND_PFC, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> (),
>;
pub type MYSQLND_READ_BUFFER = st_mysqlnd_read_buffer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_read_buffer {
    pub data: *mut zend_uchar,
    pub offset: size_t,
    pub size: size_t,
    pub len: size_t,
    pub is_empty: Option<unsafe extern "C" fn(*const st_mysqlnd_read_buffer) -> bool>,
    pub read:
        Option<unsafe extern "C" fn(*mut st_mysqlnd_read_buffer, size_t, *mut zend_uchar) -> ()>,
    pub bytes_left: Option<unsafe extern "C" fn(*const st_mysqlnd_read_buffer) -> size_t>,
    pub free_buffer: Option<unsafe extern "C" fn(*mut *mut st_mysqlnd_read_buffer) -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_plugin_header {
    pub plugin_api_version: ::core::ffi::c_uint,
    pub plugin_name: *const ::core::ffi::c_char,
    pub plugin_version: zend_ulong,
    pub plugin_string_version: *const ::core::ffi::c_char,
    pub plugin_license: *const ::core::ffi::c_char,
    pub plugin_author: *const ::core::ffi::c_char,
    pub plugin_stats: C2RustUnnamed_17,
    pub m: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub plugin_shutdown: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> enum_func_status>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub values: *mut MYSQLND_STATS,
    pub names: *const MYSQLND_STRING,
}
pub type func_mysqlnd_conn_data__connect_handshake = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *const MYSQLND_CSTRING,
        *const MYSQLND_CSTRING,
        *const MYSQLND_CSTRING,
        *const MYSQLND_CSTRING,
        ::core::ffi::c_uint,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__get_updated_connect_flags = Option<
    unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, ::core::ffi::c_uint) -> ::core::ffi::c_uint,
>;
pub type func_mysqlnd_conn_data__execute_init_commands =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__tx_savepoint_release = Option<
    unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *const ::core::ffi::c_char) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__tx_savepoint = Option<
    unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *const ::core::ffi::c_char) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__tx_cor_options_to_string = Option<
    unsafe extern "C" fn(*const MYSQLND_CONN_DATA, *mut smart_str, ::core::ffi::c_uint) -> (),
>;
pub type func_mysqlnd_conn_data__tx_commit_or_rollback = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        bool,
        ::core::ffi::c_uint,
        *const ::core::ffi::c_char,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__tx_begin = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        ::core::ffi::c_uint,
        *const ::core::ffi::c_char,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__tx_rollback =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__tx_commit =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__set_autocommit =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, ::core::ffi::c_uint) -> enum_func_status>;
pub type func_mysqlnd_conn_data__result_init =
    Option<unsafe extern "C" fn(::core::ffi::c_uint) -> *mut MYSQLND_RES>;
pub type MYSQLND_RES = st_mysqlnd_res;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_res {
    pub conn: *mut MYSQLND_CONN_DATA,
    pub type_0: enum_mysqlnd_res_type,
    pub field_count: ::core::ffi::c_uint,
    pub row_data: *mut zval,
    pub free_row_data: bool,
    pub meta: *mut MYSQLND_RES_METADATA,
    pub stored_data: *mut MYSQLND_RES_BUFFERED,
    pub unbuf: *mut MYSQLND_RES_UNBUFFERED,
    pub memory_pool: *mut MYSQLND_MEMORY_POOL,
    pub m: st_mysqlnd_res_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_res_methods {
    pub fetch_row: mysqlnd_fetch_row_func,
    pub use_result: func_mysqlnd_res__use_result,
    pub store_result: func_mysqlnd_res__store_result,
    pub fetch_into: func_mysqlnd_res__fetch_into,
    pub fetch_row_c: func_mysqlnd_res__fetch_row_c,
    pub num_rows: func_mysqlnd_res__num_rows,
    pub num_fields: func_mysqlnd_res__num_fields,
    pub skip_result: func_mysqlnd_res__skip_result,
    pub seek_data: func_mysqlnd_res__seek_data,
    pub seek_field: func_mysqlnd_res__seek_field,
    pub field_tell: func_mysqlnd_res__field_tell,
    pub fetch_field: func_mysqlnd_res__fetch_field,
    pub fetch_field_direct: func_mysqlnd_res__fetch_field_direct,
    pub fetch_fields: func_mysqlnd_res__fetch_fields,
    pub read_result_metadata: func_mysqlnd_res__read_result_metadata,
    pub fetch_lengths: func_mysqlnd_res__fetch_lengths,
    pub store_result_fetch_data: func_mysqlnd_res__store_result_fetch_data,
    pub free_result_buffers: func_mysqlnd_res__free_result_buffers,
    pub free_result: func_mysqlnd_res__free_result,
    pub free_result_contents: func_mysqlnd_res__free_result_contents,
    pub result_meta_init: func_mysqlnd_res__result_meta_init,
    pub unused1: *mut ::core::ffi::c_void,
    pub unused2: *mut ::core::ffi::c_void,
    pub unused3: *mut ::core::ffi::c_void,
    pub unused4: *mut ::core::ffi::c_void,
    pub unused5: *mut ::core::ffi::c_void,
}
pub type func_mysqlnd_res__result_meta_init = Option<
    unsafe extern "C" fn(*mut MYSQLND_RES, ::core::ffi::c_uint) -> *mut MYSQLND_RES_METADATA,
>;
pub type MYSQLND_RES_METADATA = st_mysqlnd_result_metadata;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_result_metadata {
    pub fields: *mut MYSQLND_FIELD,
    pub m: *mut st_mysqlnd_res_meta_methods,
    pub current_field: ::core::ffi::c_uint,
    pub field_count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_res_meta_methods {
    pub fetch_field: func_mysqlnd_res_meta__fetch_field,
    pub fetch_field_direct: func_mysqlnd_res_meta__fetch_field_direct,
    pub fetch_fields: func_mysqlnd_res_meta__fetch_fields,
    pub field_tell: func_mysqlnd_res_meta__field_tell,
    pub field_seek: func_mysqlnd_res_meta__field_seek,
    pub read_metadata: func_mysqlnd_res_meta__read_metadata,
    pub clone_metadata: func_mysqlnd_res_meta__clone_metadata,
    pub free_metadata: func_mysqlnd_res_meta__free_metadata,
}
pub type func_mysqlnd_res_meta__free_metadata =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES_METADATA) -> ()>;
pub type func_mysqlnd_res_meta__clone_metadata = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_RES,
        *const MYSQLND_RES_METADATA,
    ) -> *mut MYSQLND_RES_METADATA,
>;
pub type func_mysqlnd_res_meta__read_metadata = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_RES_METADATA,
        *mut MYSQLND_CONN_DATA,
        *mut MYSQLND_RES,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_res_meta__field_seek = Option<
    unsafe extern "C" fn(*mut MYSQLND_RES_METADATA, MYSQLND_FIELD_OFFSET) -> MYSQLND_FIELD_OFFSET,
>;
pub type MYSQLND_FIELD_OFFSET = ::core::ffi::c_uint;
pub type func_mysqlnd_res_meta__field_tell =
    Option<unsafe extern "C" fn(*const MYSQLND_RES_METADATA) -> MYSQLND_FIELD_OFFSET>;
pub type func_mysqlnd_res_meta__fetch_fields =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES_METADATA) -> *const MYSQLND_FIELD>;
pub type func_mysqlnd_res_meta__fetch_field_direct = Option<
    unsafe extern "C" fn(*const MYSQLND_RES_METADATA, MYSQLND_FIELD_OFFSET) -> *const MYSQLND_FIELD,
>;
pub type func_mysqlnd_res_meta__fetch_field =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES_METADATA) -> *const MYSQLND_FIELD>;
pub type func_mysqlnd_res__free_result_contents =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES) -> ()>;
pub type func_mysqlnd_res__free_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES, bool) -> enum_func_status>;
pub type func_mysqlnd_res__free_result_buffers =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES) -> ()>;
pub type func_mysqlnd_res__store_result_fetch_data = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *mut MYSQLND_RES,
        *mut MYSQLND_RES_METADATA,
        *mut *mut MYSQLND_ROW_BUFFER,
        bool,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_res__fetch_lengths =
    Option<unsafe extern "C" fn(*const MYSQLND_RES) -> *const size_t>;
pub type func_mysqlnd_res__read_result_metadata =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES, *mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_res__fetch_fields =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES) -> *const MYSQLND_FIELD>;
pub type func_mysqlnd_res__fetch_field_direct =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES, MYSQLND_FIELD_OFFSET) -> *const MYSQLND_FIELD>;
pub type func_mysqlnd_res__fetch_field =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES) -> *const MYSQLND_FIELD>;
pub type func_mysqlnd_res__field_tell =
    Option<unsafe extern "C" fn(*const MYSQLND_RES) -> MYSQLND_FIELD_OFFSET>;
pub type func_mysqlnd_res__seek_field =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES, MYSQLND_FIELD_OFFSET) -> MYSQLND_FIELD_OFFSET>;
pub type func_mysqlnd_res__seek_data =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES, uint64_t) -> enum_func_status>;
pub type func_mysqlnd_res__skip_result = Option<unsafe extern "C" fn(*mut MYSQLND_RES) -> ()>;
pub type func_mysqlnd_res__num_fields =
    Option<unsafe extern "C" fn(*const MYSQLND_RES) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_res__num_rows = Option<unsafe extern "C" fn(*const MYSQLND_RES) -> uint64_t>;
pub type func_mysqlnd_res__fetch_row_c =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES) -> MYSQLND_ROW_C>;
pub type MYSQLND_ROW_C = *mut *mut ::core::ffi::c_char;
pub type func_mysqlnd_res__fetch_into =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES, ::core::ffi::c_uint, *mut zval) -> ()>;
pub type func_mysqlnd_res__store_result = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_RES,
        *mut MYSQLND_CONN_DATA,
        *mut MYSQLND_STMT_DATA,
    ) -> *mut MYSQLND_RES,
>;
pub type MYSQLND_STMT_DATA = st_mysqlnd_stmt_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_stmt_data {
    pub conn: *mut MYSQLND_CONN_DATA,
    pub stmt_id: zend_ulong,
    pub flags: zend_ulong,
    pub state: enum_mysqlnd_stmt_state,
    pub result: *mut MYSQLND_RES,
    pub field_count: ::core::ffi::c_uint,
    pub param_count: ::core::ffi::c_uint,
    pub send_types_to_server: ::core::ffi::c_uchar,
    pub param_bind: *mut MYSQLND_PARAM_BIND,
    pub result_bind: *mut MYSQLND_RESULT_BIND,
    pub upsert_status: *mut MYSQLND_UPSERT_STATUS,
    pub upsert_status_impl: MYSQLND_UPSERT_STATUS,
    pub error_info: *mut MYSQLND_ERROR_INFO,
    pub error_info_impl: MYSQLND_ERROR_INFO,
    pub update_max_length: bool,
    pub cursor_exists: bool,
    pub default_rset_handler: mysqlnd_stmt_use_or_store_func,
    pub execute_read_cb: zval,
    pub execute_err_cb: zval,
    pub in_execute_read_cb: bool,
    pub in_execute_err_cb: bool,
    pub execute_cmd_buffer: MYSQLND_CMD_BUFFER,
    pub execute_count: ::core::ffi::c_uint,
}
pub type mysqlnd_stmt_use_or_store_func =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RES>;
pub type MYSQLND_STMT = st_mysqlnd_stmt;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_stmt {
    pub data: *mut MYSQLND_STMT_DATA,
    pub m: *mut st_mysqlnd_stmt_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_stmt_methods {
    pub prepare: func_mysqlnd_stmt__prepare,
    pub send_execute: func_mysqlnd_stmt__send_execute,
    pub execute: func_mysqlnd_stmt__execute,
    pub use_result: func_mysqlnd_stmt__use_result,
    pub store_result: func_mysqlnd_stmt__store_result,
    pub get_result: func_mysqlnd_stmt__get_result,
    pub more_results: func_mysqlnd_stmt__more_results,
    pub next_result: func_mysqlnd_stmt__next_result,
    pub free_result: func_mysqlnd_stmt__free_result,
    pub seek_data: func_mysqlnd_stmt__seek_data,
    pub reset: func_mysqlnd_stmt__reset,
    pub close_on_server: func_mysqlnd_stmt__close_on_server,
    pub dtor: func_mysqlnd_stmt__dtor,
    pub fetch: func_mysqlnd_stmt__fetch,
    pub bind_parameters: func_mysqlnd_stmt__bind_parameters,
    pub bind_one_parameter: func_mysqlnd_stmt__bind_one_parameter,
    pub refresh_bind_param: func_mysqlnd_stmt__refresh_bind_param,
    pub bind_result: func_mysqlnd_stmt__bind_result,
    pub bind_one_result: func_mysqlnd_stmt__bind_one_result,
    pub send_long_data: func_mysqlnd_stmt__send_long_data,
    pub get_result_metadata: func_mysqlnd_stmt__get_result_metadata,
    pub get_last_insert_id: func_mysqlnd_stmt__get_last_insert_id,
    pub get_affected_rows: func_mysqlnd_stmt__get_affected_rows,
    pub get_num_rows: func_mysqlnd_stmt__get_num_rows,
    pub get_param_count: func_mysqlnd_stmt__get_param_count,
    pub get_field_count: func_mysqlnd_stmt__get_field_count,
    pub get_warning_count: func_mysqlnd_stmt__get_warning_count,
    pub get_error_no: func_mysqlnd_stmt__get_error_no,
    pub get_error_str: func_mysqlnd_stmt__get_error_str,
    pub get_sqlstate: func_mysqlnd_stmt__get_sqlstate,
    pub get_attribute: func_mysqlnd_stmt__get_attribute,
    pub set_attribute: func_mysqlnd_stmt__set_attribute,
    pub alloc_parameter_bind: func_mysqlnd_stmt__alloc_param_bind,
    pub alloc_result_bind: func_mysqlnd_stmt__alloc_result_bind,
    pub free_parameter_bind: func_mysqlnd_stmt__free_parameter_bind,
    pub free_result_bind: func_mysqlnd_stmt__free_result_bind,
    pub get_server_status: func_mysqlnd_stmt__server_status,
    pub generate_execute_request: func_mysqlnd_stmt__generate_execute_request,
    pub parse_execute_response: func_mysqlnd_stmt__parse_execute_response,
    pub free_stmt_content: func_mysqlnd_stmt__free_stmt_content,
    pub flush: func_mysqlnd_stmt__flush,
    pub free_stmt_result: func_mysqlnd_stmt__free_stmt_result,
}
pub type func_mysqlnd_stmt__free_stmt_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> ()>;
pub type func_mysqlnd_stmt__flush =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status>;
pub type func_mysqlnd_stmt__free_stmt_content =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> ()>;
pub type func_mysqlnd_stmt__parse_execute_response = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_STMT,
        enum_mysqlnd_parse_exec_response_type,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_stmt__generate_execute_request = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_STMT,
        *mut *mut zend_uchar,
        *mut size_t,
        *mut bool,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_stmt__server_status =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_stmt__free_result_bind =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, *mut MYSQLND_RESULT_BIND) -> ()>;
pub type MYSQLND_RESULT_BIND = st_mysqlnd_result_bind;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_result_bind {
    pub zv: zval,
    pub bound: bool,
}
pub type func_mysqlnd_stmt__free_parameter_bind =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, *mut MYSQLND_PARAM_BIND) -> ()>;
pub type MYSQLND_PARAM_BIND = st_mysqlnd_param_bind;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_param_bind {
    pub zv: zval,
    pub type_0: zend_uchar,
    pub flags: enum_param_bind_flags,
}
pub type func_mysqlnd_stmt__alloc_result_bind =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RESULT_BIND>;
pub type func_mysqlnd_stmt__alloc_param_bind =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_PARAM_BIND>;
pub type func_mysqlnd_stmt__set_attribute = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_STMT,
        mysqlnd_stmt_attr,
        *const ::core::ffi::c_void,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_stmt__get_attribute = Option<
    unsafe extern "C" fn(
        *const MYSQLND_STMT,
        mysqlnd_stmt_attr,
        *mut ::core::ffi::c_void,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_stmt__get_sqlstate =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_stmt__get_error_str =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_stmt__get_error_no =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_stmt__get_warning_count =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_stmt__get_field_count =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_stmt__get_param_count =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_stmt__get_num_rows =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> uint64_t>;
pub type func_mysqlnd_stmt__get_affected_rows =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> uint64_t>;
pub type func_mysqlnd_stmt__get_last_insert_id =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> uint64_t>;
pub type func_mysqlnd_stmt__get_result_metadata =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RES>;
pub type func_mysqlnd_stmt__send_long_data = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_STMT,
        ::core::ffi::c_uint,
        *const ::core::ffi::c_char,
        zend_ulong,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_stmt__bind_one_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, ::core::ffi::c_uint) -> enum_func_status>;
pub type func_mysqlnd_stmt__bind_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, *mut MYSQLND_RESULT_BIND) -> enum_func_status>;
pub type func_mysqlnd_stmt__refresh_bind_param =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status>;
pub type func_mysqlnd_stmt__bind_one_parameter = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_STMT,
        ::core::ffi::c_uint,
        *mut zval,
        zend_uchar,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_stmt__bind_parameters =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, *mut MYSQLND_PARAM_BIND) -> enum_func_status>;
pub type func_mysqlnd_stmt__fetch =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, *mut bool) -> enum_func_status>;
pub type func_mysqlnd_stmt__dtor =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, bool) -> enum_func_status>;
pub type func_mysqlnd_stmt__close_on_server =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, bool) -> enum_func_status>;
pub type func_mysqlnd_stmt__reset =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status>;
pub type func_mysqlnd_stmt__seek_data =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT, uint64_t) -> enum_func_status>;
pub type func_mysqlnd_stmt__free_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status>;
pub type func_mysqlnd_stmt__next_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status>;
pub type func_mysqlnd_stmt__more_results =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> bool>;
pub type func_mysqlnd_stmt__get_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RES>;
pub type func_mysqlnd_stmt__store_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RES>;
pub type func_mysqlnd_stmt__use_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RES>;
pub type func_mysqlnd_stmt__execute =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status>;
pub type func_mysqlnd_stmt__send_execute = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_STMT,
        enum_mysqlnd_send_execute_type,
        *mut zval,
        *mut zval,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_stmt__prepare = Option<
    unsafe extern "C" fn(*mut MYSQLND_STMT, *const ::core::ffi::c_char, size_t) -> enum_func_status,
>;
pub type func_mysqlnd_res__use_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES, *mut MYSQLND_STMT_DATA) -> *mut MYSQLND_RES>;
pub type mysqlnd_fetch_row_func = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_RES,
        *mut *mut zval,
        ::core::ffi::c_uint,
        *mut bool,
    ) -> enum_func_status,
>;
pub type MYSQLND_RES_UNBUFFERED = st_mysqlnd_unbuffered_result;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_unbuffered_result {
    pub m: st_mysqlnd_result_unbuffered_methods,
    pub row_count: uint64_t,
    pub last_row_buffer: MYSQLND_ROW_BUFFER,
    pub lengths: *mut size_t,
    pub result_set_memory_pool: *mut MYSQLND_MEMORY_POOL,
    pub row_packet: *mut st_mysqlnd_packet_row,
    pub field_count: ::core::ffi::c_uint,
    pub eof_reached: bool,
    pub stmt: *mut MYSQLND_STMT_DATA,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_result_unbuffered_methods {
    pub fetch_row: mysqlnd_fetch_row_func,
    pub row_decoder: func_mysqlnd_res__row_decoder,
    pub num_rows: func_mysqlnd_result_unbuffered__num_rows,
    pub fetch_lengths: func_mysqlnd_result_unbuffered__fetch_lengths,
    pub free_result: func_mysqlnd_result_unbuffered__free_result,
}
pub type func_mysqlnd_result_unbuffered__free_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES_UNBUFFERED, *mut MYSQLND_STATS) -> ()>;
pub type func_mysqlnd_result_unbuffered__fetch_lengths =
    Option<unsafe extern "C" fn(*const MYSQLND_RES_UNBUFFERED) -> *const size_t>;
pub type func_mysqlnd_result_unbuffered__num_rows =
    Option<unsafe extern "C" fn(*const MYSQLND_RES_UNBUFFERED) -> uint64_t>;
pub type func_mysqlnd_res__row_decoder = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_ROW_BUFFER,
        *mut zval,
        ::core::ffi::c_uint,
        *const MYSQLND_FIELD,
        bool,
        *mut MYSQLND_STATS,
    ) -> enum_func_status,
>;
pub type MYSQLND_RES_BUFFERED = st_mysqlnd_buffered_result;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_buffered_result {
    pub m: st_mysqlnd_result_buffered_methods,
    pub row_buffers: *mut MYSQLND_ROW_BUFFER,
    pub row_count: uint64_t,
    pub lengths: *mut size_t,
    pub result_set_memory_pool: *mut MYSQLND_MEMORY_POOL,
    pub references: ::core::ffi::c_uint,
    pub error_info: MYSQLND_ERROR_INFO,
    pub field_count: ::core::ffi::c_uint,
    pub stmt: *mut MYSQLND_STMT_DATA,
    pub current_row: uint64_t,
    pub unused1: *mut ::core::ffi::c_void,
    pub unused2: *mut ::core::ffi::c_void,
    pub unused3: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_result_buffered_methods {
    pub fetch_row: mysqlnd_fetch_row_func,
    pub row_decoder: func_mysqlnd_res__row_decoder,
    pub num_rows: func_mysqlnd_result_buffered__num_rows,
    pub fetch_lengths: func_mysqlnd_result_buffered__fetch_lengths,
    pub data_seek: func_mysqlnd_result_buffered__data_seek,
    pub free_result: func_mysqlnd_result_buffered__free_result,
}
pub type func_mysqlnd_result_buffered__free_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES_BUFFERED) -> ()>;
pub type func_mysqlnd_result_buffered__data_seek =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES_BUFFERED, uint64_t) -> enum_func_status>;
pub type func_mysqlnd_result_buffered__fetch_lengths =
    Option<unsafe extern "C" fn(*const MYSQLND_RES_BUFFERED) -> *const size_t>;
pub type func_mysqlnd_result_buffered__num_rows =
    Option<unsafe extern "C" fn(*const MYSQLND_RES_BUFFERED) -> uint64_t>;
pub type func_mysqlnd_conn_data__ssl_set = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__send_close =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__end_psession =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> ()>;
pub type func_mysqlnd_conn_data__restart_psession =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> ()>;
pub type func_mysqlnd_conn_data__free_reference =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__get_reference =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> *mut MYSQLND_CONN_DATA>;
pub type func_mysqlnd_conn_data__query_read_result_set_header =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *mut MYSQLND_STMT) -> enum_func_status>;
pub type func_mysqlnd_conn_data__dtor = Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> ()>;
pub type func_mysqlnd_conn_data__free_options =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> ()>;
pub type func_mysqlnd_conn_data__free_contents =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> ()>;
pub type func_mysqlnd_conn_data__set_client_option = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        enum_mysqlnd_client_option,
        *const ::core::ffi::c_char,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__set_server_option = Option<
    unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, enum_mysqlnd_server_option) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__get_server_status =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_conn_data__get_field_count =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_conn_data__get_warning_count =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_conn_data__get_affected_rows =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> uint64_t>;
pub type func_mysqlnd_conn_data__get_last_insert_id =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> uint64_t>;
pub type func_mysqlnd_conn_data__list_method = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
    ) -> *mut MYSQLND_RES,
>;
pub type func_mysqlnd_conn_data__charset_name =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_conn_data__get_last_message =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_conn_data__get_protocol_information =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_conn_data__get_host_information =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_conn_data__get_server_statistics =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *mut *mut zend_string) -> enum_func_status>;
pub type func_mysqlnd_conn_data__get_server_information =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_conn_data__get_server_version =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> zend_ulong>;
pub type func_mysqlnd_conn_data__get_statistics =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA, *mut zval) -> ()>;
pub type func_mysqlnd_conn_data__get_thread_id =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> uint64_t>;
pub type func_mysqlnd_conn_data__get_sqlstate =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_conn_data__get_error_str =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_conn_data__get_error_no =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_conn_data__change_user = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        bool,
        size_t,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__server_dump_debug_information =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__select_db = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *const ::core::ffi::c_char,
        size_t,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__kill_connection =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, ::core::ffi::c_uint) -> enum_func_status>;
pub type func_mysqlnd_conn_data__ping =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__refresh_server =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, uint8_t) -> enum_func_status>;
pub type func_mysqlnd_conn_data__stmt_init =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> *mut MYSQLND_STMT>;
pub type func_mysqlnd_conn_data__more_results =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> bool>;
pub type func_mysqlnd_conn_data__next_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__store_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> *mut MYSQLND_RES>;
pub type func_mysqlnd_conn_data__use_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> *mut MYSQLND_RES>;
pub type func_mysqlnd_conn_data__reap_query =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__send_query = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *const ::core::ffi::c_char,
        size_t,
        *mut zval,
        *mut zval,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__query = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *const ::core::ffi::c_char,
        size_t,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__set_charset = Option<
    unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *const ::core::ffi::c_char) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__escape_string = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *mut ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        size_t,
    ) -> zend_ulong,
>;
pub type func_mysqlnd_conn_data__connect = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        ::core::ffi::c_uint,
        MYSQLND_CSTRING,
        ::core::ffi::c_uint,
    ) -> enum_func_status,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_command_methods {
    pub set_option: func_mysqlnd_execute_com_set_option,
    pub debug: func_mysqlnd_execute_com_debug,
    pub init_db: func_mysqlnd_execute_com_init_db,
    pub ping: func_mysqlnd_execute_com_ping,
    pub statistics: func_mysqlnd_execute_com_statistics,
    pub process_kill: func_mysqlnd_execute_com_process_kill,
    pub refresh: func_mysqlnd_execute_com_refresh,
    pub quit: func_mysqlnd_execute_com_quit,
    pub query: func_mysqlnd_execute_com_query,
    pub change_user: func_mysqlnd_execute_com_change_user,
    pub reap_result: func_mysqlnd_execute_com_reap_result,
    pub stmt_prepare: func_mysqlnd_execute_com_stmt_prepare,
    pub stmt_execute: func_mysqlnd_execute_com_stmt_execute,
    pub stmt_fetch: func_mysqlnd_execute_com_stmt_fetch,
    pub stmt_reset: func_mysqlnd_execute_com_stmt_reset,
    pub stmt_send_long_data: func_mysqlnd_execute_com_stmt_send_long_data,
    pub stmt_close: func_mysqlnd_execute_com_stmt_close,
    pub enable_ssl: func_mysqlnd_execute_com_enable_ssl,
    pub handshake: func_mysqlnd_execute_com_handshake,
}
pub type func_mysqlnd_execute_com_handshake = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        size_t,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_execute_com_enable_ssl = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        size_t,
        size_t,
        ::core::ffi::c_uint,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_execute_com_stmt_close =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, zend_ulong) -> enum_func_status>;
pub type func_mysqlnd_execute_com_stmt_send_long_data =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, MYSQLND_CSTRING) -> enum_func_status>;
pub type func_mysqlnd_execute_com_stmt_reset =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, zend_ulong) -> enum_func_status>;
pub type func_mysqlnd_execute_com_stmt_fetch =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, MYSQLND_CSTRING) -> enum_func_status>;
pub type func_mysqlnd_execute_com_stmt_execute =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, MYSQLND_CSTRING) -> enum_func_status>;
pub type func_mysqlnd_execute_com_stmt_prepare =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, MYSQLND_CSTRING) -> enum_func_status>;
pub type func_mysqlnd_execute_com_reap_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_execute_com_change_user =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, MYSQLND_CSTRING, bool) -> enum_func_status>;
pub type func_mysqlnd_execute_com_query =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, MYSQLND_CSTRING) -> enum_func_status>;
pub type func_mysqlnd_execute_com_quit =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_execute_com_refresh =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, uint8_t) -> enum_func_status>;
pub type func_mysqlnd_execute_com_process_kill = Option<
    unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, ::core::ffi::c_uint, bool) -> enum_func_status,
>;
pub type func_mysqlnd_execute_com_statistics =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *mut *mut zend_string) -> enum_func_status>;
pub type func_mysqlnd_execute_com_ping =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_execute_com_init_db =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, MYSQLND_CSTRING) -> enum_func_status>;
pub type func_mysqlnd_execute_com_debug =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_execute_com_set_option = Option<
    unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, enum_mysqlnd_server_option) -> enum_func_status,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_object_factory_methods {
    pub get_connection: func_mysqlnd_object_factory__get_connection,
    pub clone_connection_object: func_mysqlnd_object_factory__clone_connection_object,
    pub get_prepared_statement: func_mysqlnd_object_factory__get_prepared_statement,
    pub get_protocol_frame_codec: func_mysqlnd_object_factory__get_pfc,
    pub get_vio: func_mysqlnd_object_factory__get_vio,
    pub get_protocol_payload_decoder_factory:
        func_mysqlnd_object_factory__get_protocol_payload_decoder_factory,
}
pub type func_mysqlnd_object_factory__get_protocol_payload_decoder_factory = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        bool,
    ) -> *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
>;
pub type MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY = st_mysqlnd_protocol_payload_decoder_factory;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_protocol_payload_decoder_factory {
    pub conn: *mut MYSQLND_CONN_DATA,
    pub persistent: bool,
    pub m: st_mysqlnd_protocol_payload_decoder_factory_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_protocol_payload_decoder_factory_methods {
    pub init_greet_packet: func_mysqlnd_protocol_payload_decoder_factory__init_greet_packet,
    pub init_auth_packet: func_mysqlnd_protocol_payload_decoder_factory__init_auth_packet,
    pub init_auth_response_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_auth_response_packet,
    pub init_change_auth_response_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_change_auth_response_packet,
    pub init_ok_packet: func_mysqlnd_protocol_payload_decoder_factory__init_ok_packet,
    pub init_command_packet: func_mysqlnd_protocol_payload_decoder_factory__init_command_packet,
    pub init_eof_packet: func_mysqlnd_protocol_payload_decoder_factory__init_eof_packet,
    pub init_rset_header_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_rset_header_packet,
    pub init_result_field_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_result_field_packet,
    pub init_row_packet: func_mysqlnd_protocol_payload_decoder_factory__init_row_packet,
    pub init_stats_packet: func_mysqlnd_protocol_payload_decoder_factory__init_stats_packet,
    pub init_prepare_response_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_prepare_response_packet,
    pub init_change_user_response_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_change_user_response_packet,
    pub init_sha256_pk_request_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_sha256_pk_request_packet,
    pub init_sha256_pk_request_response_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_sha256_pk_request_response_packet,
    pub init_cached_sha2_result_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_cached_sha2_result_packet,
    pub send_command: func_mysqlnd_protocol_payload_decoder_factory__send_command,
    pub send_command_handle_response:
        func_mysqlnd_protocol_payload_decoder_factory__send_command_handle_response,
    pub send_command_handle_OK:
        func_mysqlnd_protocol_payload_decoder_factory__send_command_handle_OK,
    pub send_command_handle_EOF:
        func_mysqlnd_protocol_payload_decoder_factory__send_command_handle_EOF,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__send_command_handle_EOF = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
        *mut MYSQLND_ERROR_INFO,
        *mut MYSQLND_UPSERT_STATUS,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_protocol_payload_decoder_factory__send_command_handle_OK = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
        *mut MYSQLND_ERROR_INFO,
        *mut MYSQLND_UPSERT_STATUS,
        bool,
        *mut MYSQLND_STRING,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_protocol_payload_decoder_factory__send_command_handle_response = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
        mysqlnd_packet_type,
        bool,
        php_mysqlnd_server_command,
        bool,
        *mut MYSQLND_ERROR_INFO,
        *mut MYSQLND_UPSERT_STATUS,
        *mut MYSQLND_STRING,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_protocol_payload_decoder_factory__send_command = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
        php_mysqlnd_server_command,
        *const zend_uchar,
        size_t,
        bool,
        *mut MYSQLND_CONNECTION_STATE,
        *mut MYSQLND_ERROR_INFO,
        *mut MYSQLND_UPSERT_STATUS,
        *mut MYSQLND_STATS,
        func_mysqlnd_conn_data__send_close,
        *mut ::core::ffi::c_void,
    ) -> enum_func_status,
>;
pub type MYSQLND_CONNECTION_STATE = st_mysqlnd_connection_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_connection_state {
    pub state: mysqlnd_connection_state,
    pub m: *mut st_mysqlnd_connection_state_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_connection_state_methods {
    pub get: func_mysqlnd_connection_state__get,
    pub set: func_mysqlnd_connection_state__set,
}
pub type func_mysqlnd_connection_state__set =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONNECTION_STATE, mysqlnd_connection_state) -> ()>;
pub type func_mysqlnd_connection_state__get =
    Option<unsafe extern "C" fn(*const MYSQLND_CONNECTION_STATE) -> mysqlnd_connection_state>;
pub type func_mysqlnd_protocol_payload_decoder_factory__init_cached_sha2_result_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_cached_sha2_result) -> ()>;
pub type func_mysqlnd_protocol_payload_decoder_factory__init_sha256_pk_request_response_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_sha256_pk_request_response) -> ()>;
pub type func_mysqlnd_protocol_payload_decoder_factory__init_sha256_pk_request_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_sha256_pk_request) -> ()>;
pub type func_mysqlnd_protocol_payload_decoder_factory__init_change_user_response_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_chg_user_resp) -> ()>;
pub type func_mysqlnd_protocol_payload_decoder_factory__init_prepare_response_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_prepare_response) -> ()>;
pub type func_mysqlnd_protocol_payload_decoder_factory__init_stats_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_stats) -> ()>;
pub type func_mysqlnd_protocol_payload_decoder_factory__init_row_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_row) -> ()>;
pub type func_mysqlnd_protocol_payload_decoder_factory__init_result_field_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_res_field) -> ()>;
pub type func_mysqlnd_protocol_payload_decoder_factory__init_rset_header_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_rset_header) -> ()>;
pub type func_mysqlnd_protocol_payload_decoder_factory__init_eof_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_eof) -> ()>;
pub type func_mysqlnd_protocol_payload_decoder_factory__init_command_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_command) -> ()>;
pub type func_mysqlnd_protocol_payload_decoder_factory__init_ok_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_ok) -> ()>;
pub type func_mysqlnd_protocol_payload_decoder_factory__init_change_auth_response_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_change_auth_response) -> ()>;
pub type func_mysqlnd_protocol_payload_decoder_factory__init_auth_response_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_auth_response) -> ()>;
pub type func_mysqlnd_protocol_payload_decoder_factory__init_auth_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_auth) -> ()>;
pub type func_mysqlnd_protocol_payload_decoder_factory__init_greet_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_greet) -> ()>;
pub type func_mysqlnd_object_factory__get_vio = Option<
    unsafe extern "C" fn(bool, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> *mut MYSQLND_VIO,
>;
pub type func_mysqlnd_object_factory__get_pfc = Option<
    unsafe extern "C" fn(bool, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> *mut MYSQLND_PFC,
>;
pub type func_mysqlnd_object_factory__get_prepared_statement =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> *mut MYSQLND_STMT>;
pub type func_mysqlnd_object_factory__clone_connection_object =
    Option<unsafe extern "C" fn(*mut MYSQLND) -> *mut MYSQLND>;
pub type func_mysqlnd_object_factory__get_connection =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_object_factory_methods, bool) -> *mut MYSQLND>;
pub type mysqli_status = ::core::ffi::c_uint;
pub const MYSQLI_STATUS_VALID: mysqli_status = 2;
pub const MYSQLI_STATUS_INITIALIZED: mysqli_status = 1;
pub const MYSQLI_STATUS_UNKNOWN: mysqli_status = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct VAR_BUFFER {
    pub val: *mut ::core::ffi::c_char,
    pub buflen: zend_ulong,
    pub output_len: zend_ulong,
    pub type_0: zend_ulong,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct BIND_BUFFER {
    pub var_cnt: ::core::ffi::c_uint,
    pub buf: *mut VAR_BUFFER,
    pub vars: *mut zval,
    pub is_null: *mut bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct MY_STMT {
    pub stmt: *mut MYSQLND_STMT,
    pub param: BIND_BUFFER,
    pub result: BIND_BUFFER,
    pub query: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct MY_MYSQL {
    pub mysql: *mut MYSQLND,
    pub hash_key: *mut zend_string,
    pub li_read: zval,
    pub li_stream: *mut php_stream,
    pub multi_query: ::core::ffi::c_uint,
    pub persistent: bool,
    pub async_result_fetch_type: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct MYSQLI_RESOURCE {
    pub ptr: *mut ::core::ffi::c_void,
    pub info: *mut ::core::ffi::c_void,
    pub status: mysqli_status,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _mysqli_object {
    pub ptr: *mut ::core::ffi::c_void,
    pub prop_handler: *mut HashTable,
    pub zo: zend_object,
}
pub type mysqli_object = _mysqli_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mysqli_plist_entry {
    pub free_links: zend_ptr_stack,
}
pub type zend_mysqli_globals = _zend_mysqli_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_mysqli_globals {
    pub num_links: zend_long,
    pub max_links: zend_long,
    pub num_active_persistent: zend_long,
    pub num_inactive_persistent: zend_long,
    pub max_persistent: zend_long,
    pub allow_persistent: bool,
    pub default_port: zend_ulong,
    pub default_host: *mut ::core::ffi::c_char,
    pub default_user: *mut ::core::ffi::c_char,
    pub default_pw: *mut ::core::ffi::c_char,
    pub default_socket: *mut ::core::ffi::c_char,
    pub allow_local_infile: bool,
    pub local_infile_directory: *mut ::core::ffi::c_char,
    pub error_no: zend_long,
    pub error_msg: *mut ::core::ffi::c_char,
    pub report_mode: zend_long,
    pub rollback_on_cached_plink: bool,
}
pub const INT64_MAX: i64 = i64::MAX;
pub const ZEND_LONG_MAX: zend_long = zend_long::MAX;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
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
unsafe extern "C" fn add_property_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    add_property_long_ex(arg, key, strlen(key), n);
}
#[inline(always)]
unsafe extern "C" fn add_property_str(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *mut zend_string,
) {
    add_property_str_ex(arg, key, strlen(key), str);
}
#[inline(always)]
unsafe extern "C" fn add_property_string(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
) {
    add_property_string_ex(arg, key, strlen(key), str);
}
#[inline(always)]
unsafe extern "C" fn add_property_stringl(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    add_property_stringl_ex(arg, key, strlen(key), str, length);
}
#[inline(always)]
unsafe extern "C" fn try_convert_to_string(mut op: *mut zval) -> bool {
    if zval_get_type(op) as ::core::ffi::c_int == IS_STRING {
        return 1 as ::core::ffi::c_int != 0;
    }
    return _try_convert_to_string(op);
}
pub const PTR_STACK_BLOCK_SIZE: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_ptr_stack_push(
    mut stack: *mut zend_ptr_stack,
    mut ptr: *mut ::core::ffi::c_void,
) {
    if (*stack).top + 1 as ::core::ffi::c_int > (*stack).max {
        loop {
            (*stack).max += PTR_STACK_BLOCK_SIZE;
            if !((*stack).top + 1 as ::core::ffi::c_int > (*stack).max) {
                break;
            }
        }
        (*stack).elements = (if php_zend_type_core::value_is_nonzero((*stack).persistent as ::core::ffi::c_int) {
            _safe_realloc(
                (*stack).elements as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t,
                (*stack).max as size_t,
                0 as size_t,
            )
        } else {
            _safe_erealloc(
                (*stack).elements as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t,
                (*stack).max as size_t,
                0 as size_t,
            )
        }) as *mut *mut ::core::ffi::c_void;
        (*stack).top_element = (*stack).elements.offset((*stack).top as isize);
    }
    (*stack).top += 1;
    let fresh2 = (*stack).top_element;
    (*stack).top_element = (*stack).top_element.offset(1);
    *fresh2 = ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_string_forget_hash_val(mut s: *mut zend_string) {
    (*s).h = 0 as zend_ulong;
    (*s).gc.u.type_info &=
        !(((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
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
    (*ret).len = n.wrapping_mul(m).wrapping_add(l);
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_safe_alloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_safe_falloc(n, m, l, persistent, false_0 != 0);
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
unsafe extern "C" fn zend_string_ftruncate(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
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
            }) != 0
                && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
pub const TRANS_COR_NO_OPT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn php_mysqli_fetch_object(mut obj: *mut zend_object) -> *mut mysqli_object {
    return (obj as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
        as *mut mysqli_object;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_affected_rows(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut rc: uint64_t = 0;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    rc = (*(*(*(*mysql).mysql).data).m)
        .get_affected_rows
        .expect("non-null function pointer")((*(*mysql).mysql).data);
    if rc == -(1 as ::core::ffi::c_int) as uint64_t {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = -(1 as ::core::ffi::c_int) as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return;
    }
    if rc < ZEND_LONG_MAX as uint64_t {
        let mut __z_0: *mut zval = return_value;
        (*__z_0).value.lval = rc as zend_long;
        (*__z_0).u1.type_info = IS_LONG as uint32_t;
        return;
    } else {
        let mut __z_1: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_strpprintf(
            0 as size_t,
            b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
            rc,
        );
        (*__z_1).value.str_0 = __s as *mut zend_string;
        (*__z_1).u1.type_info =
            (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_autocommit(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut automode: bool = false;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"Ob\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
        &raw mut automode,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if (*(*(*(*mysql).mysql).data).m)
        .set_autocommit
        .expect("non-null function pointer")(
        (*(*mysql).mysql).data,
        automode as ::core::ffi::c_uint,
    ) as u64
        != 0
    {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
            && (*(*(*(*mysql).mysql).data).m)
                .get_error_no
                .expect("non-null function pointer")((*(*mysql).mysql).data)
                != 0
        {
            php_mysqli_report_error(
                (*(*(*(*mysql).mysql).data).m)
                    .get_sqlstate
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_no
                    .expect("non-null function pointer")((*(*mysql).mysql).data)
                    as ::core::ffi::c_int,
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_str
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn mysqli_stmt_bind_param_do_bind(
    mut stmt: *mut MY_STMT,
    mut num_vars: uint32_t,
    mut args: *mut zval,
    types: *const ::core::ffi::c_char,
    mut arg_num: ::core::ffi::c_uint,
) -> enum_func_status {
    let mut current_block: u64;
    let mut params: *mut MYSQLND_PARAM_BIND = ::core::ptr::null_mut::<MYSQLND_PARAM_BIND>();
    let mut ret: enum_func_status = FAIL;
    if php_zend_type_core::value_is_zero(num_vars) {
        return PASS;
    }
    params = (*(*(*stmt).stmt).m)
        .alloc_parameter_bind
        .expect("non-null function pointer")((*stmt).stmt);
    if php_zend_type_core::ptr_is_present(params.is_null()) {
        let mut i: uint32_t = 0 as uint32_t;
        loop {
            if !(i < num_vars) {
                current_block = 11194104282611034094;
                break;
            }
            let mut type_0: uint8_t = 0;
            match *types.offset(i as isize) as ::core::ffi::c_int {
                100 => {
                    type_0 = MYSQL_TYPE_DOUBLE as ::core::ffi::c_int as uint8_t;
                }
                105 => {
                    type_0 = MYSQL_TYPE_LONGLONG as ::core::ffi::c_int as uint8_t;
                }
                98 => {
                    type_0 = MYSQL_TYPE_LONG_BLOB as ::core::ffi::c_int as uint8_t;
                }
                115 => {
                    type_0 = MYSQL_TYPE_VAR_STRING as ::core::ffi::c_int as uint8_t;
                }
                _ => {
                    zend_argument_value_error(
                        arg_num as uint32_t,
                        b"must only contain the \"b\", \"d\", \"i\", \"s\" type specifiers\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    ret = FAIL;
                    (*(*(*stmt).stmt).m)
                        .free_parameter_bind
                        .expect("non-null function pointer")(
                        (*stmt).stmt, params
                    );
                    current_block = 5802817042658336108;
                    break;
                }
            }
            let mut _z1: *mut zval = &raw mut (*params.offset(i as isize)).zv;
            let mut _z2: *const zval = args.offset(i as isize) as *mut zval;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            (*params.offset(i as isize)).type_0 = type_0 as zend_uchar;
            i = i.wrapping_add(1);
        }
        match current_block {
            5802817042658336108 => {}
            _ => {
                ret = (*(*(*stmt).stmt).m)
                    .bind_parameters
                    .expect("non-null function pointer")((*stmt).stmt, params);
            }
        }
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_bind_param(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut argc: uint32_t = 0;
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut types: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut types_len: size_t = 0;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"Os*\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
        &raw mut types,
        &raw mut types_len,
        &raw mut args,
        &raw mut argc,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero(types_len) {
        zend_argument_must_not_be_empty_error(
            (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
                2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
            } else {
                2 as ::core::ffi::c_int
            }) as uint32_t,
        );
        return;
    }
    if types_len != argc as size_t {
        zend_argument_count_error(
            b"The number of elements in the type definition string must match the number of bind variables\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if types_len
        != (*(*(*stmt).stmt).m)
            .get_param_count
            .expect("non-null function pointer")((*stmt).stmt) as size_t
    {
        zend_argument_count_error(
            b"The number of variables must match the number of parameters in the prepared statement\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = (if mysqli_stmt_bind_param_do_bind(
        stmt,
        argc,
        args,
        types,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
        } else {
            2 as ::core::ffi::c_int
        }) as ::core::ffi::c_uint,
    ) as ::core::ffi::c_uint
        == PASS as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
        && (*(*(*stmt).stmt).m)
            .get_error_no
            .expect("non-null function pointer")((*stmt).stmt)
            != 0
    {
        php_mysqli_report_error(
            (*(*(*stmt).stmt).m)
                .get_sqlstate
                .expect("non-null function pointer")((*stmt).stmt),
            (*(*(*stmt).stmt).m)
                .get_error_no
                .expect("non-null function pointer")((*stmt).stmt)
                as ::core::ffi::c_int,
            (*(*(*stmt).stmt).m)
                .get_error_str
                .expect("non-null function pointer")((*stmt).stmt),
        );
    }
}
unsafe extern "C" fn mysqli_stmt_bind_result_do_bind(
    mut stmt: *mut MY_STMT,
    mut args: *mut zval,
    mut argc: uint32_t,
) -> enum_func_status {
    let mut params: *mut MYSQLND_RESULT_BIND =
        (*(*(*stmt).stmt).m)
            .alloc_result_bind
            .expect("non-null function pointer")((*stmt).stmt);
    if php_zend_type_core::ptr_is_present(params.is_null()) {
        let mut i: uint32_t = 0 as uint32_t;
        while i < argc {
            let mut _z1: *mut zval = &raw mut (*params.offset(i as isize)).zv;
            let mut _z2: *const zval = args.offset(i as isize) as *mut zval;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            i = i.wrapping_add(1);
        }
        return (*(*(*stmt).stmt).m)
            .bind_result
            .expect("non-null function pointer")((*stmt).stmt, params);
    }
    return FAIL;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_bind_result(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut argc: uint32_t = 0;
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O+\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
        &raw mut args,
        &raw mut argc,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if argc
        != (*(*(*stmt).stmt).m)
            .get_field_count
            .expect("non-null function pointer")((*stmt).stmt) as uint32_t
    {
        zend_argument_count_error(
            b"Number of bind variables doesn't match number of fields in prepared statement\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut rc: enum_func_status = mysqli_stmt_bind_result_do_bind(stmt, args, argc);
    (*return_value).u1.type_info =
        (if rc as ::core::ffi::c_uint == PASS as ::core::ffi::c_int as ::core::ffi::c_uint {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_change_user(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut user: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut password: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut dbname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut user_len: size_t = 0;
    let mut password_len: size_t = 0;
    let mut dbname_len: size_t = 0;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"Osss!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
        &raw mut user,
        &raw mut user_len,
        &raw mut password,
        &raw mut password_len,
        &raw mut dbname,
        &raw mut dbname_len,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut rc: enum_func_status = (*(*(*(*mysql).mysql).data).m)
        .change_user
        .expect("non-null function pointer")(
        (*(*mysql).mysql).data,
        user,
        password,
        dbname,
        0 as ::core::ffi::c_int != 0,
        password_len,
    );
    if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
        && (*(*(*(*mysql).mysql).data).m)
            .get_error_no
            .expect("non-null function pointer")((*(*mysql).mysql).data)
            != 0
    {
        php_mysqli_report_error(
            (*(*(*(*mysql).mysql).data).m)
                .get_sqlstate
                .expect("non-null function pointer")((*(*mysql).mysql).data),
            (*(*(*(*mysql).mysql).data).m)
                .get_error_no
                .expect("non-null function pointer")((*(*mysql).mysql).data)
                as ::core::ffi::c_int,
            (*(*(*(*mysql).mysql).data).m)
                .get_error_str
                .expect("non-null function pointer")((*(*mysql).mysql).data),
        );
    }
    (*return_value).u1.type_info =
        (if rc as ::core::ffi::c_uint == PASS as ::core::ffi::c_int as ::core::ffi::c_uint {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_character_set_name(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut _s: *const ::core::ffi::c_char =
        (*(*(*(*mysql).mysql).data).m)
            .charset_name
            .expect("non-null function pointer")((*(*mysql).mysql).data);
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn php_mysqli_close(
    mut mysql: *mut MY_MYSQL,
    mut close_type: ::core::ffi::c_int,
    mut resource_status: ::core::ffi::c_int,
) {
    if resource_status > MYSQLI_STATUS_INITIALIZED as ::core::ffi::c_int {
        mysqli_globals.num_links -= 1;
    }
    if !(*mysql).persistent {
        (*(*(*mysql).mysql).m)
            .close
            .expect("non-null function pointer")(
            (*mysql).mysql,
            close_type as enum_connection_close_type,
        );
    } else {
        let mut le: *mut zend_resource = ::core::ptr::null_mut::<zend_resource>();
        le = zend_hash_find_ptr(
            &raw mut executor_globals.persistent_list,
            (*mysql).hash_key as *mut zend_string,
        ) as *mut zend_resource;
        if php_zend_type_core::ptr_is_present(le.is_null()) {
            if (*le).type_0 == php_le_pmysqli() {
                let mut plist: *mut mysqli_plist_entry = (*le).ptr as *mut mysqli_plist_entry;
                (*(*(*(*mysql).mysql).data).m)
                    .end_psession
                    .expect("non-null function pointer")((*(*mysql).mysql).data);
                if php_zend_type_core::value_is_nonzero(mysqli_globals.rollback_on_cached_plink as ::core::ffi::c_int)
                    && FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
                        == (*(*(*(*mysql).mysql).data).m)
                            .tx_commit_or_rollback
                            .expect("non-null function pointer")(
                            (*(*mysql).mysql).data,
                            false_0 != 0,
                            0 as ::core::ffi::c_uint,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        ) as ::core::ffi::c_uint
                {
                    (*(*(*mysql).mysql).m)
                        .close
                        .expect("non-null function pointer")(
                        (*mysql).mysql,
                        close_type as enum_connection_close_type,
                    );
                } else {
                    zend_ptr_stack_push(
                        &raw mut (*plist).free_links,
                        (*mysql).mysql as *mut ::core::ffi::c_void,
                    );
                    mysqli_globals.num_inactive_persistent += 1;
                }
                mysqli_globals.num_active_persistent -= 1;
            }
        }
        (*mysql).persistent = false_0 != 0;
    }
    (*mysql).mysql = ::core::ptr::null_mut::<MYSQLND>();
    php_clear_mysql(mysql);
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_close(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_INITIALIZED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    php_mysqli_close(
        mysql,
        MYSQLND_CLOSE_EXPLICIT as ::core::ffi::c_int,
        (*((*php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object)).ptr
            as *mut MYSQLI_RESOURCE))
            .status as ::core::ffi::c_int,
    );
    (*((*php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object)).ptr
        as *mut MYSQLI_RESOURCE))
        .status = MYSQLI_STATUS_UNKNOWN;
    let mut intern_0: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    _efree((*intern_0).ptr);
    (*intern_0).ptr = NULL_0;
    _efree(mysql as *mut ::core::ffi::c_void);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_commit(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut flags: zend_long = TRANS_COR_NO_OPT as zend_long;
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut name_len: size_t = 0;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O|ls!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
        &raw mut flags,
        &raw mut name,
        &raw mut name_len,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == (*(*(*(*mysql).mysql).data).m)
            .tx_commit_or_rollback
            .expect("non-null function pointer")(
            (*(*mysql).mysql).data,
            true_0 != 0,
            flags as ::core::ffi::c_uint,
            name,
        ) as ::core::ffi::c_uint
    {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
            && (*(*(*(*mysql).mysql).data).m)
                .get_error_no
                .expect("non-null function pointer")((*(*mysql).mysql).data)
                != 0
        {
            php_mysqli_report_error(
                (*(*(*(*mysql).mysql).data).m)
                    .get_sqlstate
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_no
                    .expect("non-null function pointer")((*(*mysql).mysql).data)
                    as ::core::ffi::c_int,
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_str
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_data_seek(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result: *mut MYSQLND_RES = ::core::ptr::null_mut::<MYSQLND_RES>();
    let mut mysql_result: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut offset: zend_long = 0;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"Ol\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_result,
        mysqli_result_class_entry,
        &raw mut offset,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_negative(offset) {
        zend_argument_value_error(
            (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
                2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
            } else {
                2 as ::core::ffi::c_int
            }) as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_result).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    result = (*my_res).ptr as *mut MYSQLND_RES;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present((*result).unbuf.is_null()) {
        if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"mysqli_result::data_seek() cannot be used in MYSQLI_USE_RESULT mode\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"mysqli_data_seek() cannot be used in MYSQLI_USE_RESULT mode\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return;
    }
    if offset as uint64_t >= (*result).m.num_rows.expect("non-null function pointer")(result) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*result).m.seek_data.expect("non-null function pointer")(result, offset as uint64_t);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_debug(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut debug: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut debug_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut debug,
        &raw mut debug_len,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    mysqlnd_debug(debug);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_dump_debug_info(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info =
        (if (*(*(*(*mysql).mysql).data).m)
            .server_dump_debug_information
            .expect("non-null function pointer")((*(*mysql).mysql).data) as u64
            == 0
        {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_errno(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = (*(*(*(*mysql).mysql).data).m)
        .get_error_no
        .expect("non-null function pointer")((*(*mysql).mysql).data)
        as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_error(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut _s: *const ::core::ffi::c_char =
        (*(*(*(*mysql).mysql).data).m)
            .get_error_str
            .expect("non-null function pointer")((*(*mysql).mysql).data);
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_execute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut input_params: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O|h!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
        &raw mut input_params,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present(input_params.is_null()) {
        let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut index: ::core::ffi::c_uint = 0;
        let mut hash_num_elements: ::core::ffi::c_uint = 0;
        let mut param_count: ::core::ffi::c_uint = 0;
        let mut params: *mut MYSQLND_PARAM_BIND = ::core::ptr::null_mut::<MYSQLND_PARAM_BIND>();
        if !zend_array_is_list(input_params) {
            zend_argument_value_error(
                (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT
                {
                    2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                } else {
                    2 as ::core::ffi::c_int
                }) as uint32_t,
                b"must be a list array\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        hash_num_elements = zend_hash_num_elements(input_params) as ::core::ffi::c_uint;
        param_count = (*(*(*stmt).stmt).m)
            .get_param_count
            .expect("non-null function pointer")((*stmt).stmt);
        if hash_num_elements != param_count {
            zend_argument_value_error(
                (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT
                {
                    2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                } else {
                    2 as ::core::ffi::c_int
                }) as uint32_t,
                b"must consist of exactly %d elements, %d present\0" as *const u8
                    as *const ::core::ffi::c_char,
                param_count,
                hash_num_elements,
            );
            return;
        }
        params = (*(*(*stmt).stmt).m)
            .alloc_parameter_bind
            .expect("non-null function pointer")((*stmt).stmt);
        index = 0 as ::core::ffi::c_uint;
        let mut __ht: *const HashTable = input_params;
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
                tmp = _z;
                let mut _z1: *mut zval = &raw mut (*params.offset(index as isize)).zv;
                let mut _z2: *const zval = tmp;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                (*params.offset(index as isize)).type_0 =
                    MYSQL_TYPE_VAR_STRING as ::core::ffi::c_int as zend_uchar;
                index = index.wrapping_add(1);
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
        if (*(*(*stmt).stmt).m)
            .bind_parameters
            .expect("non-null function pointer")((*stmt).stmt, params) as u64
            != 0
        {
            if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
                && (*(*(*stmt).stmt).m)
                    .get_error_no
                    .expect("non-null function pointer")((*stmt).stmt)
                    != 0
            {
                php_mysqli_report_error(
                    (*(*(*stmt).stmt).m)
                        .get_sqlstate
                        .expect("non-null function pointer")((*stmt).stmt),
                    (*(*(*stmt).stmt).m)
                        .get_error_no
                        .expect("non-null function pointer")((*stmt).stmt)
                        as ::core::ffi::c_int,
                    (*(*(*stmt).stmt).m)
                        .get_error_str
                        .expect("non-null function pointer")((*stmt).stmt),
                );
            }
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        }
    }
    if (*(*(*stmt).stmt).m)
        .execute
        .expect("non-null function pointer")((*stmt).stmt) as u64
        != 0
    {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
            && (*(*(*stmt).stmt).m)
                .get_error_no
                .expect("non-null function pointer")((*stmt).stmt)
                != 0
        {
            php_mysqli_report_error(
                (*(*(*stmt).stmt).m)
                    .get_sqlstate
                    .expect("non-null function pointer")((*stmt).stmt),
                (*(*(*stmt).stmt).m)
                    .get_error_no
                    .expect("non-null function pointer")((*stmt).stmt)
                    as ::core::ffi::c_int,
                (*(*(*stmt).stmt).m)
                    .get_error_str
                    .expect("non-null function pointer")((*stmt).stmt),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    } else {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
    }
    if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_INDEX as zend_long) {
        php_mysqli_report_index(
            (*stmt).query,
            (*(*(*stmt).stmt).m)
                .get_server_status
                .expect("non-null function pointer")((*stmt).stmt),
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn close_stmt_and_copy_errors(
    mut stmt: *mut MY_STMT,
    mut mysql: *mut MY_MYSQL,
) {
    let mut error_info: MYSQLND_ERROR_INFO = *(*(*(*stmt).stmt).data).error_info;
    (*(*(*(*stmt).stmt).data).error_info).error_list.head =
        ::core::ptr::null_mut::<zend_llist_element>();
    (*(*(*(*stmt).stmt).data).error_info).error_list.tail =
        ::core::ptr::null_mut::<zend_llist_element>();
    (*(*(*(*stmt).stmt).data).error_info).error_list.count = 0 as size_t;
    let mut affected_rows: uint64_t = (*(*(*(*mysql).mysql).data).upsert_status).affected_rows;
    (*(*(*stmt).stmt).m)
        .dtor
        .expect("non-null function pointer")((*stmt).stmt, 0 as ::core::ffi::c_int != 0);
    (*stmt).stmt = ::core::ptr::null_mut::<MYSQLND_STMT>();
    php_clear_stmt_bind(stmt);
    zend_llist_clean(&raw mut (*(*(*(*mysql).mysql).data).error_info).error_list);
    *(*(*(*mysql).mysql).data).error_info = error_info;
    (*(*(*(*mysql).mysql).data).upsert_status).affected_rows = affected_rows;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_execute_query(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut query: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut query_len: size_t = 0;
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut input_params: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut result: *mut MYSQLND_RES = ::core::ptr::null_mut::<MYSQLND_RES>();
    let mut mysqli_resource: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"Os|h!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
        &raw mut query,
        &raw mut query_len,
        &raw mut input_params,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = _ecalloc(1 as size_t, ::core::mem::size_of::<MY_STMT>() as size_t) as *mut MY_STMT;
    (*stmt).stmt = (*(*(*(*mysql).mysql).data).m)
        .stmt_init
        .expect("non-null function pointer")((*(*mysql).mysql).data);
    if php_zend_type_core::ptr_is_absent((*stmt).stmt.is_null()) {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
            && (*(*(*(*mysql).mysql).data).m)
                .get_error_no
                .expect("non-null function pointer")((*(*mysql).mysql).data)
                != 0
        {
            php_mysqli_report_error(
                (*(*(*(*mysql).mysql).data).m)
                    .get_sqlstate
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_no
                    .expect("non-null function pointer")((*(*mysql).mysql).data)
                    as ::core::ffi::c_int,
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_str
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
            );
        }
        _efree(stmt as *mut ::core::ffi::c_void);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == (*(*(*stmt).stmt).m)
            .prepare
            .expect("non-null function pointer")((*stmt).stmt, query, query_len)
            as ::core::ffi::c_uint
    {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
            && (*(*(*stmt).stmt).m)
                .get_error_no
                .expect("non-null function pointer")((*stmt).stmt)
                != 0
        {
            php_mysqli_report_error(
                (*(*(*stmt).stmt).m)
                    .get_sqlstate
                    .expect("non-null function pointer")((*stmt).stmt),
                (*(*(*stmt).stmt).m)
                    .get_error_no
                    .expect("non-null function pointer")((*stmt).stmt)
                    as ::core::ffi::c_int,
                (*(*(*stmt).stmt).m)
                    .get_error_str
                    .expect("non-null function pointer")((*stmt).stmt),
            );
        }
        close_stmt_and_copy_errors(stmt, mysql);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::value_is_nonzero(query_len) && php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_INDEX as zend_long) {
        (*stmt).query = _estrdup(query);
    }
    if php_zend_type_core::ptr_is_present(input_params.is_null()) {
        let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut index: ::core::ffi::c_uint = 0;
        let mut hash_num_elements: ::core::ffi::c_uint = 0;
        let mut param_count: ::core::ffi::c_uint = 0;
        let mut params: *mut MYSQLND_PARAM_BIND = ::core::ptr::null_mut::<MYSQLND_PARAM_BIND>();
        if !zend_array_is_list(input_params) {
            if php_zend_type_core::ptr_is_present((*stmt).query.is_null()) {
                _efree((*stmt).query as *mut ::core::ffi::c_void);
                (*stmt).query = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            (*(*(*stmt).stmt).m)
                .dtor
                .expect("non-null function pointer")(
                (*stmt).stmt, 0 as ::core::ffi::c_int != 0
            );
            (*stmt).stmt = ::core::ptr::null_mut::<MYSQLND_STMT>();
            _efree(stmt as *mut ::core::ffi::c_void);
            zend_argument_value_error(
                (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT
                {
                    3 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                } else {
                    3 as ::core::ffi::c_int
                }) as uint32_t,
                b"must be a list array\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        hash_num_elements = zend_hash_num_elements(input_params) as ::core::ffi::c_uint;
        param_count = (*(*(*stmt).stmt).m)
            .get_param_count
            .expect("non-null function pointer")((*stmt).stmt);
        if hash_num_elements != param_count {
            if php_zend_type_core::ptr_is_present((*stmt).query.is_null()) {
                _efree((*stmt).query as *mut ::core::ffi::c_void);
                (*stmt).query = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            (*(*(*stmt).stmt).m)
                .dtor
                .expect("non-null function pointer")(
                (*stmt).stmt, 0 as ::core::ffi::c_int != 0
            );
            (*stmt).stmt = ::core::ptr::null_mut::<MYSQLND_STMT>();
            _efree(stmt as *mut ::core::ffi::c_void);
            zend_argument_value_error(
                (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT
                {
                    3 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                } else {
                    3 as ::core::ffi::c_int
                }) as uint32_t,
                b"must consist of exactly %d elements, %d present\0" as *const u8
                    as *const ::core::ffi::c_char,
                param_count,
                hash_num_elements,
            );
            return;
        }
        params = (*(*(*stmt).stmt).m)
            .alloc_parameter_bind
            .expect("non-null function pointer")((*stmt).stmt);
        index = 0 as ::core::ffi::c_uint;
        let mut __ht: *const HashTable = input_params;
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
                tmp = _z;
                let mut _z1: *mut zval = &raw mut (*params.offset(index as isize)).zv;
                let mut _z2: *const zval = tmp;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                (*params.offset(index as isize)).type_0 =
                    MYSQL_TYPE_VAR_STRING as ::core::ffi::c_int as zend_uchar;
                index = index.wrapping_add(1);
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
        if (*(*(*stmt).stmt).m)
            .bind_parameters
            .expect("non-null function pointer")((*stmt).stmt, params) as u64
            != 0
        {
            close_stmt_and_copy_errors(stmt, mysql);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    }
    if (*(*(*stmt).stmt).m)
        .execute
        .expect("non-null function pointer")((*stmt).stmt) as u64
        != 0
    {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
            && (*(*(*stmt).stmt).m)
                .get_error_no
                .expect("non-null function pointer")((*stmt).stmt)
                != 0
        {
            php_mysqli_report_error(
                (*(*(*stmt).stmt).m)
                    .get_sqlstate
                    .expect("non-null function pointer")((*stmt).stmt),
                (*(*(*stmt).stmt).m)
                    .get_error_no
                    .expect("non-null function pointer")((*stmt).stmt)
                    as ::core::ffi::c_int,
                (*(*(*stmt).stmt).m)
                    .get_error_str
                    .expect("non-null function pointer")((*stmt).stmt),
            );
        }
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_INDEX as zend_long) {
            php_mysqli_report_index(
                (*stmt).query,
                (*(*(*stmt).stmt).m)
                    .get_server_status
                    .expect("non-null function pointer")((*stmt).stmt),
            );
        }
        close_stmt_and_copy_errors(stmt, mysql);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if (*(*(*stmt).stmt).m)
        .get_field_count
        .expect("non-null function pointer")((*stmt).stmt)
        == 0
    {
        close_stmt_and_copy_errors(stmt, mysql);
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_INDEX as zend_long) {
        php_mysqli_report_index(
            (*stmt).query,
            (*(*(*stmt).stmt).m)
                .get_server_status
                .expect("non-null function pointer")((*stmt).stmt),
        );
    }
    result = (*(*(*stmt).stmt).m)
        .get_result
        .expect("non-null function pointer")((*stmt).stmt);
    if php_zend_type_core::ptr_is_absent(result.is_null()) {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
            && (*(*(*stmt).stmt).m)
                .get_error_no
                .expect("non-null function pointer")((*stmt).stmt)
                != 0
        {
            php_mysqli_report_error(
                (*(*(*stmt).stmt).m)
                    .get_sqlstate
                    .expect("non-null function pointer")((*stmt).stmt),
                (*(*(*stmt).stmt).m)
                    .get_error_no
                    .expect("non-null function pointer")((*stmt).stmt)
                    as ::core::ffi::c_int,
                (*(*(*stmt).stmt).m)
                    .get_error_str
                    .expect("non-null function pointer")((*stmt).stmt),
            );
        }
        close_stmt_and_copy_errors(stmt, mysql);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    mysqli_resource = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<MYSQLI_RESOURCE>() as size_t,
    ) as *mut MYSQLI_RESOURCE;
    (*mysqli_resource).ptr = result as *mut ::core::ffi::c_void;
    (*mysqli_resource).status = MYSQLI_STATUS_VALID;
    let mut __z: *mut zval = return_value;
    (*__z).value.obj = mysqli_objects_new(mysqli_result_class_entry) as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    let ref mut fresh5 =
        (*php_mysqli_fetch_object((*return_value).value.obj as *mut zend_object)).ptr;
    *fresh5 = mysqli_resource as *mut ::core::ffi::c_void;
    close_stmt_and_copy_errors(stmt, mysql);
}
#[no_mangle]
pub unsafe extern "C" fn mysqli_stmt_fetch_mysqlnd(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut fetched_anything: bool = false;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == (*(*(*stmt).stmt).m)
            .fetch
            .expect("non-null function pointer")((*stmt).stmt, &raw mut fetched_anything)
            as ::core::ffi::c_uint
    {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
            && (*(*(*stmt).stmt).m)
                .get_error_no
                .expect("non-null function pointer")((*stmt).stmt)
                != 0
        {
            php_mysqli_report_error(
                (*(*(*stmt).stmt).m)
                    .get_sqlstate
                    .expect("non-null function pointer")((*stmt).stmt),
                (*(*(*stmt).stmt).m)
                    .get_error_no
                    .expect("non-null function pointer")((*stmt).stmt)
                    as ::core::ffi::c_int,
                (*(*(*stmt).stmt).m)
                    .get_error_str
                    .expect("non-null function pointer")((*stmt).stmt),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else if fetched_anything {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_fetch(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    mysqli_stmt_fetch_mysqlnd(execute_data, return_value);
}
unsafe extern "C" fn php_add_field_properties(
    mut value: *mut zval,
    mut field: *const MYSQLND_FIELD,
) {
    add_property_str(
        value,
        b"name\0" as *const u8 as *const ::core::ffi::c_char,
        zend_string_copy((*field).sname as *mut zend_string) as *mut zend_string,
    );
    add_property_stringl(
        value,
        b"orgname\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present((*field).org_name.is_null()) {
            (*field).org_name
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        (*field).org_name_length as size_t,
    );
    add_property_stringl(
        value,
        b"table\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present((*field).table.is_null()) {
            (*field).table
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        (*field).table_length as size_t,
    );
    add_property_stringl(
        value,
        b"orgtable\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present((*field).org_table.is_null()) {
            (*field).org_table
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        (*field).org_table_length as size_t,
    );
    add_property_stringl(
        value,
        b"def\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present((*field).def.is_null()) {
            (*field).def as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        (*field).def_length as size_t,
    );
    add_property_stringl(
        value,
        b"db\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present((*field).db.is_null()) {
            (*field).db
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        (*field).db_length as size_t,
    );
    add_property_string(
        value,
        b"catalog\0" as *const u8 as *const ::core::ffi::c_char,
        b"def\0" as *const u8 as *const ::core::ffi::c_char,
    );
    add_property_long(
        value,
        b"max_length\0" as *const u8 as *const ::core::ffi::c_char,
        0 as zend_long,
    );
    add_property_long(
        value,
        b"length\0" as *const u8 as *const ::core::ffi::c_char,
        (*field).length as zend_long,
    );
    add_property_long(
        value,
        b"charsetnr\0" as *const u8 as *const ::core::ffi::c_char,
        (*field).charsetnr as zend_long,
    );
    add_property_long(
        value,
        b"flags\0" as *const u8 as *const ::core::ffi::c_char,
        (*field).flags as zend_long,
    );
    add_property_long(
        value,
        b"type\0" as *const u8 as *const ::core::ffi::c_char,
        (*field).type_0 as zend_long,
    );
    add_property_long(
        value,
        b"decimals\0" as *const u8 as *const ::core::ffi::c_char,
        (*field).decimals as zend_long,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_fetch_field(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result: *mut MYSQLND_RES = ::core::ptr::null_mut::<MYSQLND_RES>();
    let mut mysql_result: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut field: *const MYSQLND_FIELD = ::core::ptr::null::<MYSQLND_FIELD>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_result,
        mysqli_result_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_result).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    result = (*my_res).ptr as *mut MYSQLND_RES;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    field = (*result).m.fetch_field.expect("non-null function pointer")(result);
    if php_zend_type_core::ptr_is_absent(field.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    object_init(return_value);
    php_add_field_properties(return_value, field);
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_fetch_fields(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result: *mut MYSQLND_RES = ::core::ptr::null_mut::<MYSQLND_RES>();
    let mut mysql_result: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut obj: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut i: ::core::ffi::c_uint = 0;
    let mut num_fields: ::core::ffi::c_uint = 0;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_result,
        mysqli_result_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_result).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    result = (*my_res).ptr as *mut MYSQLND_RES;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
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
    num_fields = (*result).m.num_fields.expect("non-null function pointer")(result);
    i = 0 as ::core::ffi::c_uint;
    while i < num_fields {
        let mut field: *const MYSQLND_FIELD =
            (*result)
                .m
                .fetch_field_direct
                .expect("non-null function pointer")(result, i as MYSQLND_FIELD_OFFSET);
        object_init(&raw mut obj);
        php_add_field_properties(&raw mut obj, field);
        add_index_zval(return_value, i as zend_ulong, &raw mut obj);
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_fetch_field_direct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result: *mut MYSQLND_RES = ::core::ptr::null_mut::<MYSQLND_RES>();
    let mut mysql_result: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut field: *const MYSQLND_FIELD = ::core::ptr::null::<MYSQLND_FIELD>();
    let mut offset: zend_long = 0;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"Ol\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_result,
        mysqli_result_class_entry,
        &raw mut offset,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_negative(offset) {
        zend_argument_value_error(
            (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
                2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
            } else {
                2 as ::core::ffi::c_int
            }) as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_result).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    result = (*my_res).ptr as *mut MYSQLND_RES;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if offset >= (*result).m.num_fields.expect("non-null function pointer")(result) as zend_long {
        zend_argument_value_error(
            (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
                2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
            } else {
                2 as ::core::ffi::c_int
            }) as uint32_t,
            b"must be less than the number of fields for this result set\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    field = (*result)
        .m
        .fetch_field_direct
        .expect("non-null function pointer")(result, offset as MYSQLND_FIELD_OFFSET);
    if php_zend_type_core::ptr_is_absent(field.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    object_init(return_value);
    php_add_field_properties(return_value, field);
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_fetch_lengths(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result: *mut MYSQLND_RES = ::core::ptr::null_mut::<MYSQLND_RES>();
    let mut mysql_result: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut num_fields: ::core::ffi::c_uint = 0;
    let mut ret: *const size_t = ::core::ptr::null::<size_t>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_result,
        mysqli_result_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_result).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    result = (*my_res).ptr as *mut MYSQLND_RES;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    ret = (*result)
        .m
        .fetch_lengths
        .expect("non-null function pointer")(result);
    if php_zend_type_core::ptr_is_absent(ret.is_null()) {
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
    num_fields = (*result).m.num_fields.expect("non-null function pointer")(result);
    i = 0 as ::core::ffi::c_uint;
    while i < num_fields {
        add_index_long(
            return_value,
            i as zend_ulong,
            *ret.offset(i as isize) as zend_long,
        );
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_fetch_row(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_mysqli_fetch_into_hash(
        execute_data,
        return_value,
        MYSQLI_NUM,
        0 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_field_count(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = (*(*(*(*mysql).mysql).data).m)
        .get_field_count
        .expect("non-null function pointer")((*(*mysql).mysql).data)
        as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_field_seek(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result: *mut MYSQLND_RES = ::core::ptr::null_mut::<MYSQLND_RES>();
    let mut mysql_result: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut fieldnr: zend_long = 0;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"Ol\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_result,
        mysqli_result_class_entry,
        &raw mut fieldnr,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_negative(fieldnr) {
        zend_argument_value_error(
            (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
                2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
            } else {
                2 as ::core::ffi::c_int
            }) as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_result).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    result = (*my_res).ptr as *mut MYSQLND_RES;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if fieldnr as uint32_t
        >= (*result).m.num_fields.expect("non-null function pointer")(result) as uint32_t
    {
        zend_argument_value_error(
            (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
                2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
            } else {
                2 as ::core::ffi::c_int
            }) as uint32_t,
            b"must be less than the number of fields for this result set\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*result).m.seek_field.expect("non-null function pointer")(
        result,
        fieldnr as MYSQLND_FIELD_OFFSET,
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_field_tell(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result: *mut MYSQLND_RES = ::core::ptr::null_mut::<MYSQLND_RES>();
    let mut mysql_result: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_result,
        mysqli_result_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_result).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    result = (*my_res).ptr as *mut MYSQLND_RES;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval =
        (*result).m.field_tell.expect("non-null function pointer")(result) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_free_result(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result: *mut MYSQLND_RES = ::core::ptr::null_mut::<MYSQLND_RES>();
    let mut mysql_result: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_result,
        mysqli_result_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_result).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    result = (*my_res).ptr as *mut MYSQLND_RES;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    (*result).m.free_result.expect("non-null function pointer")(
        result,
        0 as ::core::ffi::c_int != 0,
    );
    let mut intern_0: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_result).value.obj as *mut zend_object);
    _efree((*intern_0).ptr);
    (*intern_0).ptr = NULL_0;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_get_client_info(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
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
    } else {
        let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"|O!\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut mysql_link,
            mysqli_link_class_entry,
        ) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        if php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_DEPRECATED,
                b"Passing connection object as an argument is deprecated\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    let mut _s: *const ::core::ffi::c_char = mysqlnd_get_client_info();
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_get_client_version(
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
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = mysqlnd_get_client_version() as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_get_host_info(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut _s: *const ::core::ffi::c_char = if !(*(*(*mysql).mysql).data).host_info.is_null() {
        (*(*(*mysql).mysql).data).host_info as *const ::core::ffi::c_char
    } else {
        b"\0" as *const u8 as *const ::core::ffi::c_char
    };
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_get_proto_info(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = (*(*(*(*mysql).mysql).data).m)
        .get_protocol_information
        .expect("non-null function pointer")((*(*mysql).mysql).data)
        as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_get_server_info(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut _s: *const ::core::ffi::c_char =
        (*(*(*(*mysql).mysql).data).m)
            .get_server_information
            .expect("non-null function pointer")((*(*mysql).mysql).data);
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_get_server_version(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = (*(*(*(*mysql).mysql).data).m)
        .get_server_version
        .expect("non-null function pointer")((*(*mysql).mysql).data)
        as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_info(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut info: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    info = (*(*(*(*mysql).mysql).data).m)
        .get_last_message
        .expect("non-null function pointer")((*(*mysql).mysql).data);
    if php_zend_type_core::ptr_is_present(info.is_null()) {
        let mut _s: *const ::core::ffi::c_char = info;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string =
            zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_mysqli_init(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut is_method: bool,
) {
    let mut mysqli_resource: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    if php_zend_type_core::value_is_nonzero(is_method as ::core::ffi::c_int)
        && !(*php_mysqli_fetch_object(
            (*(if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            }))
            .value
            .obj as *mut zend_object,
        ))
        .ptr
        .is_null()
    {
        return;
    }
    mysql = _ecalloc(1 as size_t, ::core::mem::size_of::<MY_MYSQL>() as size_t) as *mut MY_MYSQL;
    (*mysql).mysql = mysqlnd_connection_init(
        0 as size_t,
        1 as ::core::ffi::c_int != 0,
        ::core::ptr::null_mut::<st_mysqlnd_object_factory_methods>(),
    );
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        _efree(mysql as *mut ::core::ffi::c_void);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    mysqli_resource = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<MYSQLI_RESOURCE>() as size_t,
    ) as *mut MYSQLI_RESOURCE;
    (*mysqli_resource).ptr = mysql as *mut ::core::ffi::c_void;
    (*mysqli_resource).status = MYSQLI_STATUS_INITIALIZED;
    if !is_method {
        let mut __z: *mut zval = return_value;
        (*__z).value.obj = mysqli_objects_new(mysqli_link_class_entry) as *mut zend_object;
        (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
        let ref mut fresh3 =
            (*php_mysqli_fetch_object((*return_value).value.obj as *mut zend_object)).ptr;
        *fresh3 = mysqli_resource as *mut ::core::ffi::c_void;
    } else {
        let ref mut fresh4 = (*php_mysqli_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
            .value
            .obj as *mut zend_object,
        ))
        .ptr;
        *fresh4 = mysqli_resource as *mut ::core::ffi::c_void;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_init(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    php_mysqli_init(execute_data, return_value, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_insert_id(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut rc: uint64_t = 0;
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    rc = (*(*(*(*mysql).mysql).data).m)
        .get_last_insert_id
        .expect("non-null function pointer")((*(*mysql).mysql).data);
    if rc < ZEND_LONG_MAX as uint64_t {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = rc as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return;
    } else {
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_strpprintf(
            0 as size_t,
            b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
            rc,
        );
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info =
            (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_kill(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut processid: zend_long = 0;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"Ol\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
        &raw mut processid,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_nonpositive(processid) {
        zend_argument_value_error(
            (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
                2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
            } else {
                2 as ::core::ffi::c_int
            }) as uint32_t,
            b"must be greater than 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if (*(*(*(*mysql).mysql).data).m)
        .kill_connection
        .expect("non-null function pointer")(
        (*(*mysql).mysql).data,
        processid as ::core::ffi::c_uint,
    ) as u64
        != 0
    {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
            && (*(*(*(*mysql).mysql).data).m)
                .get_error_no
                .expect("non-null function pointer")((*(*mysql).mysql).data)
                != 0
        {
            php_mysqli_report_error(
                (*(*(*(*mysql).mysql).data).m)
                    .get_sqlstate
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_no
                    .expect("non-null function pointer")((*(*mysql).mysql).data)
                    as ::core::ffi::c_int,
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_str
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_more_results(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = (if (*(*(*(*mysql).mysql).data).m)
        .more_results
        .expect("non-null function pointer")(
        (*(*mysql).mysql).data
    ) as ::core::ffi::c_int
        != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_next_result(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if (*(*(*(*mysql).mysql).data).m)
        .next_result
        .expect("non-null function pointer")((*(*mysql).mysql).data) as u64
        != 0
    {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
            && (*(*(*(*mysql).mysql).data).m)
                .get_error_no
                .expect("non-null function pointer")((*(*mysql).mysql).data)
                != 0
        {
            php_mysqli_report_error(
                (*(*(*(*mysql).mysql).data).m)
                    .get_sqlstate
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_no
                    .expect("non-null function pointer")((*(*mysql).mysql).data)
                    as ::core::ffi::c_int,
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_str
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_more_results(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = (if (*(*(*stmt).stmt).m)
        .more_results
        .expect("non-null function pointer")((*stmt).stmt)
        as ::core::ffi::c_int
        != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_next_result(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if (*(*(*stmt).stmt).m)
        .next_result
        .expect("non-null function pointer")((*stmt).stmt) as u64
        != 0
    {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
            && (*(*(*stmt).stmt).m)
                .get_error_no
                .expect("non-null function pointer")((*stmt).stmt)
                != 0
        {
            php_mysqli_report_error(
                (*(*(*stmt).stmt).m)
                    .get_sqlstate
                    .expect("non-null function pointer")((*stmt).stmt),
                (*(*(*stmt).stmt).m)
                    .get_error_no
                    .expect("non-null function pointer")((*stmt).stmt)
                    as ::core::ffi::c_int,
                (*(*(*stmt).stmt).m)
                    .get_error_str
                    .expect("non-null function pointer")((*stmt).stmt),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_num_fields(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result: *mut MYSQLND_RES = ::core::ptr::null_mut::<MYSQLND_RES>();
    let mut mysql_result: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_result,
        mysqli_result_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_result).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    result = (*my_res).ptr as *mut MYSQLND_RES;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval =
        (*result).m.num_fields.expect("non-null function pointer")(result) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_num_rows(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result: *mut MYSQLND_RES = ::core::ptr::null_mut::<MYSQLND_RES>();
    let mut mysql_result: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_result,
        mysqli_result_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_result).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    result = (*my_res).ptr as *mut MYSQLND_RES;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present((*result).unbuf.is_null()) && !(*(*result).unbuf).eof_reached {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"mysqli_num_rows() cannot be used in MYSQLI_USE_RESULT mode\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*result).m.num_rows.expect("non-null function pointer")(result) < ZEND_LONG_MAX as uint64_t
    {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval =
            (*result).m.num_rows.expect("non-null function pointer")(result) as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return;
    } else {
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_strpprintf(
            0 as size_t,
            b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
            (*result).m.num_rows.expect("non-null function pointer")(result),
        );
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info =
            (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        return;
    };
}
unsafe extern "C" fn mysqli_options_get_option_zval_type(
    mut option: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    match option {
        202 | 203 | 201 | 0 | 8 | 2 | 9 | 11 | 12 | 21 | 1 | 37 => return IS_LONG,
        4 | 5 | 3 | 7 | 35 | 43 => return IS_STRING,
        _ => return IS_NULL,
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_options(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut mysql_value: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut mysql_option: zend_long = 0;
    let mut l_value: ::core::ffi::c_uint = 0;
    let mut ret: zend_long = 0;
    let mut expected_type: ::core::ffi::c_int = 0;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"Olz\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
        &raw mut mysql_option,
        &raw mut mysql_value,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_INITIALIZED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    expected_type = mysqli_options_get_option_zval_type(mysql_option as ::core::ffi::c_int);
    if expected_type != zval_get_type(mysql_value) as ::core::ffi::c_int {
        match expected_type {
            IS_STRING => {
                if !try_convert_to_string(mysql_value as *mut zval) {
                    return;
                }
            }
            IS_LONG => {
                convert_to_long(mysql_value as *mut zval);
            }
            _ => {}
        }
    }
    match expected_type {
        IS_STRING => {
            ret = (*(*(*(*mysql).mysql).data).m)
                .set_client_option
                .expect("non-null function pointer")(
                (*(*mysql).mysql).data,
                mysql_option as enum_mysqlnd_client_option,
                &raw mut (*(*mysql_value).value.str_0).val as *mut ::core::ffi::c_char,
            ) as zend_long;
            if php_zend_type_core::value_is_nonzero(ret) {
                if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
                    && (*(*(*(*mysql).mysql).data).m)
                        .get_error_no
                        .expect("non-null function pointer")(
                        (*(*mysql).mysql).data
                    ) != 0
                {
                    php_mysqli_report_error(
                        (*(*(*(*mysql).mysql).data).m)
                            .get_sqlstate
                            .expect("non-null function pointer")(
                            (*(*mysql).mysql).data
                        ),
                        (*(*(*(*mysql).mysql).data).m)
                            .get_error_no
                            .expect("non-null function pointer")(
                            (*(*mysql).mysql).data
                        ) as ::core::ffi::c_int,
                        (*(*(*(*mysql).mysql).data).m)
                            .get_error_str
                            .expect("non-null function pointer")(
                            (*(*mysql).mysql).data
                        ),
                    );
                }
            }
        }
        IS_LONG => {
            l_value = (*mysql_value).value.lval as ::core::ffi::c_uint;
            ret = (*(*(*(*mysql).mysql).data).m)
                .set_client_option
                .expect("non-null function pointer")(
                (*(*mysql).mysql).data,
                mysql_option as enum_mysqlnd_client_option,
                &raw mut l_value as *mut ::core::ffi::c_char,
            ) as zend_long;
            if php_zend_type_core::value_is_nonzero(ret) {
                if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
                    && (*(*(*(*mysql).mysql).data).m)
                        .get_error_no
                        .expect("non-null function pointer")(
                        (*(*mysql).mysql).data
                    ) != 0
                {
                    php_mysqli_report_error(
                        (*(*(*(*mysql).mysql).data).m)
                            .get_sqlstate
                            .expect("non-null function pointer")(
                            (*(*mysql).mysql).data
                        ),
                        (*(*(*(*mysql).mysql).data).m)
                            .get_error_no
                            .expect("non-null function pointer")(
                            (*(*mysql).mysql).data
                        ) as ::core::ffi::c_int,
                        (*(*(*(*mysql).mysql).data).m)
                            .get_error_str
                            .expect("non-null function pointer")(
                            (*(*mysql).mysql).data
                        ),
                    );
                }
            }
        }
        _ => {
            ret = 1 as zend_long;
        }
    }
    (*return_value).u1.type_info = (if php_zend_type_core::value_is_zero(ret) { IS_TRUE } else { IS_FALSE }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_ping(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut rc: zend_long = 0;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    rc = (*(*(*(*mysql).mysql).data).m)
        .ping
        .expect("non-null function pointer")((*(*mysql).mysql).data) as zend_long;
    if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
        && (*(*(*(*mysql).mysql).data).m)
            .get_error_no
            .expect("non-null function pointer")((*(*mysql).mysql).data)
            != 0
    {
        php_mysqli_report_error(
            (*(*(*(*mysql).mysql).data).m)
                .get_sqlstate
                .expect("non-null function pointer")((*(*mysql).mysql).data),
            (*(*(*(*mysql).mysql).data).m)
                .get_error_no
                .expect("non-null function pointer")((*(*mysql).mysql).data)
                as ::core::ffi::c_int,
            (*(*(*(*mysql).mysql).data).m)
                .get_error_str
                .expect("non-null function pointer")((*(*mysql).mysql).data),
        );
    }
    (*return_value).u1.type_info = (if php_zend_type_core::value_is_zero(rc) { IS_TRUE } else { IS_FALSE }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_prepare(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut query: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut query_len: size_t = 0;
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut mysqli_resource: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"Os\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
        &raw mut query,
        &raw mut query_len,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = _ecalloc(1 as size_t, ::core::mem::size_of::<MY_STMT>() as size_t) as *mut MY_STMT;
    (*stmt).stmt = (*(*(*(*mysql).mysql).data).m)
        .stmt_init
        .expect("non-null function pointer")((*(*mysql).mysql).data);
    if php_zend_type_core::ptr_is_present((*stmt).stmt.is_null()) {
        if (*(*(*stmt).stmt).m)
            .prepare
            .expect("non-null function pointer")((*stmt).stmt, query, query_len) as u64
            != 0
        {
            let mut error_info: MYSQLND_ERROR_INFO = *(*(*(*mysql).mysql).data).error_info;
            (*(*(*(*mysql).mysql).data).error_info).error_list.head =
                ::core::ptr::null_mut::<zend_llist_element>();
            (*(*(*(*mysql).mysql).data).error_info).error_list.tail =
                ::core::ptr::null_mut::<zend_llist_element>();
            (*(*(*(*mysql).mysql).data).error_info).error_list.count = 0 as size_t;
            (*(*(*stmt).stmt).m)
                .dtor
                .expect("non-null function pointer")(
                (*stmt).stmt, 0 as ::core::ffi::c_int != 0
            );
            (*stmt).stmt = ::core::ptr::null_mut::<MYSQLND_STMT>();
            zend_llist_clean(&raw mut (*(*(*(*mysql).mysql).data).error_info).error_list);
            *(*(*(*mysql).mysql).data).error_info = error_info;
        }
    }
    if php_zend_type_core::ptr_is_present((*stmt).stmt.is_null())
        && php_zend_type_core::value_is_nonzero(query_len)
        && php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_INDEX as zend_long)
    {
        (*stmt).query = _estrdup(query);
    }
    if php_zend_type_core::ptr_is_absent((*stmt).stmt.is_null()) {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
            && (*(*(*(*mysql).mysql).data).m)
                .get_error_no
                .expect("non-null function pointer")((*(*mysql).mysql).data)
                != 0
        {
            php_mysqli_report_error(
                (*(*(*(*mysql).mysql).data).m)
                    .get_sqlstate
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_no
                    .expect("non-null function pointer")((*(*mysql).mysql).data)
                    as ::core::ffi::c_int,
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_str
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
            );
        }
        _efree(stmt as *mut ::core::ffi::c_void);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    mysqli_resource = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<MYSQLI_RESOURCE>() as size_t,
    ) as *mut MYSQLI_RESOURCE;
    (*mysqli_resource).ptr = stmt as *mut ::core::ffi::c_void;
    (*mysqli_resource).status = MYSQLI_STATUS_VALID;
    let mut __z: *mut zval = return_value;
    (*__z).value.obj = mysqli_objects_new(mysqli_stmt_class_entry) as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    let ref mut fresh6 =
        (*php_mysqli_fetch_object((*return_value).value.obj as *mut zend_object)).ptr;
    *fresh6 = mysqli_resource as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_real_connect(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    mysqli_common_connect(execute_data, return_value, true_0 != 0, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_real_query(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut query: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut query_len: size_t = 0;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"Os\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
        &raw mut query,
        &raw mut query_len,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_nonzero((*mysql).multi_query) {
        (*(*(*(*mysql).mysql).data).m)
            .set_server_option
            .expect("non-null function pointer")(
            (*(*mysql).mysql).data,
            MYSQL_OPTION_MULTI_STATEMENTS_OFF,
        );
        (*mysql).multi_query = 0 as ::core::ffi::c_uint;
    }
    if (*(*(*(*mysql).mysql).data).m)
        .query
        .expect("non-null function pointer")((*(*mysql).mysql).data, query, query_len) as u64
        != 0
    {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
            && (*(*(*(*mysql).mysql).data).m)
                .get_error_no
                .expect("non-null function pointer")((*(*mysql).mysql).data)
                != 0
        {
            php_mysqli_report_error(
                (*(*(*(*mysql).mysql).data).m)
                    .get_sqlstate
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_no
                    .expect("non-null function pointer")((*(*mysql).mysql).data)
                    as ::core::ffi::c_int,
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_str
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if (*(*(*(*mysql).mysql).data).m)
        .get_field_count
        .expect("non-null function pointer")((*(*mysql).mysql).data)
        == 0
    {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_INDEX as zend_long) {
            php_mysqli_report_index(
                query,
                (*(*(*(*mysql).mysql).data).m)
                    .get_server_status
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
            );
        }
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_real_escape_string(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut escapestr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut escapestr_len: size_t = 0;
    let mut newstr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"Os\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
        &raw mut escapestr,
        &raw mut escapestr_len,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    newstr = zend_string_safe_alloc(
        2 as size_t,
        escapestr_len,
        0 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*newstr).len = (*(*(*(*mysql).mysql).data).m)
        .escape_string
        .expect("non-null function pointer")(
        (*(*mysql).mysql).data,
        &raw mut (*newstr).val as *mut ::core::ffi::c_char,
        escapestr,
        escapestr_len,
    ) as size_t;
    newstr = zend_string_truncate(
        newstr as *mut zend_string,
        (*newstr).len,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = newstr;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_rollback(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut flags: zend_long = TRANS_COR_NO_OPT as zend_long;
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut name_len: size_t = 0 as size_t;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O|ls!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
        &raw mut flags,
        &raw mut name,
        &raw mut name_len,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == (*(*(*(*mysql).mysql).data).m)
            .tx_commit_or_rollback
            .expect("non-null function pointer")(
            (*(*mysql).mysql).data,
            false_0 != 0,
            flags as ::core::ffi::c_uint,
            name,
        ) as ::core::ffi::c_uint
    {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
            && (*(*(*(*mysql).mysql).data).m)
                .get_error_no
                .expect("non-null function pointer")((*(*mysql).mysql).data)
                != 0
        {
            php_mysqli_report_error(
                (*(*(*(*mysql).mysql).data).m)
                    .get_sqlstate
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_no
                    .expect("non-null function pointer")((*(*mysql).mysql).data)
                    as ::core::ffi::c_int,
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_str
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_send_long_data(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut param_nr: zend_long = 0;
    let mut data_len: size_t = 0;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"Ols\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
        &raw mut param_nr,
        &raw mut data,
        &raw mut data_len,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_negative(param_nr) {
        zend_argument_value_error(
            (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
                2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
            } else {
                2 as ::core::ffi::c_int
            }) as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*(*stmt).stmt).m)
        .send_long_data
        .expect("non-null function pointer")(
        (*stmt).stmt,
        param_nr as ::core::ffi::c_uint,
        data,
        data_len as zend_ulong,
    ) as u64
        != 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_affected_rows(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut rc: uint64_t = 0;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    rc = (*(*(*stmt).stmt).m)
        .get_affected_rows
        .expect("non-null function pointer")((*stmt).stmt);
    if rc == -(1 as ::core::ffi::c_int) as uint64_t {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = -(1 as ::core::ffi::c_int) as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return;
    }
    if rc < ZEND_LONG_MAX as uint64_t {
        let mut __z_0: *mut zval = return_value;
        (*__z_0).value.lval = rc as zend_long;
        (*__z_0).u1.type_info = IS_LONG as uint32_t;
        return;
    } else {
        let mut __z_1: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_strpprintf(
            0 as size_t,
            b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
            rc,
        );
        (*__z_1).value.str_0 = __s as *mut zend_string;
        (*__z_1).u1.type_info =
            (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_close(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    (*(*(*stmt).stmt).m)
        .dtor
        .expect("non-null function pointer")((*stmt).stmt, 0 as ::core::ffi::c_int != 0);
    (*stmt).stmt = ::core::ptr::null_mut::<MYSQLND_STMT>();
    php_clear_stmt_bind(stmt);
    let mut intern_0: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    _efree((*intern_0).ptr);
    (*intern_0).ptr = NULL_0;
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_data_seek(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut offset: zend_long = 0;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"Ol\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
        &raw mut offset,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_negative(offset) {
        zend_argument_value_error(
            (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
                2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
            } else {
                2 as ::core::ffi::c_int
            }) as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    (*(*(*stmt).stmt).m)
        .seek_data
        .expect("non-null function pointer")((*stmt).stmt, offset as uint64_t);
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_field_count(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = (*(*(*stmt).stmt).m)
        .get_field_count
        .expect("non-null function pointer")((*stmt).stmt) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_free_result(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    (*(*(*stmt).stmt).m)
        .free_result
        .expect("non-null function pointer")((*stmt).stmt);
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_insert_id(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut rc: uint64_t = 0;
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    rc = (*(*(*stmt).stmt).m)
        .get_last_insert_id
        .expect("non-null function pointer")((*stmt).stmt);
    if rc < ZEND_LONG_MAX as uint64_t {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = rc as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return;
    } else {
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_strpprintf(
            0 as size_t,
            b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
            rc,
        );
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info =
            (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_param_count(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = (*(*(*stmt).stmt).m)
        .get_param_count
        .expect("non-null function pointer")((*stmt).stmt) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_reset(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if (*(*(*stmt).stmt).m)
        .reset
        .expect("non-null function pointer")((*stmt).stmt) as u64
        != 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_num_rows(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut rc: uint64_t = 0;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    rc = (*(*(*stmt).stmt).m)
        .get_num_rows
        .expect("non-null function pointer")((*stmt).stmt);
    if rc < ZEND_LONG_MAX as uint64_t {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = rc as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return;
    } else {
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_strpprintf(
            0 as size_t,
            b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
            rc,
        );
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info =
            (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_select_db(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut dbname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut dbname_len: size_t = 0;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"Os\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
        &raw mut dbname,
        &raw mut dbname_len,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if (*(*(*(*mysql).mysql).data).m)
        .select_db
        .expect("non-null function pointer")(
        (*(*mysql).mysql).data,
        dbname,
        strlen(dbname) as size_t,
    ) as u64
        != 0
    {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
            && (*(*(*(*mysql).mysql).data).m)
                .get_error_no
                .expect("non-null function pointer")((*(*mysql).mysql).data)
                != 0
        {
            php_mysqli_report_error(
                (*(*(*(*mysql).mysql).data).m)
                    .get_sqlstate
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_no
                    .expect("non-null function pointer")((*(*mysql).mysql).data)
                    as ::core::ffi::c_int,
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_str
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_sqlstate(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut _s: *const ::core::ffi::c_char =
        (*(*(*(*mysql).mysql).data).m)
            .get_sqlstate
            .expect("non-null function pointer")((*(*mysql).mysql).data);
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_ssl_set(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ssl_parm: [*mut ::core::ffi::c_char; 5] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 5];
    let mut ssl_parm_len: [size_t; 5] = [0; 5];
    let mut i: size_t = 0;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"Os!s!s!s!s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
        (&raw mut ssl_parm as *mut *mut ::core::ffi::c_char)
            .offset(0 as ::core::ffi::c_int as isize) as *mut *mut ::core::ffi::c_char,
        (&raw mut ssl_parm_len as *mut size_t).offset(0 as ::core::ffi::c_int as isize)
            as *mut size_t,
        (&raw mut ssl_parm as *mut *mut ::core::ffi::c_char)
            .offset(1 as ::core::ffi::c_int as isize) as *mut *mut ::core::ffi::c_char,
        (&raw mut ssl_parm_len as *mut size_t).offset(1 as ::core::ffi::c_int as isize)
            as *mut size_t,
        (&raw mut ssl_parm as *mut *mut ::core::ffi::c_char)
            .offset(2 as ::core::ffi::c_int as isize) as *mut *mut ::core::ffi::c_char,
        (&raw mut ssl_parm_len as *mut size_t).offset(2 as ::core::ffi::c_int as isize)
            as *mut size_t,
        (&raw mut ssl_parm as *mut *mut ::core::ffi::c_char)
            .offset(3 as ::core::ffi::c_int as isize) as *mut *mut ::core::ffi::c_char,
        (&raw mut ssl_parm_len as *mut size_t).offset(3 as ::core::ffi::c_int as isize)
            as *mut size_t,
        (&raw mut ssl_parm as *mut *mut ::core::ffi::c_char)
            .offset(4 as ::core::ffi::c_int as isize) as *mut *mut ::core::ffi::c_char,
        (&raw mut ssl_parm_len as *mut size_t).offset(4 as ::core::ffi::c_int as isize)
            as *mut size_t,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_INITIALIZED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    i = 0 as size_t;
    while i < 5 as size_t {
        if ssl_parm_len[i as usize] == 0 {
            ssl_parm[i as usize] = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        i = i.wrapping_add(1);
    }
    (*(*(*(*mysql).mysql).data).m)
        .ssl_set
        .expect("non-null function pointer")(
        (*(*mysql).mysql).data,
        ssl_parm[0 as ::core::ffi::c_int as usize],
        ssl_parm[1 as ::core::ffi::c_int as usize],
        ssl_parm[2 as ::core::ffi::c_int as usize],
        ssl_parm[3 as ::core::ffi::c_int as usize],
        ssl_parm[4 as ::core::ffi::c_int as usize],
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stat(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut stat: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if (*(*(*(*mysql).mysql).data).m)
        .get_server_statistics
        .expect("non-null function pointer")((*(*mysql).mysql).data, &raw mut stat)
        as ::core::ffi::c_uint
        == PASS as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = stat;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info =
            (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_refresh(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut options: zend_long = 0;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"Ol\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
        &raw mut options,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_INITIALIZED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = (if (*(*(*(*mysql).mysql).data).m)
        .refresh_server
        .expect("non-null function pointer")(
        (*(*mysql).mysql).data, options as uint8_t
    ) as u64
        == 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_attr_set(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut mode_in: zend_long = 0;
    let mut mode_b: bool = false;
    let mut mode: ::core::ffi::c_ulong = 0;
    let mut attr: zend_long = 0;
    let mut mode_p: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"Oll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
        &raw mut attr,
        &raw mut mode_in,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    match attr {
        0 => {
            if php_zend_type_core::value_is_nonzero(mode_in) && php_zend_type_core::value_is_not_one(mode_in) {
                zend_argument_value_error(
                    (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                        == IS_OBJECT
                    {
                        3 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                    } else {
                        3 as ::core::ffi::c_int
                    }) as uint32_t,
                    b"must be 0 or 1 for attribute MYSQLI_STMT_ATTR_UPDATE_MAX_LENGTH\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            mode_b = php_zend_type_core::value_is_nonzero(mode_in);
            mode_p = &raw mut mode_b as *mut ::core::ffi::c_void;
        }
        1 => {
            match mode_in {
                0 | 1 => {}
                _ => {
                    zend_argument_value_error(
                        (if zval_get_type(&raw mut (*execute_data).This)
                            as ::core::ffi::c_int == IS_OBJECT
                        {
                            3 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                        } else {
                            3 as ::core::ffi::c_int
                        }) as uint32_t,
                        b"must be one of the MYSQLI_CURSOR_TYPE_* constants for attribute MYSQLI_STMT_ATTR_CURSOR_TYPE\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return;
                }
            }
            mode = mode_in as ::core::ffi::c_ulong;
            mode_p = &raw mut mode as *mut ::core::ffi::c_void;
        }
        _ => {
            zend_argument_value_error(
                (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                    == IS_OBJECT
                {
                    2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                } else {
                    2 as ::core::ffi::c_int
                }) as uint32_t,
                b"must be either MYSQLI_STMT_ATTR_UPDATE_MAX_LENGTH or MYSQLI_STMT_ATTR_CURSOR_TYPE\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == (*(*(*stmt).stmt).m)
            .set_attribute
            .expect("non-null function pointer")(
            (*stmt).stmt, attr as mysqlnd_stmt_attr, mode_p
        ) as ::core::ffi::c_uint
    {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
            && (*(*(*stmt).stmt).m)
                .get_error_no
                .expect("non-null function pointer")((*stmt).stmt)
                != 0
        {
            php_mysqli_report_error(
                (*(*(*stmt).stmt).m)
                    .get_sqlstate
                    .expect("non-null function pointer")((*stmt).stmt),
                (*(*(*stmt).stmt).m)
                    .get_error_no
                    .expect("non-null function pointer")((*stmt).stmt)
                    as ::core::ffi::c_int,
                (*(*(*stmt).stmt).m)
                    .get_error_str
                    .expect("non-null function pointer")((*stmt).stmt),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_attr_get(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut value: ::core::ffi::c_ulong = 0 as ::core::ffi::c_ulong;
    let mut attr: zend_long = 0;
    let mut rc: ::core::ffi::c_int = 0;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"Ol\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
        &raw mut attr,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    rc = (*(*(*stmt).stmt).m)
        .get_attribute
        .expect("non-null function pointer")(
        (*stmt).stmt,
        attr as mysqlnd_stmt_attr,
        &raw mut value as *mut ::core::ffi::c_void,
    ) as ::core::ffi::c_int;
    if php_zend_type_core::value_is_nonzero(rc) {
        zend_argument_value_error(
            (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
                2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
            } else {
                2 as ::core::ffi::c_int
            }) as uint32_t,
            b"must be either MYSQLI_STMT_ATTR_UPDATE_MAX_LENGTH or MYSQLI_STMT_ATTR_CURSOR_TYPE\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if attr == STMT_ATTR_UPDATE_MAX_LENGTH as ::core::ffi::c_int as zend_long {
        value = (php_zend_type_core::value_is_nonzero(value)) as ::core::ffi::c_ulong;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = value as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_errno(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_INITIALIZED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = (*(*(*stmt).stmt).m)
        .get_error_no
        .expect("non-null function pointer")((*stmt).stmt) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_error(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_INITIALIZED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut _s: *const ::core::ffi::c_char =
        (*(*(*stmt).stmt).m)
            .get_error_str
            .expect("non-null function pointer")((*stmt).stmt);
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_init(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut mysqli_resource: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = _ecalloc(1 as size_t, ::core::mem::size_of::<MY_STMT>() as size_t) as *mut MY_STMT;
    (*stmt).stmt = (*(*(*(*mysql).mysql).data).m)
        .stmt_init
        .expect("non-null function pointer")((*(*mysql).mysql).data);
    if php_zend_type_core::ptr_is_absent((*stmt).stmt.is_null()) {
        _efree(stmt as *mut ::core::ffi::c_void);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    mysqli_resource = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<MYSQLI_RESOURCE>() as size_t,
    ) as *mut MYSQLI_RESOURCE;
    (*mysqli_resource).status = MYSQLI_STATUS_INITIALIZED;
    (*mysqli_resource).ptr = stmt as *mut ::core::ffi::c_void;
    let mut __z: *mut zval = return_value;
    (*__z).value.obj = mysqli_objects_new(mysqli_stmt_class_entry) as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    let ref mut fresh7 =
        (*php_mysqli_fetch_object((*return_value).value.obj as *mut zend_object)).ptr;
    *fresh7 = mysqli_resource as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_prepare(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut query: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut query_len: size_t = 0;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"Os\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
        &raw mut query,
        &raw mut query_len,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_INITIALIZED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if (*(*(*stmt).stmt).m)
        .prepare
        .expect("non-null function pointer")((*stmt).stmt, query, query_len) as u64
        != 0
    {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
            && (*(*(*stmt).stmt).m)
                .get_error_no
                .expect("non-null function pointer")((*stmt).stmt)
                != 0
        {
            php_mysqli_report_error(
                (*(*(*stmt).stmt).m)
                    .get_sqlstate
                    .expect("non-null function pointer")((*stmt).stmt),
                (*(*(*stmt).stmt).m)
                    .get_error_no
                    .expect("non-null function pointer")((*stmt).stmt)
                    as ::core::ffi::c_int,
                (*(*(*stmt).stmt).m)
                    .get_error_str
                    .expect("non-null function pointer")((*stmt).stmt),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut intern_0: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    (*((*intern_0).ptr as *mut MYSQLI_RESOURCE)).status = MYSQLI_STATUS_VALID;
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_result_metadata(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut result: *mut MYSQLND_RES = ::core::ptr::null_mut::<MYSQLND_RES>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut mysqli_resource: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    result = (*(*(*stmt).stmt).m)
        .get_result_metadata
        .expect("non-null function pointer")((*stmt).stmt);
    if php_zend_type_core::ptr_is_absent(result.is_null()) {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
            && (*(*(*stmt).stmt).m)
                .get_error_no
                .expect("non-null function pointer")((*stmt).stmt)
                != 0
        {
            php_mysqli_report_error(
                (*(*(*stmt).stmt).m)
                    .get_sqlstate
                    .expect("non-null function pointer")((*stmt).stmt),
                (*(*(*stmt).stmt).m)
                    .get_error_no
                    .expect("non-null function pointer")((*stmt).stmt)
                    as ::core::ffi::c_int,
                (*(*(*stmt).stmt).m)
                    .get_error_str
                    .expect("non-null function pointer")((*stmt).stmt),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    mysqli_resource = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<MYSQLI_RESOURCE>() as size_t,
    ) as *mut MYSQLI_RESOURCE;
    (*mysqli_resource).ptr = result as *mut ::core::ffi::c_void;
    (*mysqli_resource).status = MYSQLI_STATUS_VALID;
    let mut __z: *mut zval = return_value;
    (*__z).value.obj = mysqli_objects_new(mysqli_result_class_entry) as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    let ref mut fresh8 =
        (*php_mysqli_fetch_object((*return_value).value.obj as *mut zend_object)).ptr;
    *fresh8 = mysqli_resource as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_store_result(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if if (*(*(*stmt).stmt).m)
        .get_field_count
        .expect("non-null function pointer")((*stmt).stmt)
        == 0
    {
        PASS as ::core::ffi::c_int
    } else if !(*(*(*stmt).stmt).m)
        .store_result
        .expect("non-null function pointer")((*stmt).stmt)
    .is_null()
    {
        PASS as ::core::ffi::c_int
    } else {
        FAIL as ::core::ffi::c_int
    } != 0
    {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
            && (*(*(*stmt).stmt).m)
                .get_error_no
                .expect("non-null function pointer")((*stmt).stmt)
                != 0
        {
            php_mysqli_report_error(
                (*(*(*stmt).stmt).m)
                    .get_sqlstate
                    .expect("non-null function pointer")((*stmt).stmt),
                (*(*(*stmt).stmt).m)
                    .get_error_no
                    .expect("non-null function pointer")((*stmt).stmt)
                    as ::core::ffi::c_int,
                (*(*(*stmt).stmt).m)
                    .get_error_str
                    .expect("non-null function pointer")((*stmt).stmt),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_stmt_sqlstate(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut MY_STMT = ::core::ptr::null_mut::<MY_STMT>();
    let mut mysql_stmt: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_stmt,
        mysqli_stmt_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_stmt).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    stmt = (*my_res).ptr as *mut MY_STMT;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut _s: *const ::core::ffi::c_char =
        (*(*(*stmt).stmt).m)
            .get_sqlstate
            .expect("non-null function pointer")((*stmt).stmt);
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_store_result(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut result: *mut MYSQLND_RES = ::core::ptr::null_mut::<MYSQLND_RES>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut mysqli_resource: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut flags: zend_long = 0 as zend_long;
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
        &raw mut flags,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT
        && php_zend_type_core::value_is_one((*execute_data).This.u2.num_args)
        || (*execute_data).This.u2.num_args == 2 as uint32_t
    {
        zend_error(
            E_DEPRECATED,
            b"Passing the $mode parameter is deprecated since 8.4, as it has been ignored since 8.1\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return;
        }
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    result = (*(*(*(*mysql).mysql).data).m)
        .store_result
        .expect("non-null function pointer")((*(*mysql).mysql).data);
    if php_zend_type_core::ptr_is_absent(result.is_null()) {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
            && (*(*(*(*mysql).mysql).data).m)
                .get_error_no
                .expect("non-null function pointer")((*(*mysql).mysql).data)
                != 0
        {
            php_mysqli_report_error(
                (*(*(*(*mysql).mysql).data).m)
                    .get_sqlstate
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_no
                    .expect("non-null function pointer")((*(*mysql).mysql).data)
                    as ::core::ffi::c_int,
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_str
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_INDEX as zend_long) {
        php_mysqli_report_index(
            b"from previous query\0" as *const u8 as *const ::core::ffi::c_char,
            (*(*(*(*mysql).mysql).data).m)
                .get_server_status
                .expect("non-null function pointer")((*(*mysql).mysql).data),
        );
    }
    mysqli_resource = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<MYSQLI_RESOURCE>() as size_t,
    ) as *mut MYSQLI_RESOURCE;
    (*mysqli_resource).ptr = result as *mut ::core::ffi::c_void;
    (*mysqli_resource).status = MYSQLI_STATUS_VALID;
    let mut __z: *mut zval = return_value;
    (*__z).value.obj = mysqli_objects_new(mysqli_result_class_entry) as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    let ref mut fresh9 =
        (*php_mysqli_fetch_object((*return_value).value.obj as *mut zend_object)).ptr;
    *fresh9 = mysqli_resource as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_thread_id(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = (*(*(*(*mysql).mysql).data).m)
        .get_thread_id
        .expect("non-null function pointer")((*(*mysql).mysql).data)
        as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_thread_safe(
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
    (*return_value).u1.type_info = (if 1 as ::core::ffi::c_int != 0 {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_use_result(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut result: *mut MYSQLND_RES = ::core::ptr::null_mut::<MYSQLND_RES>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut mysqli_resource: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    result = (*(*(*(*mysql).mysql).data).m)
        .use_result
        .expect("non-null function pointer")((*(*mysql).mysql).data);
    if php_zend_type_core::ptr_is_absent(result.is_null()) {
        if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_ERROR as zend_long)
            && (*(*(*(*mysql).mysql).data).m)
                .get_error_no
                .expect("non-null function pointer")((*(*mysql).mysql).data)
                != 0
        {
            php_mysqli_report_error(
                (*(*(*(*mysql).mysql).data).m)
                    .get_sqlstate
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_no
                    .expect("non-null function pointer")((*(*mysql).mysql).data)
                    as ::core::ffi::c_int,
                (*(*(*(*mysql).mysql).data).m)
                    .get_error_str
                    .expect("non-null function pointer")((*(*mysql).mysql).data),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::flags_any_set(mysqli_globals.report_mode, MYSQLI_REPORT_INDEX as zend_long) {
        php_mysqli_report_index(
            b"from previous query\0" as *const u8 as *const ::core::ffi::c_char,
            (*(*(*(*mysql).mysql).data).m)
                .get_server_status
                .expect("non-null function pointer")((*(*mysql).mysql).data),
        );
    }
    mysqli_resource = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<MYSQLI_RESOURCE>() as size_t,
    ) as *mut MYSQLI_RESOURCE;
    (*mysqli_resource).ptr = result as *mut ::core::ffi::c_void;
    (*mysqli_resource).status = MYSQLI_STATUS_VALID;
    let mut __z: *mut zval = return_value;
    (*__z).value.obj = mysqli_objects_new(mysqli_result_class_entry) as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    let ref mut fresh10 =
        (*php_mysqli_fetch_object((*return_value).value.obj as *mut zend_object)).ptr;
    *fresh10 = mysqli_resource as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mysqli_warning_count(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mysql: *mut MY_MYSQL = ::core::ptr::null_mut::<MY_MYSQL>();
    let mut mysql_link: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_method_parameters(
        (*execute_data).This.u2.num_args,
        (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int == IS_OBJECT {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        }),
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mysql_link,
        mysqli_link_class_entry,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut my_res: *mut MYSQLI_RESOURCE = ::core::ptr::null_mut::<MYSQLI_RESOURCE>();
    let mut intern: *mut mysqli_object =
        php_mysqli_fetch_object((*mysql_link).value.obj as *mut zend_object);
    my_res = (*intern).ptr as *mut MYSQLI_RESOURCE;
    if php_zend_type_core::ptr_is_absent(my_res.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    mysql = (*my_res).ptr as *mut MY_MYSQL;
    if ((*my_res).status as ::core::ffi::c_uint)
        < MYSQLI_STATUS_VALID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).zo.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*mysql).mysql.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is not fully initialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*mysql_link).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = (*(*(*(*mysql).mysql).data).m)
        .get_warning_count
        .expect("non-null function pointer")((*(*mysql).mysql).data)
        as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
pub const MYSQLI_NUM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const MYSQLI_REPORT_ERROR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const MYSQLI_REPORT_INDEX: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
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
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_array_is_list(mut array: *const zend_array) -> bool {
    let mut expected_idx: zend_ulong = 0 as zend_ulong;
    let mut num_idx: zend_ulong = 0;
    let mut str_idx: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_hash_num_elements(array as *const HashTable) == 0 as uint32_t {
        return 1 as ::core::ffi::c_int != 0;
    }
    if php_zend_type_core::flags_any_set((*array).u.flags, HASH_FLAG_PACKED as uint32_t) {
        if (*array).nNumUsed == (*array).nNumOfElements {
            return 1 as ::core::ffi::c_int != 0;
        }
        let mut __ht: *const HashTable = array as *const HashTable;
        let mut _idx: zend_ulong = 0 as zend_ulong;
        let mut _z: *mut zval = (*__ht)
            .c2rust_unnamed
            .arPacked
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *mut zval = (*__ht)
            .c2rust_unnamed
            .arPacked
            .offset((*__ht).nNumUsed as isize);
        while _z != _end {
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                num_idx = _idx;
                let fresh0 = expected_idx;
                expected_idx = expected_idx.wrapping_add(1);
                if num_idx != fresh0 {
                    return 0 as ::core::ffi::c_int != 0;
                }
            }
            _z = _z.offset(1);
            _idx = _idx.wrapping_add(1);
        }
    } else {
        let mut __ht_0: *const HashTable = array as *const HashTable;
        let mut _p: *mut Bucket = (*__ht_0)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_0: *const Bucket = (*__ht_0)
            .c2rust_unnamed
            .arData
            .offset((*__ht_0).nNumUsed as isize);
        while _p != _end_0 as *mut Bucket {
            let mut _z_0: *mut zval = &raw mut (*_p).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_0 = (*_z_0).value.zv;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                num_idx = (*_p).h;
                str_idx = (*_p).key as *mut zend_string;
                if php_zend_type_core::ptr_is_present(str_idx.is_null()) || {
                    let fresh1 = expected_idx;
                    expected_idx = expected_idx.wrapping_add(1);
                    num_idx != fresh1
                } {
                    return 0 as ::core::ffi::c_int != 0;
                }
            }
            _p = _p.offset(1);
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);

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
pub struct st_mysqlnd_packet_row {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct st_mysqlnd_packet_cached_sha2_result {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct st_mysqlnd_packet_sha256_pk_request_response {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct st_mysqlnd_packet_sha256_pk_request {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct st_mysqlnd_packet_chg_user_resp {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct st_mysqlnd_packet_prepare_response {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct st_mysqlnd_packet_stats {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct st_mysqlnd_packet_res_field {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct st_mysqlnd_packet_rset_header {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct st_mysqlnd_packet_eof {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct st_mysqlnd_packet_command {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct st_mysqlnd_packet_ok {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct st_mysqlnd_packet_change_auth_response {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct st_mysqlnd_packet_auth_response {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct st_mysqlnd_packet_auth {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct st_mysqlnd_packet_greet {
    _private: [u8; 0],
}
