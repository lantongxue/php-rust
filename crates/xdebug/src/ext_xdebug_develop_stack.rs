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
extern "C" {
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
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
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static mut stderr: *mut FILE;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fputs(__s: *const ::core::ffi::c_char, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn _zend_bailout(filename: *const ::core::ffi::c_char, lineno: uint32_t) -> !;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_ini_string_ex(
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        orig: ::core::ffi::c_int,
        exists: *mut bool,
    ) -> *mut ::core::ffi::c_char;
    fn zend_read_property(
        scope: *mut zend_class_entry,
        object: *mut zend_object,
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        silent: bool,
        rv: *mut zval,
    ) -> *mut zval;
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
    );
    fn add_assoc_null_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
    );
    fn add_assoc_double_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        d: ::core::ffi::c_double,
    );
    fn add_assoc_str_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *mut zend_string,
    );
    fn add_assoc_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
    fn add_assoc_stringl_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
        length: size_t,
    );
    fn add_assoc_zval_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        value: *mut zval,
    );
    fn add_index_null(arg: *mut zval, index: zend_ulong);
    fn add_index_stringl(
        arg: *mut zval,
        index: zend_ulong,
        str: *const ::core::ffi::c_char,
        length: size_t,
    );
    fn zend_rebuild_symbol_table() -> *mut zend_array;
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_set_memory_limit(memory_limit: size_t) -> zend_result;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn zend_hash_index_update(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    static mut executor_globals: zend_executor_globals;
    fn zend_objects_store_mark_destructed(objects: *mut zend_objects_store);
    fn php_printf(format: *const ::core::ffi::c_char, ...) -> size_t;
    fn php_get_module_initialized() -> bool;
    fn php_log_err_with_severity(
        log_message: *const ::core::ffi::c_char,
        syslog_type_int: ::core::ffi::c_int,
    );
    static mut core_globals: _php_core_globals;
    fn xdebug_llist_insert_next(
        l: *mut xdebug_llist,
        e: *mut xdebug_llist_element,
        p: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_hash_apply_with_argument(
        h: *mut xdebug_hash,
        user: *mut ::core::ffi::c_void,
        cb: Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *mut xdebug_hash_element,
                *mut ::core::ffi::c_void,
            ) -> (),
        >,
        argument: *mut ::core::ffi::c_void,
    );
    fn xdebug_hash_destroy(h: *mut xdebug_hash);
    fn xdebug_str_add(
        xs: *mut xdebug_str,
        str: *const ::core::ffi::c_char,
        f: ::core::ffi::c_int,
    );
    fn xdebug_str_addl(
        xs: *mut xdebug_str,
        str: *const ::core::ffi::c_char,
        le: ::core::ffi::c_int,
        f: ::core::ffi::c_int,
    );
    fn xdebug_str_add_str(xs: *mut xdebug_str, str: *const xdebug_str);
    fn xdebug_str_add_zstr(xs: *mut xdebug_str, str: *const zend_string);
    fn xdebug_str_add_fmt(xs: *mut xdebug_str, fmt: *const ::core::ffi::c_char, ...);
    fn xdebug_str_addc(xs: *mut xdebug_str, letter: ::core::ffi::c_char);
    fn xdebug_str_create_from_char(c: *mut ::core::ffi::c_char) -> *mut xdebug_str;
    fn xdebug_str_destroy(s: *mut xdebug_str);
    fn xdebug_str_free(s: *mut xdebug_str);
    fn xdebug_sprintf(fmt: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    static mut xdebug_global_mode: ::core::ffi::c_int;
    fn xdebug_declared_var_hash_from_llist(list: *mut xdebug_llist) -> *mut xdebug_hash;
    fn xdebug_lib_set_active_data(execute_data: *mut zend_execute_data);
    fn xdebug_lib_set_active_symbol_table(symbol_table: *mut HashTable);
    fn xdebug_lib_get_active_symbol_table() -> *mut HashTable;
    fn xdebug_lib_register_compiled_variables(fse: *mut function_stack_entry);
    fn xdebug_strrstr(
        haystack: *const ::core::ffi::c_char,
        needle: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn xdebug_format_file_link(
        filename: *mut *mut ::core::ffi::c_char,
        error_filename: *const ::core::ffi::c_char,
        error_lineno: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn xdebug_format_filename(
        formatted_name: *mut *mut ::core::ffi::c_char,
        default_format: *const ::core::ffi::c_char,
        filename: *mut zend_string,
    ) -> ::core::ffi::c_int;
    fn xdebug_debugger_error_cb(
        error_filename: *mut zend_string,
        error_lineno: ::core::ffi::c_int,
        type_0: ::core::ffi::c_int,
        error_type_str: *mut ::core::ffi::c_char,
        buffer: *mut ::core::ffi::c_char,
    );
    static mut xdebug_globals: zend_xdebug_globals;
    fn xdebug_is_output_tty() -> ::core::ffi::c_int;
    static mut sapi_globals: sapi_globals_struct;
    fn sapi_header_op(
        op: sapi_header_op_enum,
        arg: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn php_escape_html_entities(
        old: *const ::core::ffi::c_uchar,
        oldlen: size_t,
        all: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        hint_charset: *const ::core::ffi::c_char,
    ) -> *mut zend_string;
    static mut zend_ce_throwable: *mut zend_class_entry;
    static mut zend_ce_error: *mut zend_class_entry;
    fn zend_throw_error_exception(
        exception_ce: *mut zend_class_entry,
        message: *mut zend_string,
        code: zend_long,
        severity: ::core::ffi::c_int,
    ) -> *mut zend_object;
    fn _smart_string_alloc_persistent(str: *mut smart_string, len: size_t);
    fn _smart_string_alloc(str: *mut smart_string, len: size_t);
    fn xdebug_get_printable_superglobals(
        html: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn xdebug_is_stack_frame_filtered(
        filter_type: ::core::ffi::c_int,
        fse: *mut function_stack_entry,
    ) -> ::core::ffi::c_int;
    fn xdebug_arg_ctor() -> *mut xdebug_arg;
    fn xdebug_arg_dtor(arg: *mut xdebug_arg);
    fn xdebug_explode(
        delim: *const ::core::ffi::c_char,
        str: *const ::core::ffi::c_char,
        args: *mut xdebug_arg,
        limit: ::core::ffi::c_int,
    );
    fn xdebug_get_php_symbol(retval: *mut zval, name: *mut xdebug_str);
    fn xdebug_xmlize(
        s_string: *mut ::core::ffi::c_char,
        len: size_t,
        newlen: *mut size_t,
    ) -> *mut ::core::ffi::c_char;
    fn xdebug_error_type_simple(type_0: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn xdebug_error_type(type_0: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn xdebug_show_fname(
        t: xdebug_func,
        flags: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn xdebug_get_zval_value_html(
        name: *mut ::core::ffi::c_char,
        val: *mut zval,
        debug_zval: ::core::ffi::c_int,
        options: *mut xdebug_var_export_options,
    ) -> *mut xdebug_str;
    fn xdebug_get_zval_value_line(
        val: *mut zval,
        debug_zval: ::core::ffi::c_int,
        options: *mut xdebug_var_export_options,
    ) -> *mut xdebug_str;
}
pub type size_t = usize;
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
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type off64_t = __off64_t;
pub type ssize_t = isize;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_llist_element {
    pub next: *mut _zend_llist_element,
    pub prev: *mut _zend_llist_element,
    pub data: [::core::ffi::c_char; 1],
}
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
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
pub struct smart_string {
    pub c: *mut ::core::ffi::c_char,
    pub len: size_t,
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
pub type user_opcode_handler_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
>;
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
pub type zend_bool = bool;
pub type xdebug_llist_dtor = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_llist_element {
    pub ptr: *mut ::core::ffi::c_void,
    pub prev: *mut _xdebug_llist_element,
    pub next: *mut _xdebug_llist_element,
}
pub type xdebug_llist_element = _xdebug_llist_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_llist {
    pub head: *mut xdebug_llist_element,
    pub tail: *mut xdebug_llist_element,
    pub dtor: xdebug_llist_dtor,
    pub size: size_t,
}
pub type xdebug_llist = _xdebug_llist;
pub type xdebug_hash_dtor_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type xdebug_hash_apply_sorter_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_hash {
    pub table: *mut *mut xdebug_llist,
    pub dtor: xdebug_hash_dtor_t,
    pub sorter: xdebug_hash_apply_sorter_t,
    pub slots: ::core::ffi::c_int,
    pub size: size_t,
}
pub type xdebug_hash = _xdebug_hash;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_hash_key {
    pub value: C2RustUnnamed_15,
    pub type_0: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub str_0: C2RustUnnamed_16,
    pub num: ::core::ffi::c_ulong,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub val: *mut ::core::ffi::c_char,
    pub len: ::core::ffi::c_uint,
}
pub type xdebug_hash_key = _xdebug_hash_key;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_hash_element {
    pub ptr: *mut ::core::ffi::c_void,
    pub key: xdebug_hash_key,
}
pub type xdebug_hash_element = _xdebug_hash_element;
pub type xdebug_vector_dtor = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_vector {
    pub capacity: size_t,
    pub count: size_t,
    pub element_size: size_t,
    pub data: *mut ::core::ffi::c_void,
    pub dtor: xdebug_vector_dtor,
}
pub type xdebug_vector = _xdebug_vector;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_nanotime_context {
    pub start_abs: uint64_t,
    pub last_abs: uint64_t,
    pub start_rel: uint64_t,
    pub last_rel: uint64_t,
    pub use_rel_time: ::core::ffi::c_int,
}
pub type xdebug_nanotime_context = _xdebug_nanotime_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_base_globals_t {
    pub stack: *mut xdebug_vector,
    pub fiber_stacks: *mut xdebug_hash,
    pub nanotime_context: xdebug_nanotime_context,
    pub start_nanotime: uint64_t,
    pub working_tsc_clock: ::core::ffi::c_uint,
    pub prev_memory: ::core::ffi::c_uint,
    pub output_is_tty: ::core::ffi::c_int,
    pub in_debug_info: zend_bool,
    pub error_reporting_override: zend_long,
    pub error_reporting_overridden: zend_bool,
    pub function_count: ::core::ffi::c_uint,
    pub last_eval_statement: *mut zend_string,
    pub last_exception_trace: *mut ::core::ffi::c_char,
    pub in_execution: zend_bool,
    pub in_var_serialisation: zend_bool,
    pub private_tmp: *mut ::core::ffi::c_char,
    pub control_socket_path: *mut ::core::ffi::c_char,
    pub control_socket_last_trigger: zend_long,
    pub control_socket_fd: ::core::ffi::c_int,
    pub filter_type_code_coverage: zend_long,
    pub filter_type_stack: zend_long,
    pub filter_type_tracing: zend_long,
    pub filters_code_coverage: *mut xdebug_llist,
    pub filters_stack: *mut xdebug_llist,
    pub filters_tracing: *mut xdebug_llist,
    pub php_version_compile_time: *const ::core::ffi::c_char,
    pub php_version_run_time: *const ::core::ffi::c_char,
}
pub type xdebug_base_globals_t = _xdebug_base_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_base_settings_t {
    pub control_socket_granularity: ::core::ffi::c_int,
    pub control_socket_threshold_ms: zend_long,
    pub max_nesting_level: zend_long,
}
pub type xdebug_base_settings_t = _xdebug_base_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_set {
    pub size: ::core::ffi::c_uint,
    pub setinfo: *mut ::core::ffi::c_uchar,
}
pub type xdebug_set = _xdebug_set;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_str {
    pub l: size_t,
    pub a: size_t,
    pub d: *mut ::core::ffi::c_char,
    pub rc: size_t,
    pub is_static: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_path {
    pub elements_count: ::core::ffi::c_uint,
    pub elements_size: ::core::ffi::c_uint,
    pub elements: *mut ::core::ffi::c_uint,
    pub hit: ::core::ffi::c_uchar,
}
pub type xdebug_path = _xdebug_path;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_path_info {
    pub paths_count: ::core::ffi::c_uint,
    pub paths_size: ::core::ffi::c_uint,
    pub paths: *mut *mut xdebug_path,
    pub path_hash: *mut xdebug_hash,
}
pub type xdebug_path_info = _xdebug_path_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_path_maps {
    pub remote_to_local_map: *mut xdebug_hash,
    pub local_to_remote_map: *mut xdebug_hash,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_var_name {
    pub name: *mut zend_string,
    pub data: zval,
    pub is_variadic: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_func {
    pub object_class: *mut zend_string,
    pub scope_class: *mut zend_string,
    pub function: *mut zend_string,
    pub include_filename: *mut zend_string,
    pub type_0: ::core::ffi::c_int,
    pub internal: ::core::ffi::c_int,
}
pub type xdebug_func = _xdebug_func;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_profile {
    pub nanotime: uint64_t,
    pub nanotime_mark: uint64_t,
    pub memory: ::core::ffi::c_long,
    pub mem_mark: ::core::ffi::c_long,
    pub call_list: *mut xdebug_llist,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _function_stack_entry {
    pub function: xdebug_func,
    pub function_nr: ::core::ffi::c_uint,
    pub user_defined_level: [u8; 2],
    pub varc: ::core::ffi::c_ushort,
    pub var: *mut xdebug_var_name,
    pub return_value: *mut zval,
    pub declared_vars: *mut xdebug_llist,
    pub symbol_table: *mut HashTable,
    pub execute_data: *mut zend_execute_data,
    pub is_variadic: ::core::ffi::c_uchar,
    pub is_trampoline: ::core::ffi::c_uchar,
    pub arg_done: ::core::ffi::c_uchar,
    pub has_line_breakpoints: bool,
    pub filtered_code_coverage: ::core::ffi::c_uchar,
    pub filtered_stack: ::core::ffi::c_uchar,
    pub filtered_tracing: ::core::ffi::c_uchar,
    pub code_coverage_init: bool,
    pub code_coverage_function_name: *mut ::core::ffi::c_char,
    pub code_coverage_filename: *mut zend_string,
    pub lineno: ::core::ffi::c_int,
    pub filename: *mut zend_string,
    pub memory: ::core::ffi::c_long,
    pub prev_memory: ::core::ffi::c_long,
    pub nanotime: uint64_t,
    pub function_call_traced: bool,
    pub profile: xdebug_profile,
    pub profiler: C2RustUnnamed_17,
    pub op_array: *mut zend_op_array,
    pub soap_error_cb: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut zend_string,
            uint32_t,
            *mut zend_string,
        ) -> (),
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub lineno: ::core::ffi::c_int,
    pub filename: *mut zend_string,
    pub function: *mut zend_string,
}
pub type function_stack_entry = _function_stack_entry;

// Hand-written replacement for the c2rust BitfieldStruct derive
// removed by cleanup: C `unsigned short user_defined:1; level:15;`
// (lib/lib.h) in the [u8; 2] user_defined_level storage, little-
// endian as on the x86_64 target. Setters mask to field width and
// preserve the sibling field, as the generated methods did.
impl _function_stack_entry {
    pub fn user_defined(&self) -> ::core::ffi::c_ushort {
        (u16::from_le_bytes(self.user_defined_level) & 1) as ::core::ffi::c_ushort
    }
    pub fn set_user_defined(&mut self, val: ::core::ffi::c_ushort) {
        let cur = u16::from_le_bytes(self.user_defined_level);
        self.user_defined_level =
            ((cur & !1u16) | (val as u16 & 1)).to_le_bytes();
    }
    pub fn level(&self) -> ::core::ffi::c_ushort {
        (u16::from_le_bytes(self.user_defined_level) >> 1) as ::core::ffi::c_ushort
    }
    pub fn set_level(&mut self, val: ::core::ffi::c_ushort) {
        let cur = u16::from_le_bytes(self.user_defined_level);
        self.user_defined_level =
            ((cur & 1u16) | ((val as u16 & 0x7fff) << 1)).to_le_bytes();
    }
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_multi_opcode_handler_t {
    pub handler: user_opcode_handler_t,
    pub next: *mut xdebug_multi_opcode_handler_t,
}
pub type xdebug_multi_opcode_handler_t = _xdebug_multi_opcode_handler_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_library_globals_t {
    pub start_with_request: ::core::ffi::c_int,
    pub start_upon_error: ::core::ffi::c_int,
    pub mode_from_environment: ::core::ffi::c_int,
    pub active_execute_data: *mut zend_execute_data,
    pub active_stack_entry: *mut function_stack_entry,
    pub active_symbol_table: *mut HashTable,
    pub active_object: *mut zval,
    pub headers: *mut xdebug_llist,
    pub dumped: zend_bool,
    pub do_collect_errors: zend_bool,
    pub log_file: *mut FILE,
    pub log_opened_message_sent: zend_bool,
    pub log_open_timestring: *mut ::core::ffi::c_char,
    pub diagnosis_buffer: *mut xdebug_str,
    pub path_mapping_information: *mut xdebug_path_maps,
    pub trait_location_map: *mut xdebug_hash,
    pub original_opcode_handlers: [user_opcode_handler_t; 256],
    pub opcode_multi_handlers: [*mut xdebug_multi_opcode_handler_t; 256],
    pub opcode_handlers_set: *mut xdebug_set,
}
pub type xdebug_library_globals_t = _xdebug_library_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_library_settings_t {
    pub requested_mode: *mut ::core::ffi::c_char,
    pub output_dir: *mut ::core::ffi::c_char,
    pub trigger_value: *mut ::core::ffi::c_char,
    pub file_link_format: *mut ::core::ffi::c_char,
    pub filename_format: *mut ::core::ffi::c_char,
    pub path_mapping: zend_bool,
    pub use_compression: zend_bool,
    pub display_max_children: zend_long,
    pub display_max_data: zend_long,
    pub display_max_depth: zend_long,
    pub log: *mut ::core::ffi::c_char,
    pub log_level: zend_long,
}
pub type xdebug_library_settings_t = _xdebug_library_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_coverage_file {
    pub name: *mut zend_string,
    pub lines: *mut xdebug_hash,
    pub functions: *mut xdebug_hash,
    pub has_branch_info: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_coverage_globals_t {
    pub code_coverage_active: zend_bool,
    pub code_coverage_info: *mut xdebug_hash,
    pub code_coverage_unused: zend_bool,
    pub code_coverage_dead_code_analysis: zend_bool,
    pub code_coverage_branch_check: zend_bool,
    pub dead_code_analysis_tracker_offset: ::core::ffi::c_int,
    pub dead_code_last_start_id: ::core::ffi::c_long,
    pub code_coverage_filter_offset: ::core::ffi::c_long,
    pub prefill_function_count: size_t,
    pub prefill_class_count: size_t,
    pub previous_filename: *mut zend_string,
    pub previous_file: *mut xdebug_coverage_file,
    pub previous_mark_filename: *mut zend_string,
    pub previous_mark_file: *mut xdebug_coverage_file,
    pub paths_stack: *mut xdebug_path_info,
    pub fiber_path_info_stacks: *mut xdebug_hash,
    pub visited_branches: *mut xdebug_hash,
    pub branches: C2RustUnnamed_18,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub size: ::core::ffi::c_uint,
    pub last_branch_nr: *mut ::core::ffi::c_int,
}
pub type xdebug_coverage_globals_t = _xdebug_coverage_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_coverage_settings_t {
    pub dummy: ::core::ffi::c_int,
}
pub type xdebug_coverage_settings_t = _xdebug_coverage_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _fd_buf {
    pub buffer: *mut ::core::ffi::c_char,
    pub buffer_size: ::core::ffi::c_int,
}
pub type fd_buf = _fd_buf;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_brk_info {
    pub id: ::core::ffi::c_int,
    pub brk_type: ::core::ffi::c_int,
    pub resolved: ::core::ffi::c_int,
    pub classname: *mut ::core::ffi::c_char,
    pub functionname: *mut ::core::ffi::c_char,
    pub exceptionname: *mut ::core::ffi::c_char,
    pub function_break_type: ::core::ffi::c_int,
    pub filename: *mut zend_string,
    pub original_lineno: ::core::ffi::c_int,
    pub resolved_lineno: ::core::ffi::c_int,
    pub condition: *mut ::core::ffi::c_char,
    pub disabled: ::core::ffi::c_int,
    pub temporary: ::core::ffi::c_int,
    pub hit_count: ::core::ffi::c_int,
    pub hit_value: ::core::ffi::c_int,
    pub hit_condition: ::core::ffi::c_int,
}
pub type xdebug_brk_info = _xdebug_brk_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_con {
    pub socket: ::core::ffi::c_int,
    pub host_type: ::core::ffi::c_int,
    pub options: *mut ::core::ffi::c_void,
    pub handler: *mut xdebug_remote_handler,
    pub buffer: *mut fd_buf,
    pub program_name: *mut zend_string,
    pub breakpoint_list: *mut xdebug_hash,
    pub function_breakpoints: *mut xdebug_hash,
    pub eval_id_lookup: *mut xdebug_hash,
    pub eval_id_sequence: ::core::ffi::c_int,
    pub line_breakpoints: *mut xdebug_llist,
    pub exception_breakpoints: *mut xdebug_hash,
    pub list: xdebug_debug_list,
    pub do_break: ::core::ffi::c_int,
    pub pending_breakpoint: *mut xdebug_brk_info,
    pub next_stack: *mut xdebug_vector,
    pub do_step: ::core::ffi::c_int,
    pub do_next: ::core::ffi::c_int,
    pub next_level: ::core::ffi::c_int,
    pub do_finish: ::core::ffi::c_int,
    pub do_connect_to_client: ::core::ffi::c_int,
    pub finish_level: ::core::ffi::c_int,
    pub finish_func_nr: ::core::ffi::c_int,
    pub send_notifications: ::core::ffi::c_int,
    pub inhibit_notifications: ::core::ffi::c_int,
    pub resolved_breakpoints: ::core::ffi::c_int,
    pub breakpoint_details: ::core::ffi::c_int,
    pub breakpoint_include_return_value: ::core::ffi::c_int,
    pub virtual_exception_value: ::core::ffi::c_int,
    pub connected_hostname: *mut ::core::ffi::c_char,
    pub connected_port: ::core::ffi::c_int,
    pub detached_message: *mut ::core::ffi::c_char,
}
pub type xdebug_debug_list = _xdebug_debug_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_debug_list {
    pub last_filename: *mut zend_string,
    pub last_line: ::core::ffi::c_int,
}
pub type xdebug_remote_handler = _xdebug_remote_handler;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_remote_handler {
    pub remote_init: Option<
        unsafe extern "C" fn(*mut xdebug_con, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub remote_deinit: Option<
        unsafe extern "C" fn(*mut xdebug_con) -> ::core::ffi::c_int,
    >,
    pub remote_error: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_char,
            *mut ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_uint,
            *mut xdebug_vector,
        ) -> ::core::ffi::c_int,
    >,
    pub break_on_line: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut xdebug_brk_info,
            *mut zend_string,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub remote_breakpoint: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut xdebug_vector,
            *mut xdebug_str,
            ::core::ffi::c_long,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_char,
            *mut ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            *mut xdebug_brk_info,
            *mut zval,
        ) -> ::core::ffi::c_int,
    >,
    pub resolve_breakpoints: Option<
        unsafe extern "C" fn(*mut xdebug_con, *mut zend_string) -> ::core::ffi::c_int,
    >,
    pub remote_stream_output: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            ::core::ffi::c_uint,
        ) -> ::core::ffi::c_int,
    >,
    pub remote_notification: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut xdebug_str,
            ::core::ffi::c_long,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_char,
            *mut ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub user_notification: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut zend_string,
            ::core::ffi::c_long,
            *mut zval,
        ) -> ::core::ffi::c_int,
    >,
    pub register_eval_id: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut function_stack_entry,
        ) -> ::core::ffi::c_int,
    >,
}
pub type xdebug_con = _xdebug_con;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_debugger_globals_t {
    pub status: ::core::ffi::c_int,
    pub reason: ::core::ffi::c_int,
    pub lastcmd: *const ::core::ffi::c_char,
    pub lasttransid: *mut ::core::ffi::c_char,
    pub current_return_value: *mut zval,
    pub remote_connection_enabled: zend_bool,
    pub remote_connection_pid: zend_ulong,
    pub breakpoints_allowed: zend_bool,
    pub suppress_return_value_step: zend_bool,
    pub detached: zend_bool,
    pub context: xdebug_con,
    pub breakpoint_count: ::core::ffi::c_uint,
    pub no_exec: ::core::ffi::c_uint,
    pub ide_key: *mut ::core::ffi::c_char,
    pub function_count: size_t,
    pub class_count: size_t,
    pub breakable_lines_map: *mut xdebug_hash,
    pub stdout_mode: ::core::ffi::c_int,
}
pub type xdebug_debugger_globals_t = _xdebug_debugger_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_debugger_settings_t {
    pub cloud_id: *mut ::core::ffi::c_char,
    pub cloud_shared_key: *mut ::core::ffi::c_char,
    pub client_port: zend_long,
    pub client_host: *mut ::core::ffi::c_char,
    pub discover_client_host: zend_bool,
    pub client_discovery_header: *mut ::core::ffi::c_char,
    pub connect_timeout_ms: zend_long,
    pub ide_key_setting: *mut ::core::ffi::c_char,
}
pub type xdebug_debugger_settings_t = _xdebug_debugger_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_develop_globals_t {
    pub do_monitor_functions: zend_bool,
    pub functions_to_monitor: *mut xdebug_hash,
    pub monitored_functions_found: *mut xdebug_llist,
    pub server: xdebug_llist,
    pub get: xdebug_llist,
    pub post: xdebug_llist,
    pub cookie: xdebug_llist,
    pub files: xdebug_llist,
    pub env: xdebug_llist,
    pub request: xdebug_llist,
    pub session: xdebug_llist,
    pub collected_errors: *mut xdebug_llist,
    pub in_at: zend_bool,
    pub last_exception_trace: C2RustUnnamed_19,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub next_slot: ::core::ffi::c_int,
    pub obj_ptr: [*mut zend_object; 8],
    pub stack_trace: [zval; 8],
}
pub type xdebug_develop_globals_t = _xdebug_develop_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_develop_settings_t {
    pub max_stack_frames: zend_long,
    pub show_ex_trace: zend_bool,
    pub show_error_trace: zend_bool,
    pub show_local_vars: zend_bool,
    pub force_display_errors: zend_bool,
    pub force_error_reporting: zend_long,
    pub halt_level: zend_long,
    pub cli_color: zend_long,
    pub dump_globals: zend_bool,
    pub dump_once: zend_bool,
    pub dump_undefined: zend_bool,
    pub do_scream: zend_bool,
}
pub type xdebug_develop_settings_t = _xdebug_develop_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_20 {
    pub base: xdebug_base_settings_t,
    pub coverage: xdebug_coverage_settings_t,
    pub debugger: xdebug_debugger_settings_t,
    pub develop: xdebug_develop_settings_t,
    pub gc_stats: xdebug_gc_stats_settings_t,
    pub library: xdebug_library_settings_t,
    pub profiler: xdebug_profiler_settings_t,
    pub tracing: xdebug_tracing_settings_t,
}
pub type xdebug_tracing_settings_t = _xdebug_tracing_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_tracing_settings_t {
    pub trace_output_name: *mut ::core::ffi::c_char,
    pub trace_options: zend_long,
    pub trace_format: zend_long,
    pub collect_assignments: zend_bool,
    pub collect_params: zend_bool,
    pub collect_return: zend_bool,
}
pub type xdebug_profiler_settings_t = _xdebug_profiler_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_profiler_settings_t {
    pub profiler_output_name: *mut ::core::ffi::c_char,
    pub profiler_append: zend_bool,
}
pub type xdebug_gc_stats_settings_t = _xdebug_gc_stats_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_gc_stats_settings_t {
    pub output_name: *mut ::core::ffi::c_char,
}
pub type zend_xdebug_globals = _zend_xdebug_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_xdebug_globals {
    pub globals: C2RustUnnamed_21,
    pub settings: C2RustUnnamed_20,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_21 {
    pub base: xdebug_base_globals_t,
    pub coverage: xdebug_coverage_globals_t,
    pub debugger: xdebug_debugger_globals_t,
    pub develop: xdebug_develop_globals_t,
    pub gc_stats: xdebug_gc_stats_globals_t,
    pub library: xdebug_library_globals_t,
    pub profiler: xdebug_profiler_globals_t,
    pub tracing: xdebug_tracing_globals_t,
}
pub type xdebug_tracing_globals_t = _xdebug_tracing_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_tracing_globals_t {
    pub trace_handler: *mut xdebug_trace_handler_t,
    pub trace_context: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_trace_handler_t {
    pub init: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_char,
            *mut zend_string,
            ::core::ffi::c_long,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub deinit: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub write_header: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub write_footer: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub get_filename: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_char,
    >,
    pub function_entry: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut function_stack_entry) -> (),
    >,
    pub function_exit: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut function_stack_entry) -> (),
    >,
    pub return_value: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut function_stack_entry,
            *mut zval,
        ) -> (),
    >,
    pub generator_return_value: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut function_stack_entry,
            *mut zend_generator,
        ) -> (),
    >,
    pub assignment: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut function_stack_entry,
            *mut ::core::ffi::c_char,
            *mut zval,
            *mut ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            *mut ::core::ffi::c_char,
            ::core::ffi::c_int,
        ) -> (),
    >,
}
pub type zend_generator = _zend_generator;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_generator {
    pub std: zend_object,
    pub execute_data: *mut zend_execute_data,
    pub frozen_call_stack: *mut zend_execute_data,
    pub value: zval,
    pub key: zval,
    pub retval: zval,
    pub send_target: *mut zval,
    pub largest_used_integer_key: zend_long,
    pub values: zval,
    pub node: zend_generator_node,
    pub execute_fake: zend_execute_data,
    pub func: *mut zend_function,
    pub flags: uint8_t,
}
pub type zend_generator_node = _zend_generator_node;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_generator_node {
    pub parent: *mut zend_generator,
    pub children: uint32_t,
    pub child: C2RustUnnamed_23,
    pub ptr: C2RustUnnamed_22,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_22 {
    pub leaf: *mut zend_generator,
    pub root: *mut zend_generator,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_23 {
    pub ht: *mut HashTable,
    pub single: *mut zend_generator,
}
pub type xdebug_profiler_globals_t = _xdebug_profiler_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_profiler_globals_t {
    pub active: zend_bool,
    pub profiler_start_nanotime: uint64_t,
    pub profile_file: xdebug_file,
    pub profile_filename_refs: *mut xdebug_hash,
    pub profile_last_filename_ref: ::core::ffi::c_int,
    pub php_internal_seen_before: ::core::ffi::c_int,
    pub profile_functionname_refs: *mut xdebug_hash,
    pub profile_last_functionname_ref: ::core::ffi::c_int,
}
pub type xdebug_file = _xdebug_file;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_file {
    pub type_0: ::core::ffi::c_int,
    pub fp: C2RustUnnamed_24,
    pub name: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_24 {
    pub normal: *mut FILE,
    pub gz: gzFile,
}
pub type gzFile = *mut gzFile_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct gzFile_s {
    pub have: ::core::ffi::c_uint,
    pub next: *mut ::core::ffi::c_uchar,
    pub pos: off64_t,
}
pub type xdebug_gc_stats_globals_t = _xdebug_gc_stats_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_gc_stats_globals_t {
    pub active: zend_bool,
    pub file: *mut FILE,
    pub filename: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_var_export_options {
    pub max_children: ::core::ffi::c_int,
    pub max_data: ::core::ffi::c_int,
    pub max_depth: ::core::ffi::c_int,
    pub show_hidden: ::core::ffi::c_int,
    pub extended_properties: ::core::ffi::c_int,
    pub encode_as_extended_property: ::core::ffi::c_int,
    pub show_location: ::core::ffi::c_int,
    pub runtime: *mut xdebug_var_runtime_page,
    pub no_decoration: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_var_runtime_page {
    pub page: ::core::ffi::c_int,
    pub current_element_nr: ::core::ffi::c_int,
    pub start_element_nr: ::core::ffi::c_int,
    pub end_element_nr: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_headers_struct {
    pub headers: zend_llist,
    pub http_response_code: ::core::ffi::c_int,
    pub send_default_content_type: ::core::ffi::c_uchar,
    pub mimetype: *mut ::core::ffi::c_char,
    pub http_status_line: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_post_entry {
    pub content_type: *mut ::core::ffi::c_char,
    pub content_type_len: uint32_t,
    pub post_reader: Option<unsafe extern "C" fn() -> ()>,
    pub post_handler: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_char, *mut ::core::ffi::c_void) -> (),
    >,
}
pub type sapi_post_entry = _sapi_post_entry;
pub type sapi_header_op_enum = ::core::ffi::c_uint;
pub const SAPI_HEADER_SET_STATUS: sapi_header_op_enum = 5;
pub const SAPI_HEADER_DELETE_ALL: sapi_header_op_enum = 4;
pub const SAPI_HEADER_DELETE_PREFIX: sapi_header_op_enum = 3;
pub const SAPI_HEADER_DELETE: sapi_header_op_enum = 2;
pub const SAPI_HEADER_ADD: sapi_header_op_enum = 1;
pub const SAPI_HEADER_REPLACE: sapi_header_op_enum = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_request_info {
    pub request_method: *const ::core::ffi::c_char,
    pub query_string: *mut ::core::ffi::c_char,
    pub cookie_data: *mut ::core::ffi::c_char,
    pub content_length: zend_long,
    pub path_translated: *mut ::core::ffi::c_char,
    pub request_uri: *mut ::core::ffi::c_char,
    pub request_body: *mut _php_stream,
    pub content_type: *const ::core::ffi::c_char,
    pub headers_only: bool,
    pub no_headers: bool,
    pub headers_read: bool,
    pub post_entry: *mut sapi_post_entry,
    pub content_type_dup: *mut ::core::ffi::c_char,
    pub auth_user: *mut ::core::ffi::c_char,
    pub auth_password: *mut ::core::ffi::c_char,
    pub auth_digest: *mut ::core::ffi::c_char,
    pub argv0: *mut ::core::ffi::c_char,
    pub current_user: *mut ::core::ffi::c_char,
    pub current_user_length: ::core::ffi::c_int,
    pub argc: ::core::ffi::c_int,
    pub argv: *mut *mut ::core::ffi::c_char,
    pub proto_num: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_request_parse_body_context {
    pub throw_exceptions: bool,
    pub options_cache: [C2RustUnnamed_25; 5],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_25 {
    pub set: bool,
    pub value: zend_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_globals_struct {
    pub server_context: *mut ::core::ffi::c_void,
    pub request_info: sapi_request_info,
    pub sapi_headers: sapi_headers_struct,
    pub read_post_bytes: int64_t,
    pub post_read: ::core::ffi::c_uchar,
    pub headers_sent: ::core::ffi::c_uchar,
    pub global_stat: zend_stat_t,
    pub default_mimetype: *mut ::core::ffi::c_char,
    pub default_charset: *mut ::core::ffi::c_char,
    pub rfc1867_uploaded_files: *mut HashTable,
    pub post_max_size: zend_long,
    pub options: ::core::ffi::c_int,
    pub sapi_started: bool,
    pub global_request_time: ::core::ffi::c_double,
    pub known_post_content_types: HashTable,
    pub callback_func: zval,
    pub fci_cache: zend_fcall_info_cache,
    pub request_parse_body_context: sapi_request_parse_body_context,
}
pub type sapi_globals_struct = _sapi_globals_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_header_line {
    pub line: *const ::core::ffi::c_char,
    pub line_len: size_t,
    pub c2rust_unnamed: C2RustUnnamed_26,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_26 {
    pub response_code: zend_long,
    pub header_len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_arg {
    pub c: ::core::ffi::c_int,
    pub args: *mut *mut ::core::ffi::c_char,
}
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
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
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_ACC_USER_ARG_INFO: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 26 as ::core::ffi::c_int;
pub const ZEND_CALL_HAS_SYMBOL_TABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 20 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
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
unsafe extern "C" fn add_next_index_zval(
    mut arg: *mut zval,
    mut value: *mut zval,
) -> zend_result {
    return (if !zend_hash_next_index_insert(
            (*arg).value.arr as *mut HashTable,
            value as *mut zval,
        )
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_array_ht(
    mut arg: *const zval,
    mut dest: *mut *mut HashTable,
    mut check_null: bool,
    mut or_object: bool,
    mut separate: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = (*arg).value.arr as *mut HashTable;
    } else if php_zend_type_core::value_is_nonzero(or_object as ::core::ffi::c_int)
        && (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut zobj: *mut zend_object = (*arg).value.obj as *mut zend_object;
        if php_zend_type_core::value_is_nonzero(separate as ::core::ffi::c_int) && !(*zobj).properties.is_null()
            && (zend_gc_refcount(&raw mut (*(*zobj).properties).gc) > 1 as uint32_t)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            if (zval_gc_flags((*(*zobj).properties).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
                == 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                zend_gc_delref(&raw mut (*(*zobj).properties).gc);
            }
            (*zobj).properties = zend_array_dup((*zobj).properties);
        }
        *dest = (*(*zobj).handlers)
            .get_properties
            .expect("non-null function pointer")(zobj);
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<HashTable>();
    } else {
        return 0 as ::core::ffi::c_int != 0
    }
    return 1 as ::core::ffi::c_int != 0;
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
        != 0 && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
unsafe extern "C" fn zend_string_free(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zval_gc_flags((*s).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
        {
            free(s as *mut ::core::ffi::c_void);
        } else {
            _efree(s as *mut ::core::ffi::c_void);
        };
    }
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
unsafe extern "C" fn zend_string_equal_content(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return (*s1).len == (*s2).len
        && php_zend_type_core::value_is_nonzero(zend_string_equal_val(s1, s2) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return s1 == s2 || php_zend_type_core::value_is_nonzero(zend_string_equal_content(s1, s2) as ::core::ffi::c_int);
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
    }
}
#[inline(always)]
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || php_zend_type_core::value_is_nonzero(instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int);
}
pub const LOG_NOTICE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const PHP_DISPLAY_ERRORS_STDERR: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn xdebug_vector_element_get(
    mut v: *mut xdebug_vector,
    mut index: size_t,
) -> *mut ::core::ffi::c_void {
    if v.is_null() || index >= (*v).count {
        return NULL_0;
    }
    return ((*v).data as *mut ::core::ffi::c_char)
        .offset(index.wrapping_mul((*v).element_size) as isize)
        as *mut ::core::ffi::c_void;
}
#[inline]
unsafe extern "C" fn xdebug_vector_element_is_valid(
    mut v: *mut xdebug_vector,
    mut element: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    if (element as *mut ::core::ffi::c_char) < (*v).data as *mut ::core::ffi::c_char {
        return 0 as ::core::ffi::c_int;
    }
    if element as *mut ::core::ffi::c_char
        > ((*v).data as *mut ::core::ffi::c_char)
            .offset(
                (*v).count.wrapping_sub(1 as size_t).wrapping_mul((*v).element_size)
                    as isize,
            )
    {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
pub const XFUNC_STATIC_MEMBER: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const XFUNC_INCLUDES: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const XDEBUG_BUILT_IN: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_LAST_EXCEPTION_TRACE_SLOTS: ::core::ffi::c_int = 8
    as ::core::ffi::c_int;
static mut text_formats: [*const ::core::ffi::c_char; 22] = [
    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"%s: %s in %s on line %d\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"\nCall Stack:\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"%10.4F %10ld %3d. %s(\0" as *const u8 as *const ::core::ffi::c_char,
    b"'%s'\0" as *const u8 as *const ::core::ffi::c_char,
    b") %s:%d\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"\n\nVariables in local scope (#%d):\n\0" as *const u8
        as *const ::core::ffi::c_char,
    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"  $%s = %s\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"  $%s = *uninitialized*\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"SCREAM:  Error suppression ignored for\n\0" as *const u8
        as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    b"\n%sCall Stack:\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"%sThe stack is empty or not available\n\0" as *const u8
        as *const ::core::ffi::c_char,
    b"%s%10.4F %10ld %3d. %s() %s:%d\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"\n%s\0" as *const u8 as *const ::core::ffi::c_char,
    b"\n%sNested Exceptions:\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
    b"\t\0" as *const u8 as *const ::core::ffi::c_char,
];
static mut ansi_formats: [*const ::core::ffi::c_char; 22] = [
    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"\x1B[1m\x1B[31m%s\x1B[0m: %s\x1B[22m in \x1B[31m%s\x1B[0m on line \x1B[32m%d\x1B[0m\x1B[22m\n\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"\n\x1B[1mCall Stack:\x1B[22m\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"%10.4F %10ld %3d. %s(\0" as *const u8 as *const ::core::ffi::c_char,
    b"'%s'\0" as *const u8 as *const ::core::ffi::c_char,
    b") %s:%d\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"\n\nVariables in local scope (#%d):\n\0" as *const u8
        as *const ::core::ffi::c_char,
    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"  $%s = %s\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"  $%s = *uninitialized*\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"\x1B[1m\x1B[31mSCREAM\x1B[0m:  Error suppression ignored for\n\0" as *const u8
        as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    b"\n%s\x1B[1mCall Stack:\x1B[22m\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"%sThe stack is empty or not available\n\0" as *const u8
        as *const ::core::ffi::c_char,
    b"%s%10.4F %10ld %3d. %s() %s:%d\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"\n%s\0" as *const u8 as *const ::core::ffi::c_char,
    b"\n%s\x1B[1mNested Exceptions:\x1B[22m\n\0" as *const u8
        as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
    b"\t\0" as *const u8 as *const ::core::ffi::c_char,
];
static mut html_formats: [*const ::core::ffi::c_char; 22] = [
    b"<br />\n<font size='1'><table class='xdebug-error xe-%s%s' dir='ltr' border='1' cellspacing='0' cellpadding='1'>\n\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"<tr><th align='left' bgcolor='#f57900' colspan=\"5\"><span style='background-color: #cc0000; color: #fce94f; font-size: x-large;'>( ! )</span> %s: %s in %s on line <i>%d</i></th></tr>\n\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"<tr><th align='left' bgcolor='#e9b96e' colspan='5'>Call Stack</th></tr>\n<tr><th align='center' bgcolor='#eeeeec'>#</th><th align='left' bgcolor='#eeeeec'>Time</th><th align='left' bgcolor='#eeeeec'>Memory</th><th align='left' bgcolor='#eeeeec'>Function</th><th align='left' bgcolor='#eeeeec'>Location</th></tr>\n\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"<tr><td bgcolor='#eeeeec' align='center'>%d</td><td bgcolor='#eeeeec' align='center'>%.4F</td><td bgcolor='#eeeeec' align='right'>%ld</td><td bgcolor='#eeeeec'>%s( \0"
        as *const u8 as *const ::core::ffi::c_char,
    b"<font color='#00bb00'>'%s'</font>\0" as *const u8 as *const ::core::ffi::c_char,
    b" )</td><td title='%s' bgcolor='#eeeeec'>%s<b>:</b>%d</td></tr>\n\0" as *const u8
        as *const ::core::ffi::c_char,
    b"<tr><th align='left' colspan='5' bgcolor='#e9b96e'>Variables in local scope (#%d)</th></tr>\n\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"</table></font>\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"<tr><td colspan='2' align='right' bgcolor='#eeeeec' valign='top'><pre>$%s&nbsp;=</pre></td><td colspan='3' bgcolor='#eeeeec'>%s</td></tr>\n\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"<tr><td colspan='2' align='right' bgcolor='#eeeeec' valign='top'><pre>$%s&nbsp;=</pre></td><td colspan='3' bgcolor='#eeeeec' valign='top'><i>Undefined</i></td></tr>\n\0"
        as *const u8 as *const ::core::ffi::c_char,
    b" )</td><td title='%s' bgcolor='#eeeeec'><a style='color: black' href='%s'>%s<b>:</b>%d</a></td></tr>\n\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"<tr><th align='left' bgcolor='#f57900' colspan=\"5\"><span style='background-color: #cc0000; color: #fce94f; font-size: x-large;'>( ! )</span> %s: %s in <a style='color: black' href='%s'>%s</a> on line <i>%d</i></th></tr>\n\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"<tr><th align='left' bgcolor='#f57900' colspan=\"5\"><span style='background-color: #cc0000; color: #fce94f; font-size: x-large;'>( ! )</span> SCREAM: Error suppression ignored for</th></tr>\n\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"%s<tr><th align='left' bgcolor='#e9b96e' colspan='5'>Call Stack</th></tr>\n<tr><th align='center' bgcolor='#eeeeec'>#</th><th align='left' bgcolor='#eeeeec'>Time</th><th align='left' bgcolor='#eeeeec'>Memory</th><th align='left' bgcolor='#eeeeec'>Function</th><th align='left' bgcolor='#eeeeec'>Location</th></tr>\n\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"%s<tr><td colspan='5' bgcolor='#eeeeec'>The stack is empty or not available</td></tr>\n\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"%s<tr><td bgcolor='#eeeeec' align='center'>%d</td><td bgcolor='#eeeeec' align='center'>%.4F</td><td bgcolor='#eeeeec' align='right'>%ld</td><td bgcolor='#eeeeec'>%s()</td><td title='%s' bgcolor='#eeeeec'><a style='color: black' href='%s'>%s<b>:</b>%d</a></td></tr>\n\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"%s<table class='xdebug-error xe-nested' style='width: 80%; margin: 1em' dir='ltr' border='1' cellspacing='0' cellpadding='1'>\n\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"%s<tr><th align='left' bgcolor='#e9b96e' colspan='5'>Nested Exceptions</th></tr><tr><td colspan='5'>\n\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"</table></tr>\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"<tr><td bgcolor='#eeeeec' align='center'>%d</td><td bgcolor='#eeeeec' align='center'>%.4F</td><td bgcolor='#eeeeec' align='right'>%ld</td><td bgcolor='#eeeeec'>%s()</td><td title='%s' bgcolor='#eeeeec'>%s<b>:</b>%d</td></tr>\n\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
];
unsafe extern "C" fn select_formats(
    mut html: ::core::ffi::c_int,
) -> *mut *const ::core::ffi::c_char {
    if html != 0 {
        return &raw mut html_formats as *mut *const ::core::ffi::c_char
    } else if xdebug_globals.settings.develop.cli_color == 1 as zend_long
        && xdebug_is_output_tty() != 0
        || xdebug_globals.settings.develop.cli_color == 2 as zend_long
    {
        return &raw mut ansi_formats as *mut *const ::core::ffi::c_char
    } else {
        return &raw mut text_formats as *mut *const ::core::ffi::c_char
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_log_stack(
    mut error_type_str: *const ::core::ffi::c_char,
    mut buffer: *mut ::core::ffi::c_char,
    mut error_filename: *const ::core::ffi::c_char,
    error_lineno: ::core::ffi::c_int,
) {
    let mut tmp_log_message: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut i: ::core::ffi::c_int = 0;
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    tmp_log_message = xdebug_sprintf(
        b"PHP %s:  %s in %s on line %d\0" as *const u8 as *const ::core::ffi::c_char,
        error_type_str,
        buffer,
        error_filename,
        error_lineno,
    );
    php_log_err_with_severity(tmp_log_message, LOG_NOTICE);
    free(tmp_log_message as *mut ::core::ffi::c_void);
    if xdebug_globals.globals.base.stack.is_null()
        || (*xdebug_globals.globals.base.stack).count < 1 as size_t
    {
        return;
    }
    fse = xdebug_vector_element_get(xdebug_globals.globals.base.stack, 0 as size_t)
        as *mut function_stack_entry;
    php_log_err_with_severity(
        b"PHP Stack trace:\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        LOG_NOTICE,
    );
    i = 0 as ::core::ffi::c_int;
    while (i as size_t) < (*xdebug_globals.globals.base.stack).count {
        let mut c: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut j: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        let mut tmp_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut log_buffer: xdebug_str = xdebug_str {
            l: 0 as size_t,
            a: 0 as size_t,
            d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            rc: 0 as size_t,
            is_static: true_0 != 0,
        };
        let mut variadic_opened: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut sent_variables: ::core::ffi::c_int = (*fse).varc as ::core::ffi::c_int;
        if sent_variables > 0 as ::core::ffi::c_int
            && (*(*fse).var.offset((sent_variables - 1 as ::core::ffi::c_int) as isize))
                .is_variadic != 0
            && zval_get_type(
                &raw mut (*(*fse)
                    .var
                    .offset((sent_variables - 1 as ::core::ffi::c_int) as isize))
                    .data,
            ) as ::core::ffi::c_int == IS_UNDEF
        {
            sent_variables -= 1;
        }
        tmp_name = xdebug_show_fname((*fse).function, XDEBUG_SHOW_FNAME_DEFAULT);
        xdebug_str_add_fmt(
            &raw mut log_buffer,
            b"PHP %3d. %s(\0" as *const u8 as *const ::core::ffi::c_char,
            (*fse).level() as ::core::ffi::c_int,
            tmp_name,
        );
        free(tmp_name as *mut ::core::ffi::c_void);
        j = 0 as ::core::ffi::c_uint;
        while j < sent_variables as ::core::ffi::c_uint {
            let mut tmp_value: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
            if c != 0 {
                xdebug_str_addl(
                    &raw mut log_buffer,
                    b", \0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            } else {
                c = 1 as ::core::ffi::c_int;
            }
            if (*(*fse).var.offset(j as isize)).is_variadic != 0 {
                xdebug_str_addl(
                    &raw mut log_buffer,
                    b"...\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
                variadic_opened = 1 as ::core::ffi::c_int;
            }
            if !(*(*fse).var.offset(j as isize)).name.is_null() {
                xdebug_str_add_fmt(
                    &raw mut log_buffer,
                    b"$%s = \0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*(*fse).var.offset(j as isize)).name).val
                        as *mut ::core::ffi::c_char,
                );
            }
            if (*(*fse).var.offset(j as isize)).is_variadic != 0 {
                xdebug_str_addl(
                    &raw mut log_buffer,
                    b"variadic(\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
                c = 0 as ::core::ffi::c_int;
            } else if !(zval_get_type(&raw mut (*(*fse).var.offset(j as isize)).data)
                as ::core::ffi::c_int == IS_UNDEF)
            {
                tmp_value = xdebug_get_zval_value_line(
                    &raw mut (*(*fse).var.offset(j as isize)).data,
                    0 as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<xdebug_var_export_options>(),
                );
                xdebug_str_add_str(&raw mut log_buffer, tmp_value);
                xdebug_str_free(tmp_value);
            } else {
                xdebug_str_addl(
                    &raw mut log_buffer,
                    b"*uninitialized*\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            }
            j = j.wrapping_add(1);
        }
        if variadic_opened != 0 {
            xdebug_str_addl(
                &raw mut log_buffer,
                b")\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        xdebug_str_add_fmt(
            &raw mut log_buffer,
            b") %s:%d\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*fse).filename).val as *mut ::core::ffi::c_char,
            (*fse).lineno,
        );
        php_log_err_with_severity(log_buffer.d, LOG_NOTICE);
        xdebug_str_destroy(&raw mut log_buffer);
        i += 1;
        fse = fse.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_append_error_head(
    mut str: *mut xdebug_str,
    mut html: ::core::ffi::c_int,
    mut error_type_str: *const ::core::ffi::c_char,
) {
    let mut formats: *mut *const ::core::ffi::c_char = select_formats(html);
    if html != 0 {
        xdebug_str_add_fmt(
            str,
            *formats.offset(0 as ::core::ffi::c_int as isize),
            error_type_str,
            if php_zend_type_core::value_is_nonzero(xdebug_globals.globals.develop.in_at as ::core::ffi::c_int) {
                b" xe-scream\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
        if xdebug_globals.globals.develop.in_at {
            xdebug_str_addl(
                str,
                *formats.offset(12 as ::core::ffi::c_int as isize),
                strlen(*formats.offset(12 as ::core::ffi::c_int as isize))
                    as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
    } else {
        xdebug_str_addl(
            str,
            *formats.offset(0 as ::core::ffi::c_int as isize),
            strlen(*formats.offset(0 as ::core::ffi::c_int as isize))
                as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        if xdebug_globals.globals.develop.in_at {
            xdebug_str_addl(
                str,
                *formats.offset(10 as ::core::ffi::c_int as isize),
                strlen(*formats.offset(10 as ::core::ffi::c_int as isize))
                    as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_append_error_description(
    mut str: *mut xdebug_str,
    mut html: ::core::ffi::c_int,
    mut error_type_str: *const ::core::ffi::c_char,
    mut buffer: *const ::core::ffi::c_char,
    mut error_filename: *const ::core::ffi::c_char,
    error_lineno: ::core::ffi::c_int,
) {
    let mut formats: *mut *const ::core::ffi::c_char = select_formats(html);
    let mut escaped: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if html == 0 {
        escaped = _estrdup(buffer);
    } else {
        let mut tmp: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut first_closing: *mut ::core::ffi::c_char = strchr(buffer, ']' as i32);
        if !first_closing.is_null()
            && !strstr(
                    buffer,
                    b"() [<a href=\0" as *const u8 as *const ::core::ffi::c_char,
                )
                .is_null()
        {
            let mut special_escaped: smart_string = smart_string {
                c: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                len: 0 as size_t,
                a: 0 as size_t,
            };
            *first_closing = '\0' as i32 as ::core::ffi::c_char;
            first_closing = first_closing.offset(1);
            smart_string_appendl_ex(
                &raw mut special_escaped,
                buffer,
                strlen(buffer),
                0 as ::core::ffi::c_int != 0,
            );
            tmp = php_escape_html_entities(
                first_closing as *mut ::core::ffi::c_uchar,
                strlen(first_closing),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            smart_string_appendl_ex(
                &raw mut special_escaped,
                &raw mut (*tmp).val as *mut ::core::ffi::c_char,
                strlen(&raw mut (*tmp).val as *mut ::core::ffi::c_char),
                0 as ::core::ffi::c_int != 0,
            );
            zend_string_free(tmp as *mut zend_string);
            smart_string_0(&raw mut special_escaped);
            escaped = _estrdup(special_escaped.c);
            smart_string_free_ex(&raw mut special_escaped, 0 as ::core::ffi::c_int != 0);
        } else if strncmp(
            buffer,
            b"assert()\0" as *const u8 as *const ::core::ffi::c_char,
            8 as size_t,
        ) == 0 as ::core::ffi::c_int
        {
            escaped = _estrdup(buffer);
        } else {
            tmp = php_escape_html_entities(
                buffer as *mut ::core::ffi::c_uchar,
                strlen(buffer),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            escaped = _estrdup(&raw mut (*tmp).val as *mut ::core::ffi::c_char);
            zend_string_free(tmp as *mut zend_string);
        }
    }
    if strlen(xdebug_globals.settings.library.file_link_format) > 0 as size_t
        && html != 0
        && strcmp(
            error_filename,
            b"Unknown\0" as *const u8 as *const ::core::ffi::c_char,
        ) != 0 as ::core::ffi::c_int
    {
        let mut file_link: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        xdebug_format_file_link(&raw mut file_link, error_filename, error_lineno);
        xdebug_str_add_fmt(
            str,
            *formats.offset(11 as ::core::ffi::c_int as isize),
            error_type_str,
            escaped,
            file_link,
            error_filename,
            error_lineno,
        );
        free(file_link as *mut ::core::ffi::c_void);
    } else {
        xdebug_str_add_fmt(
            str,
            *formats.offset(1 as ::core::ffi::c_int as isize),
            error_type_str,
            escaped,
            error_filename,
            error_lineno,
        );
    }
    _efree(escaped as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn xdebug_append_error_description_from_object(
    mut str: *mut xdebug_str,
    mut html: ::core::ffi::c_int,
    mut exception_obj: *mut zval,
) {
    let mut message: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut file: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut line: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut dummy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if zval_get_type(exception_obj) as ::core::ffi::c_int != IS_OBJECT
        || !instanceof_function((*(*exception_obj).value.obj).ce, zend_ce_throwable)
    {
        return;
    }
    message = zend_read_property(
        (*(*exception_obj).value.obj).ce as *mut zend_class_entry,
        (*exception_obj).value.obj as *mut zend_object,
        b"message\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
        &raw mut dummy,
    );
    file = zend_read_property(
        (*(*exception_obj).value.obj).ce as *mut zend_class_entry,
        (*exception_obj).value.obj as *mut zend_object,
        b"file\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
        &raw mut dummy,
    );
    line = zend_read_property(
        (*(*exception_obj).value.obj).ce as *mut zend_class_entry,
        (*exception_obj).value.obj as *mut zend_object,
        b"line\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
        &raw mut dummy,
    );
    if message.is_null() || file.is_null() || line.is_null()
        || zval_get_type(message) as ::core::ffi::c_int != IS_STRING
        || zval_get_type(file) as ::core::ffi::c_int != IS_STRING
        || zval_get_type(line) as ::core::ffi::c_int != IS_LONG
    {
        return;
    }
    xdebug_append_error_description(
        str,
        html,
        &raw mut (*(*(*(*exception_obj).value.obj).ce).name).val
            as *mut ::core::ffi::c_char,
        &raw mut (*(*message).value.str_0).val as *mut ::core::ffi::c_char,
        &raw mut (*(*file).value.str_0).val as *mut ::core::ffi::c_char,
        (*line).value.lval as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn xdebug_append_sub_header(
    mut str: *mut xdebug_str,
    mut html: ::core::ffi::c_int,
) {
    let mut formats: *mut *const ::core::ffi::c_char = select_formats(html);
    xdebug_str_add_fmt(
        str,
        *formats.offset(17 as ::core::ffi::c_int as isize),
        *formats.offset(21 as ::core::ffi::c_int as isize),
    );
}
unsafe extern "C" fn add_single_value(
    mut str: *mut xdebug_str,
    mut zv: *mut zval,
    mut html: ::core::ffi::c_int,
) {
    let mut tmp_value: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut tmp_html_value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut newlen: size_t = 0;
    if html != 0 {
        tmp_value = xdebug_get_zval_value_line(
            zv,
            0 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<xdebug_var_export_options>(),
        );
        tmp_html_value = xdebug_xmlize((*tmp_value).d, (*tmp_value).l, &raw mut newlen);
        xdebug_str_addl(
            str,
            b"<span>\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        xdebug_str_add(str, tmp_html_value, 0 as ::core::ffi::c_int);
        xdebug_str_addl(
            str,
            b"</span>\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        xdebug_str_free(tmp_value);
        _efree(tmp_html_value as *mut ::core::ffi::c_void);
    } else {
        tmp_value = xdebug_get_zval_value_line(
            zv,
            0 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<xdebug_var_export_options>(),
        );
        if !tmp_value.is_null() {
            xdebug_str_add_str(str, tmp_value);
            xdebug_str_free(tmp_value);
        } else {
            xdebug_str_addl(
                str,
                b"???\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
    };
}
unsafe extern "C" fn zval_from_stack_add_frame_parameters(
    mut frame: *mut zval,
    mut fse: *mut function_stack_entry,
    mut params_as_values: bool,
) {
    let mut j: ::core::ffi::c_uint = 0;
    let mut params: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut variadic_opened: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut sent_variables: ::core::ffi::c_int = (*fse).varc as ::core::ffi::c_int;
    if sent_variables > 0 as ::core::ffi::c_int
        && (*(*fse).var.offset((sent_variables - 1 as ::core::ffi::c_int) as isize))
            .is_variadic != 0
        && zval_get_type(
            &raw mut (*(*fse)
                .var
                .offset((sent_variables - 1 as ::core::ffi::c_int) as isize))
                .data,
        ) as ::core::ffi::c_int == IS_UNDEF
    {
        sent_variables -= 1;
    }
    params = _ecalloc(1 as size_t, ::core::mem::size_of::<zval>() as size_t)
        as *mut zval;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = params;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_zval_ex(
        frame,
        b"params\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        params,
    );
    j = 0 as ::core::ffi::c_uint;
    while j < sent_variables as ::core::ffi::c_uint {
        if (*(*fse).var.offset(j as isize)).is_variadic != 0 {
            let mut vparams: *mut zval = ::core::ptr::null_mut::<zval>();
            vparams = _ecalloc(1 as size_t, ::core::mem::size_of::<zval>() as size_t)
                as *mut zval;
            let mut __arr_0: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_0: *mut zval = vparams;
            (*__z_0).value.arr = __arr_0 as *mut zend_array;
            (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
            if !(*(*fse).var.offset(j as isize)).name.is_null() {
                add_assoc_zval_ex(
                    params,
                    &raw mut (*(*(*fse).var.offset(j as isize)).name).val
                        as *mut ::core::ffi::c_char,
                    (*(*(*fse).var.offset(j as isize)).name).len,
                    vparams,
                );
            } else {
                add_index_zval(params, j as zend_ulong, vparams);
            }
            _efree(params as *mut ::core::ffi::c_void);
            params = vparams;
            variadic_opened = 1 as ::core::ffi::c_int;
        } else if params_as_values {
            if !(*(*fse).var.offset(j as isize)).name.is_null() && variadic_opened == 0 {
                if zval_get_type(&raw mut (*(*fse).var.offset(j as isize)).data)
                    as ::core::ffi::c_int == IS_UNDEF
                {
                    add_assoc_null_ex(
                        params,
                        &raw mut (*(*(*fse).var.offset(j as isize)).name).val
                            as *mut ::core::ffi::c_char,
                        (*(*(*fse).var.offset(j as isize)).name).len,
                    );
                } else if zval_get_type(&raw mut (*(*fse).var.offset(j as isize)).data)
                    as ::core::ffi::c_int != IS_RESOURCE
                {
                    let mut _pz: *mut zval = &raw mut (*(*fse).var.offset(j as isize))
                        .data;
                    if (*_pz).u1.v.type_flags as ::core::ffi::c_int
                        != 0 as ::core::ffi::c_int
                    {
                        zval_addref_p(_pz as *mut zval);
                    }
                    add_assoc_zval_ex(
                        params,
                        &raw mut (*(*(*fse).var.offset(j as isize)).name).val
                            as *mut ::core::ffi::c_char,
                        (*(*(*fse).var.offset(j as isize)).name).len,
                        &raw mut (*(*fse).var.offset(j as isize)).data,
                    );
                }
            } else if zval_get_type(&raw mut (*(*fse).var.offset(j as isize)).data)
                as ::core::ffi::c_int == IS_UNDEF
            {
                add_index_null(
                    params,
                    j.wrapping_sub(variadic_opened as ::core::ffi::c_uint) as zend_ulong,
                );
            } else if zval_get_type(&raw mut (*(*fse).var.offset(j as isize)).data)
                as ::core::ffi::c_int != IS_RESOURCE
            {
                let mut _pz_0: *mut zval = &raw mut (*(*fse).var.offset(j as isize))
                    .data;
                if (*_pz_0).u1.v.type_flags as ::core::ffi::c_int
                    != 0 as ::core::ffi::c_int
                {
                    zval_addref_p(_pz_0 as *mut zval);
                }
                add_index_zval(
                    params,
                    j.wrapping_sub(variadic_opened as ::core::ffi::c_uint) as zend_ulong,
                    &raw mut (*(*fse).var.offset(j as isize)).data,
                );
            }
        } else {
            let mut argument: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
            if !(zval_get_type(&raw mut (*(*fse).var.offset(j as isize)).data)
                as ::core::ffi::c_int == IS_UNDEF)
            {
                argument = xdebug_get_zval_value_line(
                    &raw mut (*(*fse).var.offset(j as isize)).data,
                    0 as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<xdebug_var_export_options>(),
                );
            } else {
                argument = xdebug_str_create_from_char(
                    b"???\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                );
            }
            if !(*(*fse).var.offset(j as isize)).name.is_null() && variadic_opened == 0
                && !argument.is_null()
            {
                add_assoc_stringl_ex(
                    params,
                    &raw mut (*(*(*fse).var.offset(j as isize)).name).val
                        as *mut ::core::ffi::c_char,
                    (*(*(*fse).var.offset(j as isize)).name).len,
                    (*argument).d,
                    (*argument).l,
                );
            } else {
                add_index_stringl(
                    params,
                    j.wrapping_sub(variadic_opened as ::core::ffi::c_uint) as zend_ulong,
                    (*argument).d,
                    (*argument).l,
                );
            }
            if !argument.is_null() {
                xdebug_str_free(argument);
                argument = ::core::ptr::null_mut::<xdebug_str>();
            }
        }
        j = j.wrapping_add(1);
    }
    _efree(params as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn zval_from_stack_add_frame_variables(
    mut frame: *mut zval,
    mut edata: *mut zend_execute_data,
    mut symbols: *mut HashTable,
    mut opa: *mut zend_op_array,
) {
    let mut j: ::core::ffi::c_uint = 0;
    let mut variables: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = &raw mut variables;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_zval_ex(
        frame,
        b"variables\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut variables,
    );
    xdebug_lib_set_active_data(edata);
    xdebug_lib_set_active_symbol_table(symbols);
    j = 0 as ::core::ffi::c_uint;
    while j < (*opa).last_var as ::core::ffi::c_uint {
        let mut symbol_name: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
        let mut symbol: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        symbol_name = xdebug_str_create_from_char(
            &raw mut (**(*opa).vars.offset(j as isize)).val as *mut ::core::ffi::c_char,
        );
        xdebug_get_php_symbol(&raw mut symbol, symbol_name);
        xdebug_str_free(symbol_name);
        if zval_get_type(&raw mut symbol) as ::core::ffi::c_int == IS_UNDEF {
            add_assoc_null_ex(
                &raw mut variables,
                &raw mut (**(*opa).vars.offset(j as isize)).val
                    as *mut ::core::ffi::c_char,
                (**(*opa).vars.offset(j as isize)).len,
            );
        } else {
            add_assoc_zval_ex(
                &raw mut variables,
                &raw mut (**(*opa).vars.offset(j as isize)).val
                    as *mut ::core::ffi::c_char,
                (**(*opa).vars.offset(j as isize)).len,
                &raw mut symbol,
            );
        }
        j = j.wrapping_add(1);
    }
}
unsafe extern "C" fn zval_from_stack_add_frame(
    mut output: *mut zval,
    mut fse: *mut function_stack_entry,
    mut edata: *mut zend_execute_data,
    mut add_local_vars: bool,
    mut params_as_values: bool,
) {
    let mut frame: *mut zval = ::core::ptr::null_mut::<zval>();
    frame = _ecalloc(1 as size_t, ::core::mem::size_of::<zval>() as size_t) as *mut zval;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = frame;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_double_ex(
        frame,
        b"time\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        (*fse).nanotime.wrapping_sub(xdebug_globals.globals.base.start_nanotime)
            as ::core::ffi::c_double / NANOS_IN_SEC as ::core::ffi::c_double,
    );
    add_assoc_long_ex(
        frame,
        b"memory\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        (*fse).memory as zend_long,
    );
    if !(*fse).function.function.is_null() {
        add_assoc_str_ex(
            frame,
            b"function\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
            zend_string_copy((*fse).function.function as *mut zend_string)
                as *mut zend_string,
        );
    }
    if !(*fse).function.object_class.is_null() {
        add_assoc_string_ex(
            frame,
            b"type\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            (if (*fse).function.type_0 == XFUNC_STATIC_MEMBER {
                b"static\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"dynamic\0" as *const u8 as *const ::core::ffi::c_char
            }) as *mut ::core::ffi::c_char,
        );
        add_assoc_str_ex(
            frame,
            b"class\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            zend_string_copy((*fse).function.object_class as *mut zend_string)
                as *mut zend_string,
        );
    }
    add_assoc_str_ex(
        frame,
        b"file\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        zend_string_copy((*fse).filename as *mut zend_string) as *mut zend_string,
    );
    add_assoc_long_ex(
        frame,
        b"line\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        (*fse).lineno as zend_long,
    );
    zval_from_stack_add_frame_parameters(frame, fse, params_as_values);
    if php_zend_type_core::value_is_nonzero(add_local_vars as ::core::ffi::c_int) && !(*fse).op_array.is_null()
        && (*(*fse).op_array).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION
        && !(*(*fse).op_array).vars.is_null()
        && php_zend_type_core::flags_are_clear((*fse).function.type_0, XFUNC_INCLUDES)
    {
        zval_from_stack_add_frame_variables(
            frame,
            edata,
            (*fse).symbol_table,
            (*fse).op_array,
        );
    }
    if !(*fse).function.include_filename.is_null() {
        add_assoc_str_ex(
            frame,
            b"include_filename\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
            zend_string_copy((*fse).function.include_filename as *mut zend_string)
                as *mut zend_string,
        );
    }
    add_next_index_zval(output, frame);
    _efree(frame as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn zval_from_stack(
    mut output: *mut zval,
    mut add_local_vars: bool,
    mut params_as_values: bool,
) -> bool {
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    let mut next_fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    let mut i: ::core::ffi::c_uint = 0;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = output;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    fse = xdebug_vector_element_get(xdebug_globals.globals.base.stack, 0 as size_t)
        as *mut function_stack_entry;
    if fse.is_null() {
        return false_0 != 0;
    }
    next_fse = fse.offset(1 as ::core::ffi::c_int as isize);
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t)
        < (*xdebug_globals.globals.base.stack).count.wrapping_sub(1 as size_t)
    {
        zval_from_stack_add_frame(
            output,
            fse,
            (*next_fse).execute_data,
            add_local_vars,
            params_as_values,
        );
        i = i.wrapping_add(1);
        fse = fse.offset(1);
        next_fse = next_fse.offset(1);
    }
    return true_0 != 0;
}
unsafe extern "C" fn last_exception_find_trace(mut obj: *mut zend_object) -> *mut zval {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < XDEBUG_LAST_EXCEPTION_TRACE_SLOTS {
        if obj == xdebug_globals.globals.develop.last_exception_trace.obj_ptr[i as usize]
        {
            return (&raw mut xdebug_globals
                .globals
                .develop
                .last_exception_trace
                .stack_trace as *mut zval)
                .offset(i as isize) as *mut zval;
        }
        i += 1;
    }
    return ::core::ptr::null_mut::<zval>();
}
unsafe extern "C" fn last_exception_get_slot(mut obj: *mut zend_object) -> *mut zval {
    let mut slot: ::core::ffi::c_int = xdebug_globals
        .globals
        .develop
        .last_exception_trace
        .next_slot;
    if !xdebug_globals
        .globals
        .develop
        .last_exception_trace
        .obj_ptr[slot as usize]
        .is_null()
    {
        zval_ptr_dtor(
            (&raw mut xdebug_globals.globals.develop.last_exception_trace.stack_trace
                as *mut zval)
                .offset(slot as isize) as *mut zval,
        );
        xdebug_globals.globals.develop.last_exception_trace.obj_ptr[slot as usize] = ::core::ptr::null_mut::<
            zend_object,
        >();
    }
    xdebug_globals.globals.develop.last_exception_trace.obj_ptr[slot as usize] = obj;
    xdebug_globals.globals.develop.last_exception_trace.next_slot = if slot
        + 1 as ::core::ffi::c_int == XDEBUG_LAST_EXCEPTION_TRACE_SLOTS
    {
        0 as ::core::ffi::c_int
    } else {
        slot + 1 as ::core::ffi::c_int
    };
    return (&raw mut xdebug_globals.globals.develop.last_exception_trace.stack_trace
        as *mut zval)
        .offset(slot as isize) as *mut zval;
}
pub const XDEBUG_VAR_FORMAT_INITIALISED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_VAR_FORMAT_UNINITIALISED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
static mut text_var_formats: [*const ::core::ffi::c_char; 2] = [
    b"  $%s = %s\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"  $%s = *uninitialized*\n\0" as *const u8 as *const ::core::ffi::c_char,
];
static mut ansi_var_formats: [*const ::core::ffi::c_char; 2] = [
    b"  $%s = %s\n\0" as *const u8 as *const ::core::ffi::c_char,
    b"  $%s = *uninitialized*\n\0" as *const u8 as *const ::core::ffi::c_char,
];
static mut html_var_formats: [*const ::core::ffi::c_char; 2] = [
    b"<tr><td colspan='2' align='right' bgcolor='#eeeeec' valign='top'><pre>$%s&nbsp;=</pre></td><td colspan='3' bgcolor='#eeeeec'>%s</td></tr>\n\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"<tr><td colspan='2' align='right' bgcolor='#eeeeec' valign='top'><pre>$%s&nbsp;=</pre></td><td colspan='3' bgcolor='#eeeeec' valign='top'><i>Undefined</i></td></tr>\n\0"
        as *const u8 as *const ::core::ffi::c_char,
];
unsafe extern "C" fn get_var_format_string(
    mut html: ::core::ffi::c_int,
) -> *mut *const ::core::ffi::c_char {
    if html != 0 {
        return &raw mut html_var_formats as *mut *const ::core::ffi::c_char
    } else if xdebug_globals.settings.develop.cli_color == 1 as zend_long
        && xdebug_is_output_tty() != 0
        || xdebug_globals.settings.develop.cli_color == 2 as zend_long
    {
        return &raw mut ansi_var_formats as *mut *const ::core::ffi::c_char
    } else {
        return &raw mut text_var_formats as *mut *const ::core::ffi::c_char
    };
}
unsafe extern "C" fn xdebug_dump_used_var_with_contents(
    mut htmlq: *mut ::core::ffi::c_void,
    mut he: *mut xdebug_hash_element,
    mut argument: *mut ::core::ffi::c_void,
) {
    let mut html: ::core::ffi::c_int = *(htmlq as *mut ::core::ffi::c_int);
    let mut zvar: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut contents: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut name: *mut xdebug_str = (*he).ptr as *mut xdebug_str;
    let mut tmp_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut formats: *mut *const ::core::ffi::c_char = ::core::ptr::null_mut::<
        *const ::core::ffi::c_char,
    >();
    let mut str: *mut xdebug_str = argument as *mut xdebug_str;
    if (*he).ptr.is_null() {
        return;
    }
    if strcmp((*name).d, b"this\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
        || strcmp((*name).d, b"GLOBALS\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
    {
        return;
    }
    if !executor_globals.current_execute_data.is_null()
        && php_zend_type_core::flags_are_clear((*executor_globals.current_execute_data).This.u1.type_info, ZEND_CALL_HAS_SYMBOL_TABLE as uint32_t)
    {
        zend_rebuild_symbol_table();
    }
    tmp_ht = xdebug_lib_get_active_symbol_table();
    let mut ex: *mut zend_execute_data = executor_globals.current_execute_data
        as *mut zend_execute_data;
    while !ex.is_null()
        && ((*ex).func.is_null()
            || !((*(*ex).func).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION))
    {
        ex = (*ex).prev_execute_data;
    }
    if !ex.is_null() {
        xdebug_lib_set_active_data(ex);
        xdebug_lib_set_active_symbol_table((*ex).symbol_table as *mut HashTable);
    }
    xdebug_get_php_symbol(&raw mut zvar, name);
    xdebug_lib_set_active_symbol_table(tmp_ht);
    formats = get_var_format_string(core_globals.html_errors as ::core::ffi::c_int);
    if zval_get_type(&raw mut zvar) as ::core::ffi::c_int == IS_UNDEF {
        xdebug_str_add_fmt(
            str,
            *formats.offset(XDEBUG_VAR_FORMAT_UNINITIALISED as isize),
            (*name).d,
        );
        return;
    }
    if html != 0 {
        contents = xdebug_get_zval_value_html(
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            &raw mut zvar,
            0 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<xdebug_var_export_options>(),
        );
    } else {
        contents = xdebug_get_zval_value_line(
            &raw mut zvar,
            0 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<xdebug_var_export_options>(),
        );
    }
    if !contents.is_null() {
        xdebug_str_add_fmt(
            str,
            *formats.offset(XDEBUG_VAR_FORMAT_INITIALISED as isize),
            (*name).d,
            (*contents).d,
        );
    } else {
        xdebug_str_add_fmt(
            str,
            *formats.offset(XDEBUG_VAR_FORMAT_UNINITIALISED as isize),
            (*name).d,
        );
    }
    if !contents.is_null() {
        xdebug_str_free(contents);
    }
    zval_ptr_dtor_nogc(&raw mut zvar);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_append_printable_stack_from_zval(
    mut str: *mut xdebug_str,
    mut indent: bool,
    mut trace: *mut zval,
    mut html: ::core::ffi::c_int,
) {
    let mut formats: *mut *const ::core::ffi::c_char = select_formats(html);
    let mut frame: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    xdebug_str_add_fmt(
        str,
        *formats.offset(13 as ::core::ffi::c_int as isize),
        if php_zend_type_core::value_is_nonzero(indent as ::core::ffi::c_int) {
            *formats.offset(21 as ::core::ffi::c_int as isize)
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    if trace.is_null() || zval_get_type(trace) as ::core::ffi::c_int != IS_ARRAY {
        xdebug_str_add_fmt(
            str,
            *formats.offset(15 as ::core::ffi::c_int as isize),
            if php_zend_type_core::value_is_nonzero(indent as ::core::ffi::c_int) {
                *formats.offset(21 as ::core::ffi::c_int as isize)
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
        xdebug_str_addl(
            str,
            *formats.offset(14 as ::core::ffi::c_int as isize),
            strlen(*formats.offset(14 as ::core::ffi::c_int as isize))
                as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        return;
    }
    let mut __ht: *const HashTable = if zval_get_type(trace) as ::core::ffi::c_int
        == 7 as ::core::ffi::c_int
    {
        (*trace).value.arr as *mut _zend_array
    } else if zval_get_type(trace) as ::core::ffi::c_int == 8 as ::core::ffi::c_int {
        (*(*(*trace).value.obj).handlers)
            .get_properties
            .expect("non-null function pointer")((*trace).value.obj as *mut zend_object)
            as *mut _zend_array
    } else {
        ::core::ptr::null_mut::<_zend_array>()
    };
    let mut __h: zend_ulong = 0;
    let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut _idx: uint32_t = 0 as uint32_t;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
        as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
    let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
    while _count > 0 as uint32_t {
        let mut _z: *mut zval = __z;
        if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            __z = __z.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z as *mut Bucket;
            __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                as *mut zval;
            __h = (*_p).h;
            __key = (*_p).key as *mut zend_string;
            if 1 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            frame = _z;
            let mut time: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut memory: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut class: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut type_0: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut function: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut file: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut line: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut combined_function: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            counter += 1;
            if !(zval_get_type(frame) as ::core::ffi::c_int != IS_ARRAY) {
                time = zend_hash_str_find(
                    if zval_get_type(frame) as ::core::ffi::c_int == IS_ARRAY {
                        (*frame).value.arr as *mut _zend_array
                    } else if zval_get_type(frame) as ::core::ffi::c_int == IS_OBJECT {
                        (*(*(*frame).value.obj).handlers)
                            .get_properties
                            .expect(
                                "non-null function pointer",
                            )((*frame).value.obj as *mut zend_object) as *mut _zend_array
                    } else {
                        ::core::ptr::null_mut::<_zend_array>()
                    },
                    b"time\0" as *const u8 as *const ::core::ffi::c_char,
                    4 as size_t,
                ) as *mut zval;
                memory = zend_hash_str_find(
                    if zval_get_type(frame) as ::core::ffi::c_int == IS_ARRAY {
                        (*frame).value.arr as *mut _zend_array
                    } else if zval_get_type(frame) as ::core::ffi::c_int == IS_OBJECT {
                        (*(*(*frame).value.obj).handlers)
                            .get_properties
                            .expect(
                                "non-null function pointer",
                            )((*frame).value.obj as *mut zend_object) as *mut _zend_array
                    } else {
                        ::core::ptr::null_mut::<_zend_array>()
                    },
                    b"memory\0" as *const u8 as *const ::core::ffi::c_char,
                    6 as size_t,
                ) as *mut zval;
                class = zend_hash_str_find(
                    if zval_get_type(frame) as ::core::ffi::c_int == IS_ARRAY {
                        (*frame).value.arr as *mut _zend_array
                    } else if zval_get_type(frame) as ::core::ffi::c_int == IS_OBJECT {
                        (*(*(*frame).value.obj).handlers)
                            .get_properties
                            .expect(
                                "non-null function pointer",
                            )((*frame).value.obj as *mut zend_object) as *mut _zend_array
                    } else {
                        ::core::ptr::null_mut::<_zend_array>()
                    },
                    b"class\0" as *const u8 as *const ::core::ffi::c_char,
                    5 as size_t,
                ) as *mut zval;
                type_0 = zend_hash_str_find(
                    if zval_get_type(frame) as ::core::ffi::c_int == IS_ARRAY {
                        (*frame).value.arr as *mut _zend_array
                    } else if zval_get_type(frame) as ::core::ffi::c_int == IS_OBJECT {
                        (*(*(*frame).value.obj).handlers)
                            .get_properties
                            .expect(
                                "non-null function pointer",
                            )((*frame).value.obj as *mut zend_object) as *mut _zend_array
                    } else {
                        ::core::ptr::null_mut::<_zend_array>()
                    },
                    b"type\0" as *const u8 as *const ::core::ffi::c_char,
                    4 as size_t,
                ) as *mut zval;
                function = zend_hash_str_find(
                    if zval_get_type(frame) as ::core::ffi::c_int == IS_ARRAY {
                        (*frame).value.arr as *mut _zend_array
                    } else if zval_get_type(frame) as ::core::ffi::c_int == IS_OBJECT {
                        (*(*(*frame).value.obj).handlers)
                            .get_properties
                            .expect(
                                "non-null function pointer",
                            )((*frame).value.obj as *mut zend_object) as *mut _zend_array
                    } else {
                        ::core::ptr::null_mut::<_zend_array>()
                    },
                    b"function\0" as *const u8 as *const ::core::ffi::c_char,
                    8 as size_t,
                ) as *mut zval;
                file = zend_hash_str_find(
                    if zval_get_type(frame) as ::core::ffi::c_int == IS_ARRAY {
                        (*frame).value.arr as *mut _zend_array
                    } else if zval_get_type(frame) as ::core::ffi::c_int == IS_OBJECT {
                        (*(*(*frame).value.obj).handlers)
                            .get_properties
                            .expect(
                                "non-null function pointer",
                            )((*frame).value.obj as *mut zend_object) as *mut _zend_array
                    } else {
                        ::core::ptr::null_mut::<_zend_array>()
                    },
                    b"file\0" as *const u8 as *const ::core::ffi::c_char,
                    4 as size_t,
                ) as *mut zval;
                line = zend_hash_str_find(
                    if zval_get_type(frame) as ::core::ffi::c_int == IS_ARRAY {
                        (*frame).value.arr as *mut _zend_array
                    } else if zval_get_type(frame) as ::core::ffi::c_int == IS_OBJECT {
                        (*(*(*frame).value.obj).handlers)
                            .get_properties
                            .expect(
                                "non-null function pointer",
                            )((*frame).value.obj as *mut zend_object) as *mut _zend_array
                    } else {
                        ::core::ptr::null_mut::<_zend_array>()
                    },
                    b"line\0" as *const u8 as *const ::core::ffi::c_char,
                    4 as size_t,
                ) as *mut zval;
                if !(time.is_null() || memory.is_null() || function.is_null()
                    || file.is_null() || line.is_null())
                {
                    if !(zval_get_type(time) as ::core::ffi::c_int != IS_DOUBLE
                        || zval_get_type(memory) as ::core::ffi::c_int != IS_LONG
                        || zval_get_type(function) as ::core::ffi::c_int != IS_STRING
                        || zval_get_type(file) as ::core::ffi::c_int != IS_STRING
                        || zval_get_type(line) as ::core::ffi::c_int != IS_LONG)
                    {
                        if !class.is_null() && !type_0.is_null()
                            && zval_get_type(class) as ::core::ffi::c_int == IS_STRING
                            && zval_get_type(type_0) as ::core::ffi::c_int == IS_STRING
                        {
                            combined_function = xdebug_sprintf(
                                b"%s%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw mut (*(*class).value.str_0).val
                                    as *mut ::core::ffi::c_char,
                                if strcmp(
                                    &raw mut (*(*type_0).value.str_0).val
                                        as *mut ::core::ffi::c_char,
                                    b"static\0" as *const u8 as *const ::core::ffi::c_char,
                                ) == 0 as ::core::ffi::c_int
                                {
                                    b"::\0" as *const u8 as *const ::core::ffi::c_char
                                } else {
                                    b"->\0" as *const u8 as *const ::core::ffi::c_char
                                },
                                &raw mut (*(*function).value.str_0).val
                                    as *mut ::core::ffi::c_char,
                            );
                        } else {
                            combined_function = strdup(
                                &raw mut (*(*function).value.str_0).val
                                    as *mut ::core::ffi::c_char,
                            );
                        }
                        if html != 0 {
                            let mut formatted_filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            xdebug_format_filename(
                                &raw mut formatted_filename,
                                b"...%s%n\0" as *const u8 as *const ::core::ffi::c_char,
                                (*file).value.str_0 as *mut zend_string,
                            );
                            if strlen(xdebug_globals.settings.library.file_link_format)
                                > 0 as size_t
                                && strcmp(
                                    &raw mut (*(*file).value.str_0).val
                                        as *mut ::core::ffi::c_char,
                                    b"Unknown\0" as *const u8 as *const ::core::ffi::c_char,
                                ) != 0 as ::core::ffi::c_int
                            {
                                let mut file_link: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                    ::core::ffi::c_char,
                                >();
                                xdebug_format_file_link(
                                    &raw mut file_link,
                                    &raw mut (*(*file).value.str_0).val
                                        as *mut ::core::ffi::c_char,
                                    (*line).value.lval as ::core::ffi::c_int,
                                );
                                xdebug_str_add_fmt(
                                    str,
                                    *formats.offset(16 as ::core::ffi::c_int as isize),
                                    *formats.offset(21 as ::core::ffi::c_int as isize),
                                    counter,
                                    (*time).value.dval,
                                    (*memory).value.lval,
                                    combined_function,
                                    &raw mut (*(*file).value.str_0).val
                                        as *mut ::core::ffi::c_char,
                                    file_link,
                                    formatted_filename,
                                    (*line).value.lval,
                                );
                                free(file_link as *mut ::core::ffi::c_void);
                            } else {
                                xdebug_str_add_fmt(
                                    str,
                                    *formats.offset(20 as ::core::ffi::c_int as isize),
                                    counter,
                                    (*time).value.dval,
                                    (*memory).value.lval,
                                    combined_function,
                                    &raw mut (*(*file).value.str_0).val
                                        as *mut ::core::ffi::c_char,
                                    formatted_filename,
                                    (*line).value.lval,
                                );
                            }
                            free(formatted_filename as *mut ::core::ffi::c_void);
                        } else {
                            xdebug_str_add_fmt(
                                str,
                                *formats.offset(16 as ::core::ffi::c_int as isize),
                                if php_zend_type_core::value_is_nonzero(indent as ::core::ffi::c_int) {
                                    *formats.offset(21 as ::core::ffi::c_int as isize)
                                } else {
                                    b"\0" as *const u8 as *const ::core::ffi::c_char
                                },
                                (*time).value.dval,
                                (*memory).value.lval,
                                counter,
                                combined_function,
                                &raw mut (*(*file).value.str_0).val
                                    as *mut ::core::ffi::c_char,
                                (*line).value.lval,
                            );
                        }
                        free(combined_function as *mut ::core::ffi::c_void);
                    }
                }
            }
        }
        _count = _count.wrapping_sub(1);
    }
    xdebug_str_addl(
        str,
        *formats.offset(14 as ::core::ffi::c_int as isize),
        strlen(*formats.offset(14 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn xdebug_append_nested_section_header(
    mut str: *mut xdebug_str,
    mut indent: bool,
    mut html: ::core::ffi::c_int,
) {
    let mut formats: *mut *const ::core::ffi::c_char = select_formats(html);
    xdebug_str_add_fmt(
        str,
        *formats.offset(18 as ::core::ffi::c_int as isize),
        if php_zend_type_core::value_is_nonzero(indent as ::core::ffi::c_int) {
            *formats.offset(21 as ::core::ffi::c_int as isize)
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
}
unsafe extern "C" fn xdebug_append_nested_section_footer(
    mut str: *mut xdebug_str,
    mut html: ::core::ffi::c_int,
) {
    let mut formats: *mut *const ::core::ffi::c_char = select_formats(html);
    xdebug_str_addl(
        str,
        *formats.offset(19 as ::core::ffi::c_int as isize),
        strlen(*formats.offset(19 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_append_printable_stack(
    mut str: *mut xdebug_str,
    mut html: ::core::ffi::c_int,
) {
    let mut printed_frames: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut formats: *mut *const ::core::ffi::c_char = select_formats(html);
    let mut i: ::core::ffi::c_int = 0;
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    if xdebug_globals.globals.base.stack.is_null()
        || (*xdebug_globals.globals.base.stack).count < 1 as size_t
    {
        return;
    }
    fse = xdebug_vector_element_get(xdebug_globals.globals.base.stack, 0 as size_t)
        as *mut function_stack_entry;
    xdebug_str_addl(
        str,
        *formats.offset(2 as ::core::ffi::c_int as isize),
        strlen(*formats.offset(2 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    i = 0 as ::core::ffi::c_int;
    while (i as size_t) < (*xdebug_globals.globals.base.stack).count {
        let mut c: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut j: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        let mut tmp_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut variadic_opened: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut sent_variables: ::core::ffi::c_int = (*fse).varc as ::core::ffi::c_int;
        if sent_variables > 0 as ::core::ffi::c_int
            && (*(*fse).var.offset((sent_variables - 1 as ::core::ffi::c_int) as isize))
                .is_variadic != 0
            && zval_get_type(
                &raw mut (*(*fse)
                    .var
                    .offset((sent_variables - 1 as ::core::ffi::c_int) as isize))
                    .data,
            ) as ::core::ffi::c_int == IS_UNDEF
        {
            sent_variables -= 1;
        }
        if !(xdebug_is_stack_frame_filtered(XDEBUG_FILTER_STACK, fse) != 0) {
            tmp_name = xdebug_show_fname(
                (*fse).function,
                if html != 0 {
                    XDEBUG_SHOW_FNAME_ALLOW_HTML
                } else {
                    XDEBUG_SHOW_FNAME_DEFAULT
                },
            );
            if html != 0 {
                xdebug_str_add_fmt(
                    str,
                    *formats.offset(3 as ::core::ffi::c_int as isize),
                    (*fse).level() as ::core::ffi::c_int,
                    (*fse)
                        .nanotime
                        .wrapping_sub(xdebug_globals.globals.base.start_nanotime)
                        as ::core::ffi::c_double / NANOS_IN_SEC as ::core::ffi::c_double,
                    (*fse).memory,
                    tmp_name,
                );
            } else {
                xdebug_str_add_fmt(
                    str,
                    *formats.offset(3 as ::core::ffi::c_int as isize),
                    (*fse)
                        .nanotime
                        .wrapping_sub(xdebug_globals.globals.base.start_nanotime)
                        as ::core::ffi::c_double / NANOS_IN_SEC as ::core::ffi::c_double,
                    (*fse).memory,
                    (*fse).level() as ::core::ffi::c_int,
                    tmp_name,
                );
            }
            free(tmp_name as *mut ::core::ffi::c_void);
            j = 0 as ::core::ffi::c_uint;
            while j < sent_variables as ::core::ffi::c_uint {
                if c != 0 {
                    xdebug_str_addl(
                        str,
                        b", \0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                } else {
                    c = 1 as ::core::ffi::c_int;
                }
                if (*(*fse).var.offset(j as isize)).is_variadic != 0
                    && zval_get_type(&raw mut (*(*fse).var.offset(j as isize)).data)
                        as ::core::ffi::c_int == IS_UNDEF
                {
                    xdebug_str_addl(
                        str,
                        b"...\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                }
                if (*fse).user_defined() as ::core::ffi::c_int == XDEBUG_BUILT_IN
                    && php_zend_type_core::flags_any_set((*(*fse).op_array).fn_flags, ZEND_ACC_USER_ARG_INFO as uint32_t)
                    && !(*(*(*fse).op_array).arg_info.offset(j as isize)).name.is_null()
                {
                    xdebug_str_addl(
                        str,
                        if html != 0 {
                            b"<span>$\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"$\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        strlen(
                            if html != 0 {
                                b"<span>$\0" as *const u8 as *const ::core::ffi::c_char
                            } else {
                                b"$\0" as *const u8 as *const ::core::ffi::c_char
                            },
                        ) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                    xdebug_str_add_zstr(
                        str,
                        (*(*(*fse).op_array).arg_info.offset(j as isize)).name,
                    );
                    xdebug_str_addl(
                        str,
                        if html != 0 {
                            b" = </span>\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b" = \0" as *const u8 as *const ::core::ffi::c_char
                        },
                        strlen(
                            if html != 0 {
                                b" = </span>\0" as *const u8 as *const ::core::ffi::c_char
                            } else {
                                b" = \0" as *const u8 as *const ::core::ffi::c_char
                            },
                        ) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                } else if !(*(*fse).var.offset(j as isize)).name.is_null() {
                    xdebug_str_addl(
                        str,
                        if html != 0 {
                            b"<span>$\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"$\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        strlen(
                            if html != 0 {
                                b"<span>$\0" as *const u8 as *const ::core::ffi::c_char
                            } else {
                                b"$\0" as *const u8 as *const ::core::ffi::c_char
                            },
                        ) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                    xdebug_str_add_zstr(str, (*(*fse).var.offset(j as isize)).name);
                    xdebug_str_addl(
                        str,
                        if html != 0 {
                            b" = </span>\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b" = \0" as *const u8 as *const ::core::ffi::c_char
                        },
                        strlen(
                            if html != 0 {
                                b" = </span>\0" as *const u8 as *const ::core::ffi::c_char
                            } else {
                                b" = \0" as *const u8 as *const ::core::ffi::c_char
                            },
                        ) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                }
                if variadic_opened == 0
                    && (*(*fse).var.offset(j as isize)).is_variadic != 0
                    && zval_get_type(&raw mut (*(*fse).var.offset(j as isize)).data)
                        as ::core::ffi::c_int == IS_UNDEF
                {
                    if html != 0 {
                        xdebug_str_addl(
                            str,
                            b"<i>variadic</i>(\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                                as usize)
                                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                            0 as ::core::ffi::c_int,
                        );
                    } else {
                        xdebug_str_addl(
                            str,
                            b"variadic(\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                as usize)
                                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                            0 as ::core::ffi::c_int,
                        );
                    }
                    c = 0 as ::core::ffi::c_int;
                    variadic_opened = 1 as ::core::ffi::c_int;
                } else if !(zval_get_type(&raw mut (*(*fse).var.offset(j as isize)).data)
                    as ::core::ffi::c_int == IS_UNDEF)
                {
                    add_single_value(
                        str,
                        &raw mut (*(*fse).var.offset(j as isize)).data,
                        html,
                    );
                } else {
                    xdebug_str_addl(
                        str,
                        b"???\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                }
                j = j.wrapping_add(1);
            }
            if variadic_opened != 0 {
                xdebug_str_addl(
                    str,
                    b")\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            }
            if !(*fse).function.include_filename.is_null() {
                if html != 0 {
                    xdebug_str_addl(
                        str,
                        b"<font color='#00bb00'>'\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                    xdebug_str_add_zstr(str, (*fse).function.include_filename);
                    xdebug_str_addl(
                        str,
                        b"</font>\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                } else {
                    xdebug_str_addc(str, '\'' as i32 as ::core::ffi::c_char);
                    xdebug_str_add_zstr(str, (*fse).function.include_filename);
                    xdebug_str_addc(str, '\'' as i32 as ::core::ffi::c_char);
                }
            }
            if html != 0 {
                let mut formatted_filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                xdebug_format_filename(
                    &raw mut formatted_filename,
                    b"...%s%n\0" as *const u8 as *const ::core::ffi::c_char,
                    (*fse).filename,
                );
                if strlen(xdebug_globals.settings.library.file_link_format) > 0 as size_t
                    && strcmp(
                        &raw mut (*(*fse).filename).val as *mut ::core::ffi::c_char,
                        b"Unknown\0" as *const u8 as *const ::core::ffi::c_char,
                    ) != 0 as ::core::ffi::c_int
                {
                    let mut file_link: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    xdebug_format_file_link(
                        &raw mut file_link,
                        &raw mut (*(*fse).filename).val as *mut ::core::ffi::c_char,
                        (*fse).lineno,
                    );
                    xdebug_str_add_fmt(
                        str,
                        *formats.offset(10 as ::core::ffi::c_int as isize),
                        &raw mut (*(*fse).filename).val as *mut ::core::ffi::c_char,
                        file_link,
                        formatted_filename,
                        (*fse).lineno,
                    );
                    free(file_link as *mut ::core::ffi::c_void);
                } else {
                    xdebug_str_add_fmt(
                        str,
                        *formats.offset(5 as ::core::ffi::c_int as isize),
                        &raw mut (*(*fse).filename).val as *mut ::core::ffi::c_char,
                        formatted_filename,
                        (*fse).lineno,
                    );
                }
                free(formatted_filename as *mut ::core::ffi::c_void);
            } else {
                xdebug_str_add_fmt(
                    str,
                    *formats.offset(5 as ::core::ffi::c_int as isize),
                    &raw mut (*(*fse).filename).val as *mut ::core::ffi::c_char,
                    (*fse).lineno,
                );
            }
            printed_frames += 1;
            if xdebug_globals.settings.develop.max_stack_frames > 0 as zend_long
                && printed_frames as zend_long
                    >= xdebug_globals.settings.develop.max_stack_frames
            {
                break;
            }
        }
        i += 1;
        fse = fse.offset(1);
    }
    if php_zend_type_core::value_is_nonzero(xdebug_globals.settings.develop.dump_globals as ::core::ffi::c_int)
        && !(php_zend_type_core::value_is_nonzero(xdebug_globals.settings.develop.dump_once as ::core::ffi::c_int)
            && php_zend_type_core::value_is_nonzero(xdebug_globals.globals.library.dumped as ::core::ffi::c_int))
    {
        let mut tmp: *mut ::core::ffi::c_char = xdebug_get_printable_superglobals(html);
        if !tmp.is_null() {
            xdebug_str_add(str, tmp, 1 as ::core::ffi::c_int);
        }
        xdebug_globals.globals.library.dumped = 1 as ::core::ffi::c_int != 0;
    }
    if php_zend_type_core::value_is_nonzero(xdebug_globals.settings.develop.show_local_vars as ::core::ffi::c_int)
        && !xdebug_globals.globals.base.stack.is_null()
        && !xdebug_vector_element_get(
                xdebug_globals.globals.base.stack,
                (*xdebug_globals.globals.base.stack).count.wrapping_sub(1 as size_t),
            )
            .is_null()
    {
        let mut scope_nr: ::core::ffi::c_int = (*xdebug_globals.globals.base.stack).count
            as ::core::ffi::c_int;
        fse = xdebug_vector_element_get(
            xdebug_globals.globals.base.stack,
            (*xdebug_globals.globals.base.stack).count.wrapping_sub(1 as size_t),
        ) as *mut function_stack_entry;
        if (*fse).user_defined() as ::core::ffi::c_int == XDEBUG_BUILT_IN
            && xdebug_vector_element_is_valid(
                xdebug_globals.globals.base.stack,
                fse.offset(-(1 as ::core::ffi::c_int as isize))
                    as *mut ::core::ffi::c_void,
            ) != 0
        {
            fse = fse.offset(-(1 as ::core::ffi::c_int as isize));
            scope_nr -= 1;
        }
        xdebug_lib_register_compiled_variables(fse);
        if !(*fse).declared_vars.is_null() && (*(*fse).declared_vars).size != 0 {
            let mut tmp_hash: *mut xdebug_hash = ::core::ptr::null_mut::<xdebug_hash>();
            xdebug_str_add_fmt(
                str,
                *formats.offset(6 as ::core::ffi::c_int as isize),
                scope_nr,
            );
            tmp_hash = xdebug_declared_var_hash_from_llist((*fse).declared_vars);
            xdebug_hash_apply_with_argument(
                tmp_hash,
                &raw mut html as *mut ::core::ffi::c_void,
                Some(
                    xdebug_dump_used_var_with_contents
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut xdebug_hash_element,
                            *mut ::core::ffi::c_void,
                        ) -> (),
                ),
                str as *mut ::core::ffi::c_void,
            );
            xdebug_hash_destroy(tmp_hash);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_append_error_footer(
    mut str: *mut xdebug_str,
    mut html: ::core::ffi::c_int,
) {
    let mut formats: *mut *const ::core::ffi::c_char = select_formats(html);
    xdebug_str_addl(
        str,
        *formats.offset(7 as ::core::ffi::c_int as isize),
        strlen(*formats.offset(7 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_printable_stack(
    mut html: ::core::ffi::c_int,
    mut error_type: ::core::ffi::c_int,
    mut buffer: *const ::core::ffi::c_char,
    mut error_filename: *const ::core::ffi::c_char,
    error_lineno: ::core::ffi::c_int,
    mut include_decription: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut error_type_str: *mut ::core::ffi::c_char = xdebug_error_type(error_type);
    let mut error_type_str_simple: *mut ::core::ffi::c_char = xdebug_error_type_simple(
        error_type,
    );
    let mut str: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0 as size_t,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0 as size_t,
        is_static: true_0 != 0,
    };
    let mut prepend_string: *mut ::core::ffi::c_char = zend_ini_string_ex(
        b"error_prepend_string\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        strlen(
            b"error_prepend_string\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        ),
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<bool>(),
    );
    let mut append_string: *mut ::core::ffi::c_char = zend_ini_string_ex(
        b"error_append_string\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        strlen(
            b"error_append_string\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        ),
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<bool>(),
    );
    if !prepend_string.is_null() {
        xdebug_str_add(&raw mut str, prepend_string, 0 as ::core::ffi::c_int);
    }
    xdebug_append_error_head(&raw mut str, html, error_type_str_simple);
    if include_decription != 0 {
        xdebug_append_error_description(
            &raw mut str,
            html,
            error_type_str,
            buffer,
            error_filename,
            error_lineno,
        );
    }
    xdebug_append_printable_stack(&raw mut str, html);
    xdebug_append_error_footer(&raw mut str, html);
    if !append_string.is_null() {
        xdebug_str_add(&raw mut str, append_string, 0 as ::core::ffi::c_int);
    }
    free(error_type_str as *mut ::core::ffi::c_void);
    free(error_type_str_simple as *mut ::core::ffi::c_void);
    return str.d;
}
unsafe extern "C" fn php_output_error(mut error: *const ::core::ffi::c_char) {
    if core_globals.display_errors as ::core::ffi::c_int == PHP_DISPLAY_ERRORS_STDERR {
        fputs(error, stderr);
        fflush(stderr);
        return;
    }
    php_printf(b"%s\0" as *const u8 as *const ::core::ffi::c_char, error);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_strip_php_stack_trace(
    mut buffer: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut tmp_buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if strncmp(
        buffer,
        b"Uncaught \0" as *const u8 as *const ::core::ffi::c_char,
        9 as size_t,
    ) != 0 as ::core::ffi::c_int
    {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    p = strchr(buffer, '\n' as i32);
    if p.is_null() {
        p = buffer.offset(strlen(buffer) as isize);
    } else {
        p = xdebug_strrstr(buffer, b" in \0" as *const u8 as *const ::core::ffi::c_char);
        if p.is_null() {
            p = buffer.offset(strlen(buffer) as isize);
        }
    }
    tmp_buf = calloc(
        (p.offset_from(buffer) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
            as size_t,
        1 as size_t,
    ) as *mut ::core::ffi::c_char;
    strncpy(tmp_buf, buffer, p.offset_from(buffer) as ::core::ffi::c_long as size_t);
    return tmp_buf;
}
unsafe extern "C" fn xdebug_handle_stack_trace(
    mut type_0: ::core::ffi::c_int,
    mut error_type_str: *mut ::core::ffi::c_char,
    mut error_filename: *const ::core::ffi::c_char,
    error_lineno: ::core::ffi::c_uint,
    mut buffer: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut printable_stack: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut tmp_buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if type_0 == E_ERROR
        && {
            tmp_buf = xdebug_strip_php_stack_trace(buffer);
            !tmp_buf.is_null()
        }
    {
        let mut str: xdebug_str = xdebug_str {
            l: 0 as size_t,
            a: 0 as size_t,
            d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            rc: 0 as size_t,
            is_static: true_0 != 0,
        };
        let mut prepend_string: *mut ::core::ffi::c_char = zend_ini_string_ex(
            b"error_prepend_string\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            strlen(
                b"error_prepend_string\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            ),
            0 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<bool>(),
        );
        let mut append_string: *mut ::core::ffi::c_char = zend_ini_string_ex(
            b"error_append_string\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            strlen(
                b"error_append_string\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            ),
            0 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<bool>(),
        );
        if !prepend_string.is_null() {
            xdebug_str_add(&raw mut str, prepend_string, 0 as ::core::ffi::c_int);
        }
        xdebug_append_error_head(
            &raw mut str,
            core_globals.html_errors as ::core::ffi::c_int,
            b"uncaught-exception\0" as *const u8 as *const ::core::ffi::c_char,
        );
        xdebug_append_error_description(
            &raw mut str,
            core_globals.html_errors as ::core::ffi::c_int,
            error_type_str,
            tmp_buf,
            error_filename,
            error_lineno as ::core::ffi::c_int,
        );
        xdebug_append_printable_stack(
            &raw mut str,
            core_globals.html_errors as ::core::ffi::c_int,
        );
        if !xdebug_globals.globals.base.last_exception_trace.is_null() {
            xdebug_str_add(
                &raw mut str,
                xdebug_globals.globals.base.last_exception_trace,
                0 as ::core::ffi::c_int,
            );
        }
        xdebug_append_error_footer(
            &raw mut str,
            core_globals.html_errors as ::core::ffi::c_int,
        );
        if !append_string.is_null() {
            xdebug_str_add(&raw mut str, append_string, 0 as ::core::ffi::c_int);
        }
        free(tmp_buf as *mut ::core::ffi::c_void);
        printable_stack = str.d;
    } else {
        printable_stack = xdebug_get_printable_stack(
            core_globals.html_errors as ::core::ffi::c_int,
            type_0,
            buffer,
            error_filename,
            error_lineno as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    }
    return printable_stack;
}
unsafe extern "C" fn clear_last_error() {
    if !core_globals.last_error_message.is_null() {
        zend_string_release(core_globals.last_error_message as *mut zend_string);
        core_globals.last_error_message = ::core::ptr::null_mut::<zend_string>();
    }
    if !core_globals.last_error_file.is_null() {
        zend_string_release(core_globals.last_error_file as *mut zend_string);
        core_globals.last_error_file = ::core::ptr::null_mut::<zend_string>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_develop_error_cb(
    mut orig_type: ::core::ffi::c_int,
    mut error_filename: *mut zend_string,
    error_lineno: ::core::ffi::c_uint,
    mut message: *mut zend_string,
) {
    let mut error_type_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut display: ::core::ffi::c_int = 0;
    let mut type_0: ::core::ffi::c_int = orig_type & E_ALL;
    let mut error_handling: zend_error_handling_t = EH_NORMAL;
    let mut exception_class: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    error_type_str = xdebug_error_type(type_0);
    if php_zend_type_core::value_is_nonzero(core_globals.ignore_repeated_errors as ::core::ffi::c_int)
        && !core_globals.last_error_message.is_null()
    {
        if !zend_string_equals(core_globals.last_error_message, message)
            || !core_globals.ignore_repeated_source
                && (core_globals.last_error_lineno != error_lineno as ::core::ffi::c_int
                    || !zend_string_equals(core_globals.last_error_file, error_filename))
        {
            display = 1 as ::core::ffi::c_int;
        } else {
            display = 0 as ::core::ffi::c_int;
        }
    } else {
        display = 1 as ::core::ffi::c_int;
    }
    error_handling = executor_globals.error_handling;
    exception_class = executor_globals.exception_class;
    if error_handling as ::core::ffi::c_uint
        == EH_THROW as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        match type_0 {
            E_ERROR
            | E_CORE_ERROR
            | E_COMPILE_ERROR
            | E_USER_ERROR
            | E_PARSE
            | E_STRICT
            | E_DEPRECATED
            | E_USER_DEPRECATED
            | E_NOTICE
            | E_USER_NOTICE => {}
            _ => {
                if executor_globals.exception.is_null() {
                    zend_throw_error_exception(
                        exception_class,
                        message,
                        0 as zend_long,
                        type_0,
                    );
                }
                free(error_type_str as *mut ::core::ffi::c_void);
                return;
            }
        }
    }
    if display != 0 {
        clear_last_error();
        if error_filename.is_null() {
            error_filename = zend_string_init(
                b"Unknown\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                    .wrapping_sub(1 as size_t),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
        }
        core_globals.last_error_type = type_0;
        core_globals.last_error_message = zend_string_copy(message as *mut zend_string)
            as *mut zend_string;
        core_globals.last_error_file = zend_string_copy(
            error_filename as *mut zend_string,
        ) as *mut zend_string;
        core_globals.last_error_lineno = error_lineno as ::core::ffi::c_int;
    }
    if (executor_globals.error_reporting as zend_long
        | xdebug_globals.settings.develop.force_error_reporting) & type_0 as zend_long
        != 0
    {
        if core_globals.log_errors {
            xdebug_log_stack(
                error_type_str,
                &raw mut (*message).val as *mut ::core::ffi::c_char,
                &raw mut (*error_filename).val as *mut ::core::ffi::c_char,
                error_lineno as ::core::ffi::c_int,
            );
            if php_zend_type_core::value_is_nonzero(xdebug_globals.settings.develop.dump_globals as ::core::ffi::c_int)
                && !(php_zend_type_core::value_is_nonzero(xdebug_globals.settings.develop.dump_once as ::core::ffi::c_int)
                    && php_zend_type_core::value_is_nonzero(xdebug_globals.globals.library.dumped as ::core::ffi::c_int))
            {
                let mut printable_stack: *mut ::core::ffi::c_char = xdebug_get_printable_superglobals(
                    0 as ::core::ffi::c_int,
                );
                if !printable_stack.is_null() {
                    let mut pc: ::core::ffi::c_int = 0;
                    let mut parts: *mut xdebug_arg = xdebug_arg_ctor();
                    xdebug_explode(
                        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                        printable_stack,
                        parts,
                        -(1 as ::core::ffi::c_int),
                    );
                    pc = 0 as ::core::ffi::c_int;
                    while pc < (*parts).c {
                        let mut tmp_line: *mut ::core::ffi::c_char = xdebug_sprintf(
                            b"PHP %s\0" as *const u8 as *const ::core::ffi::c_char,
                            *(*parts).args.offset(pc as isize),
                        );
                        php_log_err_with_severity(tmp_line, LOG_NOTICE);
                        free(tmp_line as *mut ::core::ffi::c_void);
                        pc += 1;
                    }
                    xdebug_arg_dtor(parts);
                    free(printable_stack as *mut ::core::ffi::c_void);
                    php_log_err_with_severity(
                        b"PHP \0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        LOG_NOTICE,
                    );
                }
            }
        }
        if (php_zend_type_core::value_is_nonzero(core_globals.display_errors as ::core::ffi::c_int)
            || xdebug_globals.settings.develop.force_display_errors as ::core::ffi::c_int
                != 0) && !core_globals.during_request_startup
        {
            let mut printable_stack_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            printable_stack_0 = xdebug_handle_stack_trace(
                type_0,
                error_type_str,
                &raw mut (*error_filename).val as *mut ::core::ffi::c_char,
                error_lineno,
                &raw mut (*message).val as *mut ::core::ffi::c_char,
            );
            if xdebug_globals.globals.library.do_collect_errors as ::core::ffi::c_int
                != 0 && type_0 != E_ERROR && type_0 != E_COMPILE_ERROR
                && type_0 != E_USER_ERROR
            {
                xdebug_llist_insert_next(
                    xdebug_globals.globals.develop.collected_errors,
                    (*xdebug_globals.globals.develop.collected_errors).tail,
                    printable_stack_0 as *const ::core::ffi::c_void,
                );
            } else {
                php_output_error(printable_stack_0);
                free(printable_stack_0 as *mut ::core::ffi::c_void);
            }
        } else if xdebug_globals.globals.library.do_collect_errors {
            let mut printable_stack_1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            printable_stack_1 = xdebug_get_printable_stack(
                core_globals.html_errors as ::core::ffi::c_int,
                type_0,
                &raw mut (*message).val as *mut ::core::ffi::c_char,
                &raw mut (*error_filename).val as *mut ::core::ffi::c_char,
                error_lineno as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_llist_insert_next(
                xdebug_globals.globals.develop.collected_errors,
                (*xdebug_globals.globals.develop.collected_errors).tail,
                printable_stack_1 as *const ::core::ffi::c_void,
            );
        }
    }
    let mut tmp_error_filename: *mut zend_string = zend_string_copy(
        error_filename as *mut zend_string,
    ) as *mut zend_string;
    xdebug_debugger_error_cb(
        tmp_error_filename,
        error_lineno as ::core::ffi::c_int,
        type_0,
        error_type_str,
        &raw mut (*message).val as *mut ::core::ffi::c_char,
    );
    zend_string_release(tmp_error_filename as *mut zend_string);
    free(error_type_str as *mut ::core::ffi::c_void);
    if type_0 as zend_long & xdebug_globals.settings.develop.halt_level & XDEBUG_ALLOWED_HALT_LEVELS as zend_long != 0
    {
        type_0 = E_USER_ERROR;
    }
    let mut current_block_84: u64;
    match type_0 {
        E_CORE_ERROR => {
            if !php_get_module_initialized() {
                exit(-(2 as ::core::ffi::c_int));
            }
            current_block_84 = 5117554757328760060;
        }
        E_ERROR | E_RECOVERABLE_ERROR | E_PARSE | E_COMPILE_ERROR | E_USER_ERROR => {
            current_block_84 = 5117554757328760060;
        }
        _ => {
            current_block_84 = 10435735846551762309;
        }
    }
    match current_block_84 {
        5117554757328760060 => {
            executor_globals.exit_status = 255 as ::core::ffi::c_int;
            if php_get_module_initialized() {
                if core_globals.display_errors == 0 && sapi_globals.headers_sent == 0
                    && sapi_globals.sapi_headers.http_response_code
                        == 200 as ::core::ffi::c_int
                {
                    let mut ctr: sapi_header_line = sapi_header_line {
                        line: ::core::ptr::null::<::core::ffi::c_char>(),
                        line_len: 0,
                        c2rust_unnamed: C2RustUnnamed_26 {
                            response_code: 0,
                        },
                    };
                    ctr.line = b"HTTP/1.0 500 Internal Server Error\0" as *const u8
                        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                    ctr.line_len = (::core::mem::size_of::<[::core::ffi::c_char; 35]>()
                        as usize)
                        .wrapping_sub(1 as usize) as size_t;
                    sapi_header_op(
                        SAPI_HEADER_REPLACE,
                        &raw mut ctr as *mut ::core::ffi::c_void,
                    );
                }
                if php_zend_type_core::flags_are_clear(orig_type, E_DONT_BAIL) {
                    zend_set_memory_limit(core_globals.memory_limit as size_t);
                    zend_objects_store_mark_destructed(
                        &raw mut executor_globals.objects_store,
                    );
                    _zend_bailout(
                        b"/home/hatch/workspace/php-rust/tmp/r607/build/src/develop/stack.c\0"
                            as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        1191 as uint32_t,
                    );
                }
            }
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_develop_throw_exception_hook(
    mut exception: *mut zend_object,
    mut file: *mut zval,
    mut line: *mut zval,
    mut code: *mut zval,
    mut code_str: *mut ::core::ffi::c_char,
    mut message: *mut zval,
) {
    let mut exception_ce: *mut zend_class_entry = (*exception).ce
        as *mut zend_class_entry;
    let mut exception_trace: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut tmp_str: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0 as size_t,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0 as size_t,
        is_static: true_0 != 0,
    };
    let mut z_previous_exception: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_last_exception_slot: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_previous_trace: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut previous_exception_obj: *mut zend_object = exception;
    let mut dummy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if !core_globals.html_errors {
        xdebug_str_addc(&raw mut tmp_str, '\n' as i32 as ::core::ffi::c_char);
    }
    xdebug_append_error_description(
        &raw mut tmp_str,
        core_globals.html_errors as ::core::ffi::c_int,
        &raw mut (*(*exception_ce).name).val as *mut ::core::ffi::c_char,
        if !message.is_null() {
            &raw mut (*(*message).value.str_0).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        &raw mut (*(*file).value.str_0).val as *mut ::core::ffi::c_char,
        (*line).value.lval as ::core::ffi::c_int,
    );
    z_previous_trace = last_exception_find_trace(exception);
    if !z_previous_trace.is_null() {
        xdebug_append_printable_stack_from_zval(
            &raw mut tmp_str,
            false_0 != 0,
            z_previous_trace,
            core_globals.html_errors as ::core::ffi::c_int,
        );
    } else {
        xdebug_append_printable_stack(
            &raw mut tmp_str,
            core_globals.html_errors as ::core::ffi::c_int,
        );
    }
    let mut first: bool = true_0 != 0;
    let mut found: bool = false_0 != 0;
    loop {
        z_previous_exception = zend_read_property(
            exception_ce,
            previous_exception_obj,
            b"previous\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
            1 as ::core::ffi::c_int != 0,
            &raw mut dummy,
        );
        if z_previous_exception.is_null()
            || zval_get_type(z_previous_exception) as ::core::ffi::c_int != IS_OBJECT
        {
            break;
        }
        if first {
            first = false_0 != 0;
            found = true_0 != 0;
            xdebug_append_nested_section_header(
                &raw mut tmp_str,
                true_0 != 0,
                core_globals.html_errors as ::core::ffi::c_int,
            );
        }
        xdebug_append_sub_header(
            &raw mut tmp_str,
            core_globals.html_errors as ::core::ffi::c_int,
        );
        xdebug_append_error_description_from_object(
            &raw mut tmp_str,
            core_globals.html_errors as ::core::ffi::c_int,
            z_previous_exception,
        );
        z_previous_trace = last_exception_find_trace(
            (*z_previous_exception).value.obj as *mut zend_object,
        );
        xdebug_append_printable_stack_from_zval(
            &raw mut tmp_str,
            true_0 != 0,
            z_previous_trace,
            core_globals.html_errors as ::core::ffi::c_int,
        );
        previous_exception_obj = (*z_previous_exception).value.obj as *mut zend_object;
    }
    if found {
        xdebug_append_nested_section_footer(
            &raw mut tmp_str,
            core_globals.html_errors as ::core::ffi::c_int,
        );
    }
    z_last_exception_slot = last_exception_get_slot(exception);
    if zval_from_stack(z_last_exception_slot, true_0 != 0, true_0 != 0) {
        zval_from_stack_add_frame(
            z_last_exception_slot,
            xdebug_vector_element_get(
                xdebug_globals.globals.base.stack,
                (*xdebug_globals.globals.base.stack).count.wrapping_sub(1 as size_t),
            ) as *mut function_stack_entry,
            executor_globals.current_execute_data as *mut zend_execute_data,
            true_0 != 0,
            true_0 != 0,
        );
    }
    exception_trace = tmp_str.d;
    if !xdebug_globals.globals.base.last_exception_trace.is_null() {
        free(
            xdebug_globals.globals.base.last_exception_trace as *mut ::core::ffi::c_void,
        );
    }
    xdebug_globals.globals.base.last_exception_trace = exception_trace;
    if php_zend_type_core::value_is_nonzero(xdebug_globals.settings.develop.show_ex_trace as ::core::ffi::c_int)
        || php_zend_type_core::value_is_nonzero(instanceof_function(exception_ce, zend_ce_error) as ::core::ffi::c_int)
            && xdebug_globals.settings.develop.show_error_trace as ::core::ffi::c_int
                != 0
    {
        if core_globals.log_errors {
            xdebug_log_stack(
                &raw mut (*(*exception_ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*message).value.str_0).val as *mut ::core::ffi::c_char,
                &raw mut (*(*file).value.str_0).val as *mut ::core::ffi::c_char,
                (*line).value.lval as ::core::ffi::c_int,
            );
        }
        if core_globals.display_errors != 0 {
            let mut displ_tmp_str: xdebug_str = xdebug_str {
                l: 0 as size_t,
                a: 0 as size_t,
                d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                rc: 0 as size_t,
                is_static: true_0 != 0,
            };
            let mut prepend_string: *mut ::core::ffi::c_char = zend_ini_string_ex(
                b"error_prepend_string\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                strlen(
                    b"error_prepend_string\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                ),
                0 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<bool>(),
            );
            let mut append_string: *mut ::core::ffi::c_char = zend_ini_string_ex(
                b"error_append_string\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                strlen(
                    b"error_append_string\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                ),
                0 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<bool>(),
            );
            if !prepend_string.is_null() {
                xdebug_str_add(
                    &raw mut displ_tmp_str,
                    prepend_string,
                    0 as ::core::ffi::c_int,
                );
            }
            xdebug_append_error_head(
                &raw mut displ_tmp_str,
                core_globals.html_errors as ::core::ffi::c_int,
                b"exception\0" as *const u8 as *const ::core::ffi::c_char,
            );
            xdebug_str_add(
                &raw mut displ_tmp_str,
                exception_trace,
                0 as ::core::ffi::c_int,
            );
            xdebug_append_error_footer(
                &raw mut displ_tmp_str,
                core_globals.html_errors as ::core::ffi::c_int,
            );
            if !append_string.is_null() {
                xdebug_str_add(
                    &raw mut displ_tmp_str,
                    append_string,
                    0 as ::core::ffi::c_int,
                );
            }
            php_printf(
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                displ_tmp_str.d,
            );
            xdebug_str_destroy(&raw mut displ_tmp_str);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_get_stack_depth(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        zend_error(
            E_WARNING,
            b"Function must be enabled in php.ini by setting 'xdebug.mode' to 'develop'\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = 0 as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return;
    }
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval = (*xdebug_globals.globals.base.stack)
        .count
        .wrapping_sub(1 as size_t) as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_get_function_stack(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut options: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut add_local_vars: bool = false_0 != 0;
    let mut params_as_values: bool = false_0 != 0;
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        zend_error(
            E_WARNING,
            b"Function must be enabled in php.ini by setting 'xdebug.mode' to 'develop'\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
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
        return;
    }
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_50: u64;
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
        _optional = 1 as ::core::ffi::c_int != 0;
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_50 = 17747245473264231573;
            } else {
                current_block_50 = 15925075030174552612;
            }
        } else {
            current_block_50 = 15925075030174552612;
        }
        match current_block_50 {
            17747245473264231573 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_array_ht(
                    _arg,
                    &raw mut options,
                    1 as ::core::ffi::c_int != 0,
                    0 as ::core::ffi::c_int != 0,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_ARRAY as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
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
    if !options.is_null() {
        let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
        value = zend_hash_str_find(
            options,
            b"from_exception\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if !value.is_null() && zval_get_type(value) as ::core::ffi::c_int == IS_OBJECT
            && instanceof_function((*(*value).value.obj).ce, zend_ce_throwable)
                as ::core::ffi::c_int != 0
        {
            let mut z_previous_exception: *mut zval = last_exception_find_trace(
                (*value).value.obj as *mut zend_object,
            );
            if !z_previous_exception.is_null() {
                let mut _pz: *mut zval = z_previous_exception;
                if (*_pz).u1.v.type_flags as ::core::ffi::c_int
                    != 0 as ::core::ffi::c_int
                {
                    zval_addref_p(_pz as *mut zval);
                }
                let mut _z1: *mut zval = return_value;
                let mut _z2: *const zval = z_previous_exception;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
            } else {
                let mut __arr_1: *mut zend_array = if 0 != 0 {
                    if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                };
                let mut __z_1: *mut zval = return_value;
                (*__z_1).value.arr = __arr_1 as *mut zend_array;
                (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
            }
            if !zend_hash_str_find(
                    options,
                    b"local_vars\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                        .wrapping_sub(1 as size_t),
                )
                .is_null()
                || !zend_hash_str_find(
                        options,
                        b"params_as_values\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    )
                    .is_null()
            {
                zend_error(
                    E_WARNING,
                    b"The 'local_vars' or 'params_as_values' options are ignored when used with the 'from_exception' option\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            return;
        }
        value = zend_hash_str_find(
            options,
            b"local_vars\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if !value.is_null() {
            add_local_vars = zval_get_type(value) as ::core::ffi::c_int == IS_TRUE;
        }
        value = zend_hash_str_find(
            options,
            b"params_as_values\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if !value.is_null() {
            params_as_values = zval_get_type(value) as ::core::ffi::c_int == IS_TRUE;
        }
    }
    zval_from_stack(return_value, add_local_vars, params_as_values);
}
pub const NANOS_IN_SEC: ::core::ffi::c_int = 1000000000 as ::core::ffi::c_int;
pub const XDEBUG_ALLOWED_HALT_LEVELS: ::core::ffi::c_int = E_WARNING | E_NOTICE
    | E_USER_WARNING | E_USER_NOTICE;
#[inline(always)]
unsafe extern "C" fn smart_string_alloc(
    mut str: *mut smart_string,
    mut len: size_t,
    mut persistent: bool,
) -> size_t {
    if (*str).c.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (len >= (*str).a.wrapping_sub((*str).len)) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
    {
        if persistent {
            _smart_string_alloc_persistent(str, len);
        } else {
            _smart_string_alloc(str, len);
        }
    }
    return (*str).len.wrapping_add(len);
}
#[inline(always)]
unsafe extern "C" fn smart_string_free_ex(
    mut str: *mut smart_string,
    mut persistent: bool,
) {
    if !(*str).c.is_null() {
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*str).c as *mut ::core::ffi::c_void);
        } else {
            _efree((*str).c as *mut ::core::ffi::c_void);
        };
        (*str).c = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    (*str).len = 0 as size_t;
    (*str).a = (*str).len;
}
#[inline(always)]
unsafe extern "C" fn smart_string_0(mut str: *mut smart_string) {
    if !(*str).c.is_null() {
        *(*str).c.offset((*str).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_string_appendl_ex(
    mut dest: *mut smart_string,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    let mut new_len: size_t = smart_string_alloc(dest, len, persistent);
    memcpy(
        (*dest).c.offset((*dest).len as isize) as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*dest).len = new_len;
}
pub const XDEBUG_FILTER_STACK: ::core::ffi::c_int = 0x200 as ::core::ffi::c_int;
pub const XDEBUG_SHOW_FNAME_DEFAULT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_SHOW_FNAME_ALLOW_HTML: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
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
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_PARSE: ::core::ffi::c_int = 4;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_long;
pub const E_CORE_ERROR: ::core::ffi::c_int = 16;
pub const E_CORE_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 5 as ::core::ffi::c_long;
pub const E_COMPILE_ERROR: ::core::ffi::c_int = 64;
pub const E_COMPILE_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_long;
pub const E_USER_ERROR: ::core::ffi::c_int = 256;
pub const E_USER_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 9 as ::core::ffi::c_long;
pub const E_USER_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 10 as ::core::ffi::c_long;
pub const E_STRICT: ::core::ffi::c_int = 2048;
pub const E_RECOVERABLE_ERROR: ::core::ffi::c_int = 4096;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_long;
pub const E_USER_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 14 as ::core::ffi::c_long;
pub const E_DONT_BAIL: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 15 as ::core::ffi::c_long;
pub const E_ALL: ::core::ffi::c_int = E_ERROR | E_WARNING | E_PARSE | E_NOTICE
    | E_CORE_ERROR | E_CORE_WARNING | E_COMPILE_ERROR | E_COMPILE_WARNING | E_USER_ERROR
    | E_USER_WARNING | E_USER_NOTICE | E_RECOVERABLE_ERROR | E_DEPRECATED
    | E_USER_DEPRECATED;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
