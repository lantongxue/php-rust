extern "C" {







    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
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
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static std_object_handlers: zend_object_handlers;
    fn zend_std_get_properties(object: *mut zend_object) -> *mut HashTable;
    fn zend_std_write_property(
        object: *mut zend_object,
        member: *mut zend_string,
        value: *mut zval,
        cache_slot: *mut *mut ::core::ffi::c_void,
    ) -> *mut zval;
    fn zend_std_get_method(
        obj_ptr: *mut *mut zend_object,
        method_name: *mut zend_string,
        key: *const zval,
    ) -> *mut zend_function;
    fn rebuild_object_properties_internal(zobj: *mut zend_object) -> *mut HashTable;
    fn zend_objects_not_comparable(o1: *mut zval, o2: *mut zval) -> ::core::ffi::c_int;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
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
    fn zend_type_error(format: *const ::core::ffi::c_char, ...);
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_replace_error_handling(
        error_handling: zend_error_handling_t,
        exception_class: *mut zend_class_entry,
        current: *mut zend_error_handling,
    );
    fn zend_restore_error_handling(saved: *mut zend_error_handling);
    fn zend_set_function_arg_flags(func: *mut zend_function);
    fn zend_lazy_object_get_properties(object: *mut zend_object) -> *mut HashTable;
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_zval_value_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_register_internal_class_with_flags(
        class_entry: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        flags: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_declare_typed_class_constant(
        ce: *mut zend_class_entry,
        name: *mut zend_string,
        value: *mut zval,
        access_type: ::core::ffi::c_int,
        doc_comment: *mut zend_string,
        type_0: zend_type,
    ) -> *mut zend_class_constant;
    fn zend_update_property(
        scope: *const zend_class_entry,
        object: *mut zend_object,
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        value: *mut zval,
    );
    fn zend_update_property_long(
        scope: *const zend_class_entry,
        object: *mut zend_object,
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        value: zend_long,
    );
    fn zend_update_property_str(
        scope: *const zend_class_entry,
        object: *mut zend_object,
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        value: *mut zend_string,
    );
    fn zend_update_property_string(
        scope: *const zend_class_entry,
        object: *mut zend_object,
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        value: *const ::core::ffi::c_char,
    );
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn object_properties_init(object: *mut zend_object, class_type: *mut zend_class_entry);
    fn add_next_index_long(arg: *mut zval, n: zend_long) -> zend_result;
    fn add_next_index_null(arg: *mut zval) -> zend_result;
    fn add_next_index_str(arg: *mut zval, str: *mut zend_string) -> zend_result;
    fn add_next_index_string(arg: *mut zval, str: *const ::core::ffi::c_char) -> zend_result;
    fn add_next_index_stringl(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
        length: size_t,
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
    fn zend_wrong_parameters_none_error();
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_error(
        error_ce: *mut zend_class_entry,
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_type_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
    fn zend_argument_value_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
    fn zend_argument_must_not_be_empty_error(arg_num: uint32_t);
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
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_calloc(nmemb: size_t, len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_strdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    static mut zend_known_strings: *mut *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_str_add(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_get_gc_buffer_create() -> *mut zend_get_gc_buffer;
    fn zend_get_gc_buffer_grow(gc_buffer: *mut zend_get_gc_buffer);
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn _is_numeric_string_ex(
        str: *const ::core::ffi::c_char,
        length: size_t,
        lval: *mut zend_long,
        dval: *mut ::core::ffi::c_double,
        allow_errors: bool,
        oflow_info: *mut ::core::ffi::c_int,
        trailing_data: *mut bool,
    ) -> uint8_t;
    fn is_numeric_str_function(
        str: *const zend_string,
        lval: *mut zend_long,
        dval: *mut ::core::ffi::c_double,
    ) -> uint8_t;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_str_tolower_copy(
        dest: *mut ::core::ffi::c_char,
        source: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn zend_string_tolower_ex(str: *mut zend_string, persistent: bool) -> *mut zend_string;
    static mut executor_globals: zend_executor_globals;
    fn zend_lookup_class(name: *mut zend_string) -> *mut zend_class_entry;
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_object_std_init(object: *mut zend_object, ce: *mut zend_class_entry);
    fn zend_object_std_dtor(object: *mut zend_object);
    fn zend_list_close(res: *mut zend_resource);
    fn zend_register_persistent_resource(
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        rsrc_pointer: *mut ::core::ffi::c_void,
        rsrc_type: ::core::ffi::c_int,
    ) -> *mut zend_resource;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn zend_add_attribute(
        attributes: *mut *mut HashTable,
        name: *mut zend_string,
        argc: uint32_t,
        flags: uint32_t,
        offset: uint32_t,
        lineno: uint32_t,
    ) -> *mut zend_attribute;
    static mut pdo_dbh_ce: *mut zend_class_entry;
    fn php_pdo_get_exception() -> *mut zend_class_entry;
    static mut pdo_driver_hash: HashTable;
    static mut pdo_driver_specific_ce_hash: HashTable;
    static mut pdo_exception_ce: *mut zend_class_entry;
    fn php_pdo_list_entry() -> ::core::ffi::c_int;
    static mut pdo_dbstmt_ce: *mut zend_class_entry;
    fn pdo_stmt_describe_columns(stmt: *mut pdo_stmt_t) -> bool;
    fn pdo_stmt_setup_fetch_mode(
        stmt: *mut pdo_stmt_t,
        mode: zend_long,
        mode_arg_num: uint32_t,
        args: *mut zval,
        variadic_num_args: uint32_t,
    ) -> bool;
    fn pdo_find_driver(
        name: *const ::core::ffi::c_char,
        namelen: ::core::ffi::c_int,
    ) -> *mut pdo_driver_t;
    fn pdo_sqlstate_state_to_description(
        state: *mut ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    static mut zend_ce_exception: *mut zend_class_entry;
    fn zend_throw_exception(
        exception_ce: *mut zend_class_entry,
        message: *const ::core::ffi::c_char,
        code: zend_long,
    ) -> *mut zend_object;
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
    fn zend_throw_exception_object(exception: *mut zval);
    fn cfg_get_string(
        varname: *const ::core::ffi::c_char,
        result: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    static mut zend_observer_fcall_op_array_extension: ::core::ffi::c_int;
    fn zend_internal_run_time_cache_reserved_size() -> size_t;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_get_line(
        stream: *mut php_stream,
        buf: *mut ::core::ffi::c_char,
        maxlen: size_t,
        returned_len: *mut size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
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
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
pub type zend_string_init_interned_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string>;
pub type _zend_known_string_id = ::core::ffi::c_uint;
pub const ZEND_STR_LAST_KNOWN: _zend_known_string_id = 88;
pub const ZEND_STR_8_DOT_5: _zend_known_string_id = 87;
pub const ZEND_STR_8_DOT_4: _zend_known_string_id = 86;
pub const ZEND_STR_8_DOT_3: _zend_known_string_id = 85;
pub const ZEND_STR_8_DOT_2: _zend_known_string_id = 84;
pub const ZEND_STR_8_DOT_1: _zend_known_string_id = 83;
pub const ZEND_STR_8_DOT_0: _zend_known_string_id = 82;
pub const ZEND_STR_SET: _zend_known_string_id = 81;
pub const ZEND_STR_GET: _zend_known_string_id = 80;
pub const ZEND_STR_SINCE: _zend_known_string_id = 79;
pub const ZEND_STR_DEPRECATED_CAPITALIZED: _zend_known_string_id = 78;
pub const ZEND_STR_CONST_EXPR_PLACEHOLDER: _zend_known_string_id = 77;
pub const ZEND_STR_SENSITIVEPARAMETER: _zend_known_string_id = 76;
pub const ZEND_STR_COUNT: _zend_known_string_id = 75;
pub const ZEND_STR_AUTOGLOBAL_REQUEST: _zend_known_string_id = 74;
pub const ZEND_STR_AUTOGLOBAL_ENV: _zend_known_string_id = 73;
pub const ZEND_STR_AUTOGLOBAL_SERVER: _zend_known_string_id = 72;
pub const ZEND_STR_TRYFROM_LOWERCASE: _zend_known_string_id = 71;
pub const ZEND_STR_TRYFROM: _zend_known_string_id = 70;
pub const ZEND_STR_FROM: _zend_known_string_id = 69;
pub const ZEND_STR_CASES: _zend_known_string_id = 68;
pub const ZEND_STR_WAKEUP: _zend_known_string_id = 67;
pub const ZEND_STR_SLEEP: _zend_known_string_id = 66;
pub const ZEND_STR_PARENT: _zend_known_string_id = 65;
pub const ZEND_STR_SELF: _zend_known_string_id = 64;
pub const ZEND_STR_TRAVERSABLE: _zend_known_string_id = 63;
pub const ZEND_STR_MIXED: _zend_known_string_id = 62;
pub const ZEND_STR_NULL_LOWERCASE: _zend_known_string_id = 61;
pub const ZEND_STR_TRUE: _zend_known_string_id = 60;
pub const ZEND_STR_FALSE: _zend_known_string_id = 59;
pub const ZEND_STR_NEVER: _zend_known_string_id = 58;
pub const ZEND_STR_VOID: _zend_known_string_id = 57;
pub const ZEND_STR_ITERABLE: _zend_known_string_id = 56;
pub const ZEND_STR_CALLABLE: _zend_known_string_id = 55;
pub const ZEND_STR_FLOAT: _zend_known_string_id = 54;
pub const ZEND_STR_INT: _zend_known_string_id = 53;
pub const ZEND_STR_BOOL: _zend_known_string_id = 52;
pub const ZEND_STR_ARRAY_CAPITALIZED: _zend_known_string_id = 51;
pub const ZEND_STR_ARGC: _zend_known_string_id = 50;
pub const ZEND_STR_ARGV: _zend_known_string_id = 49;
pub const ZEND_STR_NAME: _zend_known_string_id = 48;
pub const ZEND_STR_CLOSED_RESOURCE: _zend_known_string_id = 47;
pub const ZEND_STR_RESOURCE: _zend_known_string_id = 46;
pub const ZEND_STR_ARRAY: _zend_known_string_id = 45;
pub const ZEND_STR_DOUBLE: _zend_known_string_id = 44;
pub const ZEND_STR_INTEGER: _zend_known_string_id = 43;
pub const ZEND_STR_BOOLEAN: _zend_known_string_id = 42;
pub const ZEND_STR_NULL: _zend_known_string_id = 41;
pub const ZEND_STR_FRAGMENT: _zend_known_string_id = 40;
pub const ZEND_STR_QUERY: _zend_known_string_id = 39;
pub const ZEND_STR_PATH: _zend_known_string_id = 38;
pub const ZEND_STR_PASSWORD: _zend_known_string_id = 37;
pub const ZEND_STR_PASS: _zend_known_string_id = 36;
pub const ZEND_STR_USERNAME: _zend_known_string_id = 35;
pub const ZEND_STR_USER: _zend_known_string_id = 34;
pub const ZEND_STR_PORT: _zend_known_string_id = 33;
pub const ZEND_STR_HOST: _zend_known_string_id = 32;
pub const ZEND_STR_SCHEME: _zend_known_string_id = 31;
pub const ZEND_STR_TRACE: _zend_known_string_id = 30;
pub const ZEND_STR_STRING: _zend_known_string_id = 29;
pub const ZEND_STR_SEVERITY: _zend_known_string_id = 28;
pub const ZEND_STR_MESSAGE: _zend_known_string_id = 27;
pub const ZEND_STR_CODE: _zend_known_string_id = 26;
pub const ZEND_STR_PREVIOUS: _zend_known_string_id = 25;
pub const ZEND_STR_MAGIC_INVOKE: _zend_known_string_id = 24;
pub const ZEND_STR_KEY: _zend_known_string_id = 23;
pub const ZEND_STR_VALUE: _zend_known_string_id = 22;
pub const ZEND_STR_THIS: _zend_known_string_id = 21;
pub const ZEND_STR_STATIC: _zend_known_string_id = 20;
pub const ZEND_STR_ERROR_REPORTING: _zend_known_string_id = 19;
pub const ZEND_STR_SCALAR: _zend_known_string_id = 18;
pub const ZEND_STR_REQUIRE_ONCE: _zend_known_string_id = 17;
pub const ZEND_STR_INCLUDE_ONCE: _zend_known_string_id = 16;
pub const ZEND_STR_REQUIRE: _zend_known_string_id = 15;
pub const ZEND_STR_INCLUDE: _zend_known_string_id = 14;
pub const ZEND_STR_EVAL: _zend_known_string_id = 13;
pub const ZEND_STR_CLONE: _zend_known_string_id = 12;
pub const ZEND_STR_EXIT: _zend_known_string_id = 11;
pub const ZEND_STR_UNKNOWN_CAPITALIZED: _zend_known_string_id = 10;
pub const ZEND_STR_UNKNOWN: _zend_known_string_id = 9;
pub const ZEND_STR_ARGS: _zend_known_string_id = 8;
pub const ZEND_STR_PAAMAYIM_NEKUDOTAYIM: _zend_known_string_id = 7;
pub const ZEND_STR_OBJECT_OPERATOR: _zend_known_string_id = 6;
pub const ZEND_STR_TYPE: _zend_known_string_id = 5;
pub const ZEND_STR_OBJECT: _zend_known_string_id = 4;
pub const ZEND_STR_CLASS: _zend_known_string_id = 3;
pub const ZEND_STR_FUNCTION: _zend_known_string_id = 2;
pub const ZEND_STR_LINE: _zend_known_string_id = 1;
pub const ZEND_STR_FILE: _zend_known_string_id = 0;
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
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_error_handling {
    pub handling: zend_error_handling_t,
    pub exception: *mut zend_class_entry,
}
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_constant {
    pub value: zval,
    pub doc_comment: *mut zend_string,
    pub attributes: *mut HashTable,
    pub ce: *mut zend_class_entry,
    pub type_0: zend_type,
}
pub type zend_class_constant = _zend_class_constant;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_internal_function_info {
    pub required_num_args: uintptr_t,
    pub type_0: zend_type,
    pub default_value: *const ::core::ffi::c_char,
}
pub type zend_internal_function_info = _zend_internal_function_info;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber {
    pub std: zend_object,
    pub flags: uint8_t,
    pub context: zend_fiber_context,
    pub caller: *mut zend_fiber_context,
    pub previous: *mut zend_fiber_context,
    pub fci: zend_fcall_info,
    pub fci_cache: zend_fcall_info_cache,
    pub execute_data: *mut zend_execute_data,
    pub stack_bottom: *mut zend_execute_data,
    pub vm_stack: zend_vm_stack,
    pub result: zval,
}
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type zend_fiber_context = _zend_fiber_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber_context {
    pub handle: *mut ::core::ffi::c_void,
    pub kind: *mut ::core::ffi::c_void,
    pub function: zend_fiber_coroutine,
    pub cleanup: zend_fiber_clean,
    pub stack: *mut zend_fiber_stack,
    pub status: zend_fiber_status,
    pub top_observed_frame: *mut zend_execute_data,
    pub reserved: [*mut ::core::ffi::c_void; 6],
}
pub type zend_fiber_status = ::core::ffi::c_uint;
pub const ZEND_FIBER_STATUS_DEAD: zend_fiber_status = 3;
pub const ZEND_FIBER_STATUS_SUSPENDED: zend_fiber_status = 2;
pub const ZEND_FIBER_STATUS_RUNNING: zend_fiber_status = 1;
pub const ZEND_FIBER_STATUS_INIT: zend_fiber_status = 0;
pub type zend_fiber_stack = _zend_fiber_stack;
pub type zend_fiber_clean = Option<unsafe extern "C" fn(*mut zend_fiber_context) -> ()>;
pub type zend_fiber_coroutine = Option<unsafe extern "C" fn(*mut zend_fiber_transfer) -> ()>;
pub type zend_fiber_transfer = _zend_fiber_transfer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber_transfer {
    pub context: *mut zend_fiber_context,
    pub value: zval,
    pub flags: uint8_t,
}
pub type zend_objects_store = _zend_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_objects_store {
    pub object_buckets: *mut *mut zend_object,
    pub top: uint32_t,
    pub size: uint32_t,
    pub free_list_head: ::core::ffi::c_int,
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

impl _php_stream {
    pub fn is_persistent(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1) as uint16_t
    }
    pub fn set_is_persistent(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 0)) | ((value as u16 & 1) << 0);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn in_free(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 1) & 3) as uint16_t
    }
    pub fn set_in_free(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 1)) | ((value as u16 & 3) << 1);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn eof(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 3) & 1) as uint16_t
    }
    pub fn set_eof(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value as u16 & 1) << 3);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn __exposed(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 4) & 1) as uint16_t
    }
    pub fn set___exposed(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 4)) | ((value as u16 & 1) << 4);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 5) & 3) as uint16_t
    }
    pub fn set_fclose_stdiocast(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 5)) | ((value as u16 & 3) << 5);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn has_buffered_data(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 7) & 1) as uint16_t
    }
    pub fn set_has_buffered_data(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 7)) | ((value as u16 & 1) << 7);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast_flush_in_progress(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 8) & 1) as uint16_t
    }
    pub fn set_fclose_stdiocast_flush_in_progress(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 8)) | ((value as u16 & 1) << 8);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fatal_error(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 9) & 1) as uint16_t
    }
    pub fn set_fatal_error(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 9)) | ((value as u16 & 1) << 9);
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_attribute_arg {
    pub name: *mut zend_string,
    pub value: zval,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_attribute {
    pub name: *mut zend_string,
    pub lcname: *mut zend_string,
    pub validation_error: *mut zend_string,
    pub flags: uint32_t,
    pub lineno: uint32_t,
    pub offset: uint32_t,
    pub argc: uint32_t,
    pub args: [zend_attribute_arg; 1],
}
pub type zend_attribute = _zend_attribute;
pub type pdo_dbh_object_t = _pdo_dbh_object_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _pdo_dbh_object_t {
    pub inner: *mut pdo_dbh_t,
    pub std: zend_object,
}
pub type pdo_dbh_t = _pdo_dbh_t;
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
pub type pdo_case_conversion = ::core::ffi::c_uint;
pub const PDO_CASE_LOWER: pdo_case_conversion = 2;
pub const PDO_CASE_UPPER: pdo_case_conversion = 1;
pub const PDO_CASE_NATURAL: pdo_case_conversion = 0;
pub type pdo_null_handling = ::core::ffi::c_uint;
pub const PDO_NULL_TO_STRING: pdo_null_handling = 2;
pub const PDO_NULL_EMPTY_STRING: pdo_null_handling = 1;
pub const PDO_NULL_NATURAL: pdo_null_handling = 0;
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
pub const PDO_DBH_DRIVER_METHOD_KIND__MAX: C2RustUnnamed_18 = 2;
pub const PDO_DBH_DRIVER_METHOD_KIND_STMT: C2RustUnnamed_18 = 1;
pub const PDO_DBH_DRIVER_METHOD_KIND_DBH: C2RustUnnamed_18 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct driver_specific_method_deprecation {
    pub old_name: *const ::core::ffi::c_char,
    pub new_name: *const ::core::ffi::c_char,
}
pub const _ZEND_TYPE_EXTRA_FLAGS_SHIFT: ::core::ffi::c_int = 25 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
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
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_OBJ_FREE_CALLED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
pub const IS_OBJ_LAZY_UNINITIALIZED: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const IS_OBJ_LAZY_PROXY: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 30 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_std_get_properties_ex(mut object: *mut zend_object) -> *mut HashTable {
    if zend_lazy_object_must_init(object) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return zend_lazy_object_get_properties(object);
    }
    if php_zend_type_core::ptr_is_absent((*object).properties.is_null()) {
        return rebuild_object_properties_internal(object);
    }
    return (*object).properties;
}
pub const ZEND_ACC_PUBLIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_PROTECTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_PRIVATE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_ACC_DEPRECATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int;
pub const ZEND_ACC_USE_GUARDS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int;
pub const ZEND_ACC_NOT_SERIALIZABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int;
pub const ZEND_ACC_RETURN_REFERENCE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_ACC_VARIADIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int;
pub const ZEND_ACC_NEVER_CACHE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 19 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const _ZEND_SEND_MODE_SHIFT: ::core::ffi::c_int = _ZEND_TYPE_EXTRA_FLAGS_SHIFT;
pub const _ZEND_IS_VARIADIC_BIT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << _ZEND_TYPE_EXTRA_FLAGS_SHIFT + 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_object_is_lazy(mut obj: *const zend_object) -> bool {
    return (*obj).extra_flags
        & (IS_OBJ_LAZY_UNINITIALIZED as uint32_t | IS_OBJ_LAZY_PROXY as uint32_t)
        != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_lazy_object_must_init(mut obj: *const zend_object) -> bool {
    return zend_object_is_lazy(obj);
}
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn add_next_index_zval(mut arg: *mut zval, mut value: *mut zval) -> zend_result {
    return (if !zend_hash_next_index_insert((*arg).value.arr as *mut HashTable, value as *mut zval)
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
unsafe extern "C" fn zend_parse_arg_string(
    mut arg: *mut zval,
    mut dest: *mut *mut ::core::ffi::c_char,
    mut dest_len: *mut size_t,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if !zend_parse_arg_str(arg, &raw mut str, check_null, arg_num) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<::core::ffi::c_char>();
        *dest_len = 0 as size_t;
    } else {
        *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
        *dest_len = (*str).len;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_array(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
    mut or_object: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
        || php_zend_type_core::value_is_nonzero(or_object as ::core::ffi::c_int)
            && (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
    {
        *dest = arg;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        *dest = ::core::ptr::null_mut::<zval>();
    } else {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_zval_deref(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
) {
    *dest = if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        ::core::ptr::null_mut::<zval>()
    } else {
        arg
    };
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
unsafe extern "C" fn zend_string_release_ex(mut s: *mut zend_string, mut persistent: bool) {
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_release(mut array: *mut zend_array) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*array).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
        if zend_gc_delref(&raw mut (*array).gc) == 0 as uint32_t {
            zend_hash_destroy(array as *mut HashTable);
            if zval_gc_flags((*array).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                != 0
            {
                free(array as *mut ::core::ffi::c_void);
            } else {
                _efree(array as *mut ::core::ffi::c_void);
            };
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_add_mem(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = ::core::ptr::null_mut::<::core::ffi::c_void>();
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_str_add(ht, str, len, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        (*zv).value.ptr = if zval_gc_flags((*ht).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
            != 0
        {
            __zend_malloc(size)
        } else if 0 != 0 {
            if size <= 8 as size_t {
                _emalloc_8()
            } else if size <= 16 as size_t {
                _emalloc_16()
            } else if size <= 24 as size_t {
                _emalloc_24()
            } else if size <= 32 as size_t {
                _emalloc_32()
            } else if size <= 40 as size_t {
                _emalloc_40()
            } else if size <= 48 as size_t {
                _emalloc_48()
            } else if size <= 56 as size_t {
                _emalloc_56()
            } else if size <= 64 as size_t {
                _emalloc_64()
            } else if size <= 80 as size_t {
                _emalloc_80()
            } else if size <= 96 as size_t {
                _emalloc_96()
            } else if size <= 112 as size_t {
                _emalloc_112()
            } else if size <= 128 as size_t {
                _emalloc_128()
            } else if size <= 160 as size_t {
                _emalloc_160()
            } else if size <= 192 as size_t {
                _emalloc_192()
            } else if size <= 224 as size_t {
                _emalloc_224()
            } else if size <= 256 as size_t {
                _emalloc_256()
            } else if size <= 320 as size_t {
                _emalloc_320()
            } else if size <= 384 as size_t {
                _emalloc_384()
            } else if size <= 448 as size_t {
                _emalloc_448()
            } else if size <= 512 as size_t {
                _emalloc_512()
            } else if size <= 640 as size_t {
                _emalloc_640()
            } else if size <= 768 as size_t {
                _emalloc_768()
            } else if size <= 896 as size_t {
                _emalloc_896()
            } else if size <= 1024 as size_t {
                _emalloc_1024()
            } else if size <= 1280 as size_t {
                _emalloc_1280()
            } else if size <= 1536 as size_t {
                _emalloc_1536()
            } else if size <= 1792 as size_t {
                _emalloc_1792()
            } else if size <= 2048 as size_t {
                _emalloc_2048()
            } else if size <= 2560 as size_t {
                _emalloc_2560()
            } else if size <= 3072 as size_t {
                _emalloc_3072()
            } else if size <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(size)
            } else {
                _emalloc_huge(size)
            }
        } else {
            _emalloc(size)
        };
        memcpy((*zv).value.ptr, pData, size);
        return (*zv).value.ptr;
    }
    return NULL;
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
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_find_deref(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut zval {
    let mut zv: *mut zval = zend_hash_index_find(ht, h);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zv = &raw mut (*(*zv).value.ref_0).val;
        }
    }
    return zv;
}
#[inline(always)]
unsafe extern "C" fn zend_get_gc_buffer_add_zval(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut zv: *mut zval,
) {
    if php_zend_type_core::value_is_nonzero((*zv).u1.v.type_flags as ::core::ffi::c_int) {
        if ((*gc_buffer).cur == (*gc_buffer).end) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_get_gc_buffer_grow(gc_buffer);
        }
        let mut _z1: *mut zval = (*gc_buffer).cur;
        let mut _z2: *const zval = zv;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        (*gc_buffer).cur = (*gc_buffer).cur.offset(1);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_get_gc_buffer_use(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut table: *mut *mut zval,
    mut n: *mut ::core::ffi::c_int,
) {
    *table = (*gc_buffer).start;
    *n = (*gc_buffer).cur.offset_from((*gc_buffer).start) as ::core::ffi::c_long
        as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || php_zend_type_core::value_is_nonzero(instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int);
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
unsafe extern "C" fn zend_string_tolower(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_tolower_ex(str, false_0 != 0);
}
pub const OBJ_BUCKET_INVALID: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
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
#[inline(always)]
unsafe extern "C" fn zend_object_properties_size(mut ce: *mut zend_class_entry) -> size_t {
    return (::core::mem::size_of::<zval>() as size_t).wrapping_mul(
        ((*ce).default_properties_count
            - (if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_USE_GUARDS as uint32_t) {
                0 as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            })) as size_t,
    );
}
#[inline(always)]
unsafe extern "C" fn zend_object_alloc(
    mut obj_size: size_t,
    mut ce: *mut zend_class_entry,
) -> *mut ::core::ffi::c_void {
    let mut obj: *mut ::core::ffi::c_void = if 0 != 0 {
        if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 8 as size_t {
            _emalloc_8()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 16 as size_t {
            _emalloc_16()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 24 as size_t {
            _emalloc_24()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 32 as size_t {
            _emalloc_32()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 40 as size_t {
            _emalloc_40()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 48 as size_t {
            _emalloc_48()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 56 as size_t {
            _emalloc_56()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 64 as size_t {
            _emalloc_64()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 80 as size_t {
            _emalloc_80()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 96 as size_t {
            _emalloc_96()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 112 as size_t {
            _emalloc_112()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 128 as size_t {
            _emalloc_128()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 160 as size_t {
            _emalloc_160()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 192 as size_t {
            _emalloc_192()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 224 as size_t {
            _emalloc_224()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 256 as size_t {
            _emalloc_256()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 320 as size_t {
            _emalloc_320()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 384 as size_t {
            _emalloc_384()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 448 as size_t {
            _emalloc_448()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 512 as size_t {
            _emalloc_512()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 640 as size_t {
            _emalloc_640()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 768 as size_t {
            _emalloc_768()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 896 as size_t {
            _emalloc_896()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 1024 as size_t {
            _emalloc_1024()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 1280 as size_t {
            _emalloc_1280()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 1536 as size_t {
            _emalloc_1536()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 1792 as size_t {
            _emalloc_1792()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 2048 as size_t {
            _emalloc_2048()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 2560 as size_t {
            _emalloc_2560()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 3072 as size_t {
            _emalloc_3072()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(obj_size.wrapping_add(zend_object_properties_size(ce)))
        } else {
            _emalloc_huge(obj_size.wrapping_add(zend_object_properties_size(ce)))
        }
    } else {
        _emalloc(obj_size.wrapping_add(zend_object_properties_size(ce)))
    };
    memset(
        obj,
        0 as ::core::ffi::c_int,
        obj_size.wrapping_sub(::core::mem::size_of::<zend_object>() as size_t),
    );
    return obj;
}
pub const ZEND_ATTRIBUTE_PERSISTENT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_add_parameter_attribute(
    mut func: *mut zend_function,
    mut offset: uint32_t,
    mut name: *mut zend_string,
    mut argc: uint32_t,
) -> *mut zend_attribute {
    let mut flags: uint32_t = (if (*func).common.type_0 as ::core::ffi::c_int != ZEND_USER_FUNCTION
    {
        ZEND_ATTRIBUTE_PERSISTENT
    } else {
        0 as ::core::ffi::c_int
    }) as uint32_t;
    return zend_add_attribute(
        &raw mut (*func).common.attributes,
        name,
        argc,
        flags,
        offset.wrapping_add(1 as uint32_t),
        0 as uint32_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn pdo_throw_exception(
    mut driver_errcode: ::core::ffi::c_uint,
    mut driver_errmsg: *mut ::core::ffi::c_char,
    mut pdo_error: *mut pdo_error_type,
) {
    let mut error_info: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut pdo_exception: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    object_init_ex(&raw mut pdo_exception, php_pdo_get_exception());
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = &raw mut error_info;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_next_index_string(
        &raw mut error_info,
        &raw mut *pdo_error as *mut ::core::ffi::c_char,
    );
    add_next_index_long(&raw mut error_info, driver_errcode as zend_long);
    add_next_index_string(&raw mut error_info, driver_errmsg);
    let mut pdo_exception_message: *mut zend_string = zend_strpprintf(
        0 as size_t,
        b"SQLSTATE[%s] [%d] %s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut *pdo_error as *mut ::core::ffi::c_char,
        driver_errcode,
        driver_errmsg,
    );
    zend_update_property(
        php_pdo_get_exception(),
        pdo_exception.value.obj as *mut zend_object,
        b"errorInfo\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t).wrapping_sub(1 as size_t),
        &raw mut error_info,
    );
    zend_update_property_long(
        php_pdo_get_exception(),
        pdo_exception.value.obj as *mut zend_object,
        b"code\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t).wrapping_sub(1 as size_t),
        driver_errcode as zend_long,
    );
    zend_update_property_str(
        php_pdo_get_exception(),
        pdo_exception.value.obj as *mut zend_object,
        b"message\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
        pdo_exception_message,
    );
    zend_string_release_ex(pdo_exception_message as *mut zend_string, false_0 != 0);
    zval_ptr_dtor(&raw mut error_info);
    zend_throw_exception_object(&raw mut pdo_exception);
}
#[no_mangle]
pub unsafe extern "C" fn php_pdo_stmt_valid_db_obj_handle(mut stmt: *const pdo_stmt_t) -> bool {
    return php_zend_type_core::ptr_is_present((*stmt).database_object_handle.is_null())
        && *executor_globals.objects_store.object_buckets.offset((*(*stmt).database_object_handle).handle as isize) as uintptr_t & OBJ_BUCKET_INVALID as uintptr_t == 0
        && php_zend_type_core::flags_are_clear(zval_gc_flags((*(*stmt).database_object_handle).gc.u.type_info), IS_OBJ_FREE_CALLED as uint32_t);
}
#[no_mangle]
pub unsafe extern "C" fn pdo_raise_impl_error(
    mut dbh: *mut pdo_dbh_t,
    mut stmt: *mut pdo_stmt_t,
    mut sqlstate: *mut ::core::ffi::c_char,
    mut supp: *const ::core::ffi::c_char,
) {
    let mut pdo_err: *mut pdo_error_type = &raw mut (*dbh).error_code;
    let mut msg: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    (*dbh).error_mode as ::core::ffi::c_int == PDO_ERRMODE_SILENT as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        pdo_err = &raw mut (*stmt).error_code;
    }
    memcpy(
        &raw mut *pdo_err as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        sqlstate as *const ::core::ffi::c_void,
        ::core::mem::size_of::<pdo_error_type>() as size_t,
    );
    msg = pdo_sqlstate_state_to_description(&raw mut *pdo_err as *mut ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(msg.is_null()) {
        msg = b"<<Unknown error>>\0" as *const u8 as *const ::core::ffi::c_char;
    }
    let mut message: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_present(supp.is_null()) {
        message = zend_strpprintf(
            0 as size_t,
            b"SQLSTATE[%s]: %s: %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut *pdo_err as *mut ::core::ffi::c_char,
            msg,
            supp,
        );
    } else {
        message = zend_strpprintf(
            0 as size_t,
            b"SQLSTATE[%s]: %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut *pdo_err as *mut ::core::ffi::c_char,
            msg,
        );
    }
    if (*dbh).error_mode as ::core::ffi::c_int != PDO_ERRMODE_EXCEPTION as ::core::ffi::c_int {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*message).val as *mut ::core::ffi::c_char,
        );
    } else {
        let mut ex: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut info: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut pdo_ex: *mut zend_class_entry = php_pdo_get_exception();
        object_init_ex(&raw mut ex, pdo_ex);
        zend_update_property_str(
            zend_ce_exception,
            ex.value.obj as *mut zend_object,
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
            message,
        );
        zend_update_property_string(
            zend_ce_exception,
            ex.value.obj as *mut zend_object,
            b"code\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            &raw mut *pdo_err as *mut ::core::ffi::c_char,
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
        let mut __z: *mut zval = &raw mut info;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        add_next_index_string(&raw mut info, &raw mut *pdo_err as *mut ::core::ffi::c_char);
        add_next_index_long(&raw mut info, 0 as zend_long);
        zend_update_property(
            pdo_ex,
            ex.value.obj as *mut zend_object,
            b"errorInfo\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            &raw mut info,
        );
        zval_ptr_dtor(&raw mut info);
        zend_throw_exception_object(&raw mut ex);
    }
    zend_string_release_ex(message as *mut zend_string, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn pdo_handle_error(mut dbh: *mut pdo_dbh_t, mut stmt: *mut pdo_stmt_t) {
    let mut pdo_err: *mut pdo_error_type = &raw mut (*dbh).error_code;
    let mut msg: *const ::core::ffi::c_char =
        b"<<Unknown>>\0" as *const u8 as *const ::core::ffi::c_char;
    let mut supp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut native_code: zend_long = 0 as zend_long;
    let mut message: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut info: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if (*dbh).error_mode as ::core::ffi::c_int == PDO_ERRMODE_SILENT as ::core::ffi::c_int {
        return;
    }
    if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        pdo_err = &raw mut (*stmt).error_code;
    }
    msg = pdo_sqlstate_state_to_description(&raw mut *pdo_err as *mut ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(msg.is_null()) {
        msg = b"<<Unknown error>>\0" as *const u8 as *const ::core::ffi::c_char;
    }
    info.u1.type_info = IS_UNDEF as uint32_t;
    if (*(*dbh).methods).fetch_err.is_some() {
        let mut item: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z: *mut zval = &raw mut info;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        add_next_index_string(&raw mut info, &raw mut *pdo_err as *mut ::core::ffi::c_char);
        (*(*dbh).methods)
            .fetch_err
            .expect("non-null function pointer")(dbh, stmt, &raw mut info);
        item = zend_hash_index_find(info.value.arr, 1 as zend_ulong) as *mut zval;
        if php_zend_type_core::ptr_is_present(item.is_null()) && zval_get_type(item) as ::core::ffi::c_int == IS_LONG {
            native_code = (*item).value.lval;
        }
        item = zend_hash_index_find(info.value.arr, 2 as zend_ulong) as *mut zval;
        if php_zend_type_core::ptr_is_present(item.is_null()) {
            supp = _estrndup(
                &raw mut (*(*item).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*item).value.str_0).len,
            );
        }
    }
    if php_zend_type_core::value_is_nonzero(native_code) && php_zend_type_core::ptr_is_present(supp.is_null()) {
        message = zend_strpprintf(
            0 as size_t,
            b"SQLSTATE[%s]: %s: %ld %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut *pdo_err as *mut ::core::ffi::c_char,
            msg,
            native_code,
            supp,
        );
    } else if php_zend_type_core::ptr_is_present(supp.is_null()) {
        message = zend_strpprintf(
            0 as size_t,
            b"SQLSTATE[%s]: %s: %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut *pdo_err as *mut ::core::ffi::c_char,
            msg,
            supp,
        );
    } else {
        message = zend_strpprintf(
            0 as size_t,
            b"SQLSTATE[%s]: %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut *pdo_err as *mut ::core::ffi::c_char,
            msg,
        );
    }
    if (*dbh).error_mode as ::core::ffi::c_int == PDO_ERRMODE_WARNING as ::core::ffi::c_int {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*message).val as *mut ::core::ffi::c_char,
        );
    } else if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
        let mut ex: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut pdo_ex: *mut zend_class_entry = php_pdo_get_exception();
        object_init_ex(&raw mut ex, pdo_ex);
        zend_update_property_str(
            zend_ce_exception,
            ex.value.obj as *mut zend_object,
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
            message,
        );
        zend_update_property_string(
            zend_ce_exception,
            ex.value.obj as *mut zend_object,
            b"code\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            &raw mut *pdo_err as *mut ::core::ffi::c_char,
        );
        if !(zval_get_type(&raw mut info) as ::core::ffi::c_int == IS_UNDEF) {
            zend_update_property(
                pdo_ex,
                ex.value.obj as *mut zend_object,
                b"errorInfo\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                    .wrapping_sub(1 as size_t),
                &raw mut info,
            );
        }
        zend_throw_exception_object(&raw mut ex);
    }
    if !(zval_get_type(&raw mut info) as ::core::ffi::c_int == IS_UNDEF) {
        zval_ptr_dtor(&raw mut info);
    }
    zend_string_release_ex(message as *mut zend_string, false_0 != 0);
    if php_zend_type_core::ptr_is_present(supp.is_null()) {
        _efree(supp as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn dsn_from_uri(
    mut uri: *mut ::core::ffi::c_char,
    mut buf: *mut ::core::ffi::c_char,
    mut buflen: size_t,
) -> *mut ::core::ffi::c_char {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut dsn: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    stream = _php_stream_open_wrapper_ex(
        uri,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        0x8 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<php_stream_context>(),
    );
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        dsn = _php_stream_get_line(stream, buf, buflen, ::core::ptr::null_mut::<size_t>());
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
    }
    return dsn;
}
unsafe extern "C" fn create_driver_specific_pdo_object(
    mut driver: *mut pdo_driver_t,
    mut called_scope: *mut zend_class_entry,
    mut new_zval_object: *mut zval,
) -> bool {
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut ce_based_on_driver_name: *mut zend_class_entry =
        ::core::ptr::null_mut::<zend_class_entry>();
    let mut ce_based_on_called_object: *mut zend_class_entry =
        ::core::ptr::null_mut::<zend_class_entry>();
    ce_based_on_driver_name = zend_hash_str_find_ptr(
        &raw mut pdo_driver_specific_ce_hash,
        (*driver).driver_name,
        (*driver).driver_name_len,
    ) as *mut zend_class_entry;
    let mut __ht: *const HashTable = &raw mut pdo_driver_specific_ce_hash;
    let mut _p: *mut Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end: *const Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset((*__ht).nNumUsed as isize);
    while _p != _end as *mut Bucket {
        let mut _z: *mut zval = &raw mut (*_p).val;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            ce = (*_z).value.ptr as *mut zend_class_entry;
            if called_scope != pdo_dbh_ce
                && php_zend_type_core::value_is_nonzero(instanceof_function(called_scope, ce) as ::core::ffi::c_int)
            {
                ce_based_on_called_object = called_scope;
                break;
            }
        }
        _p = _p.offset(1);
    }
    if php_zend_type_core::ptr_is_present(ce_based_on_called_object.is_null()) {
        if php_zend_type_core::ptr_is_present(ce_based_on_driver_name.is_null()) {
            if !instanceof_function(ce_based_on_called_object, ce_based_on_driver_name) {
                zend_throw_exception_ex(
                    pdo_exception_ce,
                    0 as zend_long,
                    b"%s::%s() cannot be used for connecting to the \"%s\" driver, either call %s::%s() or PDO::%s() instead\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*called_scope).name).val as *mut ::core::ffi::c_char,
                    if php_zend_type_core::ptr_is_present(new_zval_object.is_null()) {
                        b"connect\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"__construct\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    (*driver).driver_name,
                    &raw mut (*(*ce_based_on_driver_name).name).val
                        as *mut ::core::ffi::c_char,
                    if php_zend_type_core::ptr_is_present(new_zval_object.is_null()) {
                        b"connect\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"__construct\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if php_zend_type_core::ptr_is_present(new_zval_object.is_null()) {
                        b"connect\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"__construct\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
                return false_0 != 0;
            }
            if php_zend_type_core::ptr_is_present(new_zval_object.is_null()) {
                object_init_ex(new_zval_object, called_scope);
            }
            return true_0 != 0;
        } else {
            zend_throw_exception_ex(
                pdo_exception_ce,
                0 as zend_long,
                b"%s::%s() cannot be used for connecting to an unknown driver, call PDO::%s() instead\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*called_scope).name).val as *mut ::core::ffi::c_char,
                if php_zend_type_core::ptr_is_present(new_zval_object.is_null()) {
                    b"connect\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"__construct\0" as *const u8 as *const ::core::ffi::c_char
                },
                if php_zend_type_core::ptr_is_present(new_zval_object.is_null()) {
                    b"connect\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"__construct\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            return false_0 != 0;
        }
    }
    if called_scope != pdo_dbh_ce && php_zend_type_core::ptr_is_absent(new_zval_object.is_null()) {
        return true_0 != 0;
    }
    if php_zend_type_core::ptr_is_present(ce_based_on_driver_name.is_null()) {
        if called_scope != pdo_dbh_ce {
            zend_throw_exception_ex(
                pdo_exception_ce,
                0 as zend_long,
                b"%s::%s() cannot be used for connecting to the \"%s\" driver, either call %s::%s() or PDO::%s() instead\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*called_scope).name).val as *mut ::core::ffi::c_char,
                if php_zend_type_core::ptr_is_present(new_zval_object.is_null()) {
                    b"connect\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"__construct\0" as *const u8 as *const ::core::ffi::c_char
                },
                (*driver).driver_name,
                &raw mut (*(*ce_based_on_driver_name).name).val
                    as *mut ::core::ffi::c_char,
                if php_zend_type_core::ptr_is_present(new_zval_object.is_null()) {
                    b"connect\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"__construct\0" as *const u8 as *const ::core::ffi::c_char
                },
                if php_zend_type_core::ptr_is_present(new_zval_object.is_null()) {
                    b"connect\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"__construct\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            return false_0 != 0;
        }
        if php_zend_type_core::ptr_is_present(new_zval_object.is_null()) {
            object_init_ex(new_zval_object, ce_based_on_driver_name);
        }
    } else if php_zend_type_core::ptr_is_present(new_zval_object.is_null()) {
        object_init_ex(new_zval_object, called_scope);
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_pdo_internal_construct_driver(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut current_object: *mut zend_object,
    mut called_scope: *mut zend_class_entry,
    mut new_zval_object: *mut zval,
) {
    let mut dbh: *mut pdo_dbh_t = ::core::ptr::null_mut::<pdo_dbh_t>();
    let mut is_persistent: bool = 0 as ::core::ffi::c_int != 0;
    let mut data_source: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut data_source_len: size_t = 0;
    let mut colon: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut username: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut password: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut usernamelen: size_t = 0;
    let mut passwordlen: size_t = 0;
    let mut driver: *mut pdo_driver_t = ::core::ptr::null_mut::<pdo_driver_t>();
    let mut options: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut alt_dsn: [::core::ffi::c_char; 512] = [0; 512];
    let mut call_factory: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut zeh: zend_error_handling = zend_error_handling {
        handling: EH_NORMAL,
        exception: ::core::ptr::null_mut::<zend_class_entry>(),
    };
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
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
    let mut current_block_129: u64;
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
                current_block_129 = 11235674318412060590;
            } else {
                current_block_129 = 11194104282611034094;
            }
        } else {
            current_block_129 = 11194104282611034094;
        }
        match current_block_129 {
            11235674318412060590 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut data_source,
                    &raw mut data_source_len,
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
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_129 = 11235674318412060590;
                        } else {
                            current_block_129 = 17747245473264231573;
                        }
                    } else {
                        current_block_129 = 17747245473264231573;
                    }
                    match current_block_129 {
                        11235674318412060590 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_string(
                                _arg,
                                &raw mut username,
                                &raw mut usernamelen,
                                1 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_129 = 11235674318412060590;
                                    } else {
                                        current_block_129 = 8732226822098929438;
                                    }
                                } else {
                                    current_block_129 = 8732226822098929438;
                                }
                                match current_block_129 {
                                    11235674318412060590 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_string(
                                            _arg,
                                            &raw mut password,
                                            &raw mut passwordlen,
                                            1 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_STRING as ::core::ffi::c_int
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
                                                    current_block_129 = 11235674318412060590;
                                                } else {
                                                    current_block_129 = 13201766686570145889;
                                                }
                                            } else {
                                                current_block_129 = 13201766686570145889;
                                            }
                                            match current_block_129 {
                                                11235674318412060590 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_array(
                                                        _arg,
                                                        &raw mut options,
                                                        1 as ::core::ffi::c_int != 0,
                                                        0 as ::core::ffi::c_int != 0,
                                                    )
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        _expected_type = (if 1 as ::core::ffi::c_int
                                                            != 0
                                                        {
                                                            Z_EXPECTED_ARRAY_OR_NULL
                                                                as ::core::ffi::c_int
                                                        } else {
                                                            Z_EXPECTED_ARRAY as ::core::ffi::c_int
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
        return;
    }
    colon = strchr(data_source, ':' as i32);
    if php_zend_type_core::ptr_is_absent(colon.is_null()) {
        let mut ini_dsn: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        ap_php_snprintf(
            &raw mut alt_dsn as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
            b"pdo.dsn.%s\0" as *const u8 as *const ::core::ffi::c_char,
            data_source,
        );
        if FAILURE as ::core::ffi::c_int
            == cfg_get_string(
                &raw mut alt_dsn as *mut ::core::ffi::c_char,
                &raw mut ini_dsn,
            ) as ::core::ffi::c_int
        {
            zend_argument_error(
                php_pdo_get_exception(),
                1 as uint32_t,
                b"must be a valid data source name\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        data_source = ini_dsn;
        colon = strchr(data_source, ':' as i32);
        if php_zend_type_core::ptr_is_absent(colon.is_null()) {
            zend_throw_exception_ex(
                php_pdo_get_exception(),
                0 as zend_long,
                b"invalid data source name (via INI: %s)\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut alt_dsn as *mut ::core::ffi::c_char,
            );
            return;
        }
    }
    if strncmp(
        data_source,
        b"uri:\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t).wrapping_sub(1 as size_t),
    ) == 0
    {
        zend_error(
            E_DEPRECATED,
            b"Looking up the DSN from a URI is deprecated due to possible security concerns with DSNs coming from remote URIs\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
            return;
        }
        data_source = dsn_from_uri(
            data_source
                .offset(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize as isize)
                .offset(-(1 as ::core::ffi::c_int as isize)),
            &raw mut alt_dsn as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
        );
        if php_zend_type_core::ptr_is_absent(data_source.is_null()) {
            zend_argument_error(
                php_pdo_get_exception(),
                1 as uint32_t,
                b"must be a valid data source URI\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        colon = strchr(data_source, ':' as i32);
        if php_zend_type_core::ptr_is_absent(colon.is_null()) {
            zend_argument_error(
                php_pdo_get_exception(),
                1 as uint32_t,
                b"must be a valid data source name (via URI)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    driver = pdo_find_driver(
        data_source,
        colon.offset_from(data_source) as ::core::ffi::c_long as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(driver.is_null()) {
        zend_throw_exception_ex(
            php_pdo_get_exception(),
            0 as zend_long,
            b"could not find driver\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if !create_driver_specific_pdo_object(driver, called_scope, new_zval_object) {
        return;
    }
    if php_zend_type_core::ptr_is_present(new_zval_object.is_null()) {
        dbh = php_pdo_dbh_fetch_inner((*new_zval_object).value.obj as *mut zend_object);
    } else {
        dbh = php_pdo_dbh_fetch_inner(current_object);
    }
    if php_zend_type_core::ptr_is_present(options.is_null()) {
        let mut hash_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut le: *mut zend_resource = ::core::ptr::null_mut::<zend_resource>();
        let mut pdbh: *mut pdo_dbh_t = ::core::ptr::null_mut::<pdo_dbh_t>();
        let mut v: *mut zval = ::core::ptr::null_mut::<zval>();
        v = zend_hash_index_find_deref(
            (*options).value.arr,
            PDO_ATTR_PERSISTENT as ::core::ffi::c_int as zend_ulong,
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(v.is_null()) {
            if zval_get_type(v) as ::core::ffi::c_int == IS_STRING
                && is_numeric_string(
                    &raw mut (*(*v).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*v).value.str_0).len,
                    ::core::ptr::null_mut::<zend_long>(),
                    ::core::ptr::null_mut::<::core::ffi::c_double>(),
                    0 as ::core::ffi::c_int != 0,
                ) == 0
                && (*(*v).value.str_0).len > 0 as size_t
            {
                hash_key = zend_strpprintf(
                    0 as size_t,
                    b"PDO:DBH:DSN=%s:%s:%s:%s\0" as *const u8 as *const ::core::ffi::c_char,
                    data_source,
                    if php_zend_type_core::ptr_is_present(username.is_null()) {
                        username as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if php_zend_type_core::ptr_is_present(password.is_null()) {
                        password as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    &raw mut (*(*v).value.str_0).val as *mut ::core::ffi::c_char,
                );
                is_persistent = 1 as ::core::ffi::c_int != 0;
            } else {
                is_persistent = if zval_get_long(v) != 0 {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                } != 0;
                hash_key = zend_strpprintf(
                    0 as size_t,
                    b"PDO:DBH:DSN=%s:%s:%s\0" as *const u8 as *const ::core::ffi::c_char,
                    data_source,
                    if php_zend_type_core::ptr_is_present(username.is_null()) {
                        username as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if php_zend_type_core::ptr_is_present(password.is_null()) {
                        password as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
            }
        }
        if is_persistent {
            le = zend_hash_find_ptr(
                &raw mut executor_globals.persistent_list,
                hash_key as *mut zend_string,
            ) as *mut zend_resource;
            if php_zend_type_core::ptr_is_present(le.is_null()) {
                if (*le).type_0 == php_pdo_list_entry() {
                    pdbh = (*le).ptr as *mut pdo_dbh_t;
                    if (*(*pdbh).methods).check_liveness.is_some()
                        && FAILURE as ::core::ffi::c_int
                            == (*(*pdbh).methods)
                                .check_liveness
                                .expect("non-null function pointer")(
                                pdbh
                            ) as ::core::ffi::c_int
                    {
                        if (*pdbh).refcount > 1 as uint32_t {
                            (*pdbh).refcount = (*pdbh).refcount.wrapping_sub(1);
                            zend_list_close(le);
                        } else {
                            zend_hash_del(
                                &raw mut executor_globals.persistent_list,
                                hash_key as *mut zend_string,
                            );
                        }
                        pdbh = ::core::ptr::null_mut::<pdo_dbh_t>();
                    }
                }
            }
            if php_zend_type_core::ptr_is_present(pdbh.is_null()) {
                call_factory = 0 as ::core::ffi::c_int;
            } else {
                pdbh = (if 1 as ::core::ffi::c_int != 0 {
                    __zend_calloc(1 as size_t, ::core::mem::size_of::<pdo_dbh_t>() as size_t)
                } else {
                    _ecalloc(1 as size_t, ::core::mem::size_of::<pdo_dbh_t>() as size_t)
                }) as *mut pdo_dbh_t;
                (*pdbh).refcount = 1 as uint32_t;
                (*pdbh).set_is_persistent((1 as ::core::ffi::c_int != 0) as bool);
                (*pdbh).persistent_id = (if 1 as ::core::ffi::c_int != 0 {
                    __zend_malloc((*hash_key).len.wrapping_add(1 as size_t))
                } else if 0 != 0 {
                    if (*hash_key).len.wrapping_add(1 as size_t) <= 8 as size_t {
                        _emalloc_8()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 16 as size_t {
                        _emalloc_16()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 24 as size_t {
                        _emalloc_24()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 32 as size_t {
                        _emalloc_32()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 40 as size_t {
                        _emalloc_40()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 48 as size_t {
                        _emalloc_48()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 56 as size_t {
                        _emalloc_56()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 64 as size_t {
                        _emalloc_64()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 80 as size_t {
                        _emalloc_80()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 96 as size_t {
                        _emalloc_96()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 112 as size_t {
                        _emalloc_112()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 128 as size_t {
                        _emalloc_128()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 160 as size_t {
                        _emalloc_160()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 192 as size_t {
                        _emalloc_192()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 224 as size_t {
                        _emalloc_224()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 256 as size_t {
                        _emalloc_256()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 320 as size_t {
                        _emalloc_320()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 384 as size_t {
                        _emalloc_384()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 448 as size_t {
                        _emalloc_448()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 512 as size_t {
                        _emalloc_512()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 640 as size_t {
                        _emalloc_640()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 768 as size_t {
                        _emalloc_768()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 896 as size_t {
                        _emalloc_896()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 1024 as size_t {
                        _emalloc_1024()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 1280 as size_t {
                        _emalloc_1280()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 1536 as size_t {
                        _emalloc_1536()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 1792 as size_t {
                        _emalloc_1792()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 2048 as size_t {
                        _emalloc_2048()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 2560 as size_t {
                        _emalloc_2560()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= 3072 as size_t {
                        _emalloc_3072()
                    } else if (*hash_key).len.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                        _emalloc_large((*hash_key).len.wrapping_add(1 as size_t))
                    } else {
                        _emalloc_huge((*hash_key).len.wrapping_add(1 as size_t))
                    }
                } else {
                    _emalloc((*hash_key).len.wrapping_add(1 as size_t))
                }) as *const ::core::ffi::c_char;
                memcpy(
                    (*pdbh).persistent_id as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                    &raw mut (*hash_key).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    (*hash_key).len.wrapping_add(1 as size_t),
                );
                (*pdbh).persistent_id_len = (*hash_key).len;
                (*pdbh).def_stmt_ce = (*dbh).def_stmt_ce;
            }
        }
        if php_zend_type_core::ptr_is_present(pdbh.is_null()) {
            _efree(dbh as *mut ::core::ffi::c_void);
            let mut pdo_obj: *mut pdo_dbh_object_t = ::core::ptr::null_mut::<pdo_dbh_object_t>();
            if php_zend_type_core::ptr_is_present(new_zval_object.is_null()) {
                pdo_obj =
                    php_pdo_dbh_fetch_object((*new_zval_object).value.obj as *mut zend_object);
            } else {
                pdo_obj = php_pdo_dbh_fetch_object(current_object);
            }
            (*pdo_obj).inner = pdbh;
            (*pdbh).refcount = (*pdbh).refcount.wrapping_add(1);
            dbh = pdbh;
        }
        if php_zend_type_core::ptr_is_present(hash_key.is_null()) {
            zend_string_release_ex(hash_key as *mut zend_string, false_0 != 0);
        }
    }
    if php_zend_type_core::value_is_nonzero(call_factory) {
        (*dbh).data_source_len = strlen(colon.offset(1 as ::core::ffi::c_int as isize));
        (*dbh).data_source = (if php_zend_type_core::value_is_nonzero(is_persistent as ::core::ffi::c_int) {
            __zend_strdup(colon.offset(1 as ::core::ffi::c_int as isize))
        } else {
            _estrdup(colon.offset(1 as ::core::ffi::c_int as isize))
        }) as *const ::core::ffi::c_char;
        (*dbh).username = if php_zend_type_core::ptr_is_present(username.is_null()) {
            if php_zend_type_core::value_is_nonzero(is_persistent as ::core::ffi::c_int) {
                __zend_strdup(username)
            } else {
                _estrdup(username)
            }
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_char>()
        };
        (*dbh).password = if php_zend_type_core::ptr_is_present(password.is_null()) {
            if php_zend_type_core::value_is_nonzero(is_persistent as ::core::ffi::c_int) {
                __zend_strdup(password)
            } else {
                _estrdup(password)
            }
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_char>()
        };
        (*dbh).default_fetch_type = PDO_FETCH_BOTH as ::core::ffi::c_int as uint16_t;
    }
    (*dbh).set_auto_commit(
        (pdo_attr_lval(
            options,
            PDO_ATTR_AUTOCOMMIT as ::core::ffi::c_int as ::core::ffi::c_uint,
            1 as zend_long,
        ) != 0) as bool,
    );
    (*dbh).error_mode = pdo_attr_lval(
        options,
        PDO_ATTR_ERRMODE as ::core::ffi::c_int as ::core::ffi::c_uint,
        PDO_ERRMODE_EXCEPTION as ::core::ffi::c_int as zend_long,
    ) as uint8_t;
    if php_zend_type_core::ptr_is_absent((*dbh).data_source.is_null())
        || php_zend_type_core::ptr_is_present(username.is_null()) && php_zend_type_core::ptr_is_absent((*dbh).username.is_null())
        || php_zend_type_core::ptr_is_present(password.is_null()) && php_zend_type_core::ptr_is_absent((*dbh).password.is_null())
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_ERROR,
            b"Out of memory\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_replace_error_handling(
        EH_THROW,
        pdo_exception_ce as *mut zend_class_entry,
        &raw mut zeh,
    );
    if !(php_zend_type_core::value_is_zero(call_factory)) {
        if (*driver)
            .db_handle_factory
            .expect("non-null function pointer")(dbh, options)
            != 0
        {
            if is_persistent {
                if zend_register_persistent_resource(
                    (*dbh).persistent_id as *mut ::core::ffi::c_char,
                    (*dbh).persistent_id_len,
                    dbh as *mut ::core::ffi::c_void,
                    php_pdo_list_entry(),
                )
                .is_null()
                {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_ERROR,
                        b"Failed to register persistent entry\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            (*dbh).driver = driver;
        } else {
            if is_persistent {
                (*dbh).refcount = (*dbh).refcount.wrapping_sub(1);
            }
            zend_restore_error_handling(&raw mut zeh);
            if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                zend_throw_exception(
                    pdo_exception_ce,
                    b"Constructor failed\0" as *const u8 as *const ::core::ffi::c_char,
                    0 as zend_long,
                );
            }
            return;
        }
    }
    if php_zend_type_core::ptr_is_present(options.is_null()) {
        let mut attr_value: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut long_key: zend_ulong = 0;
        let mut str_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut __ht: *const HashTable = (*options).value.arr;
        let mut __h: zend_ulong = 0;
        let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx: uint32_t = 0 as uint32_t;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                (::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_div(HASH_FLAG_PACKED as size_t),
            ),
        );
        let mut __z_3: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize)
            as *mut zval;
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z_3;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z_3 = __z_3.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z_3 as *mut Bucket;
                __z_3 = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
                __h = (*_p).h;
                __key = (*_p).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                long_key = __h;
                str_key = __key;
                attr_value = _z;
                if php_zend_type_core::ptr_is_absent(str_key.is_null()) {
                    if (zval_get_type(attr_value) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        attr_value = &raw mut (*(*attr_value).value.ref_0).val as *mut zval;
                    }
                    pdo_dbh_attribute_set(dbh, long_key as zend_long, attr_value, 4 as uint32_t);
                }
            }
            _count = _count.wrapping_sub(1);
        }
    }
    zend_restore_error_handling(&raw mut zeh);
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_pdo_internal_construct_driver(
        execute_data,
        return_value,
        (*execute_data).This.value.obj as *mut zend_object,
        (*(*execute_data).This.value.obj).ce as *mut zend_class_entry,
        ::core::ptr::null_mut::<zval>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_connect(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_pdo_internal_construct_driver(
        execute_data,
        return_value,
        ::core::ptr::null_mut::<zend_object>(),
        (*execute_data).This.value.ce as *mut zend_class_entry,
        return_value,
    );
}
unsafe extern "C" fn pdo_stmt_instantiate(
    mut dbh: *mut pdo_dbh_t,
    mut object: *mut zval,
    mut dbstmt_ce: *mut zend_class_entry,
    mut ctor_args: *mut zval,
) -> *mut zval {
    if !(zval_get_type(ctor_args) as ::core::ffi::c_int == IS_UNDEF) {
        if php_zend_type_core::ptr_is_absent((*dbstmt_ce).constructor.is_null()) {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"User-supplied statement does not accept constructor arguments\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<zval>();
        }
    }
    if (object_init_ex(object, dbstmt_ce) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Cannot instantiate user-supplied statement class\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return ::core::ptr::null_mut::<zval>();
    }
    return object;
}
unsafe extern "C" fn pdo_stmt_construct(
    mut stmt: *mut pdo_stmt_t,
    mut object: *mut zval,
    mut dbstmt_ce: *mut zend_class_entry,
    mut ctor_args: *mut HashTable,
) {
    let mut query_string: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut __z: *mut zval = &raw mut query_string;
    let mut __s: *mut zend_string = (*stmt).query_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    key = zend_string_init(
        b"queryString\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"queryString\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_std_write_property(
        (*object).value.obj as *mut zend_object,
        key,
        &raw mut query_string,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
    );
    zend_string_release_ex(key as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    if php_zend_type_core::ptr_is_present((*dbstmt_ce).constructor.is_null()) {
        zend_call_known_function(
            (*dbstmt_ce).constructor as *mut zend_function,
            (*object).value.obj as *mut zend_object,
            (*(*object).value.obj).ce as *mut zend_class_entry,
            ::core::ptr::null_mut::<zval>(),
            0 as uint32_t,
            ::core::ptr::null_mut::<zval>(),
            ctor_args,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_prepare(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut pdo_stmt_t = ::core::ptr::null_mut::<pdo_stmt_t>();
    let mut statement: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut options: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut item: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ctor_args: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut dbstmt_ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut pce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut dbh_obj: *mut pdo_dbh_object_t =
        php_pdo_dbh_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    let mut dbh: *mut pdo_dbh_t = (*dbh_obj).inner;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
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
    let mut current_block_71: u64;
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
                current_block_71 = 17441561948628420366;
            } else {
                current_block_71 = 15089075282327824602;
            }
        } else {
            current_block_71 = 15089075282327824602;
        }
        match current_block_71 {
            17441561948628420366 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut statement, 0 as ::core::ffi::c_int != 0, _i)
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
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_71 = 17441561948628420366;
                        } else {
                            current_block_71 = 11793792312832361944;
                        }
                    } else {
                        current_block_71 = 11793792312832361944;
                    }
                    match current_block_71 {
                        17441561948628420366 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_array(
                                _arg,
                                &raw mut options,
                                0 as ::core::ffi::c_int != 0,
                                0 as ::core::ffi::c_int != 0,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_ARRAY as ::core::ffi::c_int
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero((*statement).len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    memcpy(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    if php_zend_type_core::ptr_is_present((*dbh).query_stmt.is_null()) {
        (*dbh).query_stmt = ::core::ptr::null_mut::<pdo_stmt_t>();
        zend_object_release((*dbh).query_stmt_obj);
        (*dbh).query_stmt_obj = ::core::ptr::null_mut::<zend_object>();
    }
    if php_zend_type_core::ptr_is_present(options.is_null()) && {
        value = zend_hash_index_find(
            (*options).value.arr,
            PDO_ATTR_STATEMENT_CLASS as ::core::ffi::c_int as zend_ulong,
        ) as *mut zval;
        php_zend_type_core::ptr_is_present(value.is_null())
    } {
        if zval_get_type(value) as ::core::ffi::c_int != IS_ARRAY {
            zend_type_error(
                b"PDO::ATTR_STATEMENT_CLASS value must be of type array, %s given\0" as *const u8
                    as *const ::core::ffi::c_char,
                zend_zval_value_name(value),
            );
            return;
        }
        item = zend_hash_index_find((*value).value.arr, 0 as zend_ulong) as *mut zval;
        if php_zend_type_core::ptr_is_absent(item.is_null()) {
            zend_value_error(
                b"PDO::ATTR_STATEMENT_CLASS value must be an array with the format array(classname, constructor_args)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        if zval_get_type(item) as ::core::ffi::c_int != IS_STRING || {
            pce = zend_lookup_class((*item).value.str_0 as *mut zend_string);
            php_zend_type_core::ptr_is_absent(pce.is_null())
        } {
            zend_type_error(
                b"PDO::ATTR_STATEMENT_CLASS class must be a valid class\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        dbstmt_ce = pce;
        if !instanceof_function(dbstmt_ce, pdo_dbstmt_ce) {
            zend_type_error(
                b"PDO::ATTR_STATEMENT_CLASS class must be derived from PDOStatement\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        if php_zend_type_core::ptr_is_present((*dbstmt_ce).constructor.is_null())
            && (*(*dbstmt_ce).constructor).common.fn_flags
                & (ZEND_ACC_PRIVATE | ZEND_ACC_PROTECTED) as uint32_t
                == 0
        {
            zend_type_error(
                b"User-supplied statement class cannot have a public constructor\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        item = zend_hash_index_find((*value).value.arr, 1 as zend_ulong) as *mut zval;
        if php_zend_type_core::ptr_is_present(item.is_null()) {
            if zval_get_type(item) as ::core::ffi::c_int != IS_ARRAY {
                zend_type_error(
                    b"PDO::ATTR_STATEMENT_CLASS constructor_args must be of type ?array, %s given\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    zend_zval_value_name(item),
                );
                return;
            }
            let mut _z1: *mut zval = &raw mut ctor_args;
            let mut _z2: *const zval = item;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
        } else {
            ctor_args.u1.type_info = IS_UNDEF as uint32_t;
        }
    } else {
        dbstmt_ce = (*dbh).def_stmt_ce;
        let mut _z1_0: *mut zval = &raw mut ctor_args;
        let mut _z2_0: *const zval = &raw mut (*dbh).def_stmt_ctor_args;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
    }
    if pdo_stmt_instantiate(dbh, return_value, dbstmt_ce, &raw mut ctor_args).is_null() {
        return;
    }
    stmt = php_pdo_stmt_fetch_object((*return_value).value.obj as *mut zend_object);
    (*stmt).query_string = zend_string_copy(statement as *mut zend_string) as *mut zend_string;
    (*stmt).default_fetch_type = (*dbh).default_fetch_type as pdo_fetch_type;
    (*stmt).dbh = dbh;
    zend_gc_addref(&raw mut (*dbh_obj).std.gc);
    (*stmt).database_object_handle = &raw mut (*dbh_obj).std;
    if (*(*dbh).methods)
        .preparer
        .expect("non-null function pointer")(dbh, statement, stmt, options)
    {
        if zval_get_type(&raw mut ctor_args) as ::core::ffi::c_int == IS_ARRAY {
            pdo_stmt_construct(
                stmt,
                return_value,
                dbstmt_ce,
                ctor_args.value.arr as *mut HashTable,
            );
        } else {
            pdo_stmt_construct(
                stmt,
                return_value,
                dbstmt_ce,
                ::core::ptr::null_mut::<HashTable>(),
            );
        }
        return;
    }
    if strcmp(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
        PDO_ERR_NONE.as_ptr(),
    ) != 0
    {
        pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
    }
    zval_ptr_dtor(return_value as *mut zval);
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
unsafe extern "C" fn pdo_is_in_transaction(mut dbh: *mut pdo_dbh_t) -> bool {
    if (*(*dbh).methods).in_transaction.is_some() {
        return (*(*dbh).methods)
            .in_transaction
            .expect("non-null function pointer")(dbh);
    }
    return (*dbh).in_txn();
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_beginTransaction(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dbh: *mut pdo_dbh_t =
        php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    if pdo_is_in_transaction(dbh) {
        zend_throw_exception_ex(
            php_pdo_get_exception(),
            0 as zend_long,
            b"There is already an active transaction\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*dbh).methods).begin.is_none() {
        zend_throw_exception_ex(
            php_pdo_get_exception(),
            0 as zend_long,
            b"This driver doesn't support transactions\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*dbh).methods).begin.expect("non-null function pointer")(dbh) {
        (*dbh).set_in_txn((true_0 != 0) as bool);
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    if strcmp(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
        PDO_ERR_NONE.as_ptr(),
    ) != 0
    {
        pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_commit(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dbh: *mut pdo_dbh_t =
        php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    if !pdo_is_in_transaction(dbh) {
        zend_throw_exception_ex(
            php_pdo_get_exception(),
            0 as zend_long,
            b"There is no active transaction\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*dbh).methods).commit.expect("non-null function pointer")(dbh) {
        (*dbh).set_in_txn((false_0 != 0) as bool);
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    if strcmp(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
        PDO_ERR_NONE.as_ptr(),
    ) != 0
    {
        pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_rollBack(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dbh: *mut pdo_dbh_t =
        php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    if !pdo_is_in_transaction(dbh) {
        zend_throw_exception_ex(
            php_pdo_get_exception(),
            0 as zend_long,
            b"There is no active transaction\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*dbh).methods)
        .rollback
        .expect("non-null function pointer")(dbh)
    {
        (*dbh).set_in_txn((false_0 != 0) as bool);
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    if strcmp(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
        PDO_ERR_NONE.as_ptr(),
    ) != 0
    {
        pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_inTransaction(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dbh: *mut pdo_dbh_t =
        php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = (if php_zend_type_core::value_is_nonzero(pdo_is_in_transaction(dbh) as ::core::ffi::c_int) {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn pdo_get_long_param(
    mut lval: *mut zend_long,
    mut value: *const zval,
) -> bool {
    match zval_get_type(value) as ::core::ffi::c_int {
        IS_LONG | IS_TRUE | IS_FALSE => {
            *lval = zval_get_long(value as *const zval);
            return true_0 != 0;
        }
        IS_STRING => {
            if IS_LONG
                == is_numeric_str_function(
                    (*value).value.str_0,
                    lval,
                    ::core::ptr::null_mut::<::core::ffi::c_double>(),
                ) as ::core::ffi::c_int
            {
                return true_0 != 0;
            }
        }
        _ => {}
    }
    zend_type_error(
        b"Attribute value must be of type int for selected attribute, %s given\0" as *const u8
            as *const ::core::ffi::c_char,
        zend_zval_value_name(value),
    );
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn pdo_get_bool_param(mut bval: *mut bool, mut value: *const zval) -> bool {
    match zval_get_type(value) as ::core::ffi::c_int {
        IS_TRUE => {
            *bval = true_0 != 0;
            return true_0 != 0;
        }
        IS_FALSE => {
            *bval = false_0 != 0;
            return true_0 != 0;
        }
        IS_LONG => {
            *bval = zend_is_true(value as *const zval);
            return true_0 != 0;
        }
        IS_STRING | _ => {
            zend_type_error(
                b"Attribute value must be of type bool for selected attribute, %s given\0"
                    as *const u8 as *const ::core::ffi::c_char,
                zend_zval_value_name(value),
            );
            return false_0 != 0;
        }
    };
}
unsafe extern "C" fn pdo_dbh_attribute_set(
    mut dbh: *mut pdo_dbh_t,
    mut attr: zend_long,
    mut value: *mut zval,
    mut value_arg_num: uint32_t,
) -> bool {
    let mut lval: zend_long = 0;
    let mut bval: bool = false;
    match attr {
        3 => {
            if !pdo_get_long_param(&raw mut lval, value) {
                return false_0 != 0;
            }
            match lval {
                0 | 1 | 2 => {
                    (*dbh).error_mode = lval as uint8_t;
                    return true_0 != 0;
                }
                _ => {
                    zend_argument_value_error(
                        value_arg_num,
                        b"Error mode must be one of the PDO::ERRMODE_* constants\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    return false_0 != 0;
                }
            }
        }
        8 => {
            if !pdo_get_long_param(&raw mut lval, value) {
                return false_0 != 0;
            }
            match lval {
                0 | 1 | 2 => {
                    (*dbh).desired_case = lval as uint8_t;
                    return true_0 != 0;
                }
                _ => {
                    zend_argument_value_error(
                        value_arg_num,
                        b"Case folding mode must be one of the PDO::CASE_* constants\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    return false_0 != 0;
                }
            }
        }
        11 => {
            if !pdo_get_long_param(&raw mut lval, value) {
                return false_0 != 0;
            }
            match lval {
                0 | 1 | 2 => {
                    (*dbh).oracle_nulls = lval as uint8_t;
                    return true_0 != 0;
                }
                _ => {
                    zend_argument_value_error(
                        value_arg_num,
                        b"PDO::ATTR_ORACLE_NULLS must be one of the PDO::NULL_* constants\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return false_0 != 0;
                }
            }
        }
        19 => {
            if zval_get_type(value) as ::core::ffi::c_int == IS_ARRAY {
                let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
                tmp = zend_hash_index_find((*value).value.arr, 0 as zend_ulong) as *mut zval;
                if php_zend_type_core::ptr_is_present(tmp.is_null()) && zval_get_type(tmp) as ::core::ffi::c_int == IS_LONG {
                    if (*tmp).value.lval == PDO_FETCH_INTO as ::core::ffi::c_int as zend_long
                        || (*tmp).value.lval == PDO_FETCH_CLASS as ::core::ffi::c_int as zend_long
                    {
                        zend_argument_value_error(
                            value_arg_num,
                            b"PDO::FETCH_INTO and PDO::FETCH_CLASS cannot be set as the default fetch mode\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        return false_0 != 0;
                    }
                }
                lval = zval_get_long(value);
            } else if !pdo_get_long_param(&raw mut lval, value) {
                return false_0 != 0;
            }
            if lval == PDO_FETCH_USE_DEFAULT as ::core::ffi::c_int as zend_long {
                zend_argument_value_error(
                    value_arg_num,
                    b"Fetch mode must be a bitmask of PDO::FETCH_* constants\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return false_0 != 0;
            }
            (*dbh).default_fetch_type = lval as uint16_t;
            return true_0 != 0;
        }
        17 => {
            if !pdo_get_bool_param(&raw mut bval, value) {
                return false_0 != 0;
            }
            (*dbh).set_stringify(bval as bool);
            if (*(*dbh).methods).set_attribute.is_some() {
                (*(*dbh).methods)
                    .set_attribute
                    .expect("non-null function pointer")(dbh, attr, value);
            }
            return true_0 != 0;
        }
        13 => {
            let mut pce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
            let mut item: *mut zval = ::core::ptr::null_mut::<zval>();
            if (*dbh).is_persistent() {
                pdo_raise_impl_error(
                    dbh,
                    ::core::ptr::null_mut::<pdo_stmt_t>(),
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    b"PDO::ATTR_STATEMENT_CLASS cannot be used with persistent PDO instances\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return false_0 != 0;
            }
            if zval_get_type(value) as ::core::ffi::c_int != IS_ARRAY {
                zend_argument_type_error(
                    value_arg_num,
                    b"PDO::ATTR_STATEMENT_CLASS value must be of type array, %s given\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    zend_zval_value_name(value),
                );
                return false_0 != 0;
            }
            item = zend_hash_index_find((*value).value.arr, 0 as zend_ulong) as *mut zval;
            if php_zend_type_core::ptr_is_absent(item.is_null()) {
                zend_argument_value_error(
                    value_arg_num,
                    b"PDO::ATTR_STATEMENT_CLASS value must be an array with the format array(classname, constructor_args)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return false_0 != 0;
            }
            if zval_get_type(item) as ::core::ffi::c_int != IS_STRING || {
                pce = zend_lookup_class((*item).value.str_0 as *mut zend_string);
                php_zend_type_core::ptr_is_absent(pce.is_null())
            } {
                zend_argument_type_error(
                    value_arg_num,
                    b"PDO::ATTR_STATEMENT_CLASS class must be a valid class\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return false_0 != 0;
            }
            if !instanceof_function(pce, pdo_dbstmt_ce) {
                zend_argument_type_error(
                    value_arg_num,
                    b"PDO::ATTR_STATEMENT_CLASS class must be derived from PDOStatement\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return false_0 != 0;
            }
            if php_zend_type_core::ptr_is_present((*pce).constructor.is_null())
                && (*(*pce).constructor).common.fn_flags
                    & (ZEND_ACC_PRIVATE | ZEND_ACC_PROTECTED) as uint32_t
                    == 0
            {
                zend_argument_type_error(
                    value_arg_num,
                    b"User-supplied statement class cannot have a public constructor\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return false_0 != 0;
            }
            item = zend_hash_index_find((*value).value.arr, 1 as zend_ulong) as *mut zval;
            if php_zend_type_core::ptr_is_present(item.is_null()) && zval_get_type(item) as ::core::ffi::c_int != IS_ARRAY {
                zend_argument_type_error(
                    value_arg_num,
                    b"PDO::ATTR_STATEMENT_CLASS constructor_args must be of type ?array, %s given\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    zend_zval_value_name(item),
                );
                return false_0 != 0;
            }
            (*dbh).def_stmt_ce = pce;
            if !(zval_get_type(&raw mut (*dbh).def_stmt_ctor_args) as ::core::ffi::c_int
                == IS_UNDEF)
            {
                zval_ptr_dtor(&raw mut (*dbh).def_stmt_ctor_args);
                (*dbh).def_stmt_ctor_args.u1.type_info = IS_UNDEF as uint32_t;
            }
            if php_zend_type_core::ptr_is_present(item.is_null()) {
                let mut _z1: *mut zval = &raw mut (*dbh).def_stmt_ctor_args;
                let mut _z2: *const zval = item;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc).gc);
                }
            }
            return true_0 != 0;
        }
        _ => {}
    }
    if !(*(*dbh).methods).set_attribute.is_none() {
        memcpy(
            &raw mut (*dbh).error_code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
        );
        if php_zend_type_core::ptr_is_present((*dbh).query_stmt.is_null()) {
            (*dbh).query_stmt = ::core::ptr::null_mut::<pdo_stmt_t>();
            zend_object_release((*dbh).query_stmt_obj);
            (*dbh).query_stmt_obj = ::core::ptr::null_mut::<zend_object>();
        }
        if (*(*dbh).methods)
            .set_attribute
            .expect("non-null function pointer")(dbh, attr, value)
        {
            return true_0 != 0;
        }
    }
    if (*(*dbh).methods).set_attribute.is_none() {
        pdo_raise_impl_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            b"IM001\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"driver does not support setting attributes\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    } else if strcmp(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
        PDO_ERR_NONE.as_ptr(),
    ) != 0
    {
        pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_setAttribute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dbh: *mut pdo_dbh_t =
        php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
    let mut attr: zend_long = 0;
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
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
    let mut current_block_69: u64;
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
                current_block_69 = 13910774313357589740;
            } else {
                current_block_69 = 26972500619410423;
            }
        } else {
            current_block_69 = 26972500619410423;
        }
        match current_block_69 {
            13910774313357589740 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut attr,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_69 = 13910774313357589740;
                        } else {
                            current_block_69 = 16738040538446813684;
                        }
                    } else {
                        current_block_69 = 16738040538446813684;
                    }
                    match current_block_69 {
                        13910774313357589740 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            zend_parse_arg_zval_deref(
                                _arg,
                                &raw mut value,
                                0 as ::core::ffi::c_int != 0,
                            );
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
    memcpy(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    if php_zend_type_core::ptr_is_present((*dbh).query_stmt.is_null()) {
        (*dbh).query_stmt = ::core::ptr::null_mut::<pdo_stmt_t>();
        zend_object_release((*dbh).query_stmt_obj);
        (*dbh).query_stmt_obj = ::core::ptr::null_mut::<zend_object>();
    }
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info =
        (if php_zend_type_core::value_is_nonzero(pdo_dbh_attribute_set(dbh, attr, value, 2 as uint32_t) as ::core::ffi::c_int) {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_getAttribute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dbh: *mut pdo_dbh_t =
        php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
    let mut attr: zend_long = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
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
                current_block_41 = 6717214610478484138;
            } else {
                current_block_41 = 13797916685926291137;
            }
        } else {
            current_block_41 = 13797916685926291137;
        }
        match current_block_41 {
            6717214610478484138 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut attr,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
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
    memcpy(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    if php_zend_type_core::ptr_is_present((*dbh).query_stmt.is_null()) {
        (*dbh).query_stmt = ::core::ptr::null_mut::<pdo_stmt_t>();
        zend_object_release((*dbh).query_stmt_obj);
        (*dbh).query_stmt_obj = ::core::ptr::null_mut::<zend_object>();
    }
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    match attr {
        12 => {
            (*return_value).u1.type_info = (if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
        8 => {
            let mut __z_0: *mut zval = return_value;
            (*__z_0).value.lval = (*dbh).desired_case as zend_long;
            (*__z_0).u1.type_info = IS_LONG as uint32_t;
            return;
        }
        11 => {
            let mut __z_1: *mut zval = return_value;
            (*__z_1).value.lval = (*dbh).oracle_nulls as zend_long;
            (*__z_1).u1.type_info = IS_LONG as uint32_t;
            return;
        }
        3 => {
            let mut __z_2: *mut zval = return_value;
            (*__z_2).value.lval = (*dbh).error_mode as zend_long;
            (*__z_2).u1.type_info = IS_LONG as uint32_t;
            return;
        }
        16 => {
            let mut __z_3: *mut zval = return_value;
            let mut __s: *mut zend_string = zend_string_init(
                (*(*dbh).driver).driver_name as *mut ::core::ffi::c_char,
                (*(*dbh).driver).driver_name_len,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_3).value.str_0 = __s as *mut zend_string;
            (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
            return;
        }
        13 => {
            let mut __arr_0: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_4: *mut zval = return_value;
            (*__z_4).value.arr = __arr_0 as *mut zend_array;
            (*__z_4).u1.type_info = IS_ARRAY_EX as uint32_t;
            add_next_index_str(
                return_value,
                zend_string_copy((*(*dbh).def_stmt_ce).name as *mut zend_string)
                    as *mut zend_string,
            );
            if !(zval_get_type(&raw mut (*dbh).def_stmt_ctor_args) as ::core::ffi::c_int
                == IS_UNDEF)
            {
                let mut _pz: *mut zval = &raw mut (*dbh).def_stmt_ctor_args;
                if php_zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                    zval_addref_p(_pz as *mut zval);
                }
                add_next_index_zval(return_value, &raw mut (*dbh).def_stmt_ctor_args);
            }
            return;
        }
        19 => {
            let mut __z_5: *mut zval = return_value;
            (*__z_5).value.lval = (*dbh).default_fetch_type as zend_long;
            (*__z_5).u1.type_info = IS_LONG as uint32_t;
            return;
        }
        17 => {
            (*return_value).u1.type_info = (if php_zend_type_core::value_is_nonzero((*dbh).stringify() as ::core::ffi::c_int) {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
        _ => {}
    }
    if (*(*dbh).methods).get_attribute.is_none() {
        pdo_raise_impl_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            b"IM001\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"driver does not support getting attributes\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    match (*(*dbh).methods)
        .get_attribute
        .expect("non-null function pointer")(dbh, attr, return_value)
    {
        -1 => {
            if strcmp(
                &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
                PDO_ERR_NONE.as_ptr(),
            ) != 0
            {
                pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
            }
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        0 => {
            pdo_raise_impl_error(
                dbh,
                ::core::ptr::null_mut::<pdo_stmt_t>(),
                b"IM001\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                b"driver does not support that attribute\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        _ => return,
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_exec(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dbh: *mut pdo_dbh_t =
        php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
    let mut statement: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ret: zend_long = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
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
                current_block_41 = 12381812505308290051;
            } else {
                current_block_41 = 26972500619410423;
            }
        } else {
            current_block_41 = 26972500619410423;
        }
        match current_block_41 {
            12381812505308290051 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut statement, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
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
    if php_zend_type_core::value_is_zero((*statement).len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    memcpy(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    if php_zend_type_core::ptr_is_present((*dbh).query_stmt.is_null()) {
        (*dbh).query_stmt = ::core::ptr::null_mut::<pdo_stmt_t>();
        zend_object_release((*dbh).query_stmt_obj);
        (*dbh).query_stmt_obj = ::core::ptr::null_mut::<zend_object>();
    }
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    ret = (*(*dbh).methods).doer.expect("non-null function pointer")(dbh, statement);
    if ret == -(1 as ::core::ffi::c_int) as zend_long {
        if strcmp(
            &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0
        {
            pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        let mut __z_0: *mut zval = return_value;
        (*__z_0).value.lval = ret;
        (*__z_0).u1.type_info = IS_LONG as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_lastInsertId(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dbh: *mut pdo_dbh_t =
        php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut last_id: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_42: u64;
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
        _optional = 1 as ::core::ffi::c_int != 0;
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_42 = 1345366029464561491;
            } else {
                current_block_42 = 224731115979188411;
            }
        } else {
            current_block_42 = 224731115979188411;
        }
        match current_block_42 {
            1345366029464561491 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut name, 1 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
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
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    memcpy(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    if php_zend_type_core::ptr_is_present((*dbh).query_stmt.is_null()) {
        (*dbh).query_stmt = ::core::ptr::null_mut::<pdo_stmt_t>();
        zend_object_release((*dbh).query_stmt_obj);
        (*dbh).query_stmt_obj = ::core::ptr::null_mut::<zend_object>();
    }
    if (*(*dbh).methods).last_id.is_none() {
        pdo_raise_impl_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            b"IM001\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"driver does not support lastInsertId()\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    last_id = (*(*dbh).methods)
        .last_id
        .expect("non-null function pointer")(dbh, name);
    if php_zend_type_core::ptr_is_absent(last_id.is_null()) {
        if strcmp(
            &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0
        {
            pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = last_id;
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_errorCode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dbh: *mut pdo_dbh_t =
        php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present((*dbh).query_stmt.is_null()) {
        let mut _s: *const ::core::ffi::c_char =
            &raw mut (*(*dbh).query_stmt).error_code as *mut ::core::ffi::c_char;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string =
            zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    }
    if (*dbh).error_code[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '\0' as i32 {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    let mut _s_0: *const ::core::ffi::c_char =
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char;
    let mut __z_0: *mut zval = return_value;
    let mut __s_0: *mut zend_string =
        zend_string_init(_s_0, strlen(_s_0), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_errorInfo(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut current_block: u64;
    let mut error_count: ::core::ffi::c_int = 0;
    let mut error_count_diff: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut error_expected_count: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
    let mut dbh: *mut pdo_dbh_t =
        php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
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
    if php_zend_type_core::ptr_is_present((*dbh).query_stmt.is_null()) {
        add_next_index_string(
            return_value,
            &raw mut (*(*dbh).query_stmt).error_code as *mut ::core::ffi::c_char,
        );
        if strncmp(
            &raw mut (*(*dbh).query_stmt).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
            ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
        ) == 0
        {
            current_block = 17945684029416060470;
        } else {
            current_block = 1109700713171191020;
        }
    } else {
        add_next_index_string(
            return_value,
            &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
        );
        if strncmp(
            &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
            ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
        ) == 0
        {
            current_block = 17945684029416060470;
        } else {
            current_block = 1109700713171191020;
        }
    }
    match current_block {
        1109700713171191020 => {
            if (*(*dbh).methods).fetch_err.is_some() {
                (*(*dbh).methods)
                    .fetch_err
                    .expect("non-null function pointer")(
                    dbh, (*dbh).query_stmt, return_value
                );
            }
        }
        _ => {}
    }
    error_count = zend_hash_num_elements((*return_value).value.arr) as ::core::ffi::c_int;
    if error_expected_count > error_count {
        let mut current_index: ::core::ffi::c_int = 0;
        error_count_diff = error_expected_count - error_count;
        current_index = 0 as ::core::ffi::c_int;
        while current_index < error_count_diff {
            add_next_index_null(return_value);
            current_index += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_query(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stmt: *mut pdo_stmt_t = ::core::ptr::null_mut::<pdo_stmt_t>();
    let mut statement: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut fetch_mode: zend_long = 0;
    let mut fetch_mode_is_null: bool = 1 as ::core::ffi::c_int != 0;
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut num_args: uint32_t = 0 as uint32_t;
    let mut dbh_obj: *mut pdo_dbh_object_t =
        php_pdo_dbh_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    let mut dbh: *mut pdo_dbh_t = (*dbh_obj).inner;
    if FAILURE as ::core::ffi::c_int
        == zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"S|l!*\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut statement,
            &raw mut fetch_mode,
            &raw mut fetch_mode_is_null,
            &raw mut args,
            &raw mut num_args,
        ) as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero((*statement).len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    memcpy(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    if php_zend_type_core::ptr_is_present((*dbh).query_stmt.is_null()) {
        (*dbh).query_stmt = ::core::ptr::null_mut::<pdo_stmt_t>();
        zend_object_release((*dbh).query_stmt_obj);
        (*dbh).query_stmt_obj = ::core::ptr::null_mut::<zend_object>();
    }
    if pdo_stmt_instantiate(
        dbh,
        return_value,
        (*dbh).def_stmt_ce,
        &raw mut (*dbh).def_stmt_ctor_args,
    )
    .is_null()
    {
        return;
    }
    stmt = php_pdo_stmt_fetch_object((*return_value).value.obj as *mut zend_object);
    (*stmt).query_string = zend_string_copy(statement as *mut zend_string) as *mut zend_string;
    (*stmt).active_query_string =
        zend_string_copy((*stmt).query_string as *mut zend_string) as *mut zend_string;
    (*stmt).default_fetch_type = (*dbh).default_fetch_type as pdo_fetch_type;
    (*stmt).dbh = dbh;
    zend_gc_addref(&raw mut (*dbh_obj).std.gc);
    (*stmt).database_object_handle = &raw mut (*dbh_obj).std;
    if (*(*dbh).methods)
        .preparer
        .expect("non-null function pointer")(
        dbh, statement, stmt, ::core::ptr::null_mut::<zval>()
    ) {
        memcpy(
            &raw mut (*stmt).error_code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
        );
        if php_zend_type_core::value_is_nonzero(fetch_mode_is_null as ::core::ffi::c_int)
            || pdo_stmt_setup_fetch_mode(stmt, fetch_mode, 2 as uint32_t, args, num_args)
                as ::core::ffi::c_int
                != 0
        {
            memcpy(
                &raw mut (*stmt).error_code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
                ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
            );
            if (*(*stmt).methods)
                .executer
                .expect("non-null function pointer")(stmt)
                != 0
            {
                let mut ret: bool = true_0 != 0;
                if (*stmt).executed() == 0 {
                    if (*(*stmt).dbh).alloc_own_columns() {
                        ret = pdo_stmt_describe_columns(stmt);
                    }
                    (*stmt).set_executed(1 as uint16_t as uint16_t);
                }
                if ret {
                    if zval_get_type(&raw mut (*dbh).def_stmt_ctor_args) as ::core::ffi::c_int
                        == IS_ARRAY
                    {
                        pdo_stmt_construct(
                            stmt,
                            return_value,
                            (*dbh).def_stmt_ce,
                            (*dbh).def_stmt_ctor_args.value.arr as *mut HashTable,
                        );
                    } else {
                        pdo_stmt_construct(
                            stmt,
                            return_value,
                            (*dbh).def_stmt_ce,
                            ::core::ptr::null_mut::<HashTable>(),
                        );
                    }
                    return;
                }
            }
        }
        (*dbh).query_stmt = stmt;
        (*dbh).query_stmt_obj = (*return_value).value.obj as *mut zend_object;
        zend_gc_delref(&raw mut (*(*stmt).database_object_handle).gc);
        (*stmt).database_object_handle = ::core::ptr::null_mut::<zend_object>();
        if strcmp(
            &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0 as ::core::ffi::c_int
        {
            pdo_handle_error((*stmt).dbh, stmt);
        }
    } else {
        if strcmp(
            &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0
        {
            pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
        }
        zval_ptr_dtor(return_value as *mut zval);
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_quote(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dbh: *mut pdo_dbh_t =
        php_pdo_dbh_fetch_inner((*execute_data).This.value.obj as *mut zend_object);
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut quoted: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut paramtype: zend_long = PDO_PARAM_STR as ::core::ffi::c_int as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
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
    let mut current_block_71: u64;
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
                current_block_71 = 2168227384378665163;
            } else {
                current_block_71 = 26972500619410423;
            }
        } else {
            current_block_71 = 26972500619410423;
        }
        match current_block_71 {
            2168227384378665163 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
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
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_71 = 2168227384378665163;
                        } else {
                            current_block_71 = 13619784596304402172;
                        }
                    } else {
                        current_block_71 = 13619784596304402172;
                    }
                    match current_block_71 {
                        2168227384378665163 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut paramtype,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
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
    if php_zend_type_core::ptr_is_absent((*dbh).driver.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    memcpy(
        &raw mut (*dbh).error_code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    if php_zend_type_core::ptr_is_present((*dbh).query_stmt.is_null()) {
        (*dbh).query_stmt = ::core::ptr::null_mut::<pdo_stmt_t>();
        zend_object_release((*dbh).query_stmt_obj);
        (*dbh).query_stmt_obj = ::core::ptr::null_mut::<zend_object>();
    }
    if (*(*dbh).methods).quoter.is_none() {
        pdo_raise_impl_error(
            dbh,
            ::core::ptr::null_mut::<pdo_stmt_t>(),
            b"IM001\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"driver does not support quoting\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    quoted = (*(*dbh).methods).quoter.expect("non-null function pointer")(
        dbh,
        str,
        paramtype as pdo_param_type,
    );
    if php_zend_type_core::ptr_is_absent(quoted.is_null()) {
        if strcmp(
            &raw mut (*dbh).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0
        {
            pdo_handle_error(dbh, ::core::ptr::null_mut::<pdo_stmt_t>());
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_1: *mut zval = return_value;
    let mut __s: *mut zend_string = quoted;
    (*__z_1).value.str_0 = __s as *mut zend_string;
    (*__z_1).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDO_getAvailableDrivers(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pdriver: *mut pdo_driver_t = ::core::ptr::null_mut::<pdo_driver_t>();
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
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
    let mut __ht: *const HashTable = &raw mut pdo_driver_hash;
    let mut _p: *mut Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end: *const Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset((*__ht).nNumUsed as isize);
    while _p != _end as *mut Bucket {
        let mut _z: *mut zval = &raw mut (*_p).val;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            pdriver = (*_z).value.ptr as *mut pdo_driver_t;
            add_next_index_stringl(
                return_value,
                (*pdriver).driver_name as *mut ::core::ffi::c_char,
                (*pdriver).driver_name_len,
            );
        }
        _p = _p.offset(1);
    }
}
unsafe extern "C" fn cls_method_dtor(mut el: *mut zval) {
    let mut func: *mut zend_function = (*el).value.ptr as *mut zend_function;
    if php_zend_type_core::ptr_is_present((*func).common.function_name.is_null()) {
        zend_string_release_ex(
            (*func).common.function_name as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
    if php_zend_type_core::ptr_is_present((*func).common.run_time_cache__ptr.is_null()) {
        _efree((*func).common.run_time_cache__ptr as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*func).common.attributes.is_null()) {
        zend_hash_release((*func).common.attributes as *mut zend_array);
    }
    _efree(func as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn cls_method_pdtor(mut el: *mut zval) {
    let mut func: *mut zend_function = (*el).value.ptr as *mut zend_function;
    if php_zend_type_core::ptr_is_present((*func).common.function_name.is_null()) {
        zend_string_release_ex(
            (*func).common.function_name as *mut zend_string,
            1 as ::core::ffi::c_int != 0,
        );
    }
    if php_zend_type_core::ptr_is_present((*func).common.run_time_cache__ptr.is_null()) {
        if 1 as ::core::ffi::c_int != 0 {
            free((*func).common.run_time_cache__ptr as *mut ::core::ffi::c_void);
        } else {
            _efree((*func).common.run_time_cache__ptr as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::ptr_is_present((*func).common.attributes.is_null()) {
        zend_hash_release((*func).common.attributes as *mut zend_array);
    }
    if 1 as ::core::ffi::c_int != 0 {
        free(func as *mut ::core::ffi::c_void);
    } else {
        _efree(func as *mut ::core::ffi::c_void);
    };
}
static mut driver_specific_method_deprecations: [driver_specific_method_deprecation; 13] = [
    driver_specific_method_deprecation {
        old_name: b"pgsqlCopyFromArray\0" as *const u8 as *const ::core::ffi::c_char,
        new_name: b"Pdo\\Pgsql::copyFromArray\0" as *const u8 as *const ::core::ffi::c_char,
    },
    driver_specific_method_deprecation {
        old_name: b"pgsqlCopyFromFile\0" as *const u8 as *const ::core::ffi::c_char,
        new_name: b"Pdo\\Pgsql::copyFromFile\0" as *const u8 as *const ::core::ffi::c_char,
    },
    driver_specific_method_deprecation {
        old_name: b"pgsqlCopyToArray\0" as *const u8 as *const ::core::ffi::c_char,
        new_name: b"Pdo\\Pgsql::copyToArray\0" as *const u8 as *const ::core::ffi::c_char,
    },
    driver_specific_method_deprecation {
        old_name: b"pgsqlCopyToFile\0" as *const u8 as *const ::core::ffi::c_char,
        new_name: b"Pdo\\Pgsql::copyToFile\0" as *const u8 as *const ::core::ffi::c_char,
    },
    driver_specific_method_deprecation {
        old_name: b"pgsqlGetNotify\0" as *const u8 as *const ::core::ffi::c_char,
        new_name: b"Pdo\\Pgsql::getNotify\0" as *const u8 as *const ::core::ffi::c_char,
    },
    driver_specific_method_deprecation {
        old_name: b"pgsqlGetPid\0" as *const u8 as *const ::core::ffi::c_char,
        new_name: b"Pdo\\Pgsql::getPid\0" as *const u8 as *const ::core::ffi::c_char,
    },
    driver_specific_method_deprecation {
        old_name: b"pgsqlLOBCreate\0" as *const u8 as *const ::core::ffi::c_char,
        new_name: b"Pdo\\Pgsql::lobCreate\0" as *const u8 as *const ::core::ffi::c_char,
    },
    driver_specific_method_deprecation {
        old_name: b"pgsqlLOBOpen\0" as *const u8 as *const ::core::ffi::c_char,
        new_name: b"Pdo\\Pgsql::lobOpen\0" as *const u8 as *const ::core::ffi::c_char,
    },
    driver_specific_method_deprecation {
        old_name: b"pgsqlLOBUnlink\0" as *const u8 as *const ::core::ffi::c_char,
        new_name: b"Pdo\\Pgsql::lobUnlink\0" as *const u8 as *const ::core::ffi::c_char,
    },
    driver_specific_method_deprecation {
        old_name: b"sqliteCreateAggregate\0" as *const u8 as *const ::core::ffi::c_char,
        new_name: b"Pdo\\Sqlite::createAggregate\0" as *const u8 as *const ::core::ffi::c_char,
    },
    driver_specific_method_deprecation {
        old_name: b"sqliteCreateCollation\0" as *const u8 as *const ::core::ffi::c_char,
        new_name: b"Pdo\\Sqlite::createCollation\0" as *const u8 as *const ::core::ffi::c_char,
    },
    driver_specific_method_deprecation {
        old_name: b"sqliteCreateFunction\0" as *const u8 as *const ::core::ffi::c_char,
        new_name: b"Pdo\\Sqlite::createFunction\0" as *const u8 as *const ::core::ffi::c_char,
    },
    driver_specific_method_deprecation {
        old_name: ::core::ptr::null::<::core::ffi::c_char>(),
        new_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
];
#[no_mangle]
pub unsafe extern "C" fn pdo_hash_methods(
    mut dbh_obj: *mut pdo_dbh_object_t,
    mut kind: ::core::ffi::c_int,
) -> bool {
    let mut funcs: *const zend_function_entry = ::core::ptr::null::<zend_function_entry>();
    let mut func: zend_internal_function = _zend_internal_function {
        type_0: 0,
        arg_flags: [0; 3],
        fn_flags: 0,
        function_name: ::core::ptr::null_mut::<zend_string>(),
        scope: ::core::ptr::null_mut::<zend_class_entry>(),
        prototype: ::core::ptr::null_mut::<zend_function>(),
        num_args: 0,
        required_num_args: 0,
        arg_info: ::core::ptr::null_mut::<zend_internal_arg_info>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        run_time_cache__ptr: ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        T: 0,
        prop_info: ::core::ptr::null::<zend_property_info>(),
        handler: None,
        module: ::core::ptr::null_mut::<_zend_module_entry>(),
        frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
        reserved: [::core::ptr::null_mut::<::core::ffi::c_void>(); 6],
    };
    let mut namelen: size_t = 0;
    let mut lc_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut dbh: *mut pdo_dbh_t = (*dbh_obj).inner;
    if php_zend_type_core::ptr_is_absent(dbh.is_null()) || php_zend_type_core::ptr_is_absent((*dbh).methods.is_null()) || (*(*dbh).methods).get_driver_methods.is_none() {
        return false_0 != 0;
    }
    funcs = (*(*dbh).methods)
        .get_driver_methods
        .expect("non-null function pointer")(dbh, kind);
    if php_zend_type_core::ptr_is_absent(funcs.is_null()) {
        return false_0 != 0;
    }
    (*dbh).cls_methods[kind as usize] = (if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
        __zend_malloc(::core::mem::size_of::<HashTable>() as size_t)
    } else if 0 != 0 {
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
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
    }) as *mut HashTable;
    _zend_hash_init(
        (*dbh).cls_methods[kind as usize],
        8 as uint32_t,
        if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
            Some(cls_method_pdtor as unsafe extern "C" fn(*mut zval) -> ())
        } else {
            Some(cls_method_dtor as unsafe extern "C" fn(*mut zval) -> ())
        },
        (*dbh).is_persistent(),
    );
    memset(
        &raw mut func as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_internal_function>() as size_t,
    );
    let mut rt_cache_size: size_t = zend_internal_run_time_cache_reserved_size();
    while php_zend_type_core::ptr_is_present((*funcs).fname.is_null()) {
        func.type_0 = ZEND_INTERNAL_FUNCTION as uint8_t;
        func.handler = (*funcs).handler;
        func.function_name = zend_string_init(
            (*funcs).fname,
            strlen((*funcs).fname),
            (*dbh).is_persistent(),
        ) as *mut zend_string;
        func.scope = pdo_dbh_ce;
        func.prototype = ::core::ptr::null_mut::<zend_function>();
        func.run_time_cache__ptr = (if php_zend_type_core::value_is_nonzero(rt_cache_size) {
            if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
                __zend_calloc(rt_cache_size, 1 as size_t)
            } else {
                _ecalloc(rt_cache_size, 1 as size_t)
            }
        } else {
            NULL_0
        }) as *mut *mut ::core::ffi::c_void;
        func.T = (zend_observer_fcall_op_array_extension != -(1 as ::core::ffi::c_int))
            as ::core::ffi::c_int as uint32_t;
        if php_zend_type_core::value_is_nonzero((*funcs).flags) {
            func.fn_flags = (*funcs).flags | ZEND_ACC_NEVER_CACHE as uint32_t;
        } else {
            func.fn_flags = (ZEND_ACC_PUBLIC | ZEND_ACC_NEVER_CACHE) as uint32_t;
        }
        func.fn_flags |= ZEND_ACC_DEPRECATED as uint32_t;
        func.doc_comment = ::core::ptr::null_mut::<zend_string>();
        if php_zend_type_core::ptr_is_present((*funcs).arg_info.is_null()) {
            let mut info: *mut zend_internal_function_info =
                (*funcs).arg_info as *mut zend_internal_function_info;
            func.arg_info = ((*funcs).arg_info as *mut zend_internal_arg_info)
                .offset(1 as ::core::ffi::c_int as isize);
            func.num_args = (*funcs).num_args;
            if (*info).required_num_args == -(1 as ::core::ffi::c_int) as uint32_t as uintptr_t {
                func.required_num_args = (*funcs).num_args;
            } else {
                func.required_num_args = (*info).required_num_args as uint32_t;
            }
            if (*info).type_0.type_mask >> _ZEND_SEND_MODE_SHIFT & 3 as uint32_t != 0 {
                func.fn_flags |= ZEND_ACC_RETURN_REFERENCE as uint32_t;
            }
            if (*(*funcs).arg_info.offset((*funcs).num_args as isize))
                .type_0
                .type_mask
                & _ZEND_IS_VARIADIC_BIT as uint32_t
                != 0 as uint32_t
            {
                func.fn_flags |= ZEND_ACC_VARIADIC as uint32_t;
                func.num_args = func.num_args.wrapping_sub(1);
            }
        } else {
            func.arg_info = ::core::ptr::null_mut::<zend_internal_arg_info>();
            func.num_args = 0 as uint32_t;
            func.required_num_args = 0 as uint32_t;
        }
        zend_set_function_arg_flags(&raw mut func as *mut zend_function);
        namelen = strlen((*funcs).fname);
        lc_name = (if 0 != 0 {
            if namelen.wrapping_add(1 as size_t) <= 8 as size_t {
                _emalloc_8()
            } else if namelen.wrapping_add(1 as size_t) <= 16 as size_t {
                _emalloc_16()
            } else if namelen.wrapping_add(1 as size_t) <= 24 as size_t {
                _emalloc_24()
            } else if namelen.wrapping_add(1 as size_t) <= 32 as size_t {
                _emalloc_32()
            } else if namelen.wrapping_add(1 as size_t) <= 40 as size_t {
                _emalloc_40()
            } else if namelen.wrapping_add(1 as size_t) <= 48 as size_t {
                _emalloc_48()
            } else if namelen.wrapping_add(1 as size_t) <= 56 as size_t {
                _emalloc_56()
            } else if namelen.wrapping_add(1 as size_t) <= 64 as size_t {
                _emalloc_64()
            } else if namelen.wrapping_add(1 as size_t) <= 80 as size_t {
                _emalloc_80()
            } else if namelen.wrapping_add(1 as size_t) <= 96 as size_t {
                _emalloc_96()
            } else if namelen.wrapping_add(1 as size_t) <= 112 as size_t {
                _emalloc_112()
            } else if namelen.wrapping_add(1 as size_t) <= 128 as size_t {
                _emalloc_128()
            } else if namelen.wrapping_add(1 as size_t) <= 160 as size_t {
                _emalloc_160()
            } else if namelen.wrapping_add(1 as size_t) <= 192 as size_t {
                _emalloc_192()
            } else if namelen.wrapping_add(1 as size_t) <= 224 as size_t {
                _emalloc_224()
            } else if namelen.wrapping_add(1 as size_t) <= 256 as size_t {
                _emalloc_256()
            } else if namelen.wrapping_add(1 as size_t) <= 320 as size_t {
                _emalloc_320()
            } else if namelen.wrapping_add(1 as size_t) <= 384 as size_t {
                _emalloc_384()
            } else if namelen.wrapping_add(1 as size_t) <= 448 as size_t {
                _emalloc_448()
            } else if namelen.wrapping_add(1 as size_t) <= 512 as size_t {
                _emalloc_512()
            } else if namelen.wrapping_add(1 as size_t) <= 640 as size_t {
                _emalloc_640()
            } else if namelen.wrapping_add(1 as size_t) <= 768 as size_t {
                _emalloc_768()
            } else if namelen.wrapping_add(1 as size_t) <= 896 as size_t {
                _emalloc_896()
            } else if namelen.wrapping_add(1 as size_t) <= 1024 as size_t {
                _emalloc_1024()
            } else if namelen.wrapping_add(1 as size_t) <= 1280 as size_t {
                _emalloc_1280()
            } else if namelen.wrapping_add(1 as size_t) <= 1536 as size_t {
                _emalloc_1536()
            } else if namelen.wrapping_add(1 as size_t) <= 1792 as size_t {
                _emalloc_1792()
            } else if namelen.wrapping_add(1 as size_t) <= 2048 as size_t {
                _emalloc_2048()
            } else if namelen.wrapping_add(1 as size_t) <= 2560 as size_t {
                _emalloc_2560()
            } else if namelen.wrapping_add(1 as size_t) <= 3072 as size_t {
                _emalloc_3072()
            } else if namelen.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(namelen.wrapping_add(1 as size_t))
            } else {
                _emalloc_huge(namelen.wrapping_add(1 as size_t))
            }
        } else {
            _emalloc(namelen.wrapping_add(1 as size_t))
        }) as *mut ::core::ffi::c_char;
        zend_str_tolower_copy(lc_name, (*funcs).fname, namelen);
        let mut func_p: *mut zend_function = zend_hash_str_add_mem(
            (*dbh).cls_methods[kind as usize],
            lc_name,
            namelen,
            &raw mut func as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<zend_internal_function>() as size_t,
        ) as *mut zend_function;
        _efree(lc_name as *mut ::core::ffi::c_void);
        let mut new_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut d: *const driver_specific_method_deprecation =
            &raw const driver_specific_method_deprecations
                as *const driver_specific_method_deprecation;
        while php_zend_type_core::ptr_is_present((*d).old_name.is_null()) {
            if strcmp((*d).old_name, (*funcs).fname) == 0 as ::core::ffi::c_int {
                new_name = (*d).new_name;
                break;
            } else {
                d = d.offset(1);
            }
        }
        if php_zend_type_core::ptr_is_present(new_name.is_null()) {
            let mut flags: uint32_t = (if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
                ZEND_ATTRIBUTE_PERSISTENT
            } else {
                0 as ::core::ffi::c_int
            }) as uint32_t;
            let mut attr: *mut zend_attribute = zend_add_attribute(
                &raw mut (*func_p).common.attributes,
                *zend_known_strings
                    .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
                    as *mut zend_string,
                2 as uint32_t,
                flags,
                0 as uint32_t,
                0 as uint32_t,
            );
            let ref mut fresh0 = (*(&raw mut (*attr).args as *mut zend_attribute_arg)
                .offset(0 as ::core::ffi::c_int as isize))
            .name;
            *fresh0 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
                as *mut zend_string;
            let mut __z: *mut zval = &raw mut (*(&raw mut (*attr).args as *mut zend_attribute_arg)
                .offset(0 as ::core::ffi::c_int as isize))
            .value;
            let mut __s: *mut zend_string = *zend_known_strings
                .offset(ZEND_STR_8_DOT_5 as ::core::ffi::c_int as isize)
                as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info =
                (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
            let mut message: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut len: size_t = zend_spprintf(
                &raw mut message,
                0 as size_t,
                b"use %s() instead\0" as *const u8 as *const ::core::ffi::c_char,
                new_name,
            );
            let mut message_str: *mut zend_string =
                zend_string_init(message, len, (*dbh).is_persistent()) as *mut zend_string;
            _efree(message as *mut ::core::ffi::c_void);
            let ref mut fresh1 = (*(&raw mut (*attr).args as *mut zend_attribute_arg)
                .offset(1 as ::core::ffi::c_int as isize))
            .name;
            *fresh1 = *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
                as *mut zend_string;
            let mut __z_0: *mut zval = &raw mut (*(&raw mut (*attr).args
                as *mut zend_attribute_arg)
                .offset(1 as ::core::ffi::c_int as isize))
            .value;
            let mut __s_0: *mut zend_string = message_str;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            (*__z_0).u1.type_info =
                (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
        }
        funcs = funcs.offset(1);
    }
    return true_0 != 0;
}
unsafe extern "C" fn dbh_method_get(
    mut object: *mut *mut zend_object,
    mut method_name: *mut zend_string,
    mut key: *const zval,
) -> *mut zend_function {
    let mut current_block: u64;
    let mut fbc: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut dbh_obj: *mut pdo_dbh_object_t = php_pdo_dbh_fetch_object(*object);
    let mut lc_method_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    fbc = zend_std_get_method(object, method_name, key as *const zval) as *mut zend_function;
    if php_zend_type_core::ptr_is_absent(fbc.is_null()) {
        if (*(*dbh_obj).inner).cls_methods
            [PDO_DBH_DRIVER_METHOD_KIND_DBH as ::core::ffi::c_int as usize]
            .is_null()
        {
            if !pdo_hash_methods(
                dbh_obj,
                PDO_DBH_DRIVER_METHOD_KIND_DBH as ::core::ffi::c_int,
            ) || (*(*dbh_obj).inner).cls_methods
                [PDO_DBH_DRIVER_METHOD_KIND_DBH as ::core::ffi::c_int as usize]
                .is_null()
            {
                current_block = 13692147827346460324;
            } else {
                current_block = 715039052867723359;
            }
        } else {
            current_block = 715039052867723359;
        }
        match current_block {
            13692147827346460324 => {}
            _ => {
                lc_method_name = zend_string_tolower(method_name);
                fbc = zend_hash_find_ptr(
                    (*(*dbh_obj).inner).cls_methods
                        [PDO_DBH_DRIVER_METHOD_KIND_DBH as ::core::ffi::c_int as usize],
                    lc_method_name as *mut zend_string,
                ) as *mut zend_function;
                zend_string_release_ex(
                    lc_method_name as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
            }
        }
    }
    return fbc;
}
unsafe extern "C" fn dbh_get_gc(
    mut object: *mut zend_object,
    mut gc_data: *mut *mut zval,
    mut gc_count: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    let mut dbh: *mut pdo_dbh_t = php_pdo_dbh_fetch_inner(object);
    let mut gc_buffer: *mut zend_get_gc_buffer = zend_get_gc_buffer_create();
    zend_get_gc_buffer_add_zval(gc_buffer, &raw mut (*dbh).def_stmt_ctor_args);
    if php_zend_type_core::ptr_is_present((*dbh).methods.is_null()) && (*(*dbh).methods).get_gc.is_some() {
        (*(*dbh).methods).get_gc.expect("non-null function pointer")(dbh, gc_buffer);
    }
    zend_get_gc_buffer_use(gc_buffer, gc_data as *mut *mut zval, gc_count);
    return zend_std_get_properties(object);
}
static mut pdo_dbh_object_handlers: zend_object_handlers = _zend_object_handlers {
    offset: 0,
    free_obj: None,
    dtor_obj: None,
    clone_obj: None,
    clone_obj_with: None,
    read_property: None,
    write_property: None,
    read_dimension: None,
    write_dimension: None,
    get_property_ptr_ptr: None,
    has_property: None,
    unset_property: None,
    has_dimension: None,
    unset_dimension: None,
    get_properties: None,
    get_method: None,
    get_constructor: None,
    get_class_name: None,
    cast_object: None,
    count_elements: None,
    get_debug_info: None,
    get_closure: None,
    get_gc: None,
    do_operation: None,
    compare: None,
    get_properties_for: None,
};
#[no_mangle]
pub unsafe extern "C" fn pdo_dbh_init(mut module_number: ::core::ffi::c_int) {
    pdo_dbh_ce = register_class_PDO();
    (*pdo_dbh_ce).c2rust_unnamed_0.create_object =
        Some(pdo_dbh_new as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object)
            as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*pdo_dbh_ce).default_object_handlers = &raw mut pdo_dbh_object_handlers;
    memcpy(
        &raw mut pdo_dbh_object_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    pdo_dbh_object_handlers.offset = 8 as ::core::ffi::c_ulong as ::core::ffi::c_int;
    pdo_dbh_object_handlers.free_obj =
        Some(pdo_dbh_free_storage as unsafe extern "C" fn(*mut zend_object) -> ())
            as zend_object_free_obj_t;
    pdo_dbh_object_handlers.clone_obj = None;
    pdo_dbh_object_handlers.get_method = Some(
        dbh_method_get
            as unsafe extern "C" fn(
                *mut *mut zend_object,
                *mut zend_string,
                *const zval,
            ) -> *mut zend_function,
    ) as zend_object_get_method_t;
    pdo_dbh_object_handlers.compare = Some(
        zend_objects_not_comparable
            as unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
    ) as zend_object_compare_t;
    pdo_dbh_object_handlers.get_gc = Some(
        dbh_get_gc
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut *mut zval,
                *mut ::core::ffi::c_int,
            ) -> *mut HashTable,
    ) as zend_object_get_gc_t;
}
unsafe extern "C" fn dbh_free(mut dbh: *mut pdo_dbh_t, mut free_persistent: bool) {
    let mut i: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_present((*dbh).query_stmt.is_null()) {
        zend_object_release((*dbh).query_stmt_obj);
        (*dbh).query_stmt_obj = ::core::ptr::null_mut::<zend_object>();
        (*dbh).query_stmt = ::core::ptr::null_mut::<pdo_stmt_t>();
    }
    if (*dbh).is_persistent() {
        if !free_persistent && {
            (*dbh).refcount = (*dbh).refcount.wrapping_sub(1);
            php_zend_type_core::value_is_nonzero((*dbh).refcount)
        } {
            return;
        }
    }
    if php_zend_type_core::ptr_is_present((*dbh).methods.is_null()) {
        (*(*dbh).methods).closer.expect("non-null function pointer")(dbh);
    }
    if php_zend_type_core::ptr_is_present((*dbh).data_source.is_null()) {
        if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
            free((*dbh).data_source as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
        } else {
            _efree((*dbh).data_source as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::ptr_is_present((*dbh).username.is_null()) {
        if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
            free((*dbh).username as *mut ::core::ffi::c_void);
        } else {
            _efree((*dbh).username as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::ptr_is_present((*dbh).password.is_null()) {
        if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
            free((*dbh).password as *mut ::core::ffi::c_void);
        } else {
            _efree((*dbh).password as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::ptr_is_present((*dbh).persistent_id.is_null()) {
        if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
            free((*dbh).persistent_id as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
        } else {
            _efree((*dbh).persistent_id as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
        };
    }
    if !(zval_get_type(&raw mut (*dbh).def_stmt_ctor_args) as ::core::ffi::c_int == IS_UNDEF) {
        zval_ptr_dtor(&raw mut (*dbh).def_stmt_ctor_args);
    }
    i = 0 as ::core::ffi::c_int;
    while i < PDO_DBH_DRIVER_METHOD_KIND__MAX as ::core::ffi::c_int {
        if !(*dbh).cls_methods[i as usize].is_null() {
            zend_hash_destroy((*dbh).cls_methods[i as usize]);
            if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
                free((*dbh).cls_methods[i as usize] as *mut ::core::ffi::c_void);
            } else {
                _efree((*dbh).cls_methods[i as usize] as *mut ::core::ffi::c_void);
            };
        }
        i += 1;
    }
    if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int) {
        free(dbh as *mut ::core::ffi::c_void);
    } else {
        _efree(dbh as *mut ::core::ffi::c_void);
    };
}
unsafe extern "C" fn pdo_dbh_free_storage(mut std: *mut zend_object) {
    let mut dbh: *mut pdo_dbh_t = php_pdo_dbh_fetch_inner(std);
    if php_zend_type_core::ptr_is_absent(dbh.is_null()) {
        return;
    }
    // Round 528: upstream pdo_dbh_free_storage sets
    // dbh->is_closed = 1 (non-persistent) before the rollback;
    // the round-20 translation predates it. pdo_pgsql's notice
    // handler checks is_closed, so without this the ROLLBACK
    // notice fired into the (GC-collected) notice callback
    // (pdopgsql_setNoticeCallback_gc_*).
    if !(*dbh).is_persistent() {
        (*dbh).set_is_closed(true);
    }
    if php_zend_type_core::ptr_is_present((*dbh).driver_data.is_null())
        && php_zend_type_core::ptr_is_present((*dbh).methods.is_null())
        && (*(*dbh).methods).rollback.is_some()
        && (!(*dbh).is_persistent() || (*dbh).refcount <= 2 as uint32_t)
        && php_zend_type_core::value_is_nonzero(pdo_is_in_transaction(dbh) as ::core::ffi::c_int)
    {
        (*(*dbh).methods)
            .rollback
            .expect("non-null function pointer")(dbh);
        (*dbh).set_in_txn((false_0 != 0) as bool);
    }
    if php_zend_type_core::value_is_nonzero((*dbh).is_persistent() as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present((*dbh).methods.is_null())
        && (*(*dbh).methods).persistent_shutdown.is_some()
    {
        (*(*dbh).methods)
            .persistent_shutdown
            .expect("non-null function pointer")(dbh);
    }
    zend_object_std_dtor(std);
    dbh_free(dbh, 0 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn pdo_dbh_new(mut ce: *mut zend_class_entry) -> *mut zend_object {
    let mut dbh: *mut pdo_dbh_object_t = ::core::ptr::null_mut::<pdo_dbh_object_t>();
    dbh = zend_object_alloc(::core::mem::size_of::<pdo_dbh_object_t>() as size_t, ce)
        as *mut pdo_dbh_object_t;
    zend_object_std_init(&raw mut (*dbh).std, ce);
    object_properties_init(&raw mut (*dbh).std, ce);
    zend_std_get_properties_ex(&raw mut (*dbh).std);
    (*dbh).inner =
        _ecalloc(1 as size_t, ::core::mem::size_of::<pdo_dbh_t>() as size_t) as *mut pdo_dbh_t;
    (*(*dbh).inner).def_stmt_ce = pdo_dbstmt_ce;
    return &raw mut (*dbh).std;
}
#[no_mangle]
pub unsafe extern "C" fn php_pdo_pdbh_dtor(mut res: *mut zend_resource) {
    if php_zend_type_core::ptr_is_present((*res).ptr.is_null()) {
        let mut dbh: *mut pdo_dbh_t = (*res).ptr as *mut pdo_dbh_t;
        dbh_free(dbh, 1 as ::core::ffi::c_int != 0);
        (*res).ptr = NULL_0;
    }
}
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
#[inline]
unsafe extern "C" fn php_pdo_dbh_fetch_object(mut obj: *mut zend_object) -> *mut pdo_dbh_object_t {
    return (obj as *mut ::core::ffi::c_char).offset(-(8 as ::core::ffi::c_ulong as isize))
        as *mut pdo_dbh_object_t;
}
#[inline]
unsafe extern "C" fn php_pdo_stmt_fetch_object(mut obj: *mut zend_object) -> *mut pdo_stmt_t {
    return (obj as *mut ::core::ffi::c_char).offset(-(160 as ::core::ffi::c_ulong as isize))
        as *mut pdo_stmt_t;
}
static mut arginfo_class_PDO___construct: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_class_PDO_connect: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_class_PDO_beginTransaction: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_PDO_errorCode: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_PDO_errorInfo: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_PDO_exec: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_PDO_getAttribute: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_PDO_lastInsertId: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_PDO_prepare: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_PDO_query: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_class_PDO_quote: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_PDO_setAttribute: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut class_PDO_methods: [zend_function_entry; 17] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 17];
unsafe extern "C" fn register_class_PDO() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned.expect("non-null function pointer")(
        b"PDO\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"PDO\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions =
        &raw const class_PDO_methods as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        ZEND_ACC_NOT_SERIALIZABLE as uint32_t,
    );
    let mut const_PARAM_NULL_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut const_PARAM_NULL_value;
    (*__z).value.lval = PDO_PARAM_NULL as ::core::ffi::c_int as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    let mut const_PARAM_NULL_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"PARAM_NULL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_PARAM_NULL_name,
        &raw mut const_PARAM_NULL_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_PARAM_NULL_name as *mut zend_string);
    let mut const_PARAM_BOOL_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_0: *mut zval = &raw mut const_PARAM_BOOL_value;
    (*__z_0).value.lval = PDO_PARAM_BOOL as ::core::ffi::c_int as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    let mut const_PARAM_BOOL_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"PARAM_BOOL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_PARAM_BOOL_name,
        &raw mut const_PARAM_BOOL_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_PARAM_BOOL_name as *mut zend_string);
    let mut const_PARAM_INT_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_1: *mut zval = &raw mut const_PARAM_INT_value;
    (*__z_1).value.lval = PDO_PARAM_INT as ::core::ffi::c_int as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
    let mut const_PARAM_INT_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"PARAM_INT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_PARAM_INT_name,
        &raw mut const_PARAM_INT_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_PARAM_INT_name as *mut zend_string);
    let mut const_PARAM_STR_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_2: *mut zval = &raw mut const_PARAM_STR_value;
    (*__z_2).value.lval = PDO_PARAM_STR as ::core::ffi::c_int as zend_long;
    (*__z_2).u1.type_info = IS_LONG as uint32_t;
    let mut const_PARAM_STR_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"PARAM_STR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_PARAM_STR_name,
        &raw mut const_PARAM_STR_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_PARAM_STR_name as *mut zend_string);
    let mut const_PARAM_LOB_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_3: *mut zval = &raw mut const_PARAM_LOB_value;
    (*__z_3).value.lval = PDO_PARAM_LOB as ::core::ffi::c_int as zend_long;
    (*__z_3).u1.type_info = IS_LONG as uint32_t;
    let mut const_PARAM_LOB_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"PARAM_LOB\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_PARAM_LOB_name,
        &raw mut const_PARAM_LOB_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_PARAM_LOB_name as *mut zend_string);
    let mut const_PARAM_STMT_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_4: *mut zval = &raw mut const_PARAM_STMT_value;
    (*__z_4).value.lval = PDO_PARAM_STMT as ::core::ffi::c_int as zend_long;
    (*__z_4).u1.type_info = IS_LONG as uint32_t;
    let mut const_PARAM_STMT_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"PARAM_STMT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_PARAM_STMT_name,
        &raw mut const_PARAM_STMT_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_PARAM_STMT_name as *mut zend_string);
    let mut const_PARAM_INPUT_OUTPUT_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_5: *mut zval = &raw mut const_PARAM_INPUT_OUTPUT_value;
    (*__z_5).value.lval = PDO_PARAM_INPUT_OUTPUT as ::core::ffi::c_uint as zend_long;
    (*__z_5).u1.type_info = IS_LONG as uint32_t;
    let mut const_PARAM_INPUT_OUTPUT_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"PARAM_INPUT_OUTPUT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_PARAM_INPUT_OUTPUT_name,
        &raw mut const_PARAM_INPUT_OUTPUT_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_PARAM_INPUT_OUTPUT_name as *mut zend_string);
    let mut const_PARAM_STR_NATL_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_6: *mut zval = &raw mut const_PARAM_STR_NATL_value;
    (*__z_6).value.lval = PDO_PARAM_STR_NATL as ::core::ffi::c_int as zend_long;
    (*__z_6).u1.type_info = IS_LONG as uint32_t;
    let mut const_PARAM_STR_NATL_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"PARAM_STR_NATL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_PARAM_STR_NATL_name,
        &raw mut const_PARAM_STR_NATL_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_PARAM_STR_NATL_name as *mut zend_string);
    let mut const_PARAM_STR_CHAR_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_7: *mut zval = &raw mut const_PARAM_STR_CHAR_value;
    (*__z_7).value.lval = PDO_PARAM_STR_CHAR as ::core::ffi::c_int as zend_long;
    (*__z_7).u1.type_info = IS_LONG as uint32_t;
    let mut const_PARAM_STR_CHAR_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"PARAM_STR_CHAR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_PARAM_STR_CHAR_name,
        &raw mut const_PARAM_STR_CHAR_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_PARAM_STR_CHAR_name as *mut zend_string);
    let mut const_PARAM_EVT_ALLOC_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_8: *mut zval = &raw mut const_PARAM_EVT_ALLOC_value;
    (*__z_8).value.lval = PDO_PARAM_EVT_ALLOC as ::core::ffi::c_int as zend_long;
    (*__z_8).u1.type_info = IS_LONG as uint32_t;
    let mut const_PARAM_EVT_ALLOC_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"PARAM_EVT_ALLOC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_PARAM_EVT_ALLOC_name,
        &raw mut const_PARAM_EVT_ALLOC_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_PARAM_EVT_ALLOC_name as *mut zend_string);
    let mut const_PARAM_EVT_FREE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_9: *mut zval = &raw mut const_PARAM_EVT_FREE_value;
    (*__z_9).value.lval = PDO_PARAM_EVT_FREE as ::core::ffi::c_int as zend_long;
    (*__z_9).u1.type_info = IS_LONG as uint32_t;
    let mut const_PARAM_EVT_FREE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"PARAM_EVT_FREE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_PARAM_EVT_FREE_name,
        &raw mut const_PARAM_EVT_FREE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_PARAM_EVT_FREE_name as *mut zend_string);
    let mut const_PARAM_EVT_EXEC_PRE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_10: *mut zval = &raw mut const_PARAM_EVT_EXEC_PRE_value;
    (*__z_10).value.lval = PDO_PARAM_EVT_EXEC_PRE as ::core::ffi::c_int as zend_long;
    (*__z_10).u1.type_info = IS_LONG as uint32_t;
    let mut const_PARAM_EVT_EXEC_PRE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"PARAM_EVT_EXEC_PRE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_PARAM_EVT_EXEC_PRE_name,
        &raw mut const_PARAM_EVT_EXEC_PRE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_PARAM_EVT_EXEC_PRE_name as *mut zend_string);
    let mut const_PARAM_EVT_EXEC_POST_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_11: *mut zval = &raw mut const_PARAM_EVT_EXEC_POST_value;
    (*__z_11).value.lval = PDO_PARAM_EVT_EXEC_POST as ::core::ffi::c_int as zend_long;
    (*__z_11).u1.type_info = IS_LONG as uint32_t;
    let mut const_PARAM_EVT_EXEC_POST_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"PARAM_EVT_EXEC_POST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_PARAM_EVT_EXEC_POST_name,
        &raw mut const_PARAM_EVT_EXEC_POST_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_PARAM_EVT_EXEC_POST_name as *mut zend_string);
    let mut const_PARAM_EVT_FETCH_PRE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_12: *mut zval = &raw mut const_PARAM_EVT_FETCH_PRE_value;
    (*__z_12).value.lval = PDO_PARAM_EVT_FETCH_PRE as ::core::ffi::c_int as zend_long;
    (*__z_12).u1.type_info = IS_LONG as uint32_t;
    let mut const_PARAM_EVT_FETCH_PRE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"PARAM_EVT_FETCH_PRE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_PARAM_EVT_FETCH_PRE_name,
        &raw mut const_PARAM_EVT_FETCH_PRE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_PARAM_EVT_FETCH_PRE_name as *mut zend_string);
    let mut const_PARAM_EVT_FETCH_POST_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_13: *mut zval = &raw mut const_PARAM_EVT_FETCH_POST_value;
    (*__z_13).value.lval = PDO_PARAM_EVT_FETCH_POST as ::core::ffi::c_int as zend_long;
    (*__z_13).u1.type_info = IS_LONG as uint32_t;
    let mut const_PARAM_EVT_FETCH_POST_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"PARAM_EVT_FETCH_POST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_PARAM_EVT_FETCH_POST_name,
        &raw mut const_PARAM_EVT_FETCH_POST_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_PARAM_EVT_FETCH_POST_name as *mut zend_string);
    let mut const_PARAM_EVT_NORMALIZE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_14: *mut zval = &raw mut const_PARAM_EVT_NORMALIZE_value;
    (*__z_14).value.lval = PDO_PARAM_EVT_NORMALIZE as ::core::ffi::c_int as zend_long;
    (*__z_14).u1.type_info = IS_LONG as uint32_t;
    let mut const_PARAM_EVT_NORMALIZE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"PARAM_EVT_NORMALIZE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_PARAM_EVT_NORMALIZE_name,
        &raw mut const_PARAM_EVT_NORMALIZE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_PARAM_EVT_NORMALIZE_name as *mut zend_string);
    let mut const_FETCH_DEFAULT_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_15: *mut zval = &raw mut const_FETCH_DEFAULT_value;
    (*__z_15).value.lval = PDO_FETCH_USE_DEFAULT as ::core::ffi::c_int as zend_long;
    (*__z_15).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_DEFAULT_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_DEFAULT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_DEFAULT_name,
        &raw mut const_FETCH_DEFAULT_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_DEFAULT_name as *mut zend_string);
    let mut const_FETCH_LAZY_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_16: *mut zval = &raw mut const_FETCH_LAZY_value;
    (*__z_16).value.lval = PDO_FETCH_LAZY as ::core::ffi::c_int as zend_long;
    (*__z_16).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_LAZY_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_LAZY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_LAZY_name,
        &raw mut const_FETCH_LAZY_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_LAZY_name as *mut zend_string);
    let mut const_FETCH_ASSOC_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_17: *mut zval = &raw mut const_FETCH_ASSOC_value;
    (*__z_17).value.lval = PDO_FETCH_ASSOC as ::core::ffi::c_int as zend_long;
    (*__z_17).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_ASSOC_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_ASSOC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_ASSOC_name,
        &raw mut const_FETCH_ASSOC_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_ASSOC_name as *mut zend_string);
    let mut const_FETCH_NUM_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_18: *mut zval = &raw mut const_FETCH_NUM_value;
    (*__z_18).value.lval = PDO_FETCH_NUM as ::core::ffi::c_int as zend_long;
    (*__z_18).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_NUM_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_NUM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_NUM_name,
        &raw mut const_FETCH_NUM_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_NUM_name as *mut zend_string);
    let mut const_FETCH_BOTH_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_19: *mut zval = &raw mut const_FETCH_BOTH_value;
    (*__z_19).value.lval = PDO_FETCH_BOTH as ::core::ffi::c_int as zend_long;
    (*__z_19).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_BOTH_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_BOTH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_BOTH_name,
        &raw mut const_FETCH_BOTH_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_BOTH_name as *mut zend_string);
    let mut const_FETCH_OBJ_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_20: *mut zval = &raw mut const_FETCH_OBJ_value;
    (*__z_20).value.lval = PDO_FETCH_OBJ as ::core::ffi::c_int as zend_long;
    (*__z_20).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_OBJ_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_OBJ\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_OBJ_name,
        &raw mut const_FETCH_OBJ_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_OBJ_name as *mut zend_string);
    let mut const_FETCH_BOUND_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_21: *mut zval = &raw mut const_FETCH_BOUND_value;
    (*__z_21).value.lval = PDO_FETCH_BOUND as ::core::ffi::c_int as zend_long;
    (*__z_21).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_BOUND_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_BOUND\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_BOUND_name,
        &raw mut const_FETCH_BOUND_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_BOUND_name as *mut zend_string);
    let mut const_FETCH_COLUMN_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_22: *mut zval = &raw mut const_FETCH_COLUMN_value;
    (*__z_22).value.lval = PDO_FETCH_COLUMN as ::core::ffi::c_int as zend_long;
    (*__z_22).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_COLUMN_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_COLUMN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_COLUMN_name,
        &raw mut const_FETCH_COLUMN_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_COLUMN_name as *mut zend_string);
    let mut const_FETCH_CLASS_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_23: *mut zval = &raw mut const_FETCH_CLASS_value;
    (*__z_23).value.lval = PDO_FETCH_CLASS as ::core::ffi::c_int as zend_long;
    (*__z_23).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_CLASS_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_CLASS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_CLASS_name,
        &raw mut const_FETCH_CLASS_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_CLASS_name as *mut zend_string);
    let mut const_FETCH_INTO_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_24: *mut zval = &raw mut const_FETCH_INTO_value;
    (*__z_24).value.lval = PDO_FETCH_INTO as ::core::ffi::c_int as zend_long;
    (*__z_24).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_INTO_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_INTO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_INTO_name,
        &raw mut const_FETCH_INTO_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_INTO_name as *mut zend_string);
    let mut const_FETCH_FUNC_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_25: *mut zval = &raw mut const_FETCH_FUNC_value;
    (*__z_25).value.lval = PDO_FETCH_FUNC as ::core::ffi::c_int as zend_long;
    (*__z_25).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_FUNC_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_FUNC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_FUNC_name,
        &raw mut const_FETCH_FUNC_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_FUNC_name as *mut zend_string);
    let mut const_FETCH_GROUP_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_26: *mut zval = &raw mut const_FETCH_GROUP_value;
    (*__z_26).value.lval = ((1 as ::core::ffi::c_uint) << 5 as ::core::ffi::c_uint) as zend_long;
    (*__z_26).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_GROUP_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_GROUP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_GROUP_name,
        &raw mut const_FETCH_GROUP_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_GROUP_name as *mut zend_string);
    let mut const_FETCH_UNIQUE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_27: *mut zval = &raw mut const_FETCH_UNIQUE_value;
    (*__z_27).value.lval = ((1 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_uint) as zend_long;
    (*__z_27).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_UNIQUE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_UNIQUE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_UNIQUE_name,
        &raw mut const_FETCH_UNIQUE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_UNIQUE_name as *mut zend_string);
    let mut const_FETCH_KEY_PAIR_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_28: *mut zval = &raw mut const_FETCH_KEY_PAIR_value;
    (*__z_28).value.lval = PDO_FETCH_KEY_PAIR as ::core::ffi::c_int as zend_long;
    (*__z_28).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_KEY_PAIR_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_KEY_PAIR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_KEY_PAIR_name,
        &raw mut const_FETCH_KEY_PAIR_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_KEY_PAIR_name as *mut zend_string);
    let mut const_FETCH_CLASSTYPE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_29: *mut zval = &raw mut const_FETCH_CLASSTYPE_value;
    (*__z_29).value.lval = ((1 as ::core::ffi::c_uint) << 7 as ::core::ffi::c_uint) as zend_long;
    (*__z_29).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_CLASSTYPE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_CLASSTYPE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_CLASSTYPE_name,
        &raw mut const_FETCH_CLASSTYPE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_CLASSTYPE_name as *mut zend_string);
    let mut const_FETCH_SERIALIZE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_30: *mut zval = &raw mut const_FETCH_SERIALIZE_value;
    (*__z_30).value.lval = ((1 as ::core::ffi::c_uint) << 9 as ::core::ffi::c_uint) as zend_long;
    (*__z_30).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_SERIALIZE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_SERIALIZE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_SERIALIZE_name,
        &raw mut const_FETCH_SERIALIZE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_SERIALIZE_name as *mut zend_string);
    let mut const_FETCH_PROPS_LATE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_31: *mut zval = &raw mut const_FETCH_PROPS_LATE_value;
    (*__z_31).value.lval = ((1 as ::core::ffi::c_uint) << 8 as ::core::ffi::c_uint) as zend_long;
    (*__z_31).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_PROPS_LATE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_PROPS_LATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_PROPS_LATE_name,
        &raw mut const_FETCH_PROPS_LATE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_PROPS_LATE_name as *mut zend_string);
    let mut const_FETCH_NAMED_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_32: *mut zval = &raw mut const_FETCH_NAMED_value;
    (*__z_32).value.lval = PDO_FETCH_NAMED as ::core::ffi::c_int as zend_long;
    (*__z_32).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_NAMED_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_NAMED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_NAMED_name,
        &raw mut const_FETCH_NAMED_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_NAMED_name as *mut zend_string);
    let mut const_ATTR_AUTOCOMMIT_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_33: *mut zval = &raw mut const_ATTR_AUTOCOMMIT_value;
    (*__z_33).value.lval = PDO_ATTR_AUTOCOMMIT as ::core::ffi::c_int as zend_long;
    (*__z_33).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_AUTOCOMMIT_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_AUTOCOMMIT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_AUTOCOMMIT_name,
        &raw mut const_ATTR_AUTOCOMMIT_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_AUTOCOMMIT_name as *mut zend_string);
    let mut const_ATTR_PREFETCH_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_34: *mut zval = &raw mut const_ATTR_PREFETCH_value;
    (*__z_34).value.lval = PDO_ATTR_PREFETCH as ::core::ffi::c_int as zend_long;
    (*__z_34).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_PREFETCH_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_PREFETCH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_PREFETCH_name,
        &raw mut const_ATTR_PREFETCH_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_PREFETCH_name as *mut zend_string);
    let mut const_ATTR_TIMEOUT_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_35: *mut zval = &raw mut const_ATTR_TIMEOUT_value;
    (*__z_35).value.lval = PDO_ATTR_TIMEOUT as ::core::ffi::c_int as zend_long;
    (*__z_35).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_TIMEOUT_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_TIMEOUT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_TIMEOUT_name,
        &raw mut const_ATTR_TIMEOUT_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_TIMEOUT_name as *mut zend_string);
    let mut const_ATTR_ERRMODE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_36: *mut zval = &raw mut const_ATTR_ERRMODE_value;
    (*__z_36).value.lval = PDO_ATTR_ERRMODE as ::core::ffi::c_int as zend_long;
    (*__z_36).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_ERRMODE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_ERRMODE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_ERRMODE_name,
        &raw mut const_ATTR_ERRMODE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_ERRMODE_name as *mut zend_string);
    let mut const_ATTR_SERVER_VERSION_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_37: *mut zval = &raw mut const_ATTR_SERVER_VERSION_value;
    (*__z_37).value.lval = PDO_ATTR_SERVER_VERSION as ::core::ffi::c_int as zend_long;
    (*__z_37).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_SERVER_VERSION_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_SERVER_VERSION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_SERVER_VERSION_name,
        &raw mut const_ATTR_SERVER_VERSION_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_SERVER_VERSION_name as *mut zend_string);
    let mut const_ATTR_CLIENT_VERSION_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_38: *mut zval = &raw mut const_ATTR_CLIENT_VERSION_value;
    (*__z_38).value.lval = PDO_ATTR_CLIENT_VERSION as ::core::ffi::c_int as zend_long;
    (*__z_38).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_CLIENT_VERSION_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_CLIENT_VERSION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_CLIENT_VERSION_name,
        &raw mut const_ATTR_CLIENT_VERSION_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_CLIENT_VERSION_name as *mut zend_string);
    let mut const_ATTR_SERVER_INFO_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_39: *mut zval = &raw mut const_ATTR_SERVER_INFO_value;
    (*__z_39).value.lval = PDO_ATTR_SERVER_INFO as ::core::ffi::c_int as zend_long;
    (*__z_39).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_SERVER_INFO_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_SERVER_INFO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_SERVER_INFO_name,
        &raw mut const_ATTR_SERVER_INFO_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_SERVER_INFO_name as *mut zend_string);
    let mut const_ATTR_CONNECTION_STATUS_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_40: *mut zval = &raw mut const_ATTR_CONNECTION_STATUS_value;
    (*__z_40).value.lval = PDO_ATTR_CONNECTION_STATUS as ::core::ffi::c_int as zend_long;
    (*__z_40).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_CONNECTION_STATUS_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_CONNECTION_STATUS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_CONNECTION_STATUS_name,
        &raw mut const_ATTR_CONNECTION_STATUS_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_CONNECTION_STATUS_name as *mut zend_string);
    let mut const_ATTR_CASE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_41: *mut zval = &raw mut const_ATTR_CASE_value;
    (*__z_41).value.lval = PDO_ATTR_CASE as ::core::ffi::c_int as zend_long;
    (*__z_41).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_CASE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_CASE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_CASE_name,
        &raw mut const_ATTR_CASE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_CASE_name as *mut zend_string);
    let mut const_ATTR_CURSOR_NAME_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_42: *mut zval = &raw mut const_ATTR_CURSOR_NAME_value;
    (*__z_42).value.lval = PDO_ATTR_CURSOR_NAME as ::core::ffi::c_int as zend_long;
    (*__z_42).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_CURSOR_NAME_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_CURSOR_NAME\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_CURSOR_NAME_name,
        &raw mut const_ATTR_CURSOR_NAME_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_CURSOR_NAME_name as *mut zend_string);
    let mut const_ATTR_CURSOR_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_43: *mut zval = &raw mut const_ATTR_CURSOR_value;
    (*__z_43).value.lval = PDO_ATTR_CURSOR as ::core::ffi::c_int as zend_long;
    (*__z_43).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_CURSOR_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_CURSOR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_CURSOR_name,
        &raw mut const_ATTR_CURSOR_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_CURSOR_name as *mut zend_string);
    let mut const_ATTR_ORACLE_NULLS_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_44: *mut zval = &raw mut const_ATTR_ORACLE_NULLS_value;
    (*__z_44).value.lval = PDO_ATTR_ORACLE_NULLS as ::core::ffi::c_int as zend_long;
    (*__z_44).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_ORACLE_NULLS_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_ORACLE_NULLS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_ORACLE_NULLS_name,
        &raw mut const_ATTR_ORACLE_NULLS_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_ORACLE_NULLS_name as *mut zend_string);
    let mut const_ATTR_PERSISTENT_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_45: *mut zval = &raw mut const_ATTR_PERSISTENT_value;
    (*__z_45).value.lval = PDO_ATTR_PERSISTENT as ::core::ffi::c_int as zend_long;
    (*__z_45).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_PERSISTENT_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_PERSISTENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_PERSISTENT_name,
        &raw mut const_ATTR_PERSISTENT_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_PERSISTENT_name as *mut zend_string);
    let mut const_ATTR_STATEMENT_CLASS_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_46: *mut zval = &raw mut const_ATTR_STATEMENT_CLASS_value;
    (*__z_46).value.lval = PDO_ATTR_STATEMENT_CLASS as ::core::ffi::c_int as zend_long;
    (*__z_46).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_STATEMENT_CLASS_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_STATEMENT_CLASS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_STATEMENT_CLASS_name,
        &raw mut const_ATTR_STATEMENT_CLASS_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_STATEMENT_CLASS_name as *mut zend_string);
    let mut const_ATTR_FETCH_TABLE_NAMES_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_47: *mut zval = &raw mut const_ATTR_FETCH_TABLE_NAMES_value;
    (*__z_47).value.lval = PDO_ATTR_FETCH_TABLE_NAMES as ::core::ffi::c_int as zend_long;
    (*__z_47).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_FETCH_TABLE_NAMES_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_FETCH_TABLE_NAMES\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_FETCH_TABLE_NAMES_name,
        &raw mut const_ATTR_FETCH_TABLE_NAMES_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_FETCH_TABLE_NAMES_name as *mut zend_string);
    let mut const_ATTR_FETCH_CATALOG_NAMES_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_48: *mut zval = &raw mut const_ATTR_FETCH_CATALOG_NAMES_value;
    (*__z_48).value.lval = PDO_ATTR_FETCH_CATALOG_NAMES as ::core::ffi::c_int as zend_long;
    (*__z_48).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_FETCH_CATALOG_NAMES_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_FETCH_CATALOG_NAMES\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_FETCH_CATALOG_NAMES_name,
        &raw mut const_ATTR_FETCH_CATALOG_NAMES_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_FETCH_CATALOG_NAMES_name as *mut zend_string);
    let mut const_ATTR_DRIVER_NAME_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_49: *mut zval = &raw mut const_ATTR_DRIVER_NAME_value;
    (*__z_49).value.lval = PDO_ATTR_DRIVER_NAME as ::core::ffi::c_int as zend_long;
    (*__z_49).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_DRIVER_NAME_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_DRIVER_NAME\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_DRIVER_NAME_name,
        &raw mut const_ATTR_DRIVER_NAME_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_DRIVER_NAME_name as *mut zend_string);
    let mut const_ATTR_STRINGIFY_FETCHES_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_50: *mut zval = &raw mut const_ATTR_STRINGIFY_FETCHES_value;
    (*__z_50).value.lval = PDO_ATTR_STRINGIFY_FETCHES as ::core::ffi::c_int as zend_long;
    (*__z_50).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_STRINGIFY_FETCHES_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_STRINGIFY_FETCHES\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_STRINGIFY_FETCHES_name,
        &raw mut const_ATTR_STRINGIFY_FETCHES_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_STRINGIFY_FETCHES_name as *mut zend_string);
    let mut const_ATTR_MAX_COLUMN_LEN_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_51: *mut zval = &raw mut const_ATTR_MAX_COLUMN_LEN_value;
    (*__z_51).value.lval = PDO_ATTR_MAX_COLUMN_LEN as ::core::ffi::c_int as zend_long;
    (*__z_51).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_MAX_COLUMN_LEN_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_MAX_COLUMN_LEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_MAX_COLUMN_LEN_name,
        &raw mut const_ATTR_MAX_COLUMN_LEN_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_MAX_COLUMN_LEN_name as *mut zend_string);
    let mut const_ATTR_EMULATE_PREPARES_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_52: *mut zval = &raw mut const_ATTR_EMULATE_PREPARES_value;
    (*__z_52).value.lval = PDO_ATTR_EMULATE_PREPARES as ::core::ffi::c_int as zend_long;
    (*__z_52).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_EMULATE_PREPARES_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_EMULATE_PREPARES\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_EMULATE_PREPARES_name,
        &raw mut const_ATTR_EMULATE_PREPARES_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_EMULATE_PREPARES_name as *mut zend_string);
    let mut const_ATTR_DEFAULT_FETCH_MODE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_53: *mut zval = &raw mut const_ATTR_DEFAULT_FETCH_MODE_value;
    (*__z_53).value.lval = PDO_ATTR_DEFAULT_FETCH_MODE as ::core::ffi::c_int as zend_long;
    (*__z_53).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_DEFAULT_FETCH_MODE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_DEFAULT_FETCH_MODE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_DEFAULT_FETCH_MODE_name,
        &raw mut const_ATTR_DEFAULT_FETCH_MODE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_DEFAULT_FETCH_MODE_name as *mut zend_string);
    let mut const_ATTR_DEFAULT_STR_PARAM_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_54: *mut zval = &raw mut const_ATTR_DEFAULT_STR_PARAM_value;
    (*__z_54).value.lval = PDO_ATTR_DEFAULT_STR_PARAM as ::core::ffi::c_int as zend_long;
    (*__z_54).u1.type_info = IS_LONG as uint32_t;
    let mut const_ATTR_DEFAULT_STR_PARAM_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ATTR_DEFAULT_STR_PARAM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ATTR_DEFAULT_STR_PARAM_name,
        &raw mut const_ATTR_DEFAULT_STR_PARAM_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ATTR_DEFAULT_STR_PARAM_name as *mut zend_string);
    let mut const_ERRMODE_SILENT_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_55: *mut zval = &raw mut const_ERRMODE_SILENT_value;
    (*__z_55).value.lval = PDO_ERRMODE_SILENT as ::core::ffi::c_int as zend_long;
    (*__z_55).u1.type_info = IS_LONG as uint32_t;
    let mut const_ERRMODE_SILENT_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ERRMODE_SILENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ERRMODE_SILENT_name,
        &raw mut const_ERRMODE_SILENT_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ERRMODE_SILENT_name as *mut zend_string);
    let mut const_ERRMODE_WARNING_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_56: *mut zval = &raw mut const_ERRMODE_WARNING_value;
    (*__z_56).value.lval = PDO_ERRMODE_WARNING as ::core::ffi::c_int as zend_long;
    (*__z_56).u1.type_info = IS_LONG as uint32_t;
    let mut const_ERRMODE_WARNING_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ERRMODE_WARNING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ERRMODE_WARNING_name,
        &raw mut const_ERRMODE_WARNING_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ERRMODE_WARNING_name as *mut zend_string);
    let mut const_ERRMODE_EXCEPTION_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_57: *mut zval = &raw mut const_ERRMODE_EXCEPTION_value;
    (*__z_57).value.lval = PDO_ERRMODE_EXCEPTION as ::core::ffi::c_int as zend_long;
    (*__z_57).u1.type_info = IS_LONG as uint32_t;
    let mut const_ERRMODE_EXCEPTION_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ERRMODE_EXCEPTION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ERRMODE_EXCEPTION_name,
        &raw mut const_ERRMODE_EXCEPTION_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ERRMODE_EXCEPTION_name as *mut zend_string);
    let mut const_CASE_NATURAL_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_58: *mut zval = &raw mut const_CASE_NATURAL_value;
    (*__z_58).value.lval = PDO_CASE_NATURAL as ::core::ffi::c_int as zend_long;
    (*__z_58).u1.type_info = IS_LONG as uint32_t;
    let mut const_CASE_NATURAL_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"CASE_NATURAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CASE_NATURAL_name,
        &raw mut const_CASE_NATURAL_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CASE_NATURAL_name as *mut zend_string);
    let mut const_CASE_LOWER_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_59: *mut zval = &raw mut const_CASE_LOWER_value;
    (*__z_59).value.lval = PDO_CASE_LOWER as ::core::ffi::c_int as zend_long;
    (*__z_59).u1.type_info = IS_LONG as uint32_t;
    let mut const_CASE_LOWER_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"CASE_LOWER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CASE_LOWER_name,
        &raw mut const_CASE_LOWER_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CASE_LOWER_name as *mut zend_string);
    let mut const_CASE_UPPER_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_60: *mut zval = &raw mut const_CASE_UPPER_value;
    (*__z_60).value.lval = PDO_CASE_UPPER as ::core::ffi::c_int as zend_long;
    (*__z_60).u1.type_info = IS_LONG as uint32_t;
    let mut const_CASE_UPPER_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"CASE_UPPER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CASE_UPPER_name,
        &raw mut const_CASE_UPPER_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CASE_UPPER_name as *mut zend_string);
    let mut const_NULL_NATURAL_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_61: *mut zval = &raw mut const_NULL_NATURAL_value;
    (*__z_61).value.lval = PDO_NULL_NATURAL as ::core::ffi::c_int as zend_long;
    (*__z_61).u1.type_info = IS_LONG as uint32_t;
    let mut const_NULL_NATURAL_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"NULL_NATURAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_NULL_NATURAL_name,
        &raw mut const_NULL_NATURAL_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_NULL_NATURAL_name as *mut zend_string);
    let mut const_NULL_EMPTY_STRING_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_62: *mut zval = &raw mut const_NULL_EMPTY_STRING_value;
    (*__z_62).value.lval = PDO_NULL_EMPTY_STRING as ::core::ffi::c_int as zend_long;
    (*__z_62).u1.type_info = IS_LONG as uint32_t;
    let mut const_NULL_EMPTY_STRING_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"NULL_EMPTY_STRING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_NULL_EMPTY_STRING_name,
        &raw mut const_NULL_EMPTY_STRING_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_NULL_EMPTY_STRING_name as *mut zend_string);
    let mut const_NULL_TO_STRING_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_63: *mut zval = &raw mut const_NULL_TO_STRING_value;
    (*__z_63).value.lval = PDO_NULL_TO_STRING as ::core::ffi::c_int as zend_long;
    (*__z_63).u1.type_info = IS_LONG as uint32_t;
    let mut const_NULL_TO_STRING_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"NULL_TO_STRING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_NULL_TO_STRING_name,
        &raw mut const_NULL_TO_STRING_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_NULL_TO_STRING_name as *mut zend_string);
    let mut const_ERR_NONE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut const_ERR_NONE_value_str: *mut zend_string = zend_string_init(
        PDO_ERR_NONE.as_ptr(),
        strlen(PDO_ERR_NONE.as_ptr()),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut __z_64: *mut zval = &raw mut const_ERR_NONE_value;
    let mut __s: *mut zend_string = const_ERR_NONE_value_str;
    (*__z_64).value.str_0 = __s as *mut zend_string;
    (*__z_64).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    let mut const_ERR_NONE_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"ERR_NONE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ERR_NONE_name,
        &raw mut const_ERR_NONE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ERR_NONE_name as *mut zend_string);
    let mut const_FETCH_ORI_NEXT_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_65: *mut zval = &raw mut const_FETCH_ORI_NEXT_value;
    (*__z_65).value.lval = PDO_FETCH_ORI_NEXT as ::core::ffi::c_int as zend_long;
    (*__z_65).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_ORI_NEXT_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_ORI_NEXT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_ORI_NEXT_name,
        &raw mut const_FETCH_ORI_NEXT_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_ORI_NEXT_name as *mut zend_string);
    let mut const_FETCH_ORI_PRIOR_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_66: *mut zval = &raw mut const_FETCH_ORI_PRIOR_value;
    (*__z_66).value.lval = PDO_FETCH_ORI_PRIOR as ::core::ffi::c_int as zend_long;
    (*__z_66).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_ORI_PRIOR_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_ORI_PRIOR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_ORI_PRIOR_name,
        &raw mut const_FETCH_ORI_PRIOR_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_ORI_PRIOR_name as *mut zend_string);
    let mut const_FETCH_ORI_FIRST_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_67: *mut zval = &raw mut const_FETCH_ORI_FIRST_value;
    (*__z_67).value.lval = PDO_FETCH_ORI_FIRST as ::core::ffi::c_int as zend_long;
    (*__z_67).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_ORI_FIRST_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_ORI_FIRST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_ORI_FIRST_name,
        &raw mut const_FETCH_ORI_FIRST_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_ORI_FIRST_name as *mut zend_string);
    let mut const_FETCH_ORI_LAST_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_68: *mut zval = &raw mut const_FETCH_ORI_LAST_value;
    (*__z_68).value.lval = PDO_FETCH_ORI_LAST as ::core::ffi::c_int as zend_long;
    (*__z_68).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_ORI_LAST_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_ORI_LAST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_ORI_LAST_name,
        &raw mut const_FETCH_ORI_LAST_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_ORI_LAST_name as *mut zend_string);
    let mut const_FETCH_ORI_ABS_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_69: *mut zval = &raw mut const_FETCH_ORI_ABS_value;
    (*__z_69).value.lval = PDO_FETCH_ORI_ABS as ::core::ffi::c_int as zend_long;
    (*__z_69).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_ORI_ABS_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_ORI_ABS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_ORI_ABS_name,
        &raw mut const_FETCH_ORI_ABS_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_ORI_ABS_name as *mut zend_string);
    let mut const_FETCH_ORI_REL_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_70: *mut zval = &raw mut const_FETCH_ORI_REL_value;
    (*__z_70).value.lval = PDO_FETCH_ORI_REL as ::core::ffi::c_int as zend_long;
    (*__z_70).u1.type_info = IS_LONG as uint32_t;
    let mut const_FETCH_ORI_REL_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"FETCH_ORI_REL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FETCH_ORI_REL_name,
        &raw mut const_FETCH_ORI_REL_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FETCH_ORI_REL_name as *mut zend_string);
    let mut const_CURSOR_FWDONLY_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_71: *mut zval = &raw mut const_CURSOR_FWDONLY_value;
    (*__z_71).value.lval = PDO_CURSOR_FWDONLY as ::core::ffi::c_int as zend_long;
    (*__z_71).u1.type_info = IS_LONG as uint32_t;
    let mut const_CURSOR_FWDONLY_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"CURSOR_FWDONLY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CURSOR_FWDONLY_name,
        &raw mut const_CURSOR_FWDONLY_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CURSOR_FWDONLY_name as *mut zend_string);
    let mut const_CURSOR_SCROLL_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_72: *mut zval = &raw mut const_CURSOR_SCROLL_value;
    (*__z_72).value.lval = PDO_CURSOR_SCROLL as ::core::ffi::c_int as zend_long;
    (*__z_72).u1.type_info = IS_LONG as uint32_t;
    let mut const_CURSOR_SCROLL_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"CURSOR_SCROLL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CURSOR_SCROLL_name,
        &raw mut const_CURSOR_SCROLL_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CURSOR_SCROLL_name as *mut zend_string);
    zend_add_parameter_attribute(
        zend_hash_str_find_ptr(
            &raw mut (*class_entry).function_table,
            b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        2 as uint32_t,
        *zend_known_strings.offset(ZEND_STR_SENSITIVEPARAMETER as ::core::ffi::c_int as isize)
            as *mut zend_string,
        0 as uint32_t,
    );
    zend_add_parameter_attribute(
        zend_hash_str_find_ptr(
            &raw mut (*class_entry).function_table,
            b"connect\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        2 as uint32_t,
        *zend_known_strings.offset(ZEND_STR_SENSITIVEPARAMETER as ::core::ffi::c_int as isize)
            as *mut zend_string,
        0 as uint32_t,
    );
    return class_entry;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int =
    PHP_STREAM_FREE_CALL_DTOR | PHP_STREAM_FREE_RELEASE_STREAM;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long;
unsafe extern "C" fn run_static_initializers() {
    class_PDO_methods = [
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO___construct
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO___construct as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"connect\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_connect as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_connect as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"beginTransaction\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_beginTransaction
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_beginTransaction
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"commit\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_commit as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_beginTransaction
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"errorCode\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_errorCode as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_errorCode as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"errorInfo\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_errorInfo as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_errorInfo as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"exec\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_exec as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_exec as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getAttribute\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_getAttribute
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_getAttribute as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getAvailableDrivers\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_getAvailableDrivers
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_errorInfo as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"inTransaction\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_inTransaction
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_beginTransaction
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"lastInsertId\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_lastInsertId
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_lastInsertId as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"prepare\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_prepare as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_prepare as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"query\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_query as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_query as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"quote\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_quote as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_quote as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"rollBack\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_rollBack as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_beginTransaction
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"setAttribute\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDO_setAttribute
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDO_setAttribute as *const _zend_internal_arg_info,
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
    arginfo_class_PDO_setAttribute = [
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
            name: b"attribute\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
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
    arginfo_class_PDO_beginTransaction = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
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
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 1 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_PDO_quote = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"string\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"type\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"PDO::PARAM_STR\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_PDO_query = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"PDOStatement\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"query\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"fetchMode\0" as *const u8 as *const ::core::ffi::c_char,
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
                }) | (if 1 as ::core::ffi::c_int != 0 {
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"fetchModeArgs\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 1 as ::core::ffi::c_int != 0 {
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
    arginfo_class_PDO_prepare = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"PDOStatement\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"query\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"options\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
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
            default_value: b"[]\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_PDO_lastInsertId = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
                        }))) as uint32_t,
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
                }) | (if 1 as ::core::ffi::c_int != 0 {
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_PDO_errorInfo = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL_0,
            type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    as uint32_t
            } else {
                (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                    (1 as uint32_t) << 21 as ::core::ffi::c_int
                } else {
                    (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                        (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    }) as uint32_t
                })
            }) | (if 0 as ::core::ffi::c_int != 0 {
                0x2 as uint32_t
            } else {
                0 as uint32_t
            }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 1 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_PDO_getAttribute = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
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
            name: b"attribute\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_PDO_exec = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"statement\0" as *const u8 as *const ::core::ffi::c_char,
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
    ];
    arginfo_class_PDO_errorCode = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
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
            }) | (if 1 as ::core::ffi::c_int != 0 {
                0x2 as uint32_t
            } else {
                0 as uint32_t
            }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 1 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_PDO_connect = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 15 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 15 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 15 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_int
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
            name: b"dsn\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"username\0" as *const u8 as *const ::core::ffi::c_char,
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
                }) | (if 1 as ::core::ffi::c_int != 0 {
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"password\0" as *const u8 as *const ::core::ffi::c_char,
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
                }) | (if 1 as ::core::ffi::c_int != 0 {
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"options\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 1 as ::core::ffi::c_int != 0 {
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_PDO___construct = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"dsn\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"username\0" as *const u8 as *const ::core::ffi::c_char,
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
                }) | (if 1 as ::core::ffi::c_int != 0 {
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"password\0" as *const u8 as *const ::core::ffi::c_char,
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
                }) | (if 1 as ::core::ffi::c_int != 0 {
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"options\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 1 as ::core::ffi::c_int != 0 {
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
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
pub struct _zend_fiber_stack {
    _private: [u8; 0],
}
