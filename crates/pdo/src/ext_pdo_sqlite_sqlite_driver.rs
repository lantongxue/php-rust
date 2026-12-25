extern "C" {









    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strncpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_type_error(format: *const ::core::ffi::c_char, ...);
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_zval_value_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_release_fcall_info_cache(fcc: *mut zend_fcall_info_cache);
    fn add_next_index_long(arg: *mut zval, n: zend_long) -> zend_result;
    fn add_next_index_string(arg: *mut zval, str: *const ::core::ffi::c_char) -> zend_result;
    fn zend_fcall_info_init(
        callable: *mut zval,
        check_flags: uint32_t,
        fci: *mut zend_fcall_info,
        fcc: *mut zend_fcall_info_cache,
        callable_name: *mut *mut zend_string,
        error: *mut *mut ::core::ffi::c_char,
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
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_parse_arg_long_slow(arg: *const zval, dest: *mut zend_long, arg_num: uint32_t) -> bool;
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
    fn zend_flf_parse_arg_long_slow(
        arg: *const zval,
        dest: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_calloc(nmemb: size_t, len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_strdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_get_gc_buffer_grow(gc_buffer: *mut zend_get_gc_buffer);
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn _try_convert_to_string(op: *mut zval) -> bool;
    fn zend_i64_to_str(num: int64_t) -> *mut zend_string;
    static mut executor_globals: zend_executor_globals;
    fn get_active_function_or_method_name() -> *mut zend_string;
    fn zend_objects_store_del(object: *mut zend_object);
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    static mut core_globals: _php_core_globals;
    fn expand_filepath(
        filepath: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn php_check_open_basedir(path: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn php_pdo_get_exception() -> *mut zend_class_entry;
    fn pdo_get_long_param(lval: *mut zend_long, value: *const zval) -> bool;
    fn pdo_throw_exception(
        driver_errcode: ::core::ffi::c_uint,
        driver_errmsg: *mut ::core::ffi::c_char,
        pdo_error: *mut pdo_error_type,
    );
    fn sqlite3_libversion() -> *const ::core::ffi::c_char;
    fn sqlite3_close_v2(_: *mut sqlite3) -> ::core::ffi::c_int;
    fn sqlite3_exec(
        _: *mut sqlite3,
        sql: *const ::core::ffi::c_char,
        callback: Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                ::core::ffi::c_int,
                *mut *mut ::core::ffi::c_char,
                *mut *mut ::core::ffi::c_char,
            ) -> ::core::ffi::c_int,
        >,
        _: *mut ::core::ffi::c_void,
        errmsg: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn sqlite3_extended_result_codes(
        _: *mut sqlite3,
        onoff: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn sqlite3_last_insert_rowid(_: *mut sqlite3) -> sqlite3_int64;
    fn sqlite3_changes(_: *mut sqlite3) -> ::core::ffi::c_int;
    fn sqlite3_busy_timeout(_: *mut sqlite3, ms: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn sqlite3_snprintf(
        _: ::core::ffi::c_int,
        _: *mut ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
        ...
    ) -> *mut ::core::ffi::c_char;
    fn sqlite3_set_authorizer(
        _: *mut sqlite3,
        xAuth: Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                ::core::ffi::c_int,
                *const ::core::ffi::c_char,
                *const ::core::ffi::c_char,
                *const ::core::ffi::c_char,
                *const ::core::ffi::c_char,
            ) -> ::core::ffi::c_int,
        >,
        pUserData: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn sqlite3_open_v2(
        filename: *const ::core::ffi::c_char,
        ppDb: *mut *mut sqlite3,
        flags: ::core::ffi::c_int,
        zVfs: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn sqlite3_errcode(db: *mut sqlite3) -> ::core::ffi::c_int;
    fn sqlite3_errmsg(_: *mut sqlite3) -> *const ::core::ffi::c_char;
    fn sqlite3_prepare_v2(
        db: *mut sqlite3,
        zSql: *const ::core::ffi::c_char,
        nByte: ::core::ffi::c_int,
        ppStmt: *mut *mut sqlite3_stmt,
        pzTail: *mut *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn sqlite3_create_function(
        db: *mut sqlite3,
        zFunctionName: *const ::core::ffi::c_char,
        nArg: ::core::ffi::c_int,
        eTextRep: ::core::ffi::c_int,
        pApp: *mut ::core::ffi::c_void,
        xFunc: Option<
            unsafe extern "C" fn(
                *mut sqlite3_context,
                ::core::ffi::c_int,
                *mut *mut sqlite3_value,
            ) -> (),
        >,
        xStep: Option<
            unsafe extern "C" fn(
                *mut sqlite3_context,
                ::core::ffi::c_int,
                *mut *mut sqlite3_value,
            ) -> (),
        >,
        xFinal: Option<unsafe extern "C" fn(*mut sqlite3_context) -> ()>,
    ) -> ::core::ffi::c_int;
    fn sqlite3_value_double(_: *mut sqlite3_value) -> ::core::ffi::c_double;
    fn sqlite3_value_int64(_: *mut sqlite3_value) -> sqlite3_int64;
    fn sqlite3_value_text(_: *mut sqlite3_value) -> *const ::core::ffi::c_uchar;
    fn sqlite3_value_bytes(_: *mut sqlite3_value) -> ::core::ffi::c_int;
    fn sqlite3_value_type(_: *mut sqlite3_value) -> ::core::ffi::c_int;
    fn sqlite3_aggregate_context(
        _: *mut sqlite3_context,
        nBytes: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn sqlite3_user_data(_: *mut sqlite3_context) -> *mut ::core::ffi::c_void;
    fn sqlite3_result_double(_: *mut sqlite3_context, _: ::core::ffi::c_double);
    fn sqlite3_result_error(
        _: *mut sqlite3_context,
        _: *const ::core::ffi::c_char,
        _: ::core::ffi::c_int,
    );
    fn sqlite3_result_int64(_: *mut sqlite3_context, _: sqlite3_int64);
    fn sqlite3_result_null(_: *mut sqlite3_context);
    fn sqlite3_result_text(
        _: *mut sqlite3_context,
        _: *const ::core::ffi::c_char,
        _: ::core::ffi::c_int,
        _: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    );
    fn sqlite3_create_collation(
        _: *mut sqlite3,
        zName: *const ::core::ffi::c_char,
        eTextRep: ::core::ffi::c_int,
        pArg: *mut ::core::ffi::c_void,
        xCompare: Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                ::core::ffi::c_int,
                *const ::core::ffi::c_void,
                ::core::ffi::c_int,
                *const ::core::ffi::c_void,
            ) -> ::core::ffi::c_int,
        >,
    ) -> ::core::ffi::c_int;
    fn sqlite3_get_autocommit(_: *mut sqlite3) -> ::core::ffi::c_int;
    fn pdo_sqlite_scanner(s: *mut pdo_scanner_t) -> ::core::ffi::c_int;
    static sqlite_stmt_methods: pdo_stmt_methods;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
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

impl _pdo_dbh_t {
    pub fn is_persistent(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 0) & 1) != 0
    }
    pub fn set_is_persistent(&mut self, value: bool) {
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 0)) | ((value as u8 & 1) << 0);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
    pub fn auto_commit(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 1) & 1) != 0
    }
    pub fn set_auto_commit(&mut self, value: bool) {
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 1)) | ((value as u8 & 1) << 1);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
    pub fn is_closed(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 2) & 1) != 0
    }
    pub fn set_is_closed(&mut self, value: bool) {
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 2)) | ((value as u8 & 1) << 2);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
    pub fn alloc_own_columns(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 3) & 1) != 0
    }
    pub fn set_alloc_own_columns(&mut self, value: bool) {
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 3)) | ((value as u8 & 1) << 3);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
    pub fn in_txn(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 4) & 1) != 0
    }
    pub fn set_in_txn(&mut self, value: bool) {
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 4)) | ((value as u8 & 1) << 4);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
    pub fn stringify(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 5) & 1) != 0
    }
    pub fn set_stringify(&mut self, value: bool) {
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 5)) | ((value as u8 & 1) << 5);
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

impl _pdo_stmt_t {
    pub fn executed(&self) -> uint16_t {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 0) & 1) as uint16_t
    }
    pub fn set_executed(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(1 << 0)) | ((value as u16 & 1) << 0);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
    pub fn in_fetch(&self) -> uint16_t {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 1) & 1) as uint16_t
    }
    pub fn set_in_fetch(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(1 << 1)) | ((value as u16 & 1) << 1);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
    pub fn supports_placeholders(&self) -> uint16_t {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 2) & 3) as uint16_t
    }
    pub fn set_supports_placeholders(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(3 << 2)) | ((value as u16 & 3) << 2);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
    pub fn in_param_event(&self) -> uint16_t {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 4) & 1) as uint16_t
    }
    pub fn set_in_param_event(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(1 << 4)) | ((value as u16 & 1) << 4);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
    pub fn execute_incomplete(&self) -> uint16_t {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 5) & 1) as uint16_t
    }
    pub fn set_execute_incomplete(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(1 << 5)) | ((value as u16 & 1) << 5);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
    pub fn reserved(&self) -> uint16_t {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 6) & 1023) as uint16_t
    }
    pub fn set_reserved(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(1023 << 6)) | ((value as u16 & 1023) << 6);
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
pub type pdo_stmt_cursor_closer_func =
    Option<unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int>;
pub type pdo_stmt_next_rowset_func =
    Option<unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int>;
pub type pdo_stmt_get_column_meta_func =
    Option<unsafe extern "C" fn(*mut pdo_stmt_t, zend_long, *mut zval) -> ::core::ffi::c_int>;
pub type pdo_stmt_get_attr_func =
    Option<unsafe extern "C" fn(*mut pdo_stmt_t, zend_long, *mut zval) -> ::core::ffi::c_int>;
pub type pdo_stmt_set_attr_func =
    Option<unsafe extern "C" fn(*mut pdo_stmt_t, zend_long, *mut zval) -> ::core::ffi::c_int>;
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
pub type pdo_stmt_describe_col_func =
    Option<unsafe extern "C" fn(*mut pdo_stmt_t, ::core::ffi::c_int) -> ::core::ffi::c_int>;
pub type pdo_stmt_fetch_func = Option<
    unsafe extern "C" fn(*mut pdo_stmt_t, pdo_fetch_orientation, zend_long) -> ::core::ffi::c_int,
>;
pub type pdo_fetch_orientation = ::core::ffi::c_uint;
pub const PDO_FETCH_ORI_REL: pdo_fetch_orientation = 5;
pub const PDO_FETCH_ORI_ABS: pdo_fetch_orientation = 4;
pub const PDO_FETCH_ORI_LAST: pdo_fetch_orientation = 3;
pub const PDO_FETCH_ORI_FIRST: pdo_fetch_orientation = 2;
pub const PDO_FETCH_ORI_PRIOR: pdo_fetch_orientation = 1;
pub const PDO_FETCH_ORI_NEXT: pdo_fetch_orientation = 0;
pub type pdo_stmt_execute_func =
    Option<unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int>;
pub type pdo_stmt_dtor_func = Option<unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_driver_t {
    pub driver_name: *const ::core::ffi::c_char,
    pub driver_name_len: size_t,
    pub api_version: zend_ulong,
    pub db_handle_factory:
        Option<unsafe extern "C" fn(*mut pdo_dbh_t, *mut zval) -> ::core::ffi::c_int>,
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
pub type pdo_dbh_sql_scanner =
    Option<unsafe extern "C" fn(*mut pdo_scanner_t) -> ::core::ffi::c_int>;
pub type pdo_scanner_t = _pdo_scanner_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _pdo_scanner_t {
    pub ptr: *const ::core::ffi::c_char,
    pub cur: *const ::core::ffi::c_char,
    pub tok: *const ::core::ffi::c_char,
    pub end: *const ::core::ffi::c_char,
}
pub type pdo_dbh_get_gc_func =
    Option<unsafe extern "C" fn(*mut pdo_dbh_t, *mut zend_get_gc_buffer) -> ()>;
pub type pdo_dbh_txn_func = Option<unsafe extern "C" fn(*mut pdo_dbh_t) -> bool>;
pub type pdo_dbh_request_shutdown = Option<unsafe extern "C" fn(*mut pdo_dbh_t) -> ()>;
pub type pdo_dbh_get_driver_methods_func =
    Option<unsafe extern "C" fn(*mut pdo_dbh_t, ::core::ffi::c_int) -> *const zend_function_entry>;
pub type pdo_dbh_check_liveness_func = Option<unsafe extern "C" fn(*mut pdo_dbh_t) -> zend_result>;
pub type pdo_dbh_get_attr_func =
    Option<unsafe extern "C" fn(*mut pdo_dbh_t, zend_long, *mut zval) -> ::core::ffi::c_int>;
pub type pdo_dbh_fetch_error_func =
    Option<unsafe extern "C" fn(*mut pdo_dbh_t, *mut pdo_stmt_t, *mut zval) -> ()>;
pub type pdo_dbh_last_id_func =
    Option<unsafe extern "C" fn(*mut pdo_dbh_t, *const zend_string) -> *mut zend_string>;
pub type pdo_dbh_set_attr_func =
    Option<unsafe extern "C" fn(*mut pdo_dbh_t, zend_long, *mut zval) -> bool>;
pub type pdo_dbh_quote_func = Option<
    unsafe extern "C" fn(*mut pdo_dbh_t, *const zend_string, pdo_param_type) -> *mut zend_string,
>;
pub type pdo_dbh_do_func =
    Option<unsafe extern "C" fn(*mut pdo_dbh_t, *const zend_string) -> zend_long>;
pub type pdo_dbh_prepare_func = Option<
    unsafe extern "C" fn(*mut pdo_dbh_t, *mut zend_string, *mut pdo_stmt_t, *mut zval) -> bool,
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
pub type pdo_error_mode = ::core::ffi::c_uint;
pub const PDO_ERRMODE_EXCEPTION: pdo_error_mode = 2;
pub const PDO_ERRMODE_WARNING: pdo_error_mode = 1;
pub const PDO_ERRMODE_SILENT: pdo_error_mode = 0;
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
pub const PDO_DBH_DRIVER_METHOD_KIND__MAX: C2RustUnnamed_18 = 2;
pub const PDO_DBH_DRIVER_METHOD_KIND_STMT: C2RustUnnamed_18 = 1;
pub const PDO_DBH_DRIVER_METHOD_KIND_DBH: C2RustUnnamed_18 = 0;
pub type pdo_placeholder_support = ::core::ffi::c_uint;
pub const PDO_PLACEHOLDER_POSITIONAL: pdo_placeholder_support = 2;
pub const PDO_PLACEHOLDER_NAMED: pdo_placeholder_support = 1;
pub const PDO_PLACEHOLDER_NONE: pdo_placeholder_support = 0;
pub type pdo_sqlite_transaction_mode = ::core::ffi::c_uint;
pub const PDO_SQLITE_TRANSACTION_MODE_EXCLUSIVE: pdo_sqlite_transaction_mode = 2;
pub const PDO_SQLITE_TRANSACTION_MODE_IMMEDIATE: pdo_sqlite_transaction_mode = 1;
pub const PDO_SQLITE_TRANSACTION_MODE_DEFERRED: pdo_sqlite_transaction_mode = 0;
pub type sqlite_int64 = ::core::ffi::c_longlong;
pub type sqlite3_int64 = sqlite_int64;
pub type sqlite3_destructor_type = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_sqlite_error_info {
    pub file: *const ::core::ffi::c_char,
    pub line: ::core::ffi::c_int,
    pub errcode: ::core::ffi::c_uint,
    pub errmsg: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_sqlite_func {
    pub next: *mut pdo_sqlite_func,
    pub argc: ::core::ffi::c_int,
    pub funcname: *mut zend_string,
    pub func: zend_fcall_info_cache,
    pub step: zend_fcall_info_cache,
    pub fini: zend_fcall_info_cache,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_sqlite_collation {
    pub next: *mut pdo_sqlite_collation,
    pub name: *mut zend_string,
    pub callback: zend_fcall_info_cache,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_sqlite_db_handle {
    pub db: *mut sqlite3,
    pub einfo: pdo_sqlite_error_info,
    pub funcs: *mut pdo_sqlite_func,
    pub collations: *mut pdo_sqlite_collation,
    pub authorizer_fcc: zend_fcall_info_cache,
    pub transaction_mode: pdo_sqlite_transaction_mode,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_sqlite_stmt {
    pub H: *mut pdo_sqlite_db_handle,
    pub stmt: *mut sqlite3_stmt,
                pub pre_fetched_done_stepping: [u8; 1],
        pub c2rust_padding: [u8; 7],
}

impl pdo_sqlite_stmt {
    pub fn pre_fetched(&self) -> ::core::ffi::c_uint {
        ((u8::from_le_bytes(self.pre_fetched_done_stepping) >> 0) & 1) as ::core::ffi::c_uint
    }
    pub fn set_pre_fetched(&mut self, value: ::core::ffi::c_uint) {
        let mut bits = u8::from_le_bytes(self.pre_fetched_done_stepping);
        bits = (bits & !(1 << 0)) | ((value as u8 & 1) << 0);
        self.pre_fetched_done_stepping = bits.to_le_bytes();
    }
    pub fn done(&self) -> ::core::ffi::c_uint {
        ((u8::from_le_bytes(self.pre_fetched_done_stepping) >> 1) & 1) as ::core::ffi::c_uint
    }
    pub fn set_done(&mut self, value: ::core::ffi::c_uint) {
        let mut bits = u8::from_le_bytes(self.pre_fetched_done_stepping);
        bits = (bits & !(1 << 1)) | ((value as u8 & 1) << 1);
        self.pre_fetched_done_stepping = bits.to_le_bytes();
    }
    pub fn stepping(&self) -> ::core::ffi::c_uint {
        ((u8::from_le_bytes(self.pre_fetched_done_stepping) >> 2) & 1) as ::core::ffi::c_uint
    }
    pub fn set_stepping(&mut self, value: ::core::ffi::c_uint) {
        let mut bits = u8::from_le_bytes(self.pre_fetched_done_stepping);
        bits = (bits & !(1 << 2)) | ((value as u8 & 1) << 2);
        self.pre_fetched_done_stepping = bits.to_le_bytes();
    }
}
pub type pdo_sqlite_create_collation_callback = unsafe extern "C" fn(
    *mut ::core::ffi::c_void,
    ::core::ffi::c_int,
    *const ::core::ffi::c_void,
    ::core::ffi::c_int,
    *const ::core::ffi::c_void,
) -> ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct aggregate_context {
    pub val: zval,
    pub row: zend_long,
}
pub const PDO_SQLITE_ATTR_TRANSACTION_MODE: C2RustUnnamed_19 = 1005;
pub const PDO_SQLITE_ATTR_EXTENDED_RESULT_CODES: C2RustUnnamed_19 = 1002;
pub const PDO_SQLITE_ATTR_OPEN_FLAGS: C2RustUnnamed_19 = 1000;
pub type C2RustUnnamed_19 = ::core::ffi::c_uint;
pub const PDO_SQLITE_ATTR_EXPLAIN_STATEMENT: C2RustUnnamed_19 = 1004;
pub const PDO_SQLITE_ATTR_BUSY_STATEMENT: C2RustUnnamed_19 = 1003;
pub const PDO_SQLITE_ATTR_READONLY_STATEMENT: C2RustUnnamed_19 = 1001;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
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
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const GC_REFERENCE: ::core::ffi::c_int = IS_REFERENCE | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_REFERENCE_EX: ::core::ffi::c_int = IS_REFERENCE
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
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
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
    if ((*fcc).function_handler == &raw mut executor_globals.trampoline) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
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
            } else if ::core::mem::size_of::<zend_function>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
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
        (*(*fcc).function_handler).common.function_name = ::core::ptr::null_mut::<zend_string>();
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
        & ((1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int) as uint32_t
        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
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
            } else if ::core::mem::size_of::<zend_function>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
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
#[inline(always)]
unsafe extern "C" fn zend_str_has_nul_byte(mut str: *const zend_string) -> bool {
    return (*str).len != strlen(&raw const (*str).val as *const ::core::ffi::c_char);
}
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CALLBACK: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CALLBACK_OR_NULL: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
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
    if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = (*arg).value.lval;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = 1 as ::core::ffi::c_int != 0;
        *dest = 0 as zend_long;
    } else if frameless {
        return zend_flf_parse_arg_long_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_long_slow(arg, dest, arg_num);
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
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = (*arg).value.str_0 as *mut zend_string;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *dest = ::core::ptr::null_mut::<zend_string>();
    } else if frameless {
        return zend_flf_parse_arg_str_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_str_slow(arg, dest, arg_num);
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
unsafe extern "C" fn zend_parse_arg_func(
    mut arg: *mut zval,
    mut dest_fci: *mut zend_fcall_info,
    mut dest_fcc: *mut zend_fcall_info_cache,
    mut check_null: bool,
    mut error: *mut *mut ::core::ffi::c_char,
    mut free_trampoline: bool,
) -> bool {
    if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        (*dest_fci).size = 0 as size_t;
        (*dest_fcc).function_handler = ::core::ptr::null_mut::<zend_function>();
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    } else if (zend_fcall_info_init(
        arg,
        0 as uint32_t,
        dest_fci,
        dest_fcc,
        ::core::ptr::null_mut::<*mut zend_string>(),
        error,
    ) as ::core::ffi::c_int
        != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    if free_trampoline {
        zend_release_fcall_info_cache(dest_fcc);
    }
    return 1 as ::core::ffi::c_int != 0;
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
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if zval_gc_flags((*s).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                != 0
            {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            };
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_get_gc_buffer_add_obj(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut obj: *mut zend_object,
) {
    if ((*gc_buffer).cur == (*gc_buffer).end) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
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
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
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
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
                as uint32_t)
        == 0 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        gc_possible_root(obj as *mut zend_refcounted);
    }
}
pub const PDO_DRIVER_API: ::core::ffi::c_int = 20240423 as ::core::ffi::c_int;
pub const PDO_ERR_NONE: [::core::ffi::c_char; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"00000\0") };
#[inline]
unsafe extern "C" fn pdo_attr_lval(
    mut options: *mut zval,
    mut option_name: ::core::ffi::c_uint,
    mut defval: zend_long,
) -> zend_long {
    let mut v: *mut zval = ::core::ptr::null_mut::<zval>();
    if php_zend_type_core::ptr_is_present(options.is_null()) && {
        v = zend_hash_index_find((*options).value.arr, option_name as zend_ulong) as *mut zval;
        php_zend_type_core::ptr_is_present(v.is_null())
    } {
        return zval_get_long(v);
    }
    return defval;
}
#[inline]
unsafe extern "C" fn php_pdo_dbh_fetch_inner(mut obj: *mut zend_object) -> *mut pdo_dbh_t {
    return (*((obj as *mut ::core::ffi::c_char).offset(-(8 as ::core::ffi::c_ulong as isize))
        as *mut pdo_dbh_object_t))
        .inner;
}
pub const SQLITE_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SQLITE_ERROR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SQLITE_INTERRUPT: ::core::ffi::c_uint = 9 as ::core::ffi::c_uint;
pub const SQLITE_NOTFOUND: ::core::ffi::c_uint = 12 as ::core::ffi::c_uint;
pub const SQLITE_TOOBIG: ::core::ffi::c_uint = 18 as ::core::ffi::c_uint;
pub const SQLITE_CONSTRAINT: ::core::ffi::c_uint = 19 as ::core::ffi::c_uint;
pub const SQLITE_NOLFS: ::core::ffi::c_uint = 22 as ::core::ffi::c_uint;
pub const SQLITE_OPEN_READWRITE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const SQLITE_OPEN_CREATE: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const SQLITE_OPEN_URI: ::core::ffi::c_int = 0x40 as ::core::ffi::c_int;
pub const SQLITE_DENY: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SQLITE_IGNORE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SQLITE_ATTACH: ::core::ffi::c_int = 24 as ::core::ffi::c_int;
pub const SQLITE_INTEGER: ::core::ffi::c_int = 1;
pub const SQLITE_FLOAT: ::core::ffi::c_int = 2;
pub const SQLITE_BLOB: ::core::ffi::c_int = 4;
pub const SQLITE_NULL: ::core::ffi::c_int = 5;
pub const SQLITE3_TEXT: ::core::ffi::c_int = 3;
pub const SQLITE_UTF8: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn _pdo_sqlite_error(
    mut dbh: *mut pdo_dbh_t,
    mut stmt: *mut pdo_stmt_t,
    mut file: *const ::core::ffi::c_char,
    mut line: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut H: *mut pdo_sqlite_db_handle = (*dbh).driver_data as *mut pdo_sqlite_db_handle;
    let mut pdo_err: *mut pdo_error_type = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        &raw mut (*stmt).error_code
    } else {
        &raw mut (*dbh).error_code
    };
    let mut einfo: *mut pdo_sqlite_error_info = &raw mut (*H).einfo;
    (*einfo).errcode = sqlite3_errcode((*H).db) as ::core::ffi::c_uint;
    (*einfo).file = file;
    (*einfo).line = line;
    if (*einfo).errcode != SQLITE_OK as ::core::ffi::c_uint {
        if php_zend_type_core::ptr_is_present((*einfo).errmsg.is_null()) {
            if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
                free((*einfo).errmsg as *mut ::core::ffi::c_void);
            } else {
                _efree((*einfo).errmsg as *mut ::core::ffi::c_void);
            };
        }
        (*einfo).errmsg = if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
            __zend_strdup(sqlite3_errmsg((*H).db) as *mut ::core::ffi::c_char)
        } else {
            _estrdup(sqlite3_errmsg((*H).db) as *mut ::core::ffi::c_char)
        };
    } else {
        strncpy(
            &raw mut *pdo_err as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
            ::core::mem::size_of::<pdo_error_type>() as size_t,
        );
        return 0 as ::core::ffi::c_int;
    }
    match (*einfo).errcode {
        12 => {
            strncpy(
                &raw mut *pdo_err as *mut ::core::ffi::c_char,
                b"42S02\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::size_of::<pdo_error_type>() as size_t,
            );
        }
        9 => {
            strncpy(
                &raw mut *pdo_err as *mut ::core::ffi::c_char,
                b"01002\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::size_of::<pdo_error_type>() as size_t,
            );
        }
        22 => {
            strncpy(
                &raw mut *pdo_err as *mut ::core::ffi::c_char,
                b"HYC00\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::size_of::<pdo_error_type>() as size_t,
            );
        }
        18 => {
            strncpy(
                &raw mut *pdo_err as *mut ::core::ffi::c_char,
                b"22001\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::size_of::<pdo_error_type>() as size_t,
            );
        }
        19 => {
            strncpy(
                &raw mut *pdo_err as *mut ::core::ffi::c_char,
                b"23000\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::size_of::<pdo_error_type>() as size_t,
            );
        }
        1 | _ => {
            strncpy(
                &raw mut *pdo_err as *mut ::core::ffi::c_char,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::size_of::<pdo_error_type>() as size_t,
            );
        }
    }
    if php_zend_type_core::ptr_is_absent((*dbh).methods.is_null()) {
        pdo_throw_exception((*einfo).errcode, (*einfo).errmsg, pdo_err);
    }
    return (*einfo).errcode as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_sqlite_fetch_error_func(
    mut dbh: *mut pdo_dbh_t,
    mut stmt: *mut pdo_stmt_t,
    mut info: *mut zval,
) {
    let mut H: *mut pdo_sqlite_db_handle = (*dbh).driver_data as *mut pdo_sqlite_db_handle;
    let mut einfo: *mut pdo_sqlite_error_info = &raw mut (*H).einfo;
    if php_zend_type_core::value_is_nonzero((*einfo).errcode) {
        add_next_index_long(info, (*einfo).errcode as zend_long);
        add_next_index_string(info, (*einfo).errmsg);
    }
}
unsafe extern "C" fn pdo_sqlite_cleanup_callbacks(mut H: *mut pdo_sqlite_db_handle) {
    let mut func: *mut pdo_sqlite_func = ::core::ptr::null_mut::<pdo_sqlite_func>();
    if php_zend_type_core::ptr_is_present((*H).authorizer_fcc.function_handler.is_null()) {
        zend_fcc_dtor(&raw mut (*H).authorizer_fcc);
    }
    while php_zend_type_core::ptr_is_present((*H).funcs.is_null()) {
        func = (*H).funcs;
        (*H).funcs = (*func).next;
        if php_zend_type_core::ptr_is_present((*H).db.is_null()) {
            sqlite3_create_function(
                (*H).db,
                &raw mut (*(*func).funcname).val as *mut ::core::ffi::c_char,
                (*func).argc,
                SQLITE_UTF8,
                func as *mut ::core::ffi::c_void,
                None,
                None,
                None,
            );
        }
        zend_string_release((*func).funcname as *mut zend_string);
        if php_zend_type_core::ptr_is_present((*func).func.function_handler.is_null()) {
            zend_fcc_dtor(&raw mut (*func).func);
        }
        if php_zend_type_core::ptr_is_present((*func).step.function_handler.is_null()) {
            zend_fcc_dtor(&raw mut (*func).step);
        }
        if php_zend_type_core::ptr_is_present((*func).fini.function_handler.is_null()) {
            zend_fcc_dtor(&raw mut (*func).fini);
        }
        _efree(func as *mut ::core::ffi::c_void);
    }
    while php_zend_type_core::ptr_is_present((*H).collations.is_null()) {
        let mut collation: *mut pdo_sqlite_collation =
            ::core::ptr::null_mut::<pdo_sqlite_collation>();
        collation = (*H).collations;
        (*H).collations = (*collation).next;
        if php_zend_type_core::ptr_is_present((*H).db.is_null()) {
            sqlite3_create_collation(
                (*H).db,
                &raw mut (*(*collation).name).val as *mut ::core::ffi::c_char,
                SQLITE_UTF8,
                collation as *mut ::core::ffi::c_void,
                None,
            );
        }
        zend_string_release((*collation).name as *mut zend_string);
        if php_zend_type_core::ptr_is_present((*collation).callback.function_handler.is_null()) {
            zend_fcc_dtor(&raw mut (*collation).callback);
        }
        _efree(collation as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn sqlite_handle_closer(mut dbh: *mut pdo_dbh_t) {
    let mut H: *mut pdo_sqlite_db_handle = (*dbh).driver_data as *mut pdo_sqlite_db_handle;
    if php_zend_type_core::ptr_is_present(H.is_null()) {
        let mut einfo: *mut pdo_sqlite_error_info = &raw mut (*H).einfo;
        pdo_sqlite_cleanup_callbacks(H);
        if php_zend_type_core::ptr_is_present((*H).db.is_null()) {
            sqlite3_close_v2((*H).db);
            (*H).db = ::core::ptr::null_mut::<sqlite3>();
        }
        if php_zend_type_core::ptr_is_present((*einfo).errmsg.is_null()) {
            if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
                free((*einfo).errmsg as *mut ::core::ffi::c_void);
            } else {
                _efree((*einfo).errmsg as *mut ::core::ffi::c_void);
            };
            (*einfo).errmsg = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
            free(H as *mut ::core::ffi::c_void);
        } else {
            _efree(H as *mut ::core::ffi::c_void);
        };
        (*dbh).driver_data = NULL_0;
    }
}
unsafe extern "C" fn sqlite_handle_preparer(
    mut dbh: *mut pdo_dbh_t,
    mut sql: *mut zend_string,
    mut stmt: *mut pdo_stmt_t,
    mut driver_options: *mut zval,
) -> bool {
    let mut H: *mut pdo_sqlite_db_handle = (*dbh).driver_data as *mut pdo_sqlite_db_handle;
    let mut S: *mut pdo_sqlite_stmt = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<pdo_sqlite_stmt>() as size_t,
    ) as *mut pdo_sqlite_stmt;
    let mut i: ::core::ffi::c_int = 0;
    let mut tail: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    (*S).H = H;
    (*stmt).driver_data = S as *mut ::core::ffi::c_void;
    (*stmt).methods = &raw const sqlite_stmt_methods;
    (*stmt).set_supports_placeholders(
        (PDO_PLACEHOLDER_POSITIONAL as ::core::ffi::c_int
            | PDO_PLACEHOLDER_NAMED as ::core::ffi::c_int) as uint16_t as uint16_t,
    );
    if PDO_CURSOR_FWDONLY as ::core::ffi::c_int as zend_long
        != pdo_attr_lval(
            driver_options,
            PDO_ATTR_CURSOR as ::core::ffi::c_int as ::core::ffi::c_uint,
            PDO_CURSOR_FWDONLY as ::core::ffi::c_int as zend_long,
        )
    {
        (*H).einfo.errcode = SQLITE_ERROR as ::core::ffi::c_uint;
        _pdo_sqlite_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            b"/home/hatch/workspace/php-src/ext/pdo_sqlite/sqlite_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            193 as ::core::ffi::c_int,
        );
        return false_0 != 0;
    }
    i = sqlite3_prepare_v2(
        (*H).db,
        &raw mut (*sql).val as *mut ::core::ffi::c_char,
        (*sql).len as ::core::ffi::c_int,
        &raw mut (*S).stmt,
        &raw mut tail,
    );
    if i == SQLITE_OK {
        return true_0 != 0;
    }
    _pdo_sqlite_error(
        dbh,
        ::core::ptr::null_mut::<pdo_stmt_t>(),
        b"/home/hatch/workspace/php-src/ext/pdo_sqlite/sqlite_driver.c\0" as *const u8
            as *const ::core::ffi::c_char,
        202 as ::core::ffi::c_int,
    );
    return false_0 != 0;
}
unsafe extern "C" fn sqlite_handle_doer(
    mut dbh: *mut pdo_dbh_t,
    mut sql: *const zend_string,
) -> zend_long {
    let mut H: *mut pdo_sqlite_db_handle = (*dbh).driver_data as *mut pdo_sqlite_db_handle;
    if sqlite3_exec(
        (*H).db,
        &raw const (*sql).val as *const ::core::ffi::c_char,
        None,
        NULL_0,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    ) != SQLITE_OK
    {
        _pdo_sqlite_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            b"/home/hatch/workspace/php-src/ext/pdo_sqlite/sqlite_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            212 as ::core::ffi::c_int,
        );
        return -(1 as ::core::ffi::c_int) as zend_long;
    } else {
        return sqlite3_changes((*H).db) as zend_long;
    };
}
unsafe extern "C" fn pdo_sqlite_last_insert_id(
    mut dbh: *mut pdo_dbh_t,
    mut name: *const zend_string,
) -> *mut zend_string {
    let mut H: *mut pdo_sqlite_db_handle = (*dbh).driver_data as *mut pdo_sqlite_db_handle;
    return zend_i64_to_str(sqlite3_last_insert_rowid((*H).db) as int64_t);
}
unsafe extern "C" fn sqlite_handle_quoter(
    mut dbh: *mut pdo_dbh_t,
    mut unquoted: *const zend_string,
    mut paramtype: pdo_param_type,
) -> *mut zend_string {
    let mut quoted: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if (*unquoted).len > ((INT_MAX - 3 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int) as size_t {
        return ::core::ptr::null_mut::<zend_string>();
    }
    if zend_str_has_nul_byte(unquoted) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if (*dbh).error_mode as ::core::ffi::c_int == PDO_ERRMODE_EXCEPTION as ::core::ffi::c_int {
            zend_throw_exception_ex(
                php_pdo_get_exception(),
                0 as zend_long,
                b"SQLite PDO::quote does not support null bytes\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else if (*dbh).error_mode as ::core::ffi::c_int
            == PDO_ERRMODE_WARNING as ::core::ffi::c_int
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"SQLite PDO::quote does not support null bytes\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return ::core::ptr::null_mut::<zend_string>();
    }
    quoted = _safe_emalloc(2 as size_t, (*unquoted).len, 3 as size_t) as *mut ::core::ffi::c_char;
    sqlite3_snprintf(
        (2 as size_t)
            .wrapping_mul((*unquoted).len)
            .wrapping_add(3 as size_t) as ::core::ffi::c_int,
        quoted,
        b"'%q'\0" as *const u8 as *const ::core::ffi::c_char,
        &raw const (*unquoted).val as *const ::core::ffi::c_char,
    );
    let mut quoted_str: *mut zend_string =
        zend_string_init(quoted, strlen(quoted), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    _efree(quoted as *mut ::core::ffi::c_void);
    return quoted_str;
}
unsafe extern "C" fn sqlite_handle_begin(mut dbh: *mut pdo_dbh_t) -> bool {
    let mut H: *mut pdo_sqlite_db_handle = (*dbh).driver_data as *mut pdo_sqlite_db_handle;
    let mut begin_statement: *const ::core::ffi::c_char =
        b"BEGIN\0" as *const u8 as *const ::core::ffi::c_char;
    match (*H).transaction_mode as ::core::ffi::c_uint {
        0 => {
            begin_statement =
                b"BEGIN DEFERRED TRANSACTION\0" as *const u8 as *const ::core::ffi::c_char;
        }
        1 => {
            begin_statement =
                b"BEGIN IMMEDIATE TRANSACTION\0" as *const u8 as *const ::core::ffi::c_char;
        }
        2 => {
            begin_statement =
                b"BEGIN EXCLUSIVE TRANSACTION\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ => {}
    }
    if sqlite3_exec(
        (*H).db,
        begin_statement,
        None,
        NULL_0,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    ) != SQLITE_OK
    {
        _pdo_sqlite_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            b"/home/hatch/workspace/php-src/ext/pdo_sqlite/sqlite_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            272 as ::core::ffi::c_int,
        );
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn sqlite_handle_commit(mut dbh: *mut pdo_dbh_t) -> bool {
    let mut H: *mut pdo_sqlite_db_handle = (*dbh).driver_data as *mut pdo_sqlite_db_handle;
    if sqlite3_exec(
        (*H).db,
        b"COMMIT\0" as *const u8 as *const ::core::ffi::c_char,
        None,
        NULL_0,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    ) != SQLITE_OK
    {
        _pdo_sqlite_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            b"/home/hatch/workspace/php-src/ext/pdo_sqlite/sqlite_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            283 as ::core::ffi::c_int,
        );
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn sqlite_handle_rollback(mut dbh: *mut pdo_dbh_t) -> bool {
    let mut H: *mut pdo_sqlite_db_handle = (*dbh).driver_data as *mut pdo_sqlite_db_handle;
    if sqlite3_exec(
        (*H).db,
        b"ROLLBACK\0" as *const u8 as *const ::core::ffi::c_char,
        None,
        NULL_0,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    ) != SQLITE_OK
    {
        _pdo_sqlite_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            b"/home/hatch/workspace/php-src/ext/pdo_sqlite/sqlite_driver.c\0" as *const u8
                as *const ::core::ffi::c_char,
            294 as ::core::ffi::c_int,
        );
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn pdo_sqlite_get_attribute(
    mut dbh: *mut pdo_dbh_t,
    mut attr: zend_long,
    mut return_value: *mut zval,
) -> ::core::ffi::c_int {
    let mut H: *mut pdo_sqlite_db_handle = (*dbh).driver_data as *mut pdo_sqlite_db_handle;
    match attr {
        5 | 4 => {
            let mut _s: *const ::core::ffi::c_char =
                sqlite3_libversion() as *mut ::core::ffi::c_char;
            let mut __z: *mut zval = return_value;
            let mut __s: *mut zend_string =
                zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        }
        1005 => {
            let mut __z_0: *mut zval = return_value;
            (*__z_0).value.lval = (*H).transaction_mode as zend_long;
            (*__z_0).u1.type_info = IS_LONG as uint32_t;
        }
        _ => return 0 as ::core::ffi::c_int,
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_sqlite_in_transaction(mut dbh: *mut pdo_dbh_t) -> bool {
    let mut H: *mut pdo_sqlite_db_handle = (*dbh).driver_data as *mut pdo_sqlite_db_handle;
    return php_zend_type_core::ptr_is_present((*H).db.is_null()) && sqlite3_get_autocommit((*H).db) == 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn pdo_sqlite_set_attr(
    mut dbh: *mut pdo_dbh_t,
    mut attr: zend_long,
    mut val: *mut zval,
) -> bool {
    let mut H: *mut pdo_sqlite_db_handle = (*dbh).driver_data as *mut pdo_sqlite_db_handle;
    let mut lval: zend_long = 0;
    match attr {
        2 => {
            if !pdo_get_long_param(&raw mut lval, val) {
                return false_0 != 0;
            }
            sqlite3_busy_timeout((*H).db, (lval * 1000 as zend_long) as ::core::ffi::c_int);
            return true_0 != 0;
        }
        1002 => {
            if !pdo_get_long_param(&raw mut lval, val) {
                return false_0 != 0;
            }
            sqlite3_extended_result_codes((*H).db, lval as ::core::ffi::c_int);
            return true_0 != 0;
        }
        1005 => {
            if !pdo_get_long_param(&raw mut lval, val) {
                return false_0 != 0;
            }
            match lval {
                0 | 1 | 2 => {
                    (*H).transaction_mode = lval as pdo_sqlite_transaction_mode;
                    return true_0 != 0;
                }
                _ => return false_0 != 0,
            }
        }
        _ => {}
    }
    return false_0 != 0;
}
unsafe extern "C" fn do_callback(
    mut fcc: *mut zend_fcall_info_cache,
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut sqlite3_value,
    mut context: *mut sqlite3_context,
    mut is_agg: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut zargs: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut i: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = SUCCESS as ::core::ffi::c_int;
    let mut fake_argc: ::core::ffi::c_int = 0;
    let mut agg_context: *mut aggregate_context = ::core::ptr::null_mut::<aggregate_context>();
    if php_zend_type_core::value_is_nonzero(is_agg) {
        is_agg = 2 as ::core::ffi::c_int;
    }
    fake_argc = argc + is_agg;
    if php_zend_type_core::value_is_nonzero(fake_argc) {
        zargs = _safe_emalloc(
            fake_argc as size_t,
            ::core::mem::size_of::<zval>() as size_t,
            0 as size_t,
        ) as *mut zval;
    }
    if php_zend_type_core::value_is_nonzero(is_agg) {
        agg_context = sqlite3_aggregate_context(
            context,
            ::core::mem::size_of::<aggregate_context>() as ::core::ffi::c_int,
        ) as *mut aggregate_context;
        if php_zend_type_core::ptr_is_absent(agg_context.is_null()) {
            _efree(zargs as *mut ::core::ffi::c_void);
            return FAILURE as ::core::ffi::c_int;
        }
        if zval_get_type(&raw mut (*agg_context).val) as ::core::ffi::c_int == IS_UNDEF {
            let mut _ref: *mut zend_reference = (if 0 != 0 {
                if ::core::mem::size_of::<zend_reference>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 1024 as usize {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 1280 as usize {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 1536 as usize {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 1792 as usize {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 2048 as usize {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 2560 as usize {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 3072 as usize {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<zend_reference>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<zend_reference>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<zend_reference>() as size_t)
            }) as *mut zend_reference;
            zend_gc_set_refcount(&raw mut (*_ref).gc, 1 as uint32_t);
            (*_ref).gc.u.type_info = GC_REFERENCE as uint32_t;
            let mut _z1: *mut zval = &raw mut (*_ref).val;
            let mut _z2: *const zval = &raw mut executor_globals.uninitialized_zval;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            (*_ref).sources.ptr = ::core::ptr::null_mut::<_zend_property_info>();
            (*agg_context).val.value.ref_0 = _ref;
            (*agg_context).val.u1.type_info = IS_REFERENCE_EX as uint32_t;
        }
        let mut _z1_0: *mut zval = zargs.offset(0 as ::core::ffi::c_int as isize) as *mut zval;
        let mut _z2_0: *const zval = &raw mut (*agg_context).val;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
        let mut __z: *mut zval = zargs.offset(1 as ::core::ffi::c_int as isize) as *mut zval;
        (*agg_context).row += 1;
        (*__z).value.lval = (*agg_context).row;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    }
    i = 0 as ::core::ffi::c_int;
    while i < argc {
        match sqlite3_value_type(*argv.offset(i as isize)) {
            SQLITE_INTEGER => {
                let mut __z_0: *mut zval = zargs.offset((i + is_agg) as isize) as *mut zval;
                (*__z_0).value.lval = sqlite3_value_int64(*argv.offset(i as isize)) as zend_long;
                (*__z_0).u1.type_info = IS_LONG as uint32_t;
            }
            SQLITE_FLOAT => {
                let mut __z_1: *mut zval = zargs.offset((i + is_agg) as isize) as *mut zval;
                (*__z_1).value.dval = sqlite3_value_double(*argv.offset(i as isize));
                (*__z_1).u1.type_info = IS_DOUBLE as uint32_t;
            }
            SQLITE_NULL => {
                (*zargs.offset((i + is_agg) as isize)).u1.type_info = IS_NULL as uint32_t;
            }
            SQLITE_BLOB | SQLITE3_TEXT | _ => {
                let mut __z_2: *mut zval = zargs.offset((i + is_agg) as isize) as *mut zval;
                let mut __s: *mut zend_string = zend_string_init(
                    sqlite3_value_text(*argv.offset(i as isize)) as *mut ::core::ffi::c_char,
                    sqlite3_value_bytes(*argv.offset(i as isize)) as size_t,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_2).value.str_0 = __s as *mut zend_string;
                (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
            }
        }
        i += 1;
    }
    zend_call_known_fcc(
        fcc,
        &raw mut retval,
        fake_argc as uint32_t,
        zargs,
        ::core::ptr::null_mut::<HashTable>(),
    );
    if php_zend_type_core::ptr_is_present(zargs.is_null()) {
        i = is_agg;
        while i < fake_argc {
            zval_ptr_dtor(zargs.offset(i as isize) as *mut zval);
            i += 1;
        }
        if php_zend_type_core::value_is_nonzero(is_agg) {
            zval_ptr_dtor(zargs.offset(1 as ::core::ffi::c_int as isize) as *mut zval);
        }
        _efree(zargs as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::value_is_zero(is_agg) || php_zend_type_core::ptr_is_absent(argv.is_null()) {
        if !(zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF) {
            match zval_get_type(&raw mut retval) as ::core::ffi::c_int {
                IS_LONG => {
                    sqlite3_result_int64(context, retval.value.lval as sqlite3_int64);
                }
                IS_NULL => {
                    sqlite3_result_null(context);
                }
                IS_DOUBLE => {
                    sqlite3_result_double(context, retval.value.dval);
                }
                _ => {
                    if !try_convert_to_string(&raw mut retval) {
                        ret = FAILURE as ::core::ffi::c_int;
                    } else {
                        sqlite3_result_text(
                            context,
                            &raw mut (*retval.value.str_0).val as *mut ::core::ffi::c_char,
                            (*retval.value.str_0).len as ::core::ffi::c_int,
                            ::core::mem::transmute::<
                                isize,
                                Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
                            >(
                                -(1 as ::core::ffi::c_int) as isize
                            ),
                        );
                    }
                }
            }
        } else {
            sqlite3_result_error(
                context,
                b"failed to invoke callback\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
        }
        if php_zend_type_core::ptr_is_present(agg_context.is_null()) {
            zval_ptr_dtor(&raw mut (*agg_context).val);
        }
    } else if php_zend_type_core::ptr_is_present(agg_context.is_null()) {
        if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF {
            return FAILURE as ::core::ffi::c_int;
        }
        zval_ptr_dtor(&raw mut (*(*agg_context).val.value.ref_0).val);
        let mut _z1_1: *mut zval = &raw mut (*(*agg_context).val.value.ref_0).val;
        let mut _z2_1: *const zval = &raw mut retval;
        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
        (*_z1_1).value.counted = _gc_1;
        (*_z1_1).u1.type_info = _t_1;
        retval.u1.type_info = IS_UNDEF as uint32_t;
    }
    if !(zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF) {
        zval_ptr_dtor(&raw mut retval);
    }
    return ret;
}
unsafe extern "C" fn php_sqlite3_func_step_callback(
    mut context: *mut sqlite3_context,
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut sqlite3_value,
) {
    let mut func: *mut pdo_sqlite_func = sqlite3_user_data(context) as *mut pdo_sqlite_func;
    do_callback(
        &raw mut (*func).step,
        argc,
        argv,
        context,
        1 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn php_sqlite3_func_final_callback(mut context: *mut sqlite3_context) {
    let mut func: *mut pdo_sqlite_func = sqlite3_user_data(context) as *mut pdo_sqlite_func;
    do_callback(
        &raw mut (*func).fini,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut sqlite3_value>(),
        context,
        1 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn php_sqlite3_collation_callback(
    mut context: *mut ::core::ffi::c_void,
    mut string1_len: ::core::ffi::c_int,
    mut string1: *const ::core::ffi::c_void,
    mut string2_len: ::core::ffi::c_int,
    mut string2: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut zargs: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut collation: *mut pdo_sqlite_collation = context as *mut pdo_sqlite_collation;
    let mut __z: *mut zval =
        (&raw mut zargs as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s: *mut zend_string = zend_string_init(
        string1 as *mut ::core::ffi::c_char,
        string1_len as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_0: *mut zval =
        (&raw mut zargs as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s_0: *mut zend_string = zend_string_init(
        string2 as *mut ::core::ffi::c_char,
        string2_len as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    zend_call_known_fcc(
        &raw mut (*collation).callback,
        &raw mut retval,
        2 as uint32_t,
        &raw mut zargs as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor(
        (&raw mut zargs as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval,
    );
    zval_ptr_dtor(
        (&raw mut zargs as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval,
    );
    if !(zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF) {
        if zval_get_type(&raw mut retval) as ::core::ffi::c_int != IS_LONG {
            let mut func_name: *mut zend_string = get_active_function_or_method_name();
            zend_type_error(
                b"%s(): Return value of the collation callback must be of type int, %s returned\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*func_name).val as *mut ::core::ffi::c_char,
                zend_zval_value_name(&raw mut retval),
            );
            zend_string_release(func_name as *mut zend_string);
            zval_ptr_dtor(&raw mut retval);
            return FAILURE as ::core::ffi::c_int;
        }
        ret = if php_zend_type_core::value_is_nonzero(retval.value.lval) {
            if php_zend_type_core::value_is_negative(retval.value.lval) {
                -(1 as ::core::ffi::c_int)
            } else {
                1 as ::core::ffi::c_int
            }
        } else {
            0 as ::core::ffi::c_int
        };
    }
    return ret;
}
unsafe extern "C" fn php_sqlite3_func_callback(
    mut context: *mut sqlite3_context,
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut sqlite3_value,
) {
    let mut func: *mut pdo_sqlite_func = sqlite3_user_data(context) as *mut pdo_sqlite_func;
    do_callback(
        &raw mut (*func).func,
        argc,
        argv,
        context,
        0 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn pdo_sqlite_create_function_internal(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut func: *mut pdo_sqlite_func = ::core::ptr::null_mut::<pdo_sqlite_func>();
    let mut fci: zend_fcall_info = empty_fcall_info;
    let mut fcc: zend_fcall_info_cache = empty_fcall_info_cache;
    let mut func_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut argc: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    let mut flags: zend_long = 0 as zend_long;
    let mut dbh: *mut pdo_dbh_t = ::core::ptr::null_mut::<pdo_dbh_t>();
    let mut H: *mut pdo_sqlite_db_handle = ::core::ptr::null_mut::<pdo_sqlite_db_handle>();
    let mut ret: ::core::ffi::c_int = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_133: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_133 = 9587810615301548814;
            } else {
                current_block_133 = 1109700713171191020;
            }
        } else {
            current_block_133 = 1109700713171191020;
        }
        match current_block_133 {
            9587810615301548814 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut func_name, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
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
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_133 = 9587810615301548814;
                        } else {
                            current_block_133 = 7990025728955927862;
                        }
                    } else {
                        current_block_133 = 7990025728955927862;
                    }
                    match current_block_133 {
                        9587810615301548814 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_func(
                                _arg,
                                &raw mut fci,
                                &raw mut fcc,
                                0 as ::core::ffi::c_int != 0,
                                &raw mut _error,
                                0 as ::core::ffi::c_int != 0,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                if php_zend_type_core::ptr_is_absent(_error.is_null()) {
                                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                        Z_EXPECTED_FUNC_OR_NULL as ::core::ffi::c_int
                                    } else {
                                        Z_EXPECTED_FUNC as ::core::ffi::c_int
                                    })
                                        as zend_expected_type;
                                    _error_code = ZPP_ERROR_WRONG_ARG;
                                } else {
                                    _error_code = if 0 as ::core::ffi::c_int != 0 {
                                        ZPP_ERROR_WRONG_CALLBACK_OR_NULL
                                    } else {
                                        ZPP_ERROR_WRONG_CALLBACK
                                    };
                                }
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_133 = 9587810615301548814;
                                    } else {
                                        current_block_133 = 9879896046554623444;
                                    }
                                } else {
                                    current_block_133 = 9879896046554623444;
                                }
                                match current_block_133 {
                                    9587810615301548814 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut argc,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    current_block_133 = 9587810615301548814;
                                                } else {
                                                    current_block_133 = 900943123863005455;
                                                }
                                            } else {
                                                current_block_133 = 900943123863005455;
                                            }
                                            match current_block_133 {
                                                9587810615301548814 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_long(
                                                        _arg,
                                                        &raw mut flags,
                                                        &raw mut _dummy,
                                                        0 as ::core::ffi::c_int != 0,
                                                        _i,
                                                    )
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        _expected_type = (if 0 as ::core::ffi::c_int
                                                            != 0
                                                        {
                                                            Z_EXPECTED_LONG_OR_NULL
                                                                as ::core::ffi::c_int
                                                        } else {
                                                            Z_EXPECTED_LONG as ::core::ffi::c_int
                                                        })
                                                            as zend_expected_type;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
    } else {
        dbh = php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
        if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                    as *mut ::core::ffi::c_char,
            );
        } else {
            H = (*dbh).driver_data as *mut pdo_sqlite_db_handle;
            func = _ecalloc(
                1 as size_t,
                ::core::mem::size_of::<pdo_sqlite_func>() as size_t,
            ) as *mut pdo_sqlite_func;
            ret = sqlite3_create_function(
                (*H).db,
                &raw mut (*func_name).val as *mut ::core::ffi::c_char,
                argc as ::core::ffi::c_int,
                (flags | SQLITE_UTF8 as zend_long) as ::core::ffi::c_int,
                func as *mut ::core::ffi::c_void,
                Some(
                    php_sqlite3_func_callback
                        as unsafe extern "C" fn(
                            *mut sqlite3_context,
                            ::core::ffi::c_int,
                            *mut *mut sqlite3_value,
                        ) -> (),
                ),
                None,
                None,
            );
            if ret == SQLITE_OK {
                (*func).funcname =
                    zend_string_copy(func_name as *mut zend_string) as *mut zend_string;
                zend_fcc_dup(&raw mut (*func).func, &raw mut fcc);
                (*func).argc = argc as ::core::ffi::c_int;
                (*func).next = (*H).funcs;
                (*H).funcs = func;
                (*return_value).u1.type_info = IS_TRUE as uint32_t;
                return;
            }
            _efree(func as *mut ::core::ffi::c_void);
        }
    }
    zend_release_fcall_info_cache(&raw mut fcc);
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_SQLite_Ext_sqliteCreateFunction(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    pdo_sqlite_create_function_internal(execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn pdo_sqlite_create_aggregate_internal(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut func: *mut pdo_sqlite_func = ::core::ptr::null_mut::<pdo_sqlite_func>();
    let mut step_fci: zend_fcall_info = empty_fcall_info;
    let mut fini_fci: zend_fcall_info = empty_fcall_info;
    let mut step_fcc: zend_fcall_info_cache = empty_fcall_info_cache;
    let mut fini_fcc: zend_fcall_info_cache = empty_fcall_info_cache;
    let mut func_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut argc: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    let mut dbh: *mut pdo_dbh_t = ::core::ptr::null_mut::<pdo_dbh_t>();
    let mut H: *mut pdo_sqlite_db_handle = ::core::ptr::null_mut::<pdo_sqlite_db_handle>();
    let mut ret: ::core::ffi::c_int = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 3 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_137: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_137 = 16974974966130203269;
            } else {
                current_block_137 = 5634871135123216486;
            }
        } else {
            current_block_137 = 5634871135123216486;
        }
        match current_block_137 {
            16974974966130203269 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut func_name, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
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
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_137 = 16974974966130203269;
                        } else {
                            current_block_137 = 11777552016271000781;
                        }
                    } else {
                        current_block_137 = 11777552016271000781;
                    }
                    match current_block_137 {
                        16974974966130203269 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_func(
                                _arg,
                                &raw mut step_fci,
                                &raw mut step_fcc,
                                0 as ::core::ffi::c_int != 0,
                                &raw mut _error,
                                0 as ::core::ffi::c_int != 0,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                if php_zend_type_core::ptr_is_absent(_error.is_null()) {
                                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                        Z_EXPECTED_FUNC_OR_NULL as ::core::ffi::c_int
                                    } else {
                                        Z_EXPECTED_FUNC as ::core::ffi::c_int
                                    })
                                        as zend_expected_type;
                                    _error_code = ZPP_ERROR_WRONG_ARG;
                                } else {
                                    _error_code = if 0 as ::core::ffi::c_int != 0 {
                                        ZPP_ERROR_WRONG_CALLBACK_OR_NULL
                                    } else {
                                        ZPP_ERROR_WRONG_CALLBACK
                                    };
                                }
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_137 = 16974974966130203269;
                                    } else {
                                        current_block_137 = 8716029205547827362;
                                    }
                                } else {
                                    current_block_137 = 8716029205547827362;
                                }
                                match current_block_137 {
                                    16974974966130203269 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_func(
                                            _arg,
                                            &raw mut fini_fci,
                                            &raw mut fini_fcc,
                                            0 as ::core::ffi::c_int != 0,
                                            &raw mut _error,
                                            0 as ::core::ffi::c_int != 0,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            if php_zend_type_core::ptr_is_absent(_error.is_null()) {
                                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                    Z_EXPECTED_FUNC_OR_NULL as ::core::ffi::c_int
                                                } else {
                                                    Z_EXPECTED_FUNC as ::core::ffi::c_int
                                                })
                                                    as zend_expected_type;
                                                _error_code = ZPP_ERROR_WRONG_ARG;
                                            } else {
                                                _error_code = if 0 as ::core::ffi::c_int != 0 {
                                                    ZPP_ERROR_WRONG_CALLBACK_OR_NULL
                                                } else {
                                                    ZPP_ERROR_WRONG_CALLBACK
                                                };
                                            }
                                        } else {
                                            _optional = 1 as ::core::ffi::c_int != 0;
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    current_block_137 = 16974974966130203269;
                                                } else {
                                                    current_block_137 = 1739363794695357236;
                                                }
                                            } else {
                                                current_block_137 = 1739363794695357236;
                                            }
                                            match current_block_137 {
                                                16974974966130203269 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_long(
                                                        _arg,
                                                        &raw mut argc,
                                                        &raw mut _dummy,
                                                        0 as ::core::ffi::c_int != 0,
                                                        _i,
                                                    )
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        _expected_type = (if 0 as ::core::ffi::c_int
                                                            != 0
                                                        {
                                                            Z_EXPECTED_LONG_OR_NULL
                                                                as ::core::ffi::c_int
                                                        } else {
                                                            Z_EXPECTED_LONG as ::core::ffi::c_int
                                                        })
                                                            as zend_expected_type;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
    } else {
        dbh = php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
        if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                    as *mut ::core::ffi::c_char,
            );
        } else {
            H = (*dbh).driver_data as *mut pdo_sqlite_db_handle;
            func = _ecalloc(
                1 as size_t,
                ::core::mem::size_of::<pdo_sqlite_func>() as size_t,
            ) as *mut pdo_sqlite_func;
            ret = sqlite3_create_function(
                (*H).db,
                &raw mut (*func_name).val as *mut ::core::ffi::c_char,
                argc as ::core::ffi::c_int,
                SQLITE_UTF8,
                func as *mut ::core::ffi::c_void,
                None,
                Some(
                    php_sqlite3_func_step_callback
                        as unsafe extern "C" fn(
                            *mut sqlite3_context,
                            ::core::ffi::c_int,
                            *mut *mut sqlite3_value,
                        ) -> (),
                ),
                Some(
                    php_sqlite3_func_final_callback
                        as unsafe extern "C" fn(*mut sqlite3_context) -> (),
                ),
            );
            if ret == SQLITE_OK {
                (*func).funcname =
                    zend_string_copy(func_name as *mut zend_string) as *mut zend_string;
                zend_fcc_dup(&raw mut (*func).step, &raw mut step_fcc);
                zend_fcc_dup(&raw mut (*func).fini, &raw mut fini_fcc);
                (*func).argc = argc as ::core::ffi::c_int;
                (*func).next = (*H).funcs;
                (*H).funcs = func;
                (*return_value).u1.type_info = IS_TRUE as uint32_t;
                return;
            }
            _efree(func as *mut ::core::ffi::c_void);
        }
    }
    zend_release_fcall_info_cache(&raw mut step_fcc);
    zend_release_fcall_info_cache(&raw mut fini_fcc);
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_SQLite_Ext_sqliteCreateAggregate(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    pdo_sqlite_create_aggregate_internal(execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn pdo_sqlite_create_collation_internal(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut callback: Option<pdo_sqlite_create_collation_callback>,
) {
    let mut collation: *mut pdo_sqlite_collation = ::core::ptr::null_mut::<pdo_sqlite_collation>();
    let mut fci: zend_fcall_info = empty_fcall_info;
    let mut fcc: zend_fcall_info_cache = empty_fcall_info_cache;
    let mut collation_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut dbh: *mut pdo_dbh_t = ::core::ptr::null_mut::<pdo_dbh_t>();
    let mut H: *mut pdo_sqlite_db_handle = ::core::ptr::null_mut::<pdo_sqlite_db_handle>();
    let mut ret: ::core::ffi::c_int = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_74 = 16108440464692313034;
            } else {
                current_block_74 = 2668756484064249700;
            }
        } else {
            current_block_74 = 2668756484064249700;
        }
        match current_block_74 {
            16108440464692313034 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut collation_name,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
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
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_74 = 16108440464692313034;
                        } else {
                            current_block_74 = 5891011138178424807;
                        }
                    } else {
                        current_block_74 = 5891011138178424807;
                    }
                    match current_block_74 {
                        16108440464692313034 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_func(
                                _arg,
                                &raw mut fci,
                                &raw mut fcc,
                                0 as ::core::ffi::c_int != 0,
                                &raw mut _error,
                                0 as ::core::ffi::c_int != 0,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                if php_zend_type_core::ptr_is_absent(_error.is_null()) {
                                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                        Z_EXPECTED_FUNC_OR_NULL as ::core::ffi::c_int
                                    } else {
                                        Z_EXPECTED_FUNC as ::core::ffi::c_int
                                    })
                                        as zend_expected_type;
                                    _error_code = ZPP_ERROR_WRONG_ARG;
                                } else {
                                    _error_code = if 0 as ::core::ffi::c_int != 0 {
                                        ZPP_ERROR_WRONG_CALLBACK_OR_NULL
                                    } else {
                                        ZPP_ERROR_WRONG_CALLBACK
                                    };
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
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
        zend_release_fcall_info_cache(&raw mut fcc);
        return;
    } else {
        H = (*dbh).driver_data as *mut pdo_sqlite_db_handle;
        collation = _ecalloc(
            1 as size_t,
            ::core::mem::size_of::<pdo_sqlite_collation>() as size_t,
        ) as *mut pdo_sqlite_collation;
        ret = sqlite3_create_collation(
            (*H).db,
            &raw mut (*collation_name).val as *mut ::core::ffi::c_char,
            SQLITE_UTF8,
            collation as *mut ::core::ffi::c_void,
            callback
                as Option<
                    unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                        *const ::core::ffi::c_void,
                        ::core::ffi::c_int,
                        *const ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
                >,
        );
        if ret == SQLITE_OK {
            (*collation).name =
                zend_string_copy(collation_name as *mut zend_string) as *mut zend_string;
            zend_fcc_dup(&raw mut (*collation).callback, &raw mut fcc);
            (*collation).next = (*H).collations;
            (*H).collations = collation;
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
        zend_release_fcall_info_cache(&raw mut fcc);
        _efree(collation as *mut ::core::ffi::c_void);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_SQLite_Ext_sqliteCreateCollation(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    pdo_sqlite_create_collation_internal(
        execute_data,
        return_value,
        Some(
            php_sqlite3_collation_callback
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    ::core::ffi::c_int,
                    *const ::core::ffi::c_void,
                    ::core::ffi::c_int,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
}
unsafe extern "C" fn get_driver_methods(
    mut dbh: *mut pdo_dbh_t,
    mut kind: ::core::ffi::c_int,
) -> *const zend_function_entry {
    match kind {
        0 => return &raw const class_PDO_SQLite_Ext_methods as *const zend_function_entry,
        _ => return ::core::ptr::null::<zend_function_entry>(),
    };
}
unsafe extern "C" fn pdo_sqlite_request_shutdown(mut dbh: *mut pdo_dbh_t) {
    let mut H: *mut pdo_sqlite_db_handle = (*dbh).driver_data as *mut pdo_sqlite_db_handle;
    if php_zend_type_core::ptr_is_present(H.is_null()) {
        pdo_sqlite_cleanup_callbacks(H);
    }
}
unsafe extern "C" fn pdo_sqlite_get_gc(
    mut dbh: *mut pdo_dbh_t,
    mut gc_buffer: *mut zend_get_gc_buffer,
) {
    let mut H: *mut pdo_sqlite_db_handle = (*dbh).driver_data as *mut pdo_sqlite_db_handle;
    if php_zend_type_core::ptr_is_present((*H).authorizer_fcc.function_handler.is_null()) {
        zend_get_gc_buffer_add_fcc(gc_buffer, &raw mut (*H).authorizer_fcc);
    }
    let mut func: *mut pdo_sqlite_func = (*H).funcs;
    while php_zend_type_core::ptr_is_present(func.is_null()) {
        if php_zend_type_core::ptr_is_present((*func).func.function_handler.is_null()) {
            zend_get_gc_buffer_add_fcc(gc_buffer, &raw mut (*func).func);
        }
        if php_zend_type_core::ptr_is_present((*func).step.function_handler.is_null()) {
            zend_get_gc_buffer_add_fcc(gc_buffer, &raw mut (*func).step);
        }
        if php_zend_type_core::ptr_is_present((*func).fini.function_handler.is_null()) {
            zend_get_gc_buffer_add_fcc(gc_buffer, &raw mut (*func).fini);
        }
        func = (*func).next;
    }
    let mut collation: *mut pdo_sqlite_collation = (*H).collations;
    while php_zend_type_core::ptr_is_present(collation.is_null()) {
        if php_zend_type_core::ptr_is_present((*collation).callback.function_handler.is_null()) {
            zend_get_gc_buffer_add_fcc(gc_buffer, &raw mut (*collation).callback);
        }
        collation = (*collation).next;
    }
}
static mut sqlite_methods: pdo_dbh_methods = unsafe {
    pdo_dbh_methods {
        closer: Some(sqlite_handle_closer as unsafe extern "C" fn(*mut pdo_dbh_t) -> ()),
        preparer: Some(
            sqlite_handle_preparer
                as unsafe extern "C" fn(
                    *mut pdo_dbh_t,
                    *mut zend_string,
                    *mut pdo_stmt_t,
                    *mut zval,
                ) -> bool,
        ),
        doer: Some(
            sqlite_handle_doer
                as unsafe extern "C" fn(*mut pdo_dbh_t, *const zend_string) -> zend_long,
        ),
        quoter: Some(
            sqlite_handle_quoter
                as unsafe extern "C" fn(
                    *mut pdo_dbh_t,
                    *const zend_string,
                    pdo_param_type,
                ) -> *mut zend_string,
        ),
        begin: Some(sqlite_handle_begin as unsafe extern "C" fn(*mut pdo_dbh_t) -> bool),
        commit: Some(sqlite_handle_commit as unsafe extern "C" fn(*mut pdo_dbh_t) -> bool),
        rollback: Some(sqlite_handle_rollback as unsafe extern "C" fn(*mut pdo_dbh_t) -> bool),
        set_attribute: Some(
            pdo_sqlite_set_attr
                as unsafe extern "C" fn(*mut pdo_dbh_t, zend_long, *mut zval) -> bool,
        ),
        last_id: Some(
            pdo_sqlite_last_insert_id
                as unsafe extern "C" fn(*mut pdo_dbh_t, *const zend_string) -> *mut zend_string,
        ),
        fetch_err: Some(
            pdo_sqlite_fetch_error_func
                as unsafe extern "C" fn(*mut pdo_dbh_t, *mut pdo_stmt_t, *mut zval) -> (),
        ),
        get_attribute: Some(
            pdo_sqlite_get_attribute
                as unsafe extern "C" fn(*mut pdo_dbh_t, zend_long, *mut zval) -> ::core::ffi::c_int,
        ),
        check_liveness: None,
        get_driver_methods: Some(
            get_driver_methods
                as unsafe extern "C" fn(
                    *mut pdo_dbh_t,
                    ::core::ffi::c_int,
                ) -> *const zend_function_entry,
        ),
        persistent_shutdown: Some(
            pdo_sqlite_request_shutdown as unsafe extern "C" fn(*mut pdo_dbh_t) -> (),
        ),
        in_transaction: Some(
            pdo_sqlite_in_transaction as unsafe extern "C" fn(*mut pdo_dbh_t) -> bool,
        ),
        get_gc: Some(
            pdo_sqlite_get_gc
                as unsafe extern "C" fn(*mut pdo_dbh_t, *mut zend_get_gc_buffer) -> (),
        ),
        scanner: Some(
            pdo_sqlite_scanner as unsafe extern "C" fn(*mut pdo_scanner_t) -> ::core::ffi::c_int,
        ),
    }
};
unsafe extern "C" fn make_filename_safe(
    mut filename: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    if php_zend_type_core::ptr_is_absent(filename.is_null()) {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::value_is_nonzero(*filename as ::core::ffi::c_int)
        && strncasecmp(
            filename,
            b"file:\0" as *const u8 as *const ::core::ffi::c_char,
            5 as size_t,
        ) == 0 as ::core::ffi::c_int
    {
        if php_zend_type_core::ptr_is_present(core_globals.open_basedir.is_null())
            && php_zend_type_core::value_is_nonzero(*core_globals.open_basedir as ::core::ffi::c_int)
        {
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        return _estrdup(filename);
    }
    if php_zend_type_core::value_is_nonzero(*filename as ::core::ffi::c_int)
        && strcmp(
            filename,
            b":memory:\0" as *const u8 as *const ::core::ffi::c_char,
        ) != 0
    {
        let mut fullpath: *mut ::core::ffi::c_char =
            expand_filepath(filename, ::core::ptr::null_mut::<::core::ffi::c_char>());
        if php_zend_type_core::ptr_is_absent(fullpath.is_null()) {
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        if php_check_open_basedir(fullpath) != 0 {
            _efree(fullpath as *mut ::core::ffi::c_void);
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        return fullpath;
    }
    return _estrdup(filename);
}
unsafe extern "C" fn authorizer(
    mut autharg: *mut ::core::ffi::c_void,
    mut access_type: ::core::ffi::c_int,
    mut arg1: *const ::core::ffi::c_char,
    mut arg2: *const ::core::ffi::c_char,
    mut arg3: *const ::core::ffi::c_char,
    mut arg4: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present(core_globals.open_basedir.is_null()) && php_zend_type_core::value_is_nonzero(*core_globals.open_basedir as ::core::ffi::c_int)
    {
        if access_type == SQLITE_ATTACH {
            let mut filename: *mut ::core::ffi::c_char = make_filename_safe(arg1);
            if php_zend_type_core::ptr_is_absent(filename.is_null()) {
                return SQLITE_DENY;
            }
            _efree(filename as *mut ::core::ffi::c_void);
        }
    }
    let mut db_obj: *mut pdo_sqlite_db_handle = autharg as *mut pdo_sqlite_db_handle;
    if php_zend_type_core::ptr_is_absent((*db_obj).authorizer_fcc.function_handler.is_null()) {
        return SQLITE_OK;
    }
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut argv: [zval; 5] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 5];
    let mut __z: *mut zval =
        (&raw mut argv as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z).value.lval = access_type as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    let mut zv_: *mut zval =
        (&raw mut argv as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    let mut str_: *const ::core::ffi::c_char = arg1;
    if php_zend_type_core::ptr_is_present(str_.is_null()) {
        let mut _s: *const ::core::ffi::c_char = str_;
        let mut __z_0: *mut zval = zv_;
        let mut __s: *mut zend_string =
            zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        (*zv_).u1.type_info = IS_NULL as uint32_t;
    }
    let mut zv__0: *mut zval =
        (&raw mut argv as *mut zval).offset(2 as ::core::ffi::c_int as isize) as *mut zval;
    let mut str__0: *const ::core::ffi::c_char = arg2;
    if php_zend_type_core::ptr_is_present(str__0.is_null()) {
        let mut _s_0: *const ::core::ffi::c_char = str__0;
        let mut __z_1: *mut zval = zv__0;
        let mut __s_0: *mut zend_string =
            zend_string_init(_s_0, strlen(_s_0), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z_1).value.str_0 = __s_0 as *mut zend_string;
        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        (*zv__0).u1.type_info = IS_NULL as uint32_t;
    }
    let mut zv__1: *mut zval =
        (&raw mut argv as *mut zval).offset(3 as ::core::ffi::c_int as isize) as *mut zval;
    let mut str__1: *const ::core::ffi::c_char = arg3;
    if php_zend_type_core::ptr_is_present(str__1.is_null()) {
        let mut _s_1: *const ::core::ffi::c_char = str__1;
        let mut __z_2: *mut zval = zv__1;
        let mut __s_1: *mut zend_string =
            zend_string_init(_s_1, strlen(_s_1), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z_2).value.str_0 = __s_1 as *mut zend_string;
        (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        (*zv__1).u1.type_info = IS_NULL as uint32_t;
    }
    let mut zv__2: *mut zval =
        (&raw mut argv as *mut zval).offset(4 as ::core::ffi::c_int as isize) as *mut zval;
    let mut str__2: *const ::core::ffi::c_char = arg4;
    if php_zend_type_core::ptr_is_present(str__2.is_null()) {
        let mut _s_2: *const ::core::ffi::c_char = str__2;
        let mut __z_3: *mut zval = zv__2;
        let mut __s_2: *mut zend_string =
            zend_string_init(_s_2, strlen(_s_2), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z_3).value.str_0 = __s_2 as *mut zend_string;
        (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        (*zv__2).u1.type_info = IS_NULL as uint32_t;
    }
    let mut authreturn: ::core::ffi::c_int = SQLITE_DENY;
    zend_call_known_fcc(
        &raw mut (*db_obj).authorizer_fcc,
        &raw mut retval,
        5 as uint32_t,
        &raw mut argv as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    if !(zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF) {
        if zval_get_type(&raw mut retval) as ::core::ffi::c_int != IS_LONG {
            let mut func_name: *mut zend_string = get_active_function_or_method_name();
            zend_type_error(
                b"%s(): Return value of the authorizer callback must be of type int, %s returned\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*func_name).val as *mut ::core::ffi::c_char,
                zend_zval_value_name(&raw mut retval),
            );
            zend_string_release(func_name as *mut zend_string);
        } else {
            authreturn = retval.value.lval as ::core::ffi::c_int;
            if authreturn != SQLITE_OK && authreturn != SQLITE_IGNORE && authreturn != SQLITE_DENY {
                let mut func_name_0: *mut zend_string = get_active_function_or_method_name();
                zend_value_error(
                    b"%s(): Return value of the authorizer callback must be one of Pdo\\Sqlite::OK, Pdo\\Sqlite::DENY, or Pdo\\Sqlite::IGNORE\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*func_name_0).val as *mut ::core::ffi::c_char,
                );
                zend_string_release(func_name_0 as *mut zend_string);
                authreturn = SQLITE_DENY;
            }
        }
    }
    zval_ptr_dtor(&raw mut retval);
    zval_ptr_dtor(
        (&raw mut argv as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval,
    );
    zval_ptr_dtor(
        (&raw mut argv as *mut zval).offset(2 as ::core::ffi::c_int as isize) as *mut zval,
    );
    zval_ptr_dtor(
        (&raw mut argv as *mut zval).offset(3 as ::core::ffi::c_int as isize) as *mut zval,
    );
    zval_ptr_dtor(
        (&raw mut argv as *mut zval).offset(4 as ::core::ffi::c_int as isize) as *mut zval,
    );
    return authreturn;
}
unsafe extern "C" fn pdo_sqlite_handle_factory(
    mut dbh: *mut pdo_dbh_t,
    mut driver_options: *mut zval,
) -> ::core::ffi::c_int {
    let mut H: *mut pdo_sqlite_db_handle = ::core::ptr::null_mut::<pdo_sqlite_db_handle>();
    let mut i: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut timeout: zend_long = 60 as zend_long;
    let mut flags: zend_long = 0;
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    H = (if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
        __zend_calloc(
            1 as size_t,
            ::core::mem::size_of::<pdo_sqlite_db_handle>() as size_t,
        )
    } else {
        _ecalloc(
            1 as size_t,
            ::core::mem::size_of::<pdo_sqlite_db_handle>() as size_t,
        )
    }) as *mut pdo_sqlite_db_handle;
    (*H).einfo.errcode = 0 as ::core::ffi::c_uint;
    (*H).einfo.errmsg = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*dbh).driver_data = H as *mut ::core::ffi::c_void;
    (*dbh).skip_param_evt = (0x7f as ::core::ffi::c_int
        ^ (1 as ::core::ffi::c_int) << PDO_PARAM_EVT_EXEC_PRE as ::core::ffi::c_int)
        as uint8_t;
    filename = make_filename_safe((*dbh).data_source);
    if php_zend_type_core::ptr_is_absent(filename.is_null()) {
        zend_throw_exception_ex(
            php_pdo_get_exception(),
            0 as zend_long,
            b"open_basedir prohibits opening %s\0" as *const u8 as *const ::core::ffi::c_char,
            (*dbh).data_source,
        );
    } else {
        flags = pdo_attr_lval(
            driver_options,
            PDO_SQLITE_ATTR_OPEN_FLAGS as ::core::ffi::c_int as ::core::ffi::c_uint,
            (SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE) as zend_long,
        );
        if !(php_zend_type_core::ptr_is_present(core_globals.open_basedir.is_null())
            && php_zend_type_core::value_is_nonzero(*core_globals.open_basedir as ::core::ffi::c_int))
        {
            flags |= SQLITE_OPEN_URI as zend_long;
        }
        i = sqlite3_open_v2(
            filename,
            &raw mut (*H).db,
            flags as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        _efree(filename as *mut ::core::ffi::c_void);
        if i != SQLITE_OK {
            _pdo_sqlite_error(
                dbh,
                ::core::ptr::null_mut::<pdo_stmt_t>(),
                b"/home/hatch/workspace/php-src/ext/pdo_sqlite/sqlite_driver.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                942 as ::core::ffi::c_int,
            );
        } else {
            sqlite3_set_authorizer(
                (*H).db,
                Some(
                    authorizer
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            ::core::ffi::c_int,
                            *const ::core::ffi::c_char,
                            *const ::core::ffi::c_char,
                            *const ::core::ffi::c_char,
                            *const ::core::ffi::c_char,
                        ) -> ::core::ffi::c_int,
                ),
                H as *mut ::core::ffi::c_void,
            );
            if php_zend_type_core::ptr_is_present(driver_options.is_null()) {
                timeout = pdo_attr_lval(
                    driver_options,
                    PDO_ATTR_TIMEOUT as ::core::ffi::c_int as ::core::ffi::c_uint,
                    timeout,
                );
            }
            sqlite3_busy_timeout((*H).db, (timeout * 1000 as zend_long) as ::core::ffi::c_int);
            (*dbh).set_alloc_own_columns((1 as ::core::ffi::c_int != 0) as bool);
            (*dbh).max_escaped_char_length = 2 as uint8_t;
            ret = 1 as ::core::ffi::c_int;
        }
    }
    (*dbh).methods = &raw const sqlite_methods;
    return ret;
}
#[no_mangle]
pub static mut pdo_sqlite_driver: pdo_driver_t = pdo_driver_t {
    driver_name: ::core::ptr::null::<::core::ffi::c_char>(),
    driver_name_len: 0,
    api_version: 0,
    db_handle_factory: None,
};
static mut arginfo_class_PDO_SQLite_Ext_sqliteCreateFunction: [zend_internal_arg_info; 5] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 5];
static mut arginfo_class_PDO_SQLite_Ext_sqliteCreateAggregate: [zend_internal_arg_info; 5] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 5];
static mut arginfo_class_PDO_SQLite_Ext_sqliteCreateCollation: [zend_internal_arg_info; 3] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 3];
static mut class_PDO_SQLite_Ext_methods: [zend_function_entry; 4] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
unsafe extern "C" fn run_static_initializers() {
    pdo_sqlite_driver = pdo_driver_t {
        driver_name: b"sqlite\0" as *const u8 as *const ::core::ffi::c_char,
        driver_name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        api_version: PDO_DRIVER_API as zend_ulong,
        db_handle_factory: Some(
            pdo_sqlite_handle_factory
                as unsafe extern "C" fn(*mut pdo_dbh_t, *mut zval) -> ::core::ffi::c_int,
        ),
    };
    class_PDO_SQLite_Ext_methods = [
        _zend_function_entry {
            fname: b"sqliteCreateFunction\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_SQLite_Ext_sqliteCreateFunction
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_SQLite_Ext_sqliteCreateFunction
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"sqliteCreateAggregate\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_SQLite_Ext_sqliteCreateAggregate
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_SQLite_Ext_sqliteCreateAggregate
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"sqliteCreateCollation\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_SQLite_Ext_sqliteCreateCollation
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_SQLite_Ext_sqliteCreateCollation
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_PDO_SQLite_Ext_sqliteCreateCollation = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"callback\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 12 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 12 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 12 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
    arginfo_class_PDO_SQLite_Ext_sqliteCreateAggregate = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"step\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 12 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 12 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 12 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"finalize\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 12 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 12 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 12 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"numArgs\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_PDO_SQLite_Ext_sqliteCreateFunction = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"callback\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 12 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 12 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 12 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"numArgs\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"flags\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];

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
pub struct sqlite3 {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct sqlite3_stmt {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct sqlite3_value {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct sqlite3_context {
    _private: [u8; 0],
}
