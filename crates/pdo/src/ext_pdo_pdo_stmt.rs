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
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static std_object_handlers: zend_object_handlers;
    fn zend_std_get_properties(object: *mut zend_object) -> *mut HashTable;
    fn zend_std_cast_object_tostring(
        object: *mut zend_object,
        writeobj: *mut zval,
        type_0: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_std_read_property(
        object: *mut zend_object,
        member: *mut zend_string,
        type_0: ::core::ffi::c_int,
        cache_slot: *mut *mut ::core::ffi::c_void,
        rv: *mut zval,
    ) -> *mut zval;
    fn zend_std_write_property(
        object: *mut zend_object,
        member: *mut zend_string,
        value: *mut zval,
        cache_slot: *mut *mut ::core::ffi::c_void,
    ) -> *mut zval;
    fn zend_std_unset_property(
        object: *mut zend_object,
        member: *mut zend_string,
        cache_slot: *mut *mut ::core::ffi::c_void,
    );
    fn zend_std_get_method(
        obj_ptr: *mut *mut zend_object,
        method_name: *mut zend_string,
        key: *const zval,
    ) -> *mut zend_function;
    fn rebuild_object_properties_internal(zobj: *mut zend_object) -> *mut HashTable;
    fn zend_objects_not_comparable(o1: *mut zval, o2: *mut zval) -> ::core::ffi::c_int;
    fn zend_std_get_properties_for(
        obj: *mut zend_object,
        purpose: zend_prop_purpose,
    ) -> *mut HashTable;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_type_error(format: *const ::core::ffi::c_char, ...);
    fn zend_argument_count_error(format: *const ::core::ffi::c_char, ...);
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    static mut zend_standard_class_def: *mut zend_class_entry;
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
    fn zend_class_implements(
        class_entry: *mut zend_class_entry,
        num_interfaces: ::core::ffi::c_int,
        ...
    );
    fn zend_is_callable_ex(
        callable: *mut zval,
        object: *mut zend_object,
        check_flags: uint32_t,
        callable_name: *mut *mut zend_string,
        fcc: *mut zend_fcall_info_cache,
        error: *mut *mut ::core::ffi::c_char,
    ) -> bool;
    fn zend_declare_typed_property(
        ce: *mut zend_class_entry,
        name: *mut zend_string,
        property: *mut zval,
        access_type: ::core::ffi::c_int,
        doc_comment: *mut zend_string,
        type_0: zend_type,
    ) -> *mut zend_property_info;
    fn zend_update_property_ex(
        scope: *const zend_class_entry,
        object: *mut zend_object,
        name: *mut zend_string,
        value: *mut zval,
    );
    fn object_init(arg: *mut zval);
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn object_properties_init(object: *mut zend_object, class_type: *mut zend_class_entry);
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
    );
    fn add_assoc_str_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *mut zend_string,
    );
    fn add_next_index_null(arg: *mut zval) -> zend_result;
    fn add_next_index_string(arg: *mut zval, str: *const ::core::ffi::c_char) -> zend_result;
    fn zend_call_function(
        fci: *mut zend_fcall_info,
        fci_cache: *mut zend_fcall_info_cache,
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
    fn zend_argument_type_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
    fn zend_argument_value_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
    fn zend_argument_must_not_be_empty_error(arg_num: uint32_t);
    fn zend_parse_arg_class(
        arg: *mut zval,
        pce: *mut *mut zend_class_entry,
        num: uint32_t,
        check_null: bool,
    ) -> bool;
    fn zend_parse_arg_long_slow(arg: *const zval, dest: *mut zend_long, arg_num: uint32_t) -> bool;
    fn zend_parse_arg_str_or_long_slow(
        arg: *mut zval,
        dest_str: *mut *mut zend_string,
        dest_long: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_long_slow(
        arg: *const zval,
        dest: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_iterator_init(iter: *mut zend_object_iterator);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_one_char_string: [*mut zend_string; 256];
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    static zend_empty_array: HashTable;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_update(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_add(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_update(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_next_index_insert_new(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_fupdate(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_index_del(ht: *mut HashTable, h: zend_ulong) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_get_gc_buffer_create() -> *mut zend_get_gc_buffer;
    fn zend_get_gc_buffer_grow(gc_buffer: *mut zend_get_gc_buffer);
    fn zend_nan_coerced_to_type_warning(type_0: uint8_t);
    fn is_numeric_str_function(
        str: *const zend_string,
        lval: *mut zend_long,
        dval: *mut ::core::ffi::c_double,
    ) -> uint8_t;
    fn _convert_to_string(op: *mut zval);
    fn convert_to_long(op: *mut zval);
    fn convert_to_null(op: *mut zval);
    fn convert_to_boolean(op: *mut zval);
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    fn _try_convert_to_string(op: *mut zval) -> bool;
    fn zend_object_is_true(op: *const zval) -> bool;
    fn zend_string_tolower_ex(str: *mut zend_string, persistent: bool) -> *mut zend_string;
    fn zend_string_toupper_ex(str: *mut zend_string, persistent: bool) -> *mut zend_string;
    static mut executor_globals: zend_executor_globals;
    fn zend_lookup_class(name: *mut zend_string) -> *mut zend_class_entry;
    fn get_active_function_or_method_name() -> *mut zend_string;
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_object_std_init(object: *mut zend_object, ce: *mut zend_class_entry);
    fn zend_object_std_dtor(object: *mut zend_object);
    fn zend_fetch_resource2_ex(
        res: *mut zval,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
        resource_type2: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn php_file_le_stream() -> ::core::ffi::c_int;
    fn php_file_le_pstream() -> ::core::ffi::c_int;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_write(
        stream: *mut php_stream,
        buf: *const ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
    fn _php_stream_printf(stream: *mut php_stream, fmt: *const ::core::ffi::c_char, ...)
        -> ssize_t;
    fn _php_stream_copy_to_mem(
        src: *mut php_stream,
        maxlen: size_t,
        persistent: bool,
    ) -> *mut zend_string;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn _php_stream_memory_open(mode: ::core::ffi::c_int, buf: *mut zend_string) -> *mut php_stream;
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
    static mut pdo_dbstmt_ce: *mut zend_class_entry;
    static mut pdo_row_ce: *mut zend_class_entry;
    fn pdo_hash_methods(dbh: *mut pdo_dbh_object_t, kind: ::core::ffi::c_int) -> bool;
    fn pdo_handle_error(dbh: *mut pdo_dbh_t, stmt: *mut pdo_stmt_t);
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
    static mut zend_ce_aggregate: *mut zend_class_entry;
    fn zend_create_internal_iterator_zval(return_value: *mut zval, obj: *mut zval) -> zend_result;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _pdo_row_t {
    pub stmt: *mut pdo_stmt_t,
    pub std: zend_object,
}
pub type pdo_row_t = _pdo_row_t;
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
pub type pdo_null_handling = ::core::ffi::c_uint;
pub const PDO_NULL_TO_STRING: pdo_null_handling = 2;
pub const PDO_NULL_EMPTY_STRING: pdo_null_handling = 1;
pub const PDO_NULL_NATURAL: pdo_null_handling = 0;
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
pub const PDO_DBH_DRIVER_METHOD_KIND__MAX: C2RustUnnamed_18 = 2;
pub const PDO_DBH_DRIVER_METHOD_KIND_STMT: C2RustUnnamed_18 = 1;
pub const PDO_DBH_DRIVER_METHOD_KIND_DBH: C2RustUnnamed_18 = 0;
pub type pdo_placeholder_support = ::core::ffi::c_uint;
pub const PDO_PLACEHOLDER_POSITIONAL: pdo_placeholder_support = 2;
pub const PDO_PLACEHOLDER_NAMED: pdo_placeholder_support = 1;
pub const PDO_PLACEHOLDER_NONE: pdo_placeholder_support = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_pdo_iterator {
    pub iter: zend_object_iterator,
    pub key: zend_ulong,
    pub fetch_ahead: zval,
}
pub const _ZEND_TYPE_NULLABLE_BIT: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const _IS_BOOL: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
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
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_RESOURCE_EX: ::core::ffi::c_int =
    IS_RESOURCE | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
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
unsafe extern "C" fn zend_gc_try_addref(mut p: *mut zend_refcounted_h) {
    if php_zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_add(1);
    }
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
pub const ZEND_ACC_FINAL: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const ZEND_ACC_USE_GUARDS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int;
pub const ZEND_ACC_NOT_SERIALIZABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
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
unsafe extern "C" fn add_assoc_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    add_assoc_long_ex(arg, key, strlen(key), n);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_str(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *mut zend_string,
) {
    add_assoc_str_ex(arg, key, strlen(key), str);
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
unsafe extern "C" fn zend_parse_arg_array_ht(
    mut arg: *const zval,
    mut dest: *mut *mut HashTable,
    mut check_null: bool,
    mut or_object: bool,
    mut separate: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = (*arg).value.arr as *mut HashTable;
    } else if php_zend_type_core::value_is_nonzero(or_object as ::core::ffi::c_int)
        && (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        let mut zobj: *mut zend_object = (*arg).value.obj as *mut zend_object;
        if php_zend_type_core::value_is_nonzero(separate as ::core::ffi::c_int)
            && php_zend_type_core::ptr_is_present((*zobj).properties.is_null())
            && (zend_gc_refcount(&raw mut (*(*zobj).properties).gc) > 1 as uint32_t)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            if (zval_gc_flags((*(*zobj).properties).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
                == 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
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
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        *dest = ::core::ptr::null_mut::<HashTable>();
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
unsafe extern "C" fn zend_parse_arg_str_or_long(
    mut arg: *mut zval,
    mut dest_str: *mut *mut zend_string,
    mut dest_long: *mut zend_long,
    mut is_null: *mut bool,
    mut allow_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if allow_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest_str = (*arg).value.str_0 as *mut zend_string;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        *dest_str = ::core::ptr::null_mut::<zend_string>();
        *dest_long = (*arg).value.lval;
    } else if php_zend_type_core::value_is_nonzero(allow_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        *dest_str = ::core::ptr::null_mut::<zend_string>();
        *is_null = 1 as ::core::ffi::c_int != 0;
    } else {
        return zend_parse_arg_str_or_long_slow(arg, dest_str, dest_long, arg_num);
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
#[inline(always)]
unsafe extern "C" fn zend_string_equals_cstr(
    mut s1: *const zend_string,
    mut s2: *const ::core::ffi::c_char,
    mut s2_length: size_t,
) -> bool {
    return (*s1).len == s2_length
        && memcmp(
            &raw const (*s1).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0;
}
#[inline(always)]
unsafe extern "C" fn zend_string_equal_content(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return (*s1).len == (*s2).len && php_zend_type_core::value_is_nonzero(zend_string_equal_val(s1, s2) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return s1 == s2 || php_zend_type_core::value_is_nonzero(zend_string_equal_content(s1, s2) as ::core::ffi::c_int);
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const HASH_NOMEM: *mut zval = -(1 as ::core::ffi::c_int) as *mut zval;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_array_release(mut array: *mut zend_array) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*array).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
        if zend_gc_delref(&raw mut (*array).gc) == 0 as uint32_t {
            zend_array_destroy(array as *mut HashTable);
        }
    }
}
#[inline(always)]
unsafe extern "C" fn _zend_handle_numeric_str(
    mut key: *const ::core::ffi::c_char,
    mut length: size_t,
    mut idx: *mut zend_ulong,
) -> bool {
    let mut tmp: *const ::core::ffi::c_char = key;
    if (*tmp as ::core::ffi::c_int > '9' as i32) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return 0 as ::core::ffi::c_int != 0;
    } else if (*tmp as ::core::ffi::c_int) < '0' as i32 {
        if *tmp as ::core::ffi::c_int != '-' as i32 {
            return 0 as ::core::ffi::c_int != 0;
        }
        tmp = tmp.offset(1);
        if *tmp as ::core::ffi::c_int > '9' as i32 || (*tmp as ::core::ffi::c_int) < '0' as i32 {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    return _zend_handle_numeric_str_ex(key, length, idx);
}
#[inline(always)]
unsafe extern "C" fn zend_symtable_update(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut zval,
) -> *mut zval {
    let mut idx: zend_ulong = 0;
    if _zend_handle_numeric_str(
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len,
        &raw mut idx,
    ) {
        return zend_hash_index_update(ht, idx, pData);
    } else {
        return zend_hash_update(ht, key, pData);
    };
}
#[inline(always)]
unsafe extern "C" fn zend_symtable_find(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut zval {
    let mut idx: zend_ulong = 0;
    if _zend_handle_numeric_str(
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len,
        &raw mut idx,
    ) {
        return zend_hash_index_find(ht, idx);
    } else {
        return zend_hash_find(ht, key);
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_update_ptr(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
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
    zv = zend_hash_update(ht, key, &raw mut tmp);
    return (*zv).value.ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_update_mem(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut p: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    p = if zval_gc_flags((*ht).gc.u.type_info)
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
    memcpy(p, pData, size);
    return zend_hash_update_ptr(ht, key, p);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_fupdate_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
    mut fallible: bool,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    if fallible {
        zv = zend_hash_index_fupdate(ht, h, &raw mut tmp);
        if (zv == -(1 as ::core::ffi::c_int) as *mut zval) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return HASH_NOMEM as *mut ::core::ffi::c_void;
        }
    } else {
        zv = zend_hash_index_update(ht, h, &raw mut tmp);
    }
    return (*zv).value.ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_update_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    return zend_hash_index_fupdate_ptr(ht, h, pData, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_update_mem(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut p: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    p = if zval_gc_flags((*ht).gc.u.type_info)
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
    memcpy(p, pData, size);
    return zend_hash_index_update_ptr(ht, h, p);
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
unsafe extern "C" fn zend_hash_index_find_ptr(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_index_find(ht, h);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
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
unsafe extern "C" fn zend_get_gc_buffer_add_ht(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut ht: *mut HashTable,
) {
    if php_zend_type_core::flags_any_set(zval_gc_flags((*ht).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
        return;
    }
    if ((*gc_buffer).cur == (*gc_buffer).end) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_get_gc_buffer_grow(gc_buffer);
    }
    let mut __arr: *mut zend_array = ht as *mut zend_array;
    let mut __z: *mut zval = (*gc_buffer).cur;
    (*__z).value.arr = __arr;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    (*gc_buffer).cur = (*gc_buffer).cur.offset(1);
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
unsafe extern "C" fn zend_tmp_string_release(mut tmp: *mut zend_string) {
    if php_zend_type_core::ptr_is_present(tmp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_string_release_ex(tmp as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
}
#[inline(always)]
unsafe extern "C" fn zval_try_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut ret: *mut zend_string = (*op).value.str_0 as *mut zend_string;
        *tmp = ::core::ptr::null_mut::<zend_string>();
        return ret;
    } else {
        *tmp = zval_try_get_string_func(op);
        return *tmp;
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
unsafe extern "C" fn i_zend_is_true(mut op: *const zval) -> bool {
    // pure-Rust line: truthiness logic in forbid php-zend-type-core.
    use php_zend_type_core::{IsTrueDecision, IsTrueInput};
    loop {
        let input = match zval_get_type(op) as ::core::ffi::c_int {
            IS_TRUE => IsTrueInput::True,
            IS_LONG => IsTrueInput::Long((*op).value.lval),
            IS_DOUBLE => IsTrueInput::Double((*op).value.dval),
            IS_STRING => IsTrueInput::Str {
                len: (*(*op).value.str_0).len as usize,
                first: if (*(*op).value.str_0).len == 0 {
                    0
                } else {
                    *(&raw mut (*(*op).value.str_0).val as *mut u8)
                },
            },
            IS_ARRAY => IsTrueInput::Array(zend_hash_num_elements((*op).value.arr)),
            IS_OBJECT => IsTrueInput::Object,
            IS_RESOURCE => IsTrueInput::Resource((*(*op).value.res).handle),
            IS_REFERENCE => IsTrueInput::Reference,
            _ => IsTrueInput::Other,
        };
        match php_zend_type_core::is_true_value(input) {
            IsTrueDecision::Bool(b) => return b,
            IsTrueDecision::NanBool(b) => {
                zend_nan_coerced_to_type_warning(_IS_BOOL as uint8_t);
                return b;
            }
            IsTrueDecision::Object => {
                if ((*(*(*op).value.obj).handlers).cast_object
                    == Some(
                        zend_std_cast_object_tostring
                            as unsafe extern "C" fn(
                                *mut zend_object,
                                *mut zval,
                                ::core::ffi::c_int,
                            ) -> zend_result,
                    )) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return true;
                } else {
                    return zend_object_is_true(op);
                }
            }
            IsTrueDecision::Reference => {
                op = &raw mut (*(*op).value.ref_0).val;
            }
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_string_tolower(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_tolower_ex(str, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_toupper(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_toupper_ex(str, false_0 != 0);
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
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int =
    PHP_STREAM_FREE_CALL_DTOR | PHP_STREAM_FREE_RELEASE_STREAM;
pub const TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PDO_PARAM_FLAGS: ::core::ffi::c_uint = 0xffff0000 as ::core::ffi::c_uint;
pub const PDO_FETCH_FLAGS: ::core::ffi::c_uint = 0xfffffff0 as ::core::ffi::c_uint;
pub const PDO_FETCH_GROUP: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 5 as ::core::ffi::c_uint;
pub const PDO_FETCH_UNIQUE: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_uint;
pub const PDO_FETCH_CLASSTYPE: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 7 as ::core::ffi::c_uint;
pub const PDO_FETCH_PROPS_LATE: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 8 as ::core::ffi::c_uint;
pub const PDO_FETCH_SERIALIZE: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 9 as ::core::ffi::c_uint;
pub const PDO_FIRST_INVALID_FLAG: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 10 as ::core::ffi::c_uint;
pub const PDO_ERR_NONE: [::core::ffi::c_char; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"00000\0") };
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
#[inline]
unsafe extern "C" fn php_pdo_row_fetch_object(mut obj: *mut zend_object) -> *mut pdo_row_t {
    return (obj as *mut ::core::ffi::c_char).offset(-(8 as ::core::ffi::c_ulong as isize))
        as *mut pdo_row_t;
}
#[inline]
unsafe extern "C" fn rewrite_name_to_position(
    mut stmt: *mut pdo_stmt_t,
    mut param: *mut pdo_bound_param_data,
) -> bool {
    if php_zend_type_core::ptr_is_present((*stmt).bound_param_map.is_null()) {
        let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut position: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if php_zend_type_core::ptr_is_present((*stmt).named_rewrite_template.is_null()) {
            return 1 as ::core::ffi::c_int != 0;
        }
        if php_zend_type_core::ptr_is_absent((*param).name.is_null()) {
            name = zend_hash_index_find_ptr((*stmt).bound_param_map, (*param).paramno as zend_ulong)
                as *mut zend_string;
            if php_zend_type_core::ptr_is_present(name.is_null()) {
                (*param).name = zend_string_copy(name as *mut zend_string) as *mut zend_string;
                return 1 as ::core::ffi::c_int != 0;
            }
            pdo_raise_impl_error(
                (*stmt).dbh,
                stmt,
                b"HY093\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                b"parameter was not defined\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return 0 as ::core::ffi::c_int != 0;
        }
        let mut __ht: *const HashTable = (*stmt).bound_param_map;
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
                name = (*_z).value.ptr as *mut zend_string;
                if !zend_string_equals(name, (*param).name) {
                    position += 1;
                } else {
                    if php_zend_type_core::value_is_nonnegative((*param).paramno) {
                        pdo_raise_impl_error(
                            (*stmt).dbh,
                            stmt,
                            b"IM001\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            b"PDO refuses to handle repeating the same :named parameter for multiple positions with this driver, as it might be unsafe to do so.  Consider using a separate name for each parameter instead\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        return false_0 != 0;
                    }
                    (*param).paramno = position as zend_long;
                    return 1 as ::core::ffi::c_int != 0;
                }
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
        pdo_raise_impl_error(
            (*stmt).dbh,
            stmt,
            b"HY093\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"parameter was not defined\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn pdo_stmt_disallow_reentrant_param_event(mut stmt: *mut pdo_stmt_t) -> bool {
    if ((*stmt).in_param_event() != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot modify a PDOStatement while parameter hooks are running\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn dispatch_param_event(
    mut stmt: *mut pdo_stmt_t,
    mut event_type: pdo_param_event,
) -> bool {
    let mut ret: bool = 1 as ::core::ffi::c_int != 0;
    let mut is_param: bool = 1 as ::core::ffi::c_int != 0;
    let mut param: *mut pdo_bound_param_data = ::core::ptr::null_mut::<pdo_bound_param_data>();
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    if (*(*stmt).dbh).skip_param_evt as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << event_type as ::core::ffi::c_uint
        != 0
    {
        return 1 as ::core::ffi::c_int != 0;
    }
    if (*(*stmt).methods).param_hook.is_none() {
        return 1 as ::core::ffi::c_int != 0;
    }
    (*stmt).set_in_param_event(1 as uint16_t as uint16_t);
    ht = (*stmt).bound_params;
    loop {
        if php_zend_type_core::ptr_is_present(ht.is_null()) {
            let mut __ht: *const HashTable = ht;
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
                    param = (*_z).value.ptr as *mut pdo_bound_param_data;
                    if (*(*stmt).methods)
                        .param_hook
                        .expect("non-null function pointer")(
                        stmt, param, event_type
                    ) == 0
                    {
                        ret = 0 as ::core::ffi::c_int != 0;
                        break;
                    }
                }
                _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
                _count = _count.wrapping_sub(1);
            }
        }
        if !(php_zend_type_core::value_is_nonzero(ret as ::core::ffi::c_int) && php_zend_type_core::value_is_nonzero(is_param as ::core::ffi::c_int)) {
            break;
        }
        ht = (*stmt).bound_columns;
        is_param = 0 as ::core::ffi::c_int != 0;
    }
    (*stmt).set_in_param_event(0 as uint16_t as uint16_t);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn pdo_stmt_describe_columns(mut stmt: *mut pdo_stmt_t) -> bool {
    let mut col: ::core::ffi::c_int = 0;
    (*stmt).columns = _ecalloc(
        (*stmt).column_count as size_t,
        ::core::mem::size_of::<pdo_column_data>() as size_t,
    ) as *mut pdo_column_data;
    col = 0 as ::core::ffi::c_int;
    while (col as int32_t) < (*stmt).column_count {
        if (*(*stmt).methods)
            .describer
            .expect("non-null function pointer")(stmt, col)
            == 0
        {
            return false_0 != 0;
        }
        if (*(*stmt).dbh).native_case as ::core::ffi::c_int
            != (*(*stmt).dbh).desired_case as ::core::ffi::c_int
            && (*(*stmt).dbh).desired_case as ::core::ffi::c_int
                != PDO_CASE_NATURAL as ::core::ffi::c_int
        {
            let mut orig_name: *mut zend_string = (*(*stmt).columns.offset(col as isize)).name;
            match (*(*stmt).dbh).desired_case as ::core::ffi::c_int {
                2 => {
                    let ref mut fresh5 = (*(*stmt).columns.offset(col as isize)).name;
                    *fresh5 = zend_string_tolower(orig_name);
                    zend_string_release(orig_name as *mut zend_string);
                }
                1 => {
                    let ref mut fresh6 = (*(*stmt).columns.offset(col as isize)).name;
                    *fresh6 = zend_string_toupper(orig_name);
                    zend_string_release(orig_name as *mut zend_string);
                }
                _ => {
                    unreachable!();
                }
            }
        }
        if php_zend_type_core::ptr_is_present((*stmt).bound_columns.is_null()) {
            let mut param: *mut pdo_bound_param_data =
                ::core::ptr::null_mut::<pdo_bound_param_data>();
            param = zend_hash_find_ptr(
                (*stmt).bound_columns,
                (*(*stmt).columns.offset(col as isize)).name as *mut zend_string,
            ) as *mut pdo_bound_param_data;
            if php_zend_type_core::ptr_is_present(param.is_null()) {
                (*param).paramno = col as zend_long;
            }
        }
        col += 1;
    }
    return true_0 != 0;
}
unsafe extern "C" fn pdo_stmt_reset_columns(mut stmt: *mut pdo_stmt_t) {
    if php_zend_type_core::ptr_is_present((*stmt).columns.is_null()) {
        let mut i: ::core::ffi::c_int = 0;
        let mut cols: *mut pdo_column_data = (*stmt).columns;
        i = 0 as ::core::ffi::c_int;
        while (i as int32_t) < (*stmt).column_count {
            if !(*cols.offset(i as isize)).name.is_null() {
                zend_string_release_ex(
                    (*cols.offset(i as isize)).name as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
            }
            i += 1;
        }
        _efree((*stmt).columns as *mut ::core::ffi::c_void);
    }
    (*stmt).columns = ::core::ptr::null_mut::<pdo_column_data>();
    (*stmt).column_count = 0 as ::core::ffi::c_int as int32_t;
}
#[no_mangle]
pub unsafe extern "C" fn php_pdo_stmt_set_column_count(
    mut stmt: *mut pdo_stmt_t,
    mut new_count: ::core::ffi::c_int,
) {
    if php_zend_type_core::ptr_is_absent((*stmt).columns.is_null()) {
        (*stmt).column_count = new_count as int32_t;
        return;
    }
    if new_count as int32_t == (*stmt).column_count {
        return;
    }
    pdo_stmt_reset_columns(stmt);
    (*stmt).column_count = new_count as int32_t;
}
unsafe extern "C" fn pdo_get_lazy_object(mut stmt: *mut pdo_stmt_t, mut return_value: *mut zval) {
    if php_zend_type_core::ptr_is_absent((*stmt).lazy_object_ref.is_null()) {
        let mut row: *mut pdo_row_t =
            zend_object_alloc(::core::mem::size_of::<pdo_row_t>() as size_t, pdo_row_ce)
                as *mut pdo_row_t;
        (*row).stmt = stmt;
        zend_object_std_init(&raw mut (*row).std, pdo_row_ce);
        object_properties_init(&raw mut (*row).std, pdo_row_ce);
        (*stmt).lazy_object_ref = &raw mut (*row).std;
        zend_gc_addref(&raw mut (*stmt).std.gc);
        zend_gc_delref(&raw mut (*row).std.gc);
    }
    let mut __z: *mut zval = return_value;
    let mut __o: *mut zend_object = (*stmt).lazy_object_ref;
    zend_gc_addref(&raw mut (*__o).gc);
    (*__z).value.obj = __o as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
}
unsafe extern "C" fn param_dtor(mut el: *mut zval) {
    let mut param: *mut pdo_bound_param_data = (*el).value.ptr as *mut pdo_bound_param_data;
    if (*(*(*param).stmt).methods).param_hook.is_some() {
        (*(*(*param).stmt).methods)
            .param_hook
            .expect("non-null function pointer")((*param).stmt, param, PDO_PARAM_EVT_FREE);
    }
    if php_zend_type_core::ptr_is_present((*param).name.is_null()) {
        zend_string_release_ex(
            (*param).name as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
    if !(zval_get_type(&raw mut (*param).parameter) as ::core::ffi::c_int == IS_UNDEF) {
        zval_ptr_dtor(&raw mut (*param).parameter);
        (*param).parameter.u1.type_info = IS_UNDEF as uint32_t;
    }
    if !(zval_get_type(&raw mut (*param).driver_params) as ::core::ffi::c_int == IS_UNDEF) {
        zval_ptr_dtor(&raw mut (*param).driver_params);
    }
    _efree(param as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn really_register_bound_param(
    mut param: *mut pdo_bound_param_data,
    mut stmt: *mut pdo_stmt_t,
    mut is_param: bool,
) -> bool {
    let mut hash: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut parameter: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut pparam: *mut pdo_bound_param_data = ::core::ptr::null_mut::<pdo_bound_param_data>();
    hash = if php_zend_type_core::value_is_nonzero(is_param as ::core::ffi::c_int) {
        (*stmt).bound_params
    } else {
        (*stmt).bound_columns
    };
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        hash = (if 0 != 0 {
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
            hash,
            13 as uint32_t,
            Some(param_dtor as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
        if is_param {
            (*stmt).bound_params = hash;
        } else {
            (*stmt).bound_columns = hash;
        }
    }
    if !(zval_get_type(&raw mut (*param).parameter) as ::core::ffi::c_int == IS_REFERENCE) {
        parameter = &raw mut (*param).parameter;
    } else {
        parameter = &raw mut (*(*param).parameter.value.ref_0).val as *mut zval;
    }
    if (*param).param_type as ::core::ffi::c_uint & !PDO_PARAM_FLAGS
        == PDO_PARAM_STR as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::value_is_nonpositive((*param).max_value_len)
        && !(zval_get_type(parameter) as ::core::ffi::c_int == IS_NULL)
    {
        if !try_convert_to_string(parameter as *mut zval) {
            return 0 as ::core::ffi::c_int != 0;
        }
    } else if (*param).param_type as ::core::ffi::c_uint & !PDO_PARAM_FLAGS
        == PDO_PARAM_INT as ::core::ffi::c_int as ::core::ffi::c_uint
        && (zval_get_type(parameter) as ::core::ffi::c_int == IS_FALSE
            || zval_get_type(parameter) as ::core::ffi::c_int == IS_TRUE)
    {
        convert_to_long(parameter as *mut zval);
    } else if (*param).param_type as ::core::ffi::c_uint & !PDO_PARAM_FLAGS
        == PDO_PARAM_BOOL as ::core::ffi::c_int as ::core::ffi::c_uint
        && zval_get_type(parameter) as ::core::ffi::c_int == IS_LONG
    {
        convert_to_boolean(parameter as *mut zval);
    }
    (*param).stmt = stmt;
    (*param).is_param = is_param as ::core::ffi::c_int;
    if !is_param && php_zend_type_core::ptr_is_present((*param).name.is_null()) && php_zend_type_core::ptr_is_present((*stmt).columns.is_null()) {
        let mut i: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        while (i as int32_t) < (*stmt).column_count {
            if zend_string_equals((*(*stmt).columns.offset(i as isize)).name, (*param).name) {
                (*param).paramno = i as zend_long;
                break;
            } else {
                i += 1;
            }
        }
        if (*param).paramno == -(1 as ::core::ffi::c_int) as zend_long {
            let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            zend_spprintf(
                &raw mut tmp,
                0 as size_t,
                b"Did not find column name '%s' in the defined columns; it will not be bound\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*param).name).val as *mut ::core::ffi::c_char,
            );
            pdo_raise_impl_error(
                (*stmt).dbh,
                stmt,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                tmp,
            );
            _efree(tmp as *mut ::core::ffi::c_void);
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    if php_zend_type_core::ptr_is_present((*param).name.is_null()) {
        if php_zend_type_core::value_is_nonzero(is_param as ::core::ffi::c_int)
            && *(&raw mut (*(*param).name).val as *mut ::core::ffi::c_char)
                .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != ':' as i32
        {
            let mut temp: *mut zend_string = zend_string_alloc(
                (*(*param).name).len.wrapping_add(1 as size_t),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            *(&raw mut (*temp).val as *mut ::core::ffi::c_char)
                .offset(0 as ::core::ffi::c_int as isize) = ':' as i32 as ::core::ffi::c_char;
            memmove(
                (&raw mut (*temp).val as *mut ::core::ffi::c_char)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                &raw mut (*(*param).name).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (*(*param).name).len.wrapping_add(1 as size_t),
            );
            (*param).name = temp;
        } else {
            (*param).name = zend_string_init(
                &raw mut (*(*param).name).val as *mut ::core::ffi::c_char,
                (*(*param).name).len,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
        }
    }
    if php_zend_type_core::value_is_nonzero(is_param as ::core::ffi::c_int) && !rewrite_name_to_position(stmt, param) {
        if php_zend_type_core::ptr_is_present((*param).name.is_null()) {
            zend_string_release_ex(
                (*param).name as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            (*param).name = ::core::ptr::null_mut::<zend_string>();
        }
        return 0 as ::core::ffi::c_int != 0;
    }
    if (*(*stmt).methods).param_hook.is_some() {
        if (*(*stmt).methods)
            .param_hook
            .expect("non-null function pointer")(stmt, param, PDO_PARAM_EVT_NORMALIZE)
            == 0
        {
            if strcmp(
                &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
                PDO_ERR_NONE.as_ptr(),
            ) != 0 as ::core::ffi::c_int
            {
                pdo_handle_error((*stmt).dbh, stmt);
            }
            if php_zend_type_core::ptr_is_present((*param).name.is_null()) {
                zend_string_release_ex(
                    (*param).name as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                (*param).name = ::core::ptr::null_mut::<zend_string>();
            }
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    if php_zend_type_core::value_is_nonnegative((*param).paramno) {
        zend_hash_index_del(hash, (*param).paramno as zend_ulong);
    }
    if php_zend_type_core::ptr_is_present((*param).name.is_null()) {
        pparam = zend_hash_update_mem(
            hash,
            (*param).name as *mut zend_string,
            param as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<pdo_bound_param_data>() as size_t,
        ) as *mut pdo_bound_param_data;
    } else {
        pparam = zend_hash_index_update_mem(
            hash,
            (*param).paramno as zend_ulong,
            param as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<pdo_bound_param_data>() as size_t,
        ) as *mut pdo_bound_param_data;
    }
    if (*(*stmt).methods).param_hook.is_some() {
        if (*(*stmt).methods)
            .param_hook
            .expect("non-null function pointer")(stmt, pparam, PDO_PARAM_EVT_ALLOC)
            == 0
        {
            if strcmp(
                &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
                PDO_ERR_NONE.as_ptr(),
            ) != 0 as ::core::ffi::c_int
            {
                pdo_handle_error((*stmt).dbh, stmt);
            }
            if php_zend_type_core::ptr_is_present((*pparam).name.is_null()) {
                zend_hash_del(hash, (*pparam).name as *mut zend_string);
            } else {
                zend_hash_index_del(hash, (*pparam).paramno as zend_ulong);
            }
            (*param).driver_params.u1.type_info = IS_UNDEF as uint32_t;
            (*param).parameter.u1.type_info = IS_UNDEF as uint32_t;
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDOStatement_execute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut input_params: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ret: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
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
                current_block_42 = 2122094917359643297;
            } else {
                current_block_42 = 11584701595673473500;
            }
        } else {
            current_block_42 = 11584701595673473500;
        }
        match current_block_42 {
            2122094917359643297 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_array(
                    _arg,
                    &raw mut input_params,
                    1 as ::core::ffi::c_int != 0,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut stmt: *mut pdo_stmt_t =
        php_pdo_stmt_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*stmt).dbh.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    if !pdo_stmt_disallow_reentrant_param_event(stmt) {
        return;
    }
    if php_zend_type_core::value_is_nonzero((*stmt).executed() as ::core::ffi::c_int) && (*(*stmt).methods).cursor_closer.is_some() {
        (*(*stmt).methods)
            .cursor_closer
            .expect("non-null function pointer")(stmt);
    }
    (*stmt).set_execute_incomplete(1 as uint16_t as uint16_t);
    memcpy(
        &raw mut (*stmt).error_code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    if php_zend_type_core::ptr_is_present(input_params.is_null()) {
        let mut param: pdo_bound_param_data = pdo_bound_param_data {
            parameter: _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            },
            driver_params: _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            },
            paramno: 0,
            name: ::core::ptr::null_mut::<zend_string>(),
            max_value_len: 0,
            driver_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            stmt: ::core::ptr::null_mut::<pdo_stmt_t>(),
            param_type: PDO_PARAM_NULL,
            is_param: 0,
        };
        let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut num_index: zend_ulong = 0;
        if php_zend_type_core::ptr_is_present((*stmt).bound_params.is_null()) {
            zend_hash_destroy((*stmt).bound_params);
            if 0 != 0 {
                if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                    _efree_8((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                    _efree_16((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                    _efree_24((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                    _efree_32((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                    _efree_40((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                    _efree_48((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                    _efree_56((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                    _efree_64((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                    _efree_80((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                    _efree_96((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                    _efree_112((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                    _efree_128((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                    _efree_160((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                    _efree_192((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                    _efree_224((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                    _efree_256((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                    _efree_320((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                    _efree_384((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                    _efree_448((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                    _efree_512((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                    _efree_640((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                    _efree_768((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                    _efree_896((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                    _efree_1024((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                    _efree_1280((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                    _efree_1536((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                    _efree_1792((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                    _efree_2048((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                    _efree_2560((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                    _efree_3072((*stmt).bound_params as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                    _efree_large(
                        (*stmt).bound_params as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<HashTable>() as size_t,
                    );
                } else {
                    _efree_huge(
                        (*stmt).bound_params as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<HashTable>() as size_t,
                    );
                }
            } else {
                _efree((*stmt).bound_params as *mut ::core::ffi::c_void);
            }
            (*stmt).bound_params = ::core::ptr::null_mut::<HashTable>();
        }
        let mut __ht: *const HashTable = (*input_params).value.arr;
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
        let mut __z_0: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize)
            as *mut zval;
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z_0;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z_0 = __z_0.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z_0 as *mut Bucket;
                __z_0 = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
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
                num_index = __h;
                key = __key;
                tmp = _z;
                memset(
                    &raw mut param as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<pdo_bound_param_data>() as size_t,
                );
                if php_zend_type_core::ptr_is_present(key.is_null()) {
                    param.name = key;
                    param.paramno = -(1 as ::core::ffi::c_int) as zend_long;
                } else {
                    param.paramno = num_index as zend_long;
                }
                param.param_type = PDO_PARAM_STR;
                let mut _z1: *mut zval = &raw mut param.parameter;
                let mut _z2: *const zval = tmp;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc).gc);
                }
                if !really_register_bound_param(&raw mut param, stmt, 1 as ::core::ffi::c_int != 0)
                {
                    if !(zval_get_type(&raw mut param.parameter) as ::core::ffi::c_int == IS_UNDEF)
                    {
                        zval_ptr_dtor(&raw mut param.parameter);
                    }
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
            }
            _count = _count.wrapping_sub(1);
        }
    }
    if PDO_PLACEHOLDER_NONE as ::core::ffi::c_int
        == (*stmt).supports_placeholders() as ::core::ffi::c_int
    {
        if php_zend_type_core::ptr_is_present((*stmt).active_query_string.is_null()) {
            zend_string_release((*stmt).active_query_string as *mut zend_string);
            (*stmt).active_query_string = ::core::ptr::null_mut::<zend_string>();
        }
        ret = pdo_parse_params(
            stmt,
            (*stmt).query_string,
            &raw mut (*stmt).active_query_string,
        );
        if ret == 0 as ::core::ffi::c_int {
            (*stmt).active_query_string =
                zend_string_copy((*stmt).query_string as *mut zend_string) as *mut zend_string;
            ret = 1 as ::core::ffi::c_int;
        } else if ret == -(1 as ::core::ffi::c_int) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    } else if !dispatch_param_event(stmt, PDO_PARAM_EVT_EXEC_PRE) {
        if strcmp(
            &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0 as ::core::ffi::c_int
        {
            pdo_handle_error((*stmt).dbh, stmt);
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if (*(*stmt).methods)
        .executer
        .expect("non-null function pointer")(stmt)
        != 0
    {
        (*stmt).set_execute_incomplete(0 as uint16_t as uint16_t);
        if (*stmt).executed() == 0 {
            if (*(*stmt).dbh).alloc_own_columns() as ::core::ffi::c_int != 0
                && php_zend_type_core::ptr_is_absent((*stmt).columns.is_null())
            {
                ret = pdo_stmt_describe_columns(stmt) as ::core::ffi::c_int;
            }
            (*stmt).set_executed(1 as uint16_t as uint16_t);
        }
        if php_zend_type_core::value_is_nonzero(ret) && !dispatch_param_event(stmt, PDO_PARAM_EVT_EXEC_POST) {
            if strcmp(
                &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
                PDO_ERR_NONE.as_ptr(),
            ) != 0 as ::core::ffi::c_int
            {
                pdo_handle_error((*stmt).dbh, stmt);
            }
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        (*return_value).u1.type_info = (if php_zend_type_core::value_is_nonzero(ret) { IS_TRUE } else { IS_FALSE }) as uint32_t;
        return;
    }
    if strcmp(
        &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
        PDO_ERR_NONE.as_ptr(),
    ) != 0 as ::core::ffi::c_int
    {
        pdo_handle_error((*stmt).dbh, stmt);
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[inline]
unsafe extern "C" fn fetch_value(
    mut stmt: *mut pdo_stmt_t,
    mut dest: *mut zval,
    mut colno: ::core::ffi::c_int,
    mut type_override: *mut pdo_param_type,
) {
    if colno < 0 as ::core::ffi::c_int {
        zend_value_error(
            b"Column index must be greater than or equal to 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*dest).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    if colno as int32_t >= (*stmt).column_count {
        zend_value_error(b"Invalid column index\0" as *const u8 as *const ::core::ffi::c_char);
        (*dest).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    (*dest).u1.type_info = IS_NULL as uint32_t;
    (*(*stmt).methods)
        .get_col
        .expect("non-null function pointer")(stmt, colno, dest, type_override);
    if zval_get_type(dest) as ::core::ffi::c_int == IS_STRING
        && (*(*dest).value.str_0).len == 0 as size_t
        && (*(*stmt).dbh).oracle_nulls as ::core::ffi::c_int
            == PDO_NULL_EMPTY_STRING as ::core::ffi::c_int
    {
        zval_ptr_dtor_str(dest as *mut zval);
        (*dest).u1.type_info = IS_NULL as uint32_t;
    }
    let mut pdo_param_str: pdo_param_type = PDO_PARAM_STR;
    if (*(*stmt).dbh).stringify() {
        type_override = &raw mut pdo_param_str;
    }
    if php_zend_type_core::ptr_is_present(type_override.is_null()) && zval_get_type(dest) as ::core::ffi::c_int != IS_NULL {
        match *type_override as ::core::ffi::c_uint {
            1 => {
                convert_to_long(dest as *mut zval);
            }
            5 => {
                convert_to_boolean(dest as *mut zval);
            }
            2 => {
                if zval_get_type(dest) as ::core::ffi::c_int == IS_FALSE {
                    zval_ptr_dtor_nogc(dest as *mut zval);
                    let mut __z: *mut zval = dest;
                    let mut __s: *mut zend_string = zend_one_char_string['0' as i32 as usize];
                    (*__z).value.str_0 = __s as *mut zend_string;
                    (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                } else if zval_get_type(dest) as ::core::ffi::c_int == IS_RESOURCE {
                    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
                    stream = zend_fetch_resource2_ex(
                        dest,
                        b"stream\0" as *const u8 as *const ::core::ffi::c_char,
                        php_file_le_stream(),
                        php_file_le_pstream(),
                    ) as *mut php_stream;
                    let mut str: *mut zend_string = _php_stream_copy_to_mem(
                        stream,
                        -(1 as ::core::ffi::c_int) as size_t,
                        0 as ::core::ffi::c_int != 0,
                    );
                    zval_ptr_dtor_nogc(dest as *mut zval);
                    if php_zend_type_core::ptr_is_absent(str.is_null()) {
                        let mut __z_0: *mut zval = dest;
                        let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
                        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                    } else {
                        let mut __z_1: *mut zval = dest;
                        let mut __s_1: *mut zend_string = str;
                        (*__z_1).value.str_0 = __s_1 as *mut zend_string;
                        (*__z_1).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_1).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                        {
                            IS_INTERNED_STRING_EX
                        } else {
                            IS_STRING_EX
                        }) as uint32_t;
                    }
                } else if zval_get_type(dest) as ::core::ffi::c_int != IS_STRING {
                    _convert_to_string(dest as *mut zval);
                }
            }
            0 => {
                convert_to_null(dest as *mut zval);
            }
            3 => {
                if zval_get_type(dest) as ::core::ffi::c_int == IS_STRING {
                    let mut stream_0: *mut php_stream = _php_stream_memory_open(
                        0x1 as ::core::ffi::c_int,
                        (*dest).value.str_0 as *mut zend_string,
                    );
                    zval_ptr_dtor_str(dest as *mut zval);
                    let mut __z_2: *mut zval = dest;
                    (*__z_2).value.res = (*stream_0).res;
                    (*__z_2).u1.type_info = IS_RESOURCE_EX as uint32_t;
                    (*stream_0).set___exposed(1 as uint16_t as uint16_t);
                }
            }
            _ => {}
        }
    }
    if zval_get_type(dest) as ::core::ffi::c_int == IS_NULL
        && (*(*stmt).dbh).oracle_nulls as ::core::ffi::c_int
            == PDO_NULL_TO_STRING as ::core::ffi::c_int
    {
        let mut __z_3: *mut zval = dest;
        let mut __s_2: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_3).value.str_0 = __s_2 as *mut zend_string;
        (*__z_3).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    }
}
unsafe extern "C" fn do_fetch_common(
    mut stmt: *mut pdo_stmt_t,
    mut ori: pdo_fetch_orientation,
    mut offset: zend_long,
) -> bool {
    if (*stmt).executed() == 0 || php_zend_type_core::value_is_nonzero((*stmt).execute_incomplete() as ::core::ffi::c_int) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if !dispatch_param_event(stmt, PDO_PARAM_EVT_FETCH_PRE) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if (*(*stmt).methods)
        .fetcher
        .expect("non-null function pointer")(stmt, ori, offset)
        == 0
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    if php_zend_type_core::ptr_is_absent((*stmt).columns.is_null()) && !pdo_stmt_describe_columns(stmt) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if !dispatch_param_event(stmt, PDO_PARAM_EVT_FETCH_POST) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if php_zend_type_core::ptr_is_present((*stmt).bound_columns.is_null()) {
        let mut param: *mut pdo_bound_param_data = ::core::ptr::null_mut::<pdo_bound_param_data>();
        let mut __ht: *const HashTable = (*stmt).bound_columns;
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
                param = (*_z).value.ptr as *mut pdo_bound_param_data;
                if php_zend_type_core::value_is_nonnegative((*param).paramno) {
                    if zval_get_type(&raw mut (*param).parameter) as ::core::ffi::c_int
                        == IS_REFERENCE
                    {
                        zval_ptr_dtor(&raw mut (*(*param).parameter.value.ref_0).val);
                        fetch_value(
                            stmt,
                            &raw mut (*(*param).parameter.value.ref_0).val,
                            (*param).paramno as ::core::ffi::c_int,
                            &raw mut (*param).param_type,
                        );
                    }
                }
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn pdo_do_key_pair_fetch(
    mut stmt: *mut pdo_stmt_t,
    mut ori: pdo_fetch_orientation,
    mut offset: zend_long,
    mut container: *mut HashTable,
) -> bool {
    if !do_fetch_common(stmt, ori, offset) {
        return false_0 != 0;
    }
    if (*stmt).column_count != 2 as int32_t {
        pdo_raise_impl_error(
            (*stmt).dbh,
            stmt,
            b"HY000\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            b"PDO::FETCH_KEY_PAIR fetch mode requires the result set to contain exactly 2 columns.\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    let mut key: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut val: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    fetch_value(
        stmt,
        &raw mut key,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<pdo_param_type>(),
    );
    fetch_value(
        stmt,
        &raw mut val,
        1 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<pdo_param_type>(),
    );
    if zval_get_type(&raw mut key) as ::core::ffi::c_int == IS_LONG {
        zend_hash_index_update(container, key.value.lval as zend_ulong, &raw mut val);
    } else {
        if zval_get_type(&raw mut key) as ::core::ffi::c_int != IS_STRING {
            _convert_to_string(&raw mut key);
        }
        zend_symtable_update(container, key.value.str_0 as *mut zend_string, &raw mut val);
    }
    zval_ptr_dtor(&raw mut key);
    return true_0 != 0;
}
unsafe extern "C" fn pdo_call_fetch_object_constructor(
    mut constructor: *mut zend_function,
    mut ctor_args: *mut HashTable,
    mut return_value: *mut zval,
) -> bool {
    let mut retval_constructor_call: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut fci: zend_fcall_info = _zend_fcall_info {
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
    fci.size = ::core::mem::size_of::<zend_fcall_info>() as usize as size_t;
    fci.object = (*return_value).value.obj as *mut zend_object;
    fci.retval = &raw mut retval_constructor_call;
    fci.named_params = ctor_args;
    let mut fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: constructor,
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: (*(*return_value).value.obj).ce as *mut zend_class_entry,
        object: (*return_value).value.obj as *mut zend_object,
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    zend_call_function(&raw mut fci, &raw mut fcc);
    let mut failed: bool =
        zval_get_type(&raw mut retval_constructor_call) as ::core::ffi::c_int == IS_UNDEF;
    zval_ptr_dtor(&raw mut retval_constructor_call);
    return failed;
}
unsafe extern "C" fn do_fetch(
    mut stmt: *mut pdo_stmt_t,
    mut return_value: *mut zval,
    mut how: pdo_fetch_type,
    mut ori: pdo_fetch_orientation,
    mut offset: zend_long,
    mut group_key: *mut zval,
) -> bool {
    let mut current_block: u64;
    let mut flags: ::core::ffi::c_int = 0;
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut ctor_arguments: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut column_index_to_fetch: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut fetch_function_params: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut fetch_function_param_num: uint32_t = 0 as uint32_t;
    if how as ::core::ffi::c_uint
        == PDO_FETCH_USE_DEFAULT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        how = (*stmt).default_fetch_type;
    }
    flags = (how as ::core::ffi::c_uint & PDO_FETCH_FLAGS) as ::core::ffi::c_int;
    how = (how as ::core::ffi::c_uint & !PDO_FETCH_FLAGS) as pdo_fetch_type;
    if !do_fetch_common(stmt, ori, offset) {
        return false_0 != 0;
    }
    if how as ::core::ffi::c_uint == PDO_FETCH_BOUND as ::core::ffi::c_int as ::core::ffi::c_uint {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return true_0 != 0;
    }
    if how as ::core::ffi::c_uint == PDO_FETCH_LAZY as ::core::ffi::c_int as ::core::ffi::c_uint {
        pdo_get_lazy_object(stmt, return_value);
        return true_0 != 0;
    }
    if how as ::core::ffi::c_uint == PDO_FETCH_COLUMN as ::core::ffi::c_int as ::core::ffi::c_uint {
        let mut colno: ::core::ffi::c_int = (*stmt).fetch.column;
        if flags as ::core::ffi::c_uint & (PDO_FETCH_GROUP | PDO_FETCH_UNIQUE) != 0
            && (*stmt).fetch.column == -(1 as ::core::ffi::c_int)
        {
            colno = 1 as ::core::ffi::c_int;
        }
        if colno < 0 as ::core::ffi::c_int {
            zend_value_error(
                b"Column index must be greater than or equal to 0\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return false_0 != 0;
        }
        if colno as int32_t >= (*stmt).column_count {
            zend_value_error(b"Invalid column index\0" as *const u8 as *const ::core::ffi::c_char);
            return false_0 != 0;
        }
        if flags as ::core::ffi::c_uint == PDO_FETCH_GROUP
            && (*stmt).fetch.column == -(1 as ::core::ffi::c_int)
        {
            fetch_value(
                stmt,
                return_value,
                1 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<pdo_param_type>(),
            );
        } else if flags as ::core::ffi::c_uint == PDO_FETCH_GROUP && php_zend_type_core::value_is_nonzero(colno) {
            fetch_value(
                stmt,
                return_value,
                0 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<pdo_param_type>(),
            );
        } else {
            fetch_value(
                stmt,
                return_value,
                colno,
                ::core::ptr::null_mut::<pdo_param_type>(),
            );
        }
        if php_zend_type_core::ptr_is_present(group_key.is_null()) {
            if flags as ::core::ffi::c_uint == PDO_FETCH_GROUP
                && (*stmt).fetch.column > 0 as ::core::ffi::c_int
            {
                fetch_value(
                    stmt,
                    group_key,
                    colno,
                    ::core::ptr::null_mut::<pdo_param_type>(),
                );
            } else {
                fetch_value(
                    stmt,
                    group_key,
                    0 as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<pdo_param_type>(),
                );
            }
            if zval_get_type(group_key) as ::core::ffi::c_int != IS_STRING {
                _convert_to_string(group_key as *mut zval);
            }
        }
        return true_0 != 0;
    }
    (*stmt).set_in_fetch(true_0 as uint16_t as uint16_t);
    match how as ::core::ffi::c_uint {
        0 | 2 | 4 | 3 | 11 => {
            if php_zend_type_core::ptr_is_absent(group_key.is_null()) {
                let mut __arr: *mut zend_array = if 0 != 0 {
                    if (*stmt).column_count as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array((*stmt).column_count as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array((*stmt).column_count as uint32_t) as *mut zend_array
                };
                let mut __z: *mut zval = return_value;
                (*__z).value.arr = __arr as *mut zend_array;
                (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
            } else {
                let mut __arr_0: *mut zend_array = if 0 != 0 {
                    if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                };
                let mut __z_0: *mut zval = return_value;
                (*__z_0).value.arr = __arr_0 as *mut zend_array;
                (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
            }
            current_block = 3634396408142324656;
        }
        5 => {
            ce = zend_standard_class_def as *mut zend_class_entry;
            object_init(return_value);
            current_block = 3634396408142324656;
        }
        8 => {
            ce = (*stmt).fetch.cls.ce;
            if php_zend_type_core::flags_any_set(flags as ::core::ffi::c_uint, PDO_FETCH_CLASSTYPE) {
                let mut ce_name_from_column: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let fresh3 = column_index_to_fetch;
                column_index_to_fetch = column_index_to_fetch + 1;
                fetch_value(
                    stmt,
                    &raw mut ce_name_from_column,
                    fresh3,
                    ::core::ptr::null_mut::<pdo_param_type>(),
                );
                if zval_get_type(&raw mut ce_name_from_column) as ::core::ffi::c_int == IS_STRING {
                    ce = zend_lookup_class(ce_name_from_column.value.str_0 as *mut zend_string);
                }
                if php_zend_type_core::ptr_is_absent(ce.is_null()) {
                    ce = zend_standard_class_def as *mut zend_class_entry;
                }
                zval_ptr_dtor(&raw mut ce_name_from_column);
                current_block = 1868291631715963762;
            } else if php_zend_type_core::ptr_is_absent(ce.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                pdo_raise_impl_error(
                    (*stmt).dbh,
                    stmt,
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    b"No fetch class specified\0" as *const u8 as *const ::core::ffi::c_char,
                );
                current_block = 14960403409846511386;
            } else {
                current_block = 1868291631715963762;
            }
            match current_block {
                14960403409846511386 => {}
                _ => {
                    ctor_arguments = (*stmt).fetch.cls.ctor_args;
                    if php_zend_type_core::flags_any_set(flags as ::core::ffi::c_uint, PDO_FETCH_SERIALIZE) {
                        if (*ce).unserialize.is_none() {
                            pdo_raise_impl_error(
                                (*stmt).dbh,
                                stmt,
                                b"HY000\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                b"cannot unserialize class\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            current_block = 14960403409846511386;
                        } else {
                            current_block = 3634396408142324656;
                        }
                    } else if (object_init_ex(return_value, ce) as ::core::ffi::c_int
                        != SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        current_block = 14960403409846511386;
                    } else if php_zend_type_core::ptr_is_present((*ce).constructor.is_null())
                        && php_zend_type_core::flags_any_set(flags as ::core::ffi::c_uint, PDO_FETCH_PROPS_LATE)
                    {
                        let mut failed: bool = pdo_call_fetch_object_constructor(
                            (*ce).constructor as *mut zend_function,
                            ctor_arguments,
                            return_value,
                        );
                        if failed as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            zval_ptr_dtor(return_value as *mut zval);
                            current_block = 14960403409846511386;
                        } else {
                            current_block = 3634396408142324656;
                        }
                    } else {
                        current_block = 3634396408142324656;
                    }
                }
            }
        }
        9 => {
            if php_zend_type_core::ptr_is_absent((*stmt).fetch.into.is_null()) {
                pdo_raise_impl_error(
                    (*stmt).dbh,
                    stmt,
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    b"No fetch-into object specified.\0" as *const u8 as *const ::core::ffi::c_char,
                );
                current_block = 14960403409846511386;
            } else {
                let mut __z_1: *mut zval = return_value;
                let mut __o: *mut zend_object = (*stmt).fetch.into;
                zend_gc_addref(&raw mut (*__o).gc);
                (*__z_1).value.obj = __o as *mut zend_object;
                (*__z_1).u1.type_info = IS_OBJECT_EX as uint32_t;
                ce = ::core::ptr::null_mut::<zend_class_entry>();
                current_block = 3634396408142324656;
            }
        }
        10 => {
            if php_zend_type_core::ptr_is_absent((*stmt).fetch.func.fcc.function_handler.is_null()) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                pdo_raise_impl_error(
                    (*stmt).dbh,
                    stmt,
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    b"No fetch function specified\0" as *const u8 as *const ::core::ffi::c_char,
                );
                current_block = 14960403409846511386;
            } else {
                fetch_function_params = _safe_emalloc(
                    ::core::mem::size_of::<zval>() as size_t,
                    (*stmt).column_count as size_t,
                    0 as size_t,
                ) as *mut zval;
                current_block = 3634396408142324656;
            }
        }
        _ => {
            unreachable!();
        }
    }
    match current_block {
        3634396408142324656 => {
            if php_zend_type_core::ptr_is_present(group_key.is_null()) {
                fetch_value(
                    stmt,
                    group_key,
                    column_index_to_fetch,
                    ::core::ptr::null_mut::<pdo_param_type>(),
                );
                if zval_get_type(group_key) as ::core::ffi::c_int != IS_STRING {
                    _convert_to_string(group_key as *mut zval);
                }
                column_index_to_fetch += 1;
            }
            if how as ::core::ffi::c_uint
                == PDO_FETCH_CLASS as ::core::ffi::c_int as ::core::ffi::c_uint
                && php_zend_type_core::flags_any_set(flags as ::core::ffi::c_uint, PDO_FETCH_SERIALIZE)
            {
                let mut unserialization_string: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                fetch_value(
                    stmt,
                    &raw mut unserialization_string,
                    column_index_to_fetch,
                    ::core::ptr::null_mut::<pdo_param_type>(),
                );
                let mut str: *const ::core::ffi::c_uchar =
                    b"\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_uchar;
                let mut str_len: size_t = 0 as size_t;
                if zval_get_type(&raw mut unserialization_string) as ::core::ffi::c_int == IS_STRING
                {
                    str = &raw mut (*unserialization_string.value.str_0).val
                        as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_uchar;
                    str_len = (*unserialization_string.value.str_0).len;
                }
                let mut unserialize_res: zend_result =
                    (*ce).unserialize.expect("non-null function pointer")(
                        return_value as *mut zval,
                        ce as *mut zend_class_entry,
                        str,
                        str_len,
                        ::core::ptr::null_mut::<zend_unserialize_data>(),
                    ) as zend_result;
                zval_ptr_dtor(&raw mut unserialization_string);
                if unserialize_res as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
                    pdo_raise_impl_error(
                        (*stmt).dbh,
                        stmt,
                        b"HY000\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        b"cannot unserialize class\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    zval_ptr_dtor(return_value as *mut zval);
                    current_block = 14960403409846511386;
                } else {
                    column_index_to_fetch += 1;
                    current_block = 16590946904645350046;
                }
            } else {
                current_block = 16590946904645350046;
            }
            match current_block {
                14960403409846511386 => {}
                _ => {
                    while (column_index_to_fetch as int32_t) < (*stmt).column_count {
                        let mut val: zval = _zval_struct {
                            value: _zend_value { lval: 0 },
                            u1: C2RustUnnamed_0 { type_info: 0 },
                            u2: C2RustUnnamed { next: 0 },
                        };
                        fetch_value(
                            stmt,
                            &raw mut val,
                            column_index_to_fetch,
                            ::core::ptr::null_mut::<pdo_param_type>(),
                        );
                        let mut column_name: *mut zend_string =
                            (*(*stmt).columns.offset(column_index_to_fetch as isize)).name;
                        match how as ::core::ffi::c_uint {
                            2 => {
                                zend_symtable_update(
                                    (*return_value).value.arr as *mut HashTable,
                                    column_name as *mut zend_string,
                                    &raw mut val,
                                );
                            }
                            0 | 4 => {
                                zend_symtable_update(
                                    (*return_value).value.arr as *mut HashTable,
                                    column_name as *mut zend_string,
                                    &raw mut val,
                                );
                                if !zend_hash_index_add(
                                    (*return_value).value.arr as *mut HashTable,
                                    column_index_to_fetch as zend_ulong,
                                    &raw mut val,
                                )
                                .is_null()
                                {
                                    let mut _pz: *mut zval = &raw mut val;
                                    if (*_pz).u1.v.type_flags as ::core::ffi::c_int
                                        != 0 as ::core::ffi::c_int
                                    {
                                        zval_addref_p(_pz as *mut zval);
                                    }
                                }
                            }
                            11 => {
                                let mut curr_val: *mut zval = zend_hash_find(
                                    (*return_value).value.arr,
                                    column_name as *mut zend_string,
                                )
                                    as *mut zval;
                                if php_zend_type_core::ptr_is_present(curr_val.is_null()) {
                                    let mut arr: zval = _zval_struct {
                                        value: _zend_value { lval: 0 },
                                        u1: C2RustUnnamed_0 { type_info: 0 },
                                        u2: C2RustUnnamed { next: 0 },
                                    };
                                    if zval_get_type(curr_val) as ::core::ffi::c_int != IS_ARRAY {
                                        let mut cur: zval = _zval_struct {
                                            value: _zend_value { lval: 0 },
                                            u1: C2RustUnnamed_0 { type_info: 0 },
                                            u2: C2RustUnnamed { next: 0 },
                                        };
                                        let mut __arr_1: *mut zend_array = if 0 != 0 {
                                            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t
                                            {
                                                _zend_new_array_0() as *mut zend_array
                                            } else {
                                                _zend_new_array(0 as uint32_t) as *mut zend_array
                                            }
                                        } else {
                                            _zend_new_array(0 as uint32_t) as *mut zend_array
                                        };
                                        let mut __z_2: *mut zval = &raw mut arr;
                                        (*__z_2).value.arr = __arr_1 as *mut zend_array;
                                        (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
                                        let mut _z1: *mut zval = &raw mut cur;
                                        let mut _z2: *const zval = curr_val;
                                        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                                        let mut _t: uint32_t = (*_z2).u1.type_info;
                                        (*_z1).value.counted = _gc;
                                        (*_z1).u1.type_info = _t;
                                        let mut _z1_0: *mut zval = curr_val;
                                        let mut _z2_0: *const zval = &raw mut arr;
                                        let mut _gc_0: *mut zend_refcounted =
                                            (*_z2_0).value.counted;
                                        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                                        (*_z1_0).value.counted = _gc_0;
                                        (*_z1_0).u1.type_info = _t_0;
                                        zend_hash_next_index_insert_new(
                                            arr.value.arr as *mut HashTable,
                                            &raw mut cur,
                                        );
                                    } else {
                                        let mut _z1_1: *mut zval = &raw mut arr;
                                        let mut _z2_1: *const zval = curr_val;
                                        let mut _gc_1: *mut zend_refcounted =
                                            (*_z2_1).value.counted;
                                        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                                        (*_z1_1).value.counted = _gc_1;
                                        (*_z1_1).u1.type_info = _t_1;
                                    }
                                    zend_hash_next_index_insert_new(
                                        arr.value.arr as *mut HashTable,
                                        &raw mut val,
                                    );
                                } else {
                                    zend_hash_update(
                                        (*return_value).value.arr as *mut HashTable,
                                        column_name as *mut zend_string,
                                        &raw mut val,
                                    );
                                }
                            }
                            3 => {
                                zend_hash_next_index_insert_new(
                                    (*return_value).value.arr as *mut HashTable,
                                    &raw mut val,
                                );
                            }
                            8 | 5 | 9 => {
                                zend_update_property_ex(
                                    ce,
                                    (*return_value).value.obj as *mut zend_object,
                                    column_name,
                                    &raw mut val,
                                );
                                zval_ptr_dtor(&raw mut val);
                            }
                            10 => {
                                let fresh4 = fetch_function_param_num;
                                fetch_function_param_num = fetch_function_param_num.wrapping_add(1);
                                let mut _z1_2: *mut zval =
                                    fetch_function_params.offset(fresh4 as isize) as *mut zval;
                                let mut _z2_2: *const zval = &raw mut val;
                                let mut _gc_2: *mut zend_refcounted = (*_z2_2).value.counted;
                                let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
                                (*_z1_2).value.counted = _gc_2;
                                (*_z1_2).u1.type_info = _t_2;
                            }
                            _ => {
                                unreachable!();
                            }
                        }
                        column_index_to_fetch += 1;
                    }
                    if how as ::core::ffi::c_uint
                        == PDO_FETCH_CLASS as ::core::ffi::c_int as ::core::ffi::c_uint
                        && php_zend_type_core::ptr_is_present((*ce).constructor.is_null())
                        && flags as ::core::ffi::c_uint
                            & (PDO_FETCH_PROPS_LATE | PDO_FETCH_SERIALIZE)
                            == 0
                    {
                        let mut failed_0: bool = pdo_call_fetch_object_constructor(
                            (*ce).constructor as *mut zend_function,
                            ctor_arguments,
                            return_value,
                        );
                        if failed_0 as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            zval_ptr_dtor(return_value as *mut zval);
                            current_block = 14960403409846511386;
                        } else {
                            current_block = 9985465603744958559;
                        }
                    } else {
                        if how as ::core::ffi::c_uint
                            == PDO_FETCH_FUNC as ::core::ffi::c_int as ::core::ffi::c_uint
                        {
                            zend_call_known_fcc(
                                &raw mut (*stmt).fetch.func.fcc,
                                return_value,
                                fetch_function_param_num,
                                fetch_function_params,
                                ::core::ptr::null_mut::<HashTable>(),
                            );
                            let mut param_num: uint32_t = 0 as uint32_t;
                            while param_num < fetch_function_param_num {
                                zval_ptr_dtor(
                                    fetch_function_params.offset(param_num as isize) as *mut zval
                                );
                                param_num = param_num.wrapping_add(1);
                            }
                            _efree(fetch_function_params as *mut ::core::ffi::c_void);
                        }
                        current_block = 9985465603744958559;
                    }
                    match current_block {
                        14960403409846511386 => {}
                        _ => {
                            (*stmt).set_in_fetch(false_0 as uint16_t as uint16_t);
                            return true_0 != 0;
                        }
                    }
                }
            }
        }
        _ => {}
    }
    (*stmt).set_in_fetch(false_0 as uint16_t as uint16_t);
    return false_0 != 0;
}
unsafe extern "C" fn pdo_verify_fetch_mode(
    mut default_mode_and_flags: uint32_t,
    mut mode_and_flags: zend_long,
    mut mode_arg_num: uint32_t,
    mut fetch_all: bool,
) -> bool {
    if php_zend_type_core::value_is_negative(mode_and_flags) || mode_and_flags >= PDO_FIRST_INVALID_FLAG as zend_long {
        zend_argument_value_error(
            mode_arg_num,
            b"must be a bitmask of PDO::FETCH_* constants\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    let mut flags: uint32_t =
        (mode_and_flags as zend_ulong & PDO_FETCH_FLAGS as zend_ulong) as uint32_t;
    let mut mode: pdo_fetch_type =
        (mode_and_flags as zend_ulong & !PDO_FETCH_FLAGS as zend_ulong) as pdo_fetch_type;
    if mode as ::core::ffi::c_uint
        == PDO_FETCH_USE_DEFAULT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        flags = default_mode_and_flags & PDO_FETCH_FLAGS as uint32_t;
        mode = (default_mode_and_flags & !(PDO_FETCH_FLAGS as uint32_t)) as pdo_fetch_type;
    }
    if php_zend_type_core::value_is_nonzero(flags) {
        let mut has_class_flags: bool = flags
            & (PDO_FETCH_CLASSTYPE as uint32_t
                | PDO_FETCH_PROPS_LATE as uint32_t
                | PDO_FETCH_SERIALIZE as uint32_t)
            != 0 as uint32_t;
        if php_zend_type_core::value_is_nonzero(has_class_flags as ::core::ffi::c_int)
            && mode as ::core::ffi::c_uint
                != PDO_FETCH_CLASS as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            zend_argument_value_error(
                mode_arg_num,
                b"cannot use PDO::FETCH_CLASSTYPE, PDO::FETCH_PROPS_LATE, or PDO::FETCH_SERIALIZE fetch flags with a fetch mode other than PDO::FETCH_CLASS\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return false_0 != 0;
        }
        if php_zend_type_core::flags_any_set(flags, PDO_FETCH_SERIALIZE as uint32_t) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_DEPRECATED,
                b"The PDO::FETCH_SERIALIZE mode is deprecated\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return false_0 != 0;
            }
        }
    }
    match mode as ::core::ffi::c_uint {
        10 => {
            if !fetch_all {
                zend_argument_value_error(
                    mode_arg_num,
                    b"PDO::FETCH_FUNC can only be used with PDOStatement::fetchAll()\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return false_0 != 0;
            }
            return true_0 != 0;
        }
        1 => {
            if fetch_all {
                zend_argument_value_error(
                    mode_arg_num,
                    b"PDO::FETCH_LAZY cannot be used with PDOStatement::fetchAll()\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return false_0 != 0;
            }
            return true_0 != 0;
        }
        9 => {
            if fetch_all {
                zend_argument_value_error(
                    mode_arg_num,
                    b"PDO::FETCH_INTO cannot be used with PDOStatement::fetchAll()\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return false_0 != 0;
            }
            return true_0 != 0;
        }
        2 | 3 | 4 | 5 | 6 | 7 | 8 | 11 | 12 => return true_0 != 0,
        _ => {
            zend_argument_value_error(
                mode_arg_num,
                b"must be a bitmask of PDO::FETCH_* constants\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return false_0 != 0;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDOStatement_fetch(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut how: zend_long = PDO_FETCH_USE_DEFAULT as ::core::ffi::c_int as zend_long;
    let mut ori: zend_long = PDO_FETCH_ORI_NEXT as ::core::ffi::c_int as zend_long;
    let mut off: zend_long = 0 as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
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
                current_block_100 = 17372050596571538954;
            } else {
                current_block_100 = 224731115979188411;
            }
        } else {
            current_block_100 = 224731115979188411;
        }
        match current_block_100 {
            17372050596571538954 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut how,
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
                            current_block_100 = 17372050596571538954;
                        } else {
                            current_block_100 = 13619784596304402172;
                        }
                    } else {
                        current_block_100 = 13619784596304402172;
                    }
                    match current_block_100 {
                        17372050596571538954 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut ori,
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
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_100 = 17372050596571538954;
                                    } else {
                                        current_block_100 = 479107131381816815;
                                    }
                                } else {
                                    current_block_100 = 479107131381816815;
                                }
                                match current_block_100 {
                                    17372050596571538954 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut off,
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
    let mut stmt: *mut pdo_stmt_t =
        php_pdo_stmt_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*stmt).dbh.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    memcpy(
        &raw mut (*stmt).error_code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    if !pdo_verify_fetch_mode(
        (*stmt).default_fetch_type as uint32_t,
        how,
        1 as uint32_t,
        false_0 != 0,
    ) {
        return;
    }
    let mut fetch_mode: ::core::ffi::c_int =
        (how & !PDO_FETCH_FLAGS as zend_long) as ::core::ffi::c_int;
    if fetch_mode == PDO_FETCH_KEY_PAIR as ::core::ffi::c_int {
        let mut __arr_2: *mut zend_array = if 0 != 0 {
            if 1 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(1 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(1 as uint32_t) as *mut zend_array
        };
        let mut __z_2: *mut zval = return_value;
        (*__z_2).value.arr = __arr_2 as *mut zend_array;
        (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
        let mut success: bool = pdo_do_key_pair_fetch(
            stmt,
            ori as pdo_fetch_orientation,
            off,
            (*return_value).value.arr as *mut HashTable,
        );
        if !success {
            zval_ptr_dtor_nogc(return_value as *mut zval);
            if strcmp(
                &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
                PDO_ERR_NONE.as_ptr(),
            ) != 0 as ::core::ffi::c_int
            {
                pdo_handle_error((*stmt).dbh, stmt);
            }
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        return;
    }
    if !do_fetch(
        stmt,
        return_value,
        how as pdo_fetch_type,
        ori as pdo_fetch_orientation,
        off,
        ::core::ptr::null_mut::<zval>(),
    ) {
        if strcmp(
            &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0 as ::core::ffi::c_int
        {
            pdo_handle_error((*stmt).dbh, stmt);
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDOStatement_fetchObject(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut old_ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut old_ctor_args: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut ctor_args: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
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
    let mut current_block_70: u64;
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
                current_block_70 = 5873035170358615968;
            } else {
                current_block_70 = 224731115979188411;
            }
        } else {
            current_block_70 = 224731115979188411;
        }
        match current_block_70 {
            5873035170358615968 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_class(_arg, &raw mut ce, _i, 1 as ::core::ffi::c_int != 0)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_70 = 5873035170358615968;
                        } else {
                            current_block_70 = 16738040538446813684;
                        }
                    } else {
                        current_block_70 = 16738040538446813684;
                    }
                    match current_block_70 {
                        5873035170358615968 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_array_ht(
                                _arg,
                                &raw mut ctor_args,
                                0 as ::core::ffi::c_int != 0,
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
    let mut stmt: *mut pdo_stmt_t =
        php_pdo_stmt_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*stmt).dbh.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    memcpy(
        &raw mut (*stmt).error_code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    old_ce = (*stmt).fetch.cls.ce;
    old_ctor_args = (*stmt).fetch.cls.ctor_args;
    if php_zend_type_core::ptr_is_absent(ce.is_null()) {
        ce = zend_standard_class_def as *mut zend_class_entry;
    }
    if php_zend_type_core::ptr_is_present(ctor_args.is_null()) && zend_hash_num_elements(ctor_args) != 0 && php_zend_type_core::ptr_is_absent((*ce).constructor.is_null())
    {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be empty when class provided in argument #1 ($class) does not have a constructor\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*stmt).fetch.cls.ce = ce;
    (*stmt).fetch.cls.ctor_args = ctor_args;
    if !do_fetch(
        stmt,
        return_value,
        PDO_FETCH_CLASS,
        PDO_FETCH_ORI_NEXT,
        0 as zend_long,
        ::core::ptr::null_mut::<zval>(),
    ) {
        if strcmp(
            &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0 as ::core::ffi::c_int
        {
            pdo_handle_error((*stmt).dbh, stmt);
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    }
    (*stmt).fetch.cls.ce = old_ce;
    (*stmt).fetch.cls.ctor_args = old_ctor_args;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDOStatement_fetchColumn(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut col_n: zend_long = 0 as zend_long;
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
                current_block_42 = 11626999923138678822;
            } else {
                current_block_42 = 4808432441040389987;
            }
        } else {
            current_block_42 = 4808432441040389987;
        }
        match current_block_42 {
            11626999923138678822 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut col_n,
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
    let mut stmt: *mut pdo_stmt_t =
        php_pdo_stmt_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*stmt).dbh.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    memcpy(
        &raw mut (*stmt).error_code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    if !do_fetch_common(stmt, PDO_FETCH_ORI_NEXT, 0 as zend_long) {
        if strcmp(
            &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0 as ::core::ffi::c_int
        {
            pdo_handle_error((*stmt).dbh, stmt);
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    fetch_value(
        stmt,
        return_value,
        col_n as ::core::ffi::c_int,
        ::core::ptr::null_mut::<pdo_param_type>(),
    );
}
unsafe extern "C" fn pdo_get_fcc_from_zval(
    mut fcc: *mut zend_fcall_info_cache,
    mut callable: *mut zval,
) -> bool {
    if php_zend_type_core::ptr_is_absent(callable.is_null()) {
        zend_argument_type_error(
            2 as uint32_t,
            b"must be a callable, null given\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    let mut is_callable_error: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    if !zend_is_callable_ex(
        callable,
        ::core::ptr::null_mut::<zend_object>(),
        0 as uint32_t,
        ::core::ptr::null_mut::<*mut zend_string>(),
        fcc,
        &raw mut is_callable_error,
    ) {
        if php_zend_type_core::ptr_is_present(is_callable_error.is_null()) {
            zend_type_error(
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                is_callable_error,
            );
            _efree(is_callable_error as *mut ::core::ffi::c_void);
        } else {
            zend_type_error(
                b"User-supplied function must be a valid callback\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDOStatement_fetchAll(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut how: zend_long = PDO_FETCH_USE_DEFAULT as ::core::ffi::c_int as zend_long;
    let mut arg2: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut old_ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut old_ctor_args: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut ctor_args: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_99: u64;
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
                current_block_99 = 722119776535234387;
            } else {
                current_block_99 = 4495394744059808450;
            }
        } else {
            current_block_99 = 4495394744059808450;
        }
        match current_block_99 {
            722119776535234387 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut how,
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
                            current_block_99 = 722119776535234387;
                        } else {
                            current_block_99 = 13678349939556791712;
                        }
                    } else {
                        current_block_99 = 13678349939556791712;
                    }
                    match current_block_99 {
                        722119776535234387 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            zend_parse_arg_zval_deref(
                                _arg,
                                &raw mut arg2,
                                1 as ::core::ffi::c_int != 0,
                            );
                            _i = _i.wrapping_add(1);
                            if _optional {
                                if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                    != 0
                                {
                                    current_block_99 = 722119776535234387;
                                } else {
                                    current_block_99 = 10435735846551762309;
                                }
                            } else {
                                current_block_99 = 10435735846551762309;
                            }
                            match current_block_99 {
                                722119776535234387 => {}
                                _ => {
                                    _real_arg = _real_arg.offset(1);
                                    _arg = _real_arg;
                                    if !zend_parse_arg_array_ht(
                                        _arg,
                                        &raw mut ctor_args,
                                        1 as ::core::ffi::c_int != 0,
                                        0 as ::core::ffi::c_int != 0,
                                        0 as ::core::ffi::c_int != 0,
                                    ) as ::core::ffi::c_int
                                        as ::core::ffi::c_long
                                        != 0
                                    {
                                        _expected_type = (if 1 as ::core::ffi::c_int != 0 {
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
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut stmt: *mut pdo_stmt_t =
        php_pdo_stmt_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*stmt).dbh.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    if !pdo_verify_fetch_mode(
        (*stmt).default_fetch_type as uint32_t,
        how,
        1 as uint32_t,
        true_0 != 0,
    ) {
        return;
    }
    let mut fetch_mode: ::core::ffi::c_int =
        (how & !PDO_FETCH_FLAGS as zend_long) as ::core::ffi::c_int;
    let mut flags: ::core::ffi::c_int = (how & PDO_FETCH_FLAGS as zend_long) as ::core::ffi::c_int;
    old_ce = (*stmt).fetch.cls.ce;
    old_ctor_args = (*stmt).fetch.cls.ctor_args;
    match fetch_mode {
        8 => {
            let mut fetch_class: *mut zend_class_entry =
                ::core::ptr::null_mut::<zend_class_entry>();
            if php_zend_type_core::ptr_is_present(arg2.is_null()) {
                if zval_get_type(arg2) as ::core::ffi::c_int != IS_STRING {
                    zend_argument_type_error(
                        2 as uint32_t,
                        b"must be of type string, %s given\0" as *const u8
                            as *const ::core::ffi::c_char,
                        zend_zval_value_name(arg2),
                    );
                    return;
                }
                fetch_class = zend_lookup_class((*arg2).value.str_0 as *mut zend_string);
                if php_zend_type_core::ptr_is_absent(fetch_class.is_null()) {
                    zend_argument_type_error(
                        2 as uint32_t,
                        b"must be a valid class\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    return;
                }
            } else {
                fetch_class = zend_standard_class_def as *mut zend_class_entry;
            }
            if php_zend_type_core::ptr_is_present(ctor_args.is_null()) && zend_hash_num_elements(ctor_args) > 0 as uint32_t {
                if php_zend_type_core::ptr_is_absent((*fetch_class).constructor.is_null()) {
                    zend_argument_value_error(
                        3 as uint32_t,
                        b"must be empty when class provided in argument #2 ($class) does not have a constructor\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return;
                }
                (*stmt).fetch.cls.ctor_args = ctor_args;
            }
            (*stmt).fetch.cls.ce = fetch_class;
        }
        10 => {
            if (*execute_data).This.u2.num_args != 2 as uint32_t {
                let mut func: *mut zend_string = get_active_function_or_method_name();
                zend_argument_count_error(
                    b"%s() expects exactly 2 argument for PDO::FETCH_FUNC, %d given\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*func).val as *mut ::core::ffi::c_char,
                    (*execute_data).This.u2.num_args,
                );
                zend_string_release(func as *mut zend_string);
                return;
            }
            if !pdo_get_fcc_from_zval(&raw mut (*stmt).fetch.func.fcc, arg2) {
                return;
            }
        }
        7 => {
            if (*execute_data).This.u2.num_args > 2 as uint32_t {
                let mut func_0: *mut zend_string = get_active_function_or_method_name();
                zend_argument_count_error(
                    b"%s() expects at most 2 argument for the fetch mode provided, %d given\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*func_0).val as *mut ::core::ffi::c_char,
                    (*execute_data).This.u2.num_args,
                );
                zend_string_release(func_0 as *mut zend_string);
                return;
            }
            if php_zend_type_core::ptr_is_present(arg2.is_null()) {
                if zval_get_type(arg2) as ::core::ffi::c_int != IS_LONG {
                    zend_argument_type_error(
                        2 as uint32_t,
                        b"must be of type int, %s given\0" as *const u8
                            as *const ::core::ffi::c_char,
                        zend_zval_value_name(arg2),
                    );
                    return;
                }
                if php_zend_type_core::value_is_negative((*arg2).value.lval) {
                    zend_argument_value_error(
                        2 as uint32_t,
                        b"must be greater than or equal to 0\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    return;
                }
                (*stmt).fetch.column = (*arg2).value.lval as ::core::ffi::c_int;
            } else {
                (*stmt).fetch.column =
                    if flags as ::core::ffi::c_uint & (PDO_FETCH_GROUP | PDO_FETCH_UNIQUE) != 0 {
                        -(1 as ::core::ffi::c_int)
                    } else {
                        0 as ::core::ffi::c_int
                    };
            }
        }
        _ => {
            if (*execute_data).This.u2.num_args > 1 as uint32_t {
                let mut func_1: *mut zend_string = get_active_function_or_method_name();
                zend_argument_count_error(
                    b"%s() expects exactly 1 argument for the fetch mode provided, %d given\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*func_1).val as *mut ::core::ffi::c_char,
                    (*execute_data).This.u2.num_args,
                );
                zend_string_release(func_1 as *mut zend_string);
                return;
            }
        }
    }
    if fetch_mode == PDO_FETCH_USE_DEFAULT as ::core::ffi::c_int {
        flags = (flags as ::core::ffi::c_uint
            | (*stmt).default_fetch_type as ::core::ffi::c_uint & PDO_FETCH_FLAGS)
            as ::core::ffi::c_int;
        fetch_mode = ((*stmt).default_fetch_type as ::core::ffi::c_uint & !PDO_FETCH_FLAGS)
            as ::core::ffi::c_int;
        how = (fetch_mode | flags) as zend_long;
    }
    memcpy(
        &raw mut (*stmt).error_code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    let mut data: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut group_key: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    data.u1.type_info = IS_UNDEF as uint32_t;
    let mut __arr_2: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_2: *mut zval = return_value;
    (*__z_2).value.arr = __arr_2 as *mut zend_array;
    (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
    if fetch_mode == PDO_FETCH_KEY_PAIR as ::core::ffi::c_int {
        while pdo_do_key_pair_fetch(
            stmt,
            PDO_FETCH_ORI_NEXT,
            0 as zend_long,
            (*return_value).value.arr as *mut HashTable,
        ) {}
        if strcmp(
            &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0 as ::core::ffi::c_int
        {
            pdo_handle_error((*stmt).dbh, stmt);
        }
        return;
    }
    if php_zend_type_core::flags_any_set(flags as ::core::ffi::c_uint, PDO_FETCH_GROUP)
        || php_zend_type_core::flags_any_set(flags as ::core::ffi::c_uint, PDO_FETCH_UNIQUE)
    {
        while do_fetch(
            stmt,
            &raw mut data,
            (how | flags as zend_long) as pdo_fetch_type,
            PDO_FETCH_ORI_NEXT,
            0 as zend_long,
            &raw mut group_key,
        ) {
            if flags as ::core::ffi::c_uint & PDO_FETCH_UNIQUE == PDO_FETCH_UNIQUE {
                zend_symtable_update(
                    (*return_value).value.arr as *mut HashTable,
                    group_key.value.str_0 as *mut zend_string,
                    &raw mut data,
                );
            } else {
                let mut group_ptr: *mut zval = zend_symtable_find(
                    (*return_value).value.arr,
                    group_key.value.str_0 as *mut zend_string,
                ) as *mut zval;
                let mut group: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                if php_zend_type_core::ptr_is_absent(group_ptr.is_null()) {
                    group_ptr = &raw mut group;
                    let mut __arr_3: *mut zend_array = if 0 != 0 {
                        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                            _zend_new_array_0() as *mut zend_array
                        } else {
                            _zend_new_array(0 as uint32_t) as *mut zend_array
                        }
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    };
                    let mut __z_3: *mut zval = group_ptr;
                    (*__z_3).value.arr = __arr_3 as *mut zend_array;
                    (*__z_3).u1.type_info = IS_ARRAY_EX as uint32_t;
                    zend_symtable_update(
                        (*return_value).value.arr as *mut HashTable,
                        group_key.value.str_0 as *mut zend_string,
                        group_ptr as *mut zval,
                    );
                }
                zend_hash_next_index_insert(
                    (*group_ptr).value.arr as *mut HashTable,
                    &raw mut data,
                );
            }
            zval_ptr_dtor_str(&raw mut group_key);
        }
    } else {
        while do_fetch(
            stmt,
            &raw mut data,
            how as pdo_fetch_type,
            PDO_FETCH_ORI_NEXT,
            0 as zend_long,
            ::core::ptr::null_mut::<zval>(),
        ) {
            zend_hash_next_index_insert_new(
                (*return_value).value.arr as *mut HashTable,
                &raw mut data,
            );
        }
    }
    (*stmt).fetch.cls.ce = old_ce;
    (*stmt).fetch.cls.ctor_args = old_ctor_args;
    if strcmp(
        &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
        PDO_ERR_NONE.as_ptr(),
    ) != 0 as ::core::ffi::c_int
    {
        zval_ptr_dtor(return_value as *mut zval);
        let mut __z_4: *mut zval = return_value;
        (*__z_4).value.arr = &raw const zend_empty_array as *mut zend_array as *mut zend_array;
        (*__z_4).u1.type_info = 7 as uint32_t;
        pdo_handle_error((*stmt).dbh, stmt);
    }
}
unsafe extern "C" fn register_bound_param(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut is_param: ::core::ffi::c_int,
) {
    let mut param: pdo_bound_param_data = pdo_bound_param_data {
        parameter: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        driver_params: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        paramno: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        max_value_len: 0,
        driver_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        stmt: ::core::ptr::null_mut::<pdo_stmt_t>(),
        param_type: PDO_PARAM_NULL,
        is_param: 0,
    };
    let mut param_type: zend_long = PDO_PARAM_STR as ::core::ffi::c_int as zend_long;
    let mut parameter: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut driver_params: *mut zval = ::core::ptr::null_mut::<zval>();
    memset(
        &raw mut param as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<pdo_bound_param_data>() as size_t,
    );
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 5 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_158: u64;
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
                current_block_158 = 2415422468722899689;
            } else {
                current_block_158 = 224731115979188411;
            }
        } else {
            current_block_158 = 224731115979188411;
        }
        match current_block_158 {
            2415422468722899689 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str_or_long(
                    _arg,
                    &raw mut param.name,
                    &raw mut param.paramno,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING_OR_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_158 = 2415422468722899689;
                        } else {
                            current_block_158 = 1423531122933789233;
                        }
                    } else {
                        current_block_158 = 1423531122933789233;
                    }
                    match current_block_158 {
                        2415422468722899689 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            zend_parse_arg_zval_deref(
                                _arg,
                                &raw mut parameter,
                                0 as ::core::ffi::c_int != 0,
                            );
                            _optional = 1 as ::core::ffi::c_int != 0;
                            _i = _i.wrapping_add(1);
                            if _optional {
                                if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                    != 0
                                {
                                    current_block_158 = 2415422468722899689;
                                } else {
                                    current_block_158 = 5854763015135596753;
                                }
                            } else {
                                current_block_158 = 5854763015135596753;
                            }
                            match current_block_158 {
                                2415422468722899689 => {}
                                _ => {
                                    _real_arg = _real_arg.offset(1);
                                    _arg = _real_arg;
                                    if !zend_parse_arg_long(
                                        _arg,
                                        &raw mut param_type,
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
                                    } else {
                                        _i = _i.wrapping_add(1);
                                        if _optional {
                                            if (_i > _num_args) as ::core::ffi::c_int
                                                as ::core::ffi::c_long
                                                != 0
                                            {
                                                current_block_158 = 2415422468722899689;
                                            } else {
                                                current_block_158 = 14851765859726653900;
                                            }
                                        } else {
                                            current_block_158 = 14851765859726653900;
                                        }
                                        match current_block_158 {
                                            2415422468722899689 => {}
                                            _ => {
                                                _real_arg = _real_arg.offset(1);
                                                _arg = _real_arg;
                                                if !zend_parse_arg_long(
                                                    _arg,
                                                    &raw mut param.max_value_len,
                                                    &raw mut _dummy,
                                                    0 as ::core::ffi::c_int != 0,
                                                    _i,
                                                )
                                                    as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    _expected_type =
                                                        (if 0 as ::core::ffi::c_int != 0 {
                                                            Z_EXPECTED_LONG_OR_NULL
                                                                as ::core::ffi::c_int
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
                                                            current_block_158 = 2415422468722899689;
                                                        } else {
                                                            current_block_158 =
                                                                15390340004388940261;
                                                        }
                                                    } else {
                                                        current_block_158 = 15390340004388940261;
                                                    }
                                                    match current_block_158 {
                                                        2415422468722899689 => {}
                                                        _ => {
                                                            _real_arg = _real_arg.offset(1);
                                                            _arg = _real_arg;
                                                            zend_parse_arg_zval_deref(
                                                                _arg,
                                                                &raw mut driver_params,
                                                                1 as ::core::ffi::c_int != 0,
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
    let mut stmt: *mut pdo_stmt_t =
        php_pdo_stmt_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*stmt).dbh.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    if !pdo_stmt_disallow_reentrant_param_event(stmt) {
        return;
    }
    param.param_type = param_type as ::core::ffi::c_int as pdo_param_type;
    if php_zend_type_core::ptr_is_present(param.name.is_null()) {
        if php_zend_type_core::value_is_zero((*param.name).len) {
            zend_argument_must_not_be_empty_error(1 as uint32_t);
            return;
        }
        param.paramno = -(1 as ::core::ffi::c_int) as zend_long;
    } else if php_zend_type_core::value_is_positive(param.paramno) {
        param.paramno -= 1;
    } else {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be greater than or equal to 1\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present(driver_params.is_null()) {
        let mut _z1: *mut zval = &raw mut param.driver_params;
        let mut _z2: *const zval = driver_params;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
    }
    let mut _z1_0: *mut zval = &raw mut param.parameter;
    let mut _z2_0: *const zval = parameter;
    let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
    let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
    (*_z1_0).value.counted = _gc_0;
    (*_z1_0).u1.type_info = _t_0;
    if php_zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc_0).gc);
    }
    if !really_register_bound_param(&raw mut param, stmt, php_zend_type_core::value_is_nonzero(is_param)) {
        if !(zval_get_type(&raw mut param.parameter) as ::core::ffi::c_int == IS_UNDEF) {
            zval_ptr_dtor(&raw mut param.parameter);
        }
        if !(zval_get_type(&raw mut param.driver_params) as ::core::ffi::c_int == IS_UNDEF) {
            zval_ptr_dtor(&raw mut param.driver_params);
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDOStatement_bindValue(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut param: pdo_bound_param_data = pdo_bound_param_data {
        parameter: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        driver_params: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        paramno: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        max_value_len: 0,
        driver_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        stmt: ::core::ptr::null_mut::<pdo_stmt_t>(),
        param_type: PDO_PARAM_NULL,
        is_param: 0,
    };
    let mut param_type: zend_long = PDO_PARAM_STR as ::core::ffi::c_int as zend_long;
    let mut parameter: *mut zval = ::core::ptr::null_mut::<zval>();
    memset(
        &raw mut param as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<pdo_bound_param_data>() as size_t,
    );
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_101: u64;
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
                current_block_101 = 2705889988320590074;
            } else {
                current_block_101 = 224731115979188411;
            }
        } else {
            current_block_101 = 224731115979188411;
        }
        match current_block_101 {
            2705889988320590074 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str_or_long(
                    _arg,
                    &raw mut param.name,
                    &raw mut param.paramno,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING_OR_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_101 = 2705889988320590074;
                        } else {
                            current_block_101 = 1423531122933789233;
                        }
                    } else {
                        current_block_101 = 1423531122933789233;
                    }
                    match current_block_101 {
                        2705889988320590074 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            zend_parse_arg_zval_deref(
                                _arg,
                                &raw mut parameter,
                                0 as ::core::ffi::c_int != 0,
                            );
                            _optional = 1 as ::core::ffi::c_int != 0;
                            _i = _i.wrapping_add(1);
                            if _optional {
                                if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                    != 0
                                {
                                    current_block_101 = 2705889988320590074;
                                } else {
                                    current_block_101 = 5854763015135596753;
                                }
                            } else {
                                current_block_101 = 5854763015135596753;
                            }
                            match current_block_101 {
                                2705889988320590074 => {}
                                _ => {
                                    _real_arg = _real_arg.offset(1);
                                    _arg = _real_arg;
                                    if !zend_parse_arg_long(
                                        _arg,
                                        &raw mut param_type,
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
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut stmt: *mut pdo_stmt_t =
        php_pdo_stmt_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*stmt).dbh.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    if !pdo_stmt_disallow_reentrant_param_event(stmt) {
        return;
    }
    param.param_type = param_type as ::core::ffi::c_int as pdo_param_type;
    if php_zend_type_core::ptr_is_present(param.name.is_null()) {
        if php_zend_type_core::value_is_zero((*param.name).len) {
            zend_argument_must_not_be_empty_error(1 as uint32_t);
            return;
        }
        param.paramno = -(1 as ::core::ffi::c_int) as zend_long;
    } else if php_zend_type_core::value_is_positive(param.paramno) {
        param.paramno -= 1;
    } else {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be greater than or equal to 1\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut _z1: *mut zval = &raw mut param.parameter;
    let mut _z2: *const zval = parameter;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    if !really_register_bound_param(&raw mut param, stmt, php_zend_type_core::value_is_nonzero(TRUE)) {
        if !(zval_get_type(&raw mut param.parameter) as ::core::ffi::c_int == IS_UNDEF) {
            zval_ptr_dtor(&raw mut param.parameter);
            param.parameter.u1.type_info = IS_UNDEF as uint32_t;
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDOStatement_bindParam(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    register_bound_param(execute_data, return_value, 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDOStatement_bindColumn(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    register_bound_param(execute_data, return_value, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDOStatement_rowCount(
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
    let mut stmt: *mut pdo_stmt_t =
        php_pdo_stmt_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*stmt).dbh.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = (*stmt).row_count;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDOStatement_errorCode(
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
    let mut stmt: *mut pdo_stmt_t =
        php_pdo_stmt_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*stmt).dbh.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    if (*stmt).error_code[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '\0' as i32 {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    let mut _s: *const ::core::ffi::c_char =
        &raw mut (*stmt).error_code as *mut ::core::ffi::c_char;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDOStatement_errorInfo(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut error_count: ::core::ffi::c_int = 0;
    let mut error_count_diff: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut error_expected_count: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut stmt: *mut pdo_stmt_t =
        php_pdo_stmt_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*stmt).dbh.is_null()) {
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
    add_next_index_string(
        return_value,
        &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
    );
    if strncmp(
        &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
        PDO_ERR_NONE.as_ptr(),
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    ) != 0
    {
        if (*(*(*stmt).dbh).methods).fetch_err.is_some() {
            (*(*(*stmt).dbh).methods)
                .fetch_err
                .expect("non-null function pointer")((*stmt).dbh, stmt, return_value);
        }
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
pub unsafe extern "C" fn zim_PDOStatement_setAttribute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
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
                current_block_69 = 777662472977924419;
            } else {
                current_block_69 = 13797916685926291137;
            }
        } else {
            current_block_69 = 13797916685926291137;
        }
        match current_block_69 {
            777662472977924419 => {}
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
                            current_block_69 = 777662472977924419;
                        } else {
                            current_block_69 = 1924505913685386279;
                        }
                    } else {
                        current_block_69 = 1924505913685386279;
                    }
                    match current_block_69 {
                        777662472977924419 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            zend_parse_arg_zval_deref(
                                _arg,
                                &raw mut value,
                                1 as ::core::ffi::c_int != 0,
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
    let mut stmt: *mut pdo_stmt_t =
        php_pdo_stmt_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*stmt).dbh.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    if (*(*stmt).methods).set_attribute.is_none() {
        pdo_raise_impl_error(
            (*stmt).dbh,
            stmt,
            b"IM001\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"This driver doesn't support setting attributes\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    memcpy(
        &raw mut (*stmt).error_code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    if (*(*stmt).methods)
        .set_attribute
        .expect("non-null function pointer")(stmt, attr, value)
        != 0
    {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    if strcmp(
        &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
        PDO_ERR_NONE.as_ptr(),
    ) != 0 as ::core::ffi::c_int
    {
        pdo_handle_error((*stmt).dbh, stmt);
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
unsafe extern "C" fn generic_stmt_attr_get(
    mut stmt: *mut pdo_stmt_t,
    mut return_value: *mut zval,
    mut attr: zend_long,
) -> bool {
    match attr {
        20 => {
            (*return_value).u1.type_info = (if (*stmt).supports_placeholders() as ::core::ffi::c_int
                == PDO_PLACEHOLDER_NONE as ::core::ffi::c_int
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return 1 as ::core::ffi::c_int != 0;
        }
        _ => {}
    }
    return 0 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDOStatement_getAttribute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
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
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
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
    let mut stmt: *mut pdo_stmt_t =
        php_pdo_stmt_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*stmt).dbh.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    if (*(*stmt).methods).get_attribute.is_none() {
        if !generic_stmt_attr_get(stmt, return_value, attr) {
            pdo_raise_impl_error(
                (*stmt).dbh,
                stmt,
                b"IM001\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                b"This driver doesn't support getting attributes\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        return;
    }
    memcpy(
        &raw mut (*stmt).error_code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    match (*(*stmt).methods)
        .get_attribute
        .expect("non-null function pointer")(stmt, attr, return_value)
    {
        -1 => {
            if strcmp(
                &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
                PDO_ERR_NONE.as_ptr(),
            ) != 0 as ::core::ffi::c_int
            {
                pdo_handle_error((*stmt).dbh, stmt);
            }
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        0 => {
            if !generic_stmt_attr_get(stmt, return_value, attr) {
                pdo_raise_impl_error(
                    (*stmt).dbh,
                    stmt,
                    b"IM001\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    b"driver doesn't support getting that attribute\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            return;
        }
        _ => return,
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDOStatement_columnCount(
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
    let mut stmt: *mut pdo_stmt_t =
        php_pdo_stmt_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*stmt).dbh.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = (*stmt).column_count as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDOStatement_getColumnMeta(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut colno: zend_long = 0;
    let mut col: *mut pdo_column_data = ::core::ptr::null_mut::<pdo_column_data>();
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
                    &raw mut colno,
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
    let mut stmt: *mut pdo_stmt_t =
        php_pdo_stmt_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*stmt).dbh.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_negative(colno) {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*stmt).methods).get_column_meta.is_none() {
        pdo_raise_impl_error(
            (*stmt).dbh,
            stmt,
            b"IM001\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"driver doesn't support meta data\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    memcpy(
        &raw mut (*stmt).error_code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    if FAILURE as ::core::ffi::c_int
        == (*(*stmt).methods)
            .get_column_meta
            .expect("non-null function pointer")(stmt, colno, return_value)
    {
        if strcmp(
            &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0 as ::core::ffi::c_int
        {
            pdo_handle_error((*stmt).dbh, stmt);
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_absent((*stmt).columns.is_null()) || colno >= (*stmt).column_count as zend_long {
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_UNDEF as uint32_t;
        pdo_raise_impl_error(
            (*stmt).dbh,
            stmt,
            b"07009\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"invalid column index\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    col = (*stmt).columns.offset(colno as isize) as *mut pdo_column_data;
    add_assoc_str(
        return_value,
        b"name\0" as *const u8 as *const ::core::ffi::c_char,
        zend_string_copy((*col).name as *mut zend_string) as *mut zend_string,
    );
    add_assoc_long(
        return_value,
        b"len\0" as *const u8 as *const ::core::ffi::c_char,
        (*col).maxlen as zend_long,
    );
    add_assoc_long(
        return_value,
        b"precision\0" as *const u8 as *const ::core::ffi::c_char,
        (*col).precision as zend_long,
    );
}
#[no_mangle]
pub unsafe extern "C" fn pdo_stmt_free_default_fetch_mode(mut stmt: *mut pdo_stmt_t) {
    let mut default_fetch_mode: pdo_fetch_type =
        ((*stmt).default_fetch_type as ::core::ffi::c_uint & !PDO_FETCH_FLAGS) as pdo_fetch_type;
    if default_fetch_mode as ::core::ffi::c_uint
        == PDO_FETCH_INTO as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_present((*stmt).fetch.into.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_object_release((*stmt).fetch.into);
        }
    } else if default_fetch_mode as ::core::ffi::c_uint
        == PDO_FETCH_CLASS as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_present((*stmt).fetch.cls.ctor_args.is_null()) {
            zend_array_release((*stmt).fetch.cls.ctor_args as *mut zend_array);
        }
    }
    memset(
        &raw mut (*stmt).fetch as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<C2RustUnnamed_15>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn pdo_stmt_setup_fetch_mode(
    mut stmt: *mut pdo_stmt_t,
    mut mode: zend_long,
    mut mode_arg_num: uint32_t,
    mut args: *mut zval,
    mut variadic_num_args: uint32_t,
) -> bool {
    let mut flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut arg1_arg_num: uint32_t = mode_arg_num.wrapping_add(1 as uint32_t);
    let mut constructor_arg_num: uint32_t = mode_arg_num.wrapping_add(2 as uint32_t);
    let mut total_num_args: uint32_t = mode_arg_num.wrapping_add(variadic_num_args);
    let mut fetch_type: zend_long = mode & !PDO_FETCH_FLAGS as zend_long;
    let mut fetch_column: zend_long = 0 as zend_long;
    let mut fetch_class: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut fetch_ctor_args: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut fetch_into: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut old_into: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut old_ctor_args: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    flags = (mode & PDO_FETCH_FLAGS as zend_long) as ::core::ffi::c_int;
    if !pdo_verify_fetch_mode(
        (*(*stmt).dbh).default_fetch_type as uint32_t,
        mode,
        mode_arg_num,
        false_0 != 0,
    ) {
        return false_0 != 0;
    }
    match fetch_type {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 11 | 12 => {
            if php_zend_type_core::value_is_nonzero(variadic_num_args) {
                let mut func: *mut zend_string = get_active_function_or_method_name();
                zend_argument_count_error(
                    b"%s() expects exactly %d arguments for the fetch mode provided, %d given\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*func).val as *mut ::core::ffi::c_char,
                    mode_arg_num,
                    total_num_args,
                );
                zend_string_release(func as *mut zend_string);
                return false_0 != 0;
            }
        }
        7 => {
            if php_zend_type_core::value_is_not_one(variadic_num_args) {
                let mut func_0: *mut zend_string = get_active_function_or_method_name();
                zend_argument_count_error(
                    b"%s() expects exactly %d arguments for the fetch mode provided, %d given\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*func_0).val as *mut ::core::ffi::c_char,
                    arg1_arg_num,
                    total_num_args,
                );
                zend_string_release(func_0 as *mut zend_string);
                return false_0 != 0;
            }
            if zval_get_type(args.offset(0 as ::core::ffi::c_int as isize) as *mut zval)
                as ::core::ffi::c_int
                != IS_LONG
            {
                zend_argument_type_error(
                    arg1_arg_num,
                    b"must be of type int, %s given\0" as *const u8 as *const ::core::ffi::c_char,
                    zend_zval_value_name(args.offset(0 as ::core::ffi::c_int as isize) as *mut zval),
                );
                return false_0 != 0;
            }
            if (*args.offset(0 as ::core::ffi::c_int as isize)).value.lval < 0 as zend_long {
                zend_argument_value_error(
                    arg1_arg_num,
                    b"must be greater than or equal to 0\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return false_0 != 0;
            }
            fetch_column = (*args.offset(0 as ::core::ffi::c_int as isize)).value.lval;
        }
        8 => {
            if flags as ::core::ffi::c_uint & PDO_FETCH_CLASSTYPE == PDO_FETCH_CLASSTYPE {
                if php_zend_type_core::value_is_nonzero(variadic_num_args) {
                    let mut func_1: *mut zend_string = get_active_function_or_method_name();
                    zend_argument_count_error(
                        b"%s() expects exactly %d arguments for the fetch mode provided, %d given\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*func_1).val as *mut ::core::ffi::c_char,
                        mode_arg_num,
                        total_num_args,
                    );
                    zend_string_release(func_1 as *mut zend_string);
                    return false_0 != 0;
                }
            } else {
                let mut cep: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
                if php_zend_type_core::value_is_zero(variadic_num_args) {
                    let mut func_2: *mut zend_string = get_active_function_or_method_name();
                    zend_argument_count_error(
                        b"%s() expects at least %d arguments for the fetch mode provided, %d given\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*func_2).val as *mut ::core::ffi::c_char,
                        arg1_arg_num,
                        total_num_args,
                    );
                    zend_string_release(func_2 as *mut zend_string);
                    return false_0 != 0;
                }
                if variadic_num_args > 2 as uint32_t {
                    let mut func_3: *mut zend_string = get_active_function_or_method_name();
                    zend_argument_count_error(
                        b"%s() expects at most %d arguments for the fetch mode provided, %d given\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*func_3).val as *mut ::core::ffi::c_char,
                        constructor_arg_num,
                        total_num_args,
                    );
                    zend_string_release(func_3 as *mut zend_string);
                    return false_0 != 0;
                }
                if zval_get_type(args.offset(0 as ::core::ffi::c_int as isize) as *mut zval)
                    as ::core::ffi::c_int
                    != IS_STRING
                {
                    zend_argument_type_error(
                        arg1_arg_num,
                        b"must be of type string, %s given\0" as *const u8
                            as *const ::core::ffi::c_char,
                        zend_zval_value_name(
                            args.offset(0 as ::core::ffi::c_int as isize) as *mut zval
                        ),
                    );
                    return false_0 != 0;
                }
                cep = zend_lookup_class(
                    (*args.offset(0 as ::core::ffi::c_int as isize)).value.str_0
                        as *mut zend_string,
                );
                if php_zend_type_core::ptr_is_absent(cep.is_null()) {
                    zend_argument_type_error(
                        arg1_arg_num,
                        b"must be a valid class\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    return false_0 != 0;
                }
                if variadic_num_args == 2 as uint32_t {
                    if zval_get_type(args.offset(1 as ::core::ffi::c_int as isize) as *mut zval)
                        as ::core::ffi::c_int
                        != IS_NULL
                        && zval_get_type(args.offset(1 as ::core::ffi::c_int as isize) as *mut zval)
                            as ::core::ffi::c_int
                            != IS_ARRAY
                    {
                        zend_argument_type_error(
                            constructor_arg_num,
                            b"must be of type ?array, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(
                                args.offset(1 as ::core::ffi::c_int as isize) as *mut zval
                            ),
                        );
                        return false_0 != 0;
                    }
                    if zval_get_type(args.offset(1 as ::core::ffi::c_int as isize) as *mut zval)
                        as ::core::ffi::c_int
                        == IS_ARRAY
                        && zend_hash_num_elements(
                            (*args.offset(1 as ::core::ffi::c_int as isize)).value.arr,
                        ) != 0
                    {
                        if php_zend_type_core::ptr_is_absent((*cep).constructor.is_null()) {
                            zend_argument_value_error(
                                constructor_arg_num,
                                b"must be empty when class provided in argument #%d ($class) does not have a constructor\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                arg1_arg_num,
                            );
                            return false_0 != 0;
                        }
                        fetch_ctor_args = (*args.offset(1 as ::core::ffi::c_int as isize)).value.arr
                            as *mut HashTable;
                    }
                }
                fetch_class = cep;
            }
        }
        9 => {
            if total_num_args != arg1_arg_num {
                let mut func_4: *mut zend_string = get_active_function_or_method_name();
                zend_argument_count_error(
                    b"%s() expects exactly %d arguments for the fetch mode provided, %d given\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*func_4).val as *mut ::core::ffi::c_char,
                    arg1_arg_num,
                    total_num_args,
                );
                zend_string_release(func_4 as *mut zend_string);
                return false_0 != 0;
            }
            if zval_get_type(args.offset(0 as ::core::ffi::c_int as isize) as *mut zval)
                as ::core::ffi::c_int
                != IS_OBJECT
            {
                zend_argument_type_error(
                    arg1_arg_num,
                    b"must be of type object, %s given\0" as *const u8
                        as *const ::core::ffi::c_char,
                    zend_zval_value_name(args.offset(0 as ::core::ffi::c_int as isize) as *mut zval),
                );
                return false_0 != 0;
            }
            fetch_into =
                (*args.offset(0 as ::core::ffi::c_int as isize)).value.obj as *mut zend_object;
        }
        _ => {
            zend_argument_value_error(
                mode_arg_num,
                b"must be one of the PDO::FETCH_* constants\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return false_0 != 0;
        }
    }
    if (*stmt).default_fetch_type as ::core::ffi::c_uint & !PDO_FETCH_FLAGS
        == PDO_FETCH_INTO as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        old_into = (*stmt).fetch.into;
    } else if (*stmt).default_fetch_type as ::core::ffi::c_uint & !PDO_FETCH_FLAGS
        == PDO_FETCH_CLASS as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        old_ctor_args = (*stmt).fetch.cls.ctor_args;
    }
    memset(
        &raw mut (*stmt).fetch as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<C2RustUnnamed_15>() as size_t,
    );
    match fetch_type {
        7 => {
            (*stmt).fetch.column = fetch_column as ::core::ffi::c_int;
        }
        8 => {
            (*stmt).fetch.cls.ce = fetch_class;
            if php_zend_type_core::ptr_is_present(fetch_ctor_args.is_null()) {
                zend_gc_try_addref(&raw mut (*fetch_ctor_args).gc);
                (*stmt).fetch.cls.ctor_args = fetch_ctor_args;
            }
        }
        9 => {
            zend_gc_addref(&raw mut (*fetch_into).gc);
            (*stmt).fetch.into = fetch_into;
        }
        _ => {}
    }
    if fetch_type == PDO_FETCH_USE_DEFAULT as ::core::ffi::c_int as zend_long {
        (*stmt).default_fetch_type = (*(*stmt).dbh).default_fetch_type as pdo_fetch_type;
    } else {
        (*stmt).default_fetch_type = mode as pdo_fetch_type;
    }
    if php_zend_type_core::ptr_is_present(old_into.is_null()) {
        zend_object_release(old_into);
    }
    if php_zend_type_core::ptr_is_present(old_ctor_args.is_null()) {
        zend_array_release(old_ctor_args as *mut zend_array);
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDOStatement_setFetchMode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fetch_mode: zend_long = 0;
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut num_args: uint32_t = 0 as uint32_t;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l*\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fetch_mode,
        &raw mut args,
        &raw mut num_args,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut stmt: *mut pdo_stmt_t =
        php_pdo_stmt_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*stmt).dbh.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    if (*stmt).in_fetch() != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot change default fetch mode while fetching\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if !pdo_stmt_setup_fetch_mode(stmt, fetch_mode, 1 as uint32_t, args, num_args) {
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn pdo_stmt_do_next_rowset(mut stmt: *mut pdo_stmt_t) -> bool {
    pdo_stmt_reset_columns(stmt);
    if (*(*stmt).methods)
        .next_rowset
        .expect("non-null function pointer")(stmt)
        == 0
    {
        (*stmt).set_executed(0 as uint16_t as uint16_t);
        return 0 as ::core::ffi::c_int != 0;
    }
    pdo_stmt_describe_columns(stmt);
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDOStatement_nextRowset(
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
    let mut stmt: *mut pdo_stmt_t =
        php_pdo_stmt_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*stmt).dbh.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    if (*(*stmt).methods).next_rowset.is_none() {
        pdo_raise_impl_error(
            (*stmt).dbh,
            stmt,
            b"IM001\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"driver does not support multiple rowsets\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    memcpy(
        &raw mut (*stmt).error_code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    if !pdo_stmt_do_next_rowset(stmt) {
        if strcmp(
            &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0 as ::core::ffi::c_int
        {
            pdo_handle_error((*stmt).dbh, stmt);
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDOStatement_closeCursor(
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
    let mut stmt: *mut pdo_stmt_t =
        php_pdo_stmt_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*stmt).dbh.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    if !pdo_stmt_disallow_reentrant_param_event(stmt) {
        return;
    }
    if (*(*stmt).methods).cursor_closer.is_none() {
        loop {
            while (*(*stmt).methods)
                .fetcher
                .expect("non-null function pointer")(
                stmt, PDO_FETCH_ORI_NEXT, 0 as zend_long
            ) != 0
            {}
            if (*(*stmt).methods).next_rowset.is_none() {
                break;
            }
            if !pdo_stmt_do_next_rowset(stmt) {
                break;
            }
        }
        (*stmt).set_executed(0 as uint16_t as uint16_t);
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    memcpy(
        &raw mut (*stmt).error_code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        PDO_ERR_NONE.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    if (*(*stmt).methods)
        .cursor_closer
        .expect("non-null function pointer")(stmt)
        == 0
    {
        if strcmp(
            &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0 as ::core::ffi::c_int
        {
            pdo_handle_error((*stmt).dbh, stmt);
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*stmt).set_executed(0 as uint16_t as uint16_t);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDOStatement_debugDumpParams(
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
    let mut out: *mut php_stream = _php_stream_open_wrapper_ex(
        b"php://output\0" as *const u8 as *const ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<php_stream_context>(),
    );
    let mut param: *mut pdo_bound_param_data = ::core::ptr::null_mut::<pdo_bound_param_data>();
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut stmt: *mut pdo_stmt_t =
        php_pdo_stmt_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*stmt).dbh.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent(out.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    _php_stream_printf(
        out,
        b"SQL: [%zd] \0" as *const u8 as *const ::core::ffi::c_char,
        (*(*stmt).query_string).len,
    );
    _php_stream_write(
        out,
        &raw mut (*(*stmt).query_string).val as *mut ::core::ffi::c_char,
        (*(*stmt).query_string).len,
    );
    _php_stream_write(
        out,
        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
        1 as size_t,
    );
    if php_zend_type_core::ptr_is_present((*stmt).active_query_string.is_null()) && (*stmt).active_query_string != (*stmt).query_string
    {
        _php_stream_printf(
            out,
            b"Sent SQL: [%zd] \0" as *const u8 as *const ::core::ffi::c_char,
            (*(*stmt).active_query_string).len,
        );
        _php_stream_write(
            out,
            &raw mut (*(*stmt).active_query_string).val as *mut ::core::ffi::c_char,
            (*(*stmt).active_query_string).len,
        );
        _php_stream_write(
            out,
            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
            1 as size_t,
        );
    }
    _php_stream_printf(
        out,
        b"Params:  %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present((*stmt).bound_params.is_null()) {
            zend_hash_num_elements((*stmt).bound_params)
        } else {
            0 as uint32_t
        },
    );
    if php_zend_type_core::ptr_is_present((*stmt).bound_params.is_null()) {
        let mut num: zend_ulong = 0;
        let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut __ht: *const HashTable = (*stmt).bound_params;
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
        let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize)
            as *mut zval;
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z = __z.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z as *mut Bucket;
                __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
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
                num = __h;
                key = __key;
                param = (*_z).value.ptr as *mut pdo_bound_param_data;
                if php_zend_type_core::ptr_is_present(key.is_null()) {
                    _php_stream_printf(
                        out,
                        b"Key: Name: [%zd] %.*s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        (*key).len,
                        (*key).len as ::core::ffi::c_int,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                    );
                } else {
                    _php_stream_printf(
                        out,
                        b"Key: Position #%lu:\n\0" as *const u8 as *const ::core::ffi::c_char,
                        num,
                    );
                }
                _php_stream_printf(
                    out,
                    b"paramno=%ld\nname=[%zd] \"%.*s\"\nis_param=%d\nparam_type=%d\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*param).paramno,
                    if php_zend_type_core::ptr_is_present((*param).name.is_null()) {
                        (*(*param).name).len
                    } else {
                        0 as size_t
                    },
                    if php_zend_type_core::ptr_is_present((*param).name.is_null()) {
                        (*(*param).name).len as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    },
                    if php_zend_type_core::ptr_is_present((*param).name.is_null()) {
                        &raw mut (*(*param).name).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    (*param).is_param,
                    (*param).param_type as ::core::ffi::c_uint,
                );
            }
            _count = _count.wrapping_sub(1);
        }
    }
    _php_stream_free(out, PHP_STREAM_FREE_CLOSE);
}
#[no_mangle]
pub unsafe extern "C" fn zim_PDOStatement_getIterator(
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
    zend_create_internal_iterator_zval(return_value, &raw mut (*execute_data).This);
}
unsafe extern "C" fn dbstmt_prop_write(
    mut object: *mut zend_object,
    mut name: *mut zend_string,
    mut value: *mut zval,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
) -> *mut zval {
    if zend_string_equals_cstr(
        name,
        b"queryString\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        let mut query_string: *mut zval = (&raw mut (*object).properties_table as *mut zval)
            .offset(0 as ::core::ffi::c_int as isize)
            as *mut zval;
        if !(zval_get_type(query_string) as ::core::ffi::c_int == IS_UNDEF) {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Property queryString is read only\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return value;
        }
    }
    return zend_std_write_property(object, name, value as *mut zval, cache_slot) as *mut zval;
}
unsafe extern "C" fn dbstmt_prop_delete(
    mut object: *mut zend_object,
    mut name: *mut zend_string,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
) {
    if zend_string_equals_cstr(
        name,
        b"queryString\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Property queryString is read only\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        zend_std_unset_property(object, name, cache_slot);
    };
}
unsafe extern "C" fn dbstmt_method_get(
    mut object_pp: *mut *mut zend_object,
    mut method_name: *mut zend_string,
    mut key: *const zval,
) -> *mut zend_function {
    let mut current_block: u64;
    let mut fbc: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut lc_method_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut object: *mut zend_object = *object_pp;
    lc_method_name = zend_string_tolower(method_name);
    fbc = zend_hash_find_ptr(
        &raw mut (*(*object).ce).function_table,
        lc_method_name as *mut zend_string,
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_absent(fbc.is_null()) {
        let mut stmt: *mut pdo_stmt_t = php_pdo_stmt_fetch_object(object);
        if php_zend_type_core::ptr_is_present((*stmt).dbh.is_null()) {
            if (*(*stmt).dbh).cls_methods
                [PDO_DBH_DRIVER_METHOD_KIND_STMT as ::core::ffi::c_int as usize]
                .is_null()
            {
                if !pdo_hash_methods(
                    php_pdo_dbh_fetch_object((*stmt).database_object_handle),
                    PDO_DBH_DRIVER_METHOD_KIND_STMT as ::core::ffi::c_int,
                ) || (*(*stmt).dbh).cls_methods
                    [PDO_DBH_DRIVER_METHOD_KIND_STMT as ::core::ffi::c_int as usize]
                    .is_null()
                {
                    current_block = 951573729253901457;
                } else {
                    current_block = 4906268039856690917;
                }
            } else {
                current_block = 4906268039856690917;
            }
            match current_block {
                951573729253901457 => {}
                _ => {
                    fbc = zend_hash_find_ptr(
                        (*(*stmt).dbh).cls_methods
                            [PDO_DBH_DRIVER_METHOD_KIND_STMT as ::core::ffi::c_int as usize],
                        lc_method_name as *mut zend_string,
                    ) as *mut zend_function;
                    php_zend_type_core::ptr_is_absent(fbc.is_null());
                }
            }
        }
    }
    zend_string_release_ex(
        lc_method_name as *mut zend_string,
        0 as ::core::ffi::c_int != 0,
    );
    if php_zend_type_core::ptr_is_absent(fbc.is_null()) {
        fbc = zend_std_get_method(object_pp, method_name, key as *const zval) as *mut zend_function;
    }
    return fbc;
}
unsafe extern "C" fn dbstmt_get_gc(
    mut object: *mut zend_object,
    mut gc_data: *mut *mut zval,
    mut gc_count: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    let mut stmt: *mut pdo_stmt_t = php_pdo_stmt_fetch_object(object);
    let mut default_fetch_mode: pdo_fetch_type =
        ((*stmt).default_fetch_type as ::core::ffi::c_uint & !PDO_FETCH_FLAGS) as pdo_fetch_type;
    let mut gc_buffer: *mut zend_get_gc_buffer = zend_get_gc_buffer_create();
    if php_zend_type_core::ptr_is_present((*stmt).database_object_handle.is_null()) {
        zend_get_gc_buffer_add_obj(
            gc_buffer,
            (*stmt).database_object_handle as *mut zend_object,
        );
    }
    if default_fetch_mode as ::core::ffi::c_uint
        == PDO_FETCH_INTO as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_present((*stmt).fetch.into.is_null()) {
            zend_get_gc_buffer_add_obj(gc_buffer, (*stmt).fetch.into as *mut zend_object);
        }
    } else if default_fetch_mode as ::core::ffi::c_uint
        == PDO_FETCH_CLASS as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::ptr_is_present((*stmt).fetch.cls.ctor_args.is_null())
    {
        zend_get_gc_buffer_add_ht(gc_buffer, (*stmt).fetch.cls.ctor_args);
    }
    if php_zend_type_core::ptr_is_present((*stmt).bound_params.is_null()) {
        let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut __ht: *const HashTable = (*stmt).bound_params;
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
                val = _z;
                let mut param: *mut pdo_bound_param_data =
                    (*val).value.ptr as *mut pdo_bound_param_data;
                zend_get_gc_buffer_add_zval(gc_buffer, &raw mut (*param).parameter);
                zend_get_gc_buffer_add_zval(gc_buffer, &raw mut (*param).driver_params);
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*stmt).bound_columns.is_null()) {
        let mut val_0: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut __ht_0: *const HashTable = (*stmt).bound_columns;
        let mut _count_0: uint32_t = (*__ht_0).nNumUsed;
        let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
            ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                (::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_div(HASH_FLAG_PACKED as size_t),
            ),
        );
        let mut _z_0: *mut zval = (*__ht_0).c2rust_unnamed.arPacked as *mut zval;
        while php_zend_type_core::value_is_positive(_count_0) {
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                val_0 = _z_0;
                let mut param_0: *mut pdo_bound_param_data =
                    (*val_0).value.ptr as *mut pdo_bound_param_data;
                zend_get_gc_buffer_add_zval(gc_buffer, &raw mut (*param_0).parameter);
                zend_get_gc_buffer_add_zval(gc_buffer, &raw mut (*param_0).driver_params);
            }
            _z_0 = (_z_0 as *mut ::core::ffi::c_char).offset(_size_0 as isize) as *mut zval;
            _count_0 = _count_0.wrapping_sub(1);
        }
    }
    zend_get_gc_buffer_use(gc_buffer, gc_data as *mut *mut zval, gc_count);
    if php_zend_type_core::ptr_is_absent((*object).properties.is_null())
        && (*(*object).ce).default_properties_count <= 1 as ::core::ffi::c_int
    {
        return ::core::ptr::null_mut::<HashTable>();
    } else {
        return zend_std_get_properties(object);
    };
}
#[no_mangle]
pub static mut pdo_dbstmt_object_handlers: zend_object_handlers = _zend_object_handlers {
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
pub static mut pdo_row_object_handlers: zend_object_handlers = _zend_object_handlers {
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
pub unsafe extern "C" fn php_pdo_free_statement(mut stmt: *mut pdo_stmt_t) {
    if php_zend_type_core::ptr_is_present((*stmt).bound_params.is_null()) {
        zend_hash_destroy((*stmt).bound_params);
        if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _efree_8((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _efree_16((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _efree_24((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _efree_32((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _efree_40((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _efree_48((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _efree_56((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _efree_64((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _efree_80((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _efree_96((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _efree_112((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _efree_128((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _efree_160((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _efree_192((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _efree_224((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _efree_256((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _efree_320((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _efree_384((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _efree_448((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _efree_512((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _efree_640((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _efree_768((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _efree_896((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _efree_1024((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _efree_1280((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _efree_1536((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _efree_1792((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _efree_2048((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _efree_2560((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _efree_3072((*stmt).bound_params as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _efree_large(
                    (*stmt).bound_params as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            } else {
                _efree_huge(
                    (*stmt).bound_params as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            }
        } else {
            _efree((*stmt).bound_params as *mut ::core::ffi::c_void);
        }
        (*stmt).bound_params = ::core::ptr::null_mut::<HashTable>();
    }
    if php_zend_type_core::ptr_is_present((*stmt).bound_param_map.is_null()) {
        zend_hash_destroy((*stmt).bound_param_map);
        if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _efree_8((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _efree_16((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _efree_24((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _efree_32((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _efree_40((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _efree_48((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _efree_56((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _efree_64((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _efree_80((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _efree_96((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _efree_112((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _efree_128((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _efree_160((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _efree_192((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _efree_224((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _efree_256((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _efree_320((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _efree_384((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _efree_448((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _efree_512((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _efree_640((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _efree_768((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _efree_896((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _efree_1024((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _efree_1280((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _efree_1536((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _efree_1792((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _efree_2048((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _efree_2560((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _efree_3072((*stmt).bound_param_map as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _efree_large(
                    (*stmt).bound_param_map as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            } else {
                _efree_huge(
                    (*stmt).bound_param_map as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            }
        } else {
            _efree((*stmt).bound_param_map as *mut ::core::ffi::c_void);
        }
        (*stmt).bound_param_map = ::core::ptr::null_mut::<HashTable>();
    }
    if php_zend_type_core::ptr_is_present((*stmt).bound_columns.is_null()) {
        zend_hash_destroy((*stmt).bound_columns);
        if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _efree_8((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _efree_16((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _efree_24((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _efree_32((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _efree_40((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _efree_48((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _efree_56((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _efree_64((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _efree_80((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _efree_96((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _efree_112((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _efree_128((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _efree_160((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _efree_192((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _efree_224((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _efree_256((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _efree_320((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _efree_384((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _efree_448((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _efree_512((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _efree_640((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _efree_768((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _efree_896((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _efree_1024((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _efree_1280((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _efree_1536((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _efree_1792((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _efree_2048((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _efree_2560((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _efree_3072((*stmt).bound_columns as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _efree_large(
                    (*stmt).bound_columns as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            } else {
                _efree_huge(
                    (*stmt).bound_columns as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            }
        } else {
            _efree((*stmt).bound_columns as *mut ::core::ffi::c_void);
        }
        (*stmt).bound_columns = ::core::ptr::null_mut::<HashTable>();
    }
    if php_zend_type_core::ptr_is_present((*stmt).methods.is_null()) && (*(*stmt).methods).dtor.is_some() {
        (*(*stmt).methods).dtor.expect("non-null function pointer")(stmt);
    }
    if php_zend_type_core::ptr_is_present((*stmt).active_query_string.is_null()) {
        zend_string_release((*stmt).active_query_string as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present((*stmt).query_string.is_null()) {
        zend_string_release((*stmt).query_string as *mut zend_string);
    }
    pdo_stmt_reset_columns(stmt);
    pdo_stmt_free_default_fetch_mode(stmt);
    if php_zend_type_core::ptr_is_present((*stmt).database_object_handle.is_null()) {
        zend_object_release((*stmt).database_object_handle);
        (*stmt).database_object_handle = ::core::ptr::null_mut::<zend_object>();
    }
    zend_object_std_dtor(&raw mut (*stmt).std);
}
#[no_mangle]
pub unsafe extern "C" fn pdo_dbstmt_free_storage(mut std: *mut zend_object) {
    let mut stmt: *mut pdo_stmt_t = php_pdo_stmt_fetch_object(std);
    php_pdo_free_statement(stmt);
}
#[no_mangle]
pub unsafe extern "C" fn pdo_dbstmt_new(mut ce: *mut zend_class_entry) -> *mut zend_object {
    let mut stmt: *mut pdo_stmt_t = ::core::ptr::null_mut::<pdo_stmt_t>();
    stmt = zend_object_alloc(::core::mem::size_of::<pdo_stmt_t>() as size_t, ce) as *mut pdo_stmt_t;
    zend_object_std_init(&raw mut (*stmt).std, ce);
    object_properties_init(&raw mut (*stmt).std, ce);
    return &raw mut (*stmt).std;
}
unsafe extern "C" fn pdo_stmt_iter_dtor(mut iter: *mut zend_object_iterator) {
    let mut I: *mut php_pdo_iterator = iter as *mut php_pdo_iterator;
    zval_ptr_dtor(&raw mut (*I).iter.data);
    if !(zval_get_type(&raw mut (*I).fetch_ahead) as ::core::ffi::c_int == IS_UNDEF) {
        zval_ptr_dtor(&raw mut (*I).fetch_ahead);
        (*I).fetch_ahead.u1.type_info = IS_UNDEF as uint32_t;
    }
}
unsafe extern "C" fn pdo_stmt_iter_valid(mut iter: *mut zend_object_iterator) -> zend_result {
    let mut I: *mut php_pdo_iterator = iter as *mut php_pdo_iterator;
    return (if zval_get_type(&raw mut (*I).fetch_ahead) as ::core::ffi::c_int == IS_UNDEF {
        FAILURE as ::core::ffi::c_int
    } else {
        SUCCESS as ::core::ffi::c_int
    }) as zend_result;
}
unsafe extern "C" fn pdo_stmt_iter_get_data(mut iter: *mut zend_object_iterator) -> *mut zval {
    let mut I: *mut php_pdo_iterator = iter as *mut php_pdo_iterator;
    if zval_get_type(&raw mut (*I).fetch_ahead) as ::core::ffi::c_int == IS_UNDEF {
        return ::core::ptr::null_mut::<zval>();
    }
    return &raw mut (*I).fetch_ahead;
}
unsafe extern "C" fn pdo_stmt_iter_get_key(
    mut iter: *mut zend_object_iterator,
    mut key: *mut zval,
) {
    let mut I: *mut php_pdo_iterator = iter as *mut php_pdo_iterator;
    if (*I).key == -(1 as ::core::ffi::c_int) as zend_ulong {
        (*key).u1.type_info = IS_NULL as uint32_t;
    } else {
        let mut __z: *mut zval = key;
        (*__z).value.lval = (*I).key as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    };
}
unsafe extern "C" fn pdo_stmt_iter_move_forwards(mut iter: *mut zend_object_iterator) {
    let mut I: *mut php_pdo_iterator = iter as *mut php_pdo_iterator;
    let mut stmt: *mut pdo_stmt_t =
        php_pdo_stmt_fetch_object((*I).iter.data.value.obj as *mut zend_object);
    if !(zval_get_type(&raw mut (*I).fetch_ahead) as ::core::ffi::c_int == IS_UNDEF) {
        zval_ptr_dtor(&raw mut (*I).fetch_ahead);
        (*I).fetch_ahead.u1.type_info = IS_UNDEF as uint32_t;
    }
    if !do_fetch(
        stmt,
        &raw mut (*I).fetch_ahead,
        PDO_FETCH_USE_DEFAULT,
        PDO_FETCH_ORI_NEXT,
        0 as zend_long,
        ::core::ptr::null_mut::<zval>(),
    ) {
        if strcmp(
            &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0 as ::core::ffi::c_int
        {
            pdo_handle_error((*stmt).dbh, stmt);
        }
        (*I).key = -(1 as ::core::ffi::c_int) as zend_ulong;
        (*I).fetch_ahead.u1.type_info = IS_UNDEF as uint32_t;
        return;
    }
    (*I).key = (*I).key.wrapping_add(1);
}
static mut pdo_stmt_iter_funcs: zend_object_iterator_funcs = unsafe {
    _zend_object_iterator_funcs {
        dtor: Some(pdo_stmt_iter_dtor as unsafe extern "C" fn(*mut zend_object_iterator) -> ()),
        valid: Some(
            pdo_stmt_iter_valid as unsafe extern "C" fn(*mut zend_object_iterator) -> zend_result,
        ),
        get_current_data: Some(
            pdo_stmt_iter_get_data as unsafe extern "C" fn(*mut zend_object_iterator) -> *mut zval,
        ),
        get_current_key: Some(
            pdo_stmt_iter_get_key
                as unsafe extern "C" fn(*mut zend_object_iterator, *mut zval) -> (),
        ),
        move_forward: Some(
            pdo_stmt_iter_move_forwards as unsafe extern "C" fn(*mut zend_object_iterator) -> (),
        ),
        rewind: None,
        invalidate_current: None,
        get_gc: None,
    }
};
#[no_mangle]
pub unsafe extern "C" fn pdo_stmt_iter_get(
    mut ce: *mut zend_class_entry,
    mut object: *mut zval,
    mut by_ref: ::core::ffi::c_int,
) -> *mut zend_object_iterator {
    if php_zend_type_core::value_is_nonzero(by_ref) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"An iterator cannot be used with foreach by reference\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_object_iterator>();
    }
    let mut stmt: *mut pdo_stmt_t =
        php_pdo_stmt_fetch_object((*object).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*stmt).dbh.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s object is uninitialized\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_object_iterator>();
    }
    let mut I: *mut php_pdo_iterator = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<php_pdo_iterator>() as size_t,
    ) as *mut php_pdo_iterator;
    zend_iterator_init(&raw mut (*I).iter);
    (*I).iter.funcs = &raw const pdo_stmt_iter_funcs;
    zval_addref_p(object as *mut zval);
    let mut __z: *mut zval = &raw mut (*I).iter.data;
    (*__z).value.obj = (*object).value.obj;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    if !do_fetch(
        stmt,
        &raw mut (*I).fetch_ahead,
        PDO_FETCH_USE_DEFAULT,
        PDO_FETCH_ORI_NEXT,
        0 as zend_long,
        ::core::ptr::null_mut::<zval>(),
    ) {
        if strcmp(
            &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
            PDO_ERR_NONE.as_ptr(),
        ) != 0 as ::core::ffi::c_int
        {
            pdo_handle_error((*stmt).dbh, stmt);
        }
        (*I).key = -(1 as ::core::ffi::c_int) as zend_ulong;
        (*I).fetch_ahead.u1.type_info = IS_UNDEF as uint32_t;
    }
    return &raw mut (*I).iter;
}
unsafe extern "C" fn row_read_column_name(
    mut stmt: *mut pdo_stmt_t,
    mut name: *mut zend_string,
    mut rv: *mut zval,
) -> *mut zval {
    let mut colno: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while (colno as int32_t) < (*stmt).column_count {
        if zend_string_equals((*(*stmt).columns.offset(colno as isize)).name, name) {
            fetch_value(stmt, rv, colno, ::core::ptr::null_mut::<pdo_param_type>());
            return rv;
        }
        colno += 1;
    }
    return ::core::ptr::null_mut::<zval>();
}
unsafe extern "C" fn row_read_column_number(
    mut stmt: *mut pdo_stmt_t,
    mut column: zend_long,
    mut rv: *mut zval,
) -> *mut zval {
    if php_zend_type_core::value_is_nonnegative(column) && column < (*stmt).column_count as zend_long {
        fetch_value(
            stmt,
            rv,
            column as ::core::ffi::c_int,
            ::core::ptr::null_mut::<pdo_param_type>(),
        );
        return rv;
    }
    return ::core::ptr::null_mut::<zval>();
}
unsafe extern "C" fn row_prop_read(
    mut object: *mut zend_object,
    mut name: *mut zend_string,
    mut type_0: ::core::ffi::c_int,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
    mut rv: *mut zval,
) -> *mut zval {
    let mut row: *mut pdo_row_t = php_pdo_row_fetch_object(object);
    let mut stmt: *mut pdo_stmt_t = (*row).stmt;
    let mut lval: zend_long = 0;
    let mut retval: *mut zval = ::core::ptr::null_mut::<zval>();
    (*rv).u1.type_info = IS_NULL as uint32_t;
    if zend_string_equals_cstr(
        name,
        b"queryString\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        return zend_std_read_property(
            &raw mut (*stmt).std,
            name,
            type_0,
            cache_slot,
            rv as *mut zval,
        ) as *mut zval;
    } else if is_numeric_str_function(
        name,
        &raw mut lval,
        ::core::ptr::null_mut::<::core::ffi::c_double>(),
    ) as ::core::ffi::c_int
        == IS_LONG
    {
        retval = row_read_column_number(stmt, lval, rv);
    } else {
        retval = row_read_column_name(stmt, name, rv);
    }
    if php_zend_type_core::ptr_is_absent(retval.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*rv).u1.type_info = IS_NULL as uint32_t;
        return rv;
    }
    return retval;
}
unsafe extern "C" fn row_dim_read(
    mut object: *mut zend_object,
    mut offset: *mut zval,
    mut type_0: ::core::ffi::c_int,
    mut rv: *mut zval,
) -> *mut zval {
    if php_zend_type_core::ptr_is_absent(offset.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot append to PDORow offset\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zval>();
    }
    if zval_get_type(offset) as ::core::ffi::c_int == IS_LONG {
        let mut row: *mut pdo_row_t = php_pdo_row_fetch_object(object);
        let mut stmt: *mut pdo_stmt_t = (*row).stmt;
        (*rv).u1.type_info = IS_NULL as uint32_t;
        if php_zend_type_core::value_is_nonnegative((*offset).value.lval)
            && (*offset).value.lval < (*stmt).column_count as zend_long
        {
            fetch_value(
                stmt,
                rv,
                (*offset).value.lval as ::core::ffi::c_int,
                ::core::ptr::null_mut::<pdo_param_type>(),
            );
        }
        return rv;
    } else {
        let mut tmp_member: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut member: *mut zend_string =
            zval_try_get_tmp_string(offset as *mut zval, &raw mut tmp_member);
        if php_zend_type_core::ptr_is_absent(member.is_null()) {
            return ::core::ptr::null_mut::<zval>();
        }
        let mut result: *mut zval = row_prop_read(
            object,
            member,
            type_0,
            ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
            rv,
        );
        zend_tmp_string_release(tmp_member);
        return result;
    };
}
unsafe extern "C" fn row_prop_write(
    mut object: *mut zend_object,
    mut name: *mut zend_string,
    mut value: *mut zval,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
) -> *mut zval {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Cannot write to PDORow property\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return value;
}
unsafe extern "C" fn row_dim_write(
    mut object: *mut zend_object,
    mut member: *mut zval,
    mut value: *mut zval,
) {
    if php_zend_type_core::ptr_is_absent(member.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot append to PDORow offset\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot write to PDORow offset\0" as *const u8 as *const ::core::ffi::c_char,
        );
    };
}
unsafe extern "C" fn row_prop_exists(
    mut object: *mut zend_object,
    mut name: *mut zend_string,
    mut check_empty: ::core::ffi::c_int,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut row: *mut pdo_row_t = php_pdo_row_fetch_object(object);
    let mut stmt: *mut pdo_stmt_t = (*row).stmt;
    let mut lval: zend_long = 0;
    let mut tmp_val: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut retval: *mut zval = ::core::ptr::null_mut::<zval>();
    if is_numeric_str_function(
        name,
        &raw mut lval,
        ::core::ptr::null_mut::<::core::ffi::c_double>(),
    ) as ::core::ffi::c_int
        == IS_LONG
    {
        retval = row_read_column_number(stmt, lval, &raw mut tmp_val);
    } else {
        retval = row_read_column_name(stmt, name, &raw mut tmp_val);
    }
    if php_zend_type_core::ptr_is_absent(retval.is_null()) {
        return false_0;
    }
    let mut res: bool = if php_zend_type_core::value_is_nonzero(check_empty) {
        i_zend_is_true(retval) as ::core::ffi::c_int
    } else {
        (zval_get_type(&raw mut tmp_val) as ::core::ffi::c_int != IS_NULL) as ::core::ffi::c_int
    } != 0;
    zval_ptr_dtor_nogc(retval as *mut zval);
    return res as ::core::ffi::c_int;
}
unsafe extern "C" fn row_dim_exists(
    mut object: *mut zend_object,
    mut offset: *mut zval,
    mut check_empty: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if zval_get_type(offset) as ::core::ffi::c_int == IS_LONG {
        let mut row: *mut pdo_row_t = php_pdo_row_fetch_object(object);
        let mut stmt: *mut pdo_stmt_t = (*row).stmt;
        let mut column: zend_long = (*offset).value.lval;
        if php_zend_type_core::value_is_zero(check_empty) {
            return (php_zend_type_core::value_is_nonnegative(column) && column < (*stmt).column_count as zend_long)
                as ::core::ffi::c_int;
        }
        let mut tmp_val: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut retval: *mut zval = row_read_column_number(stmt, column, &raw mut tmp_val);
        if php_zend_type_core::ptr_is_absent(retval.is_null()) {
            return false_0;
        }
        let mut res: bool = i_zend_is_true(retval);
        zval_ptr_dtor_nogc(retval as *mut zval);
        return res as ::core::ffi::c_int;
    } else {
        let mut tmp_member: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut member: *mut zend_string =
            zval_try_get_tmp_string(offset as *mut zval, &raw mut tmp_member);
        if php_zend_type_core::ptr_is_absent(member.is_null()) {
            return 0 as ::core::ffi::c_int;
        }
        let mut result: ::core::ffi::c_int = row_prop_exists(
            object,
            member,
            check_empty,
            ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
        );
        zend_tmp_string_release(tmp_member);
        return result;
    };
}
unsafe extern "C" fn row_prop_delete(
    mut object: *mut zend_object,
    mut offset: *mut zend_string,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
) {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Cannot unset PDORow property\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn row_dim_delete(mut object: *mut zend_object, mut offset: *mut zval) {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Cannot unset PDORow offset\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn row_get_properties_for(
    mut object: *mut zend_object,
    mut purpose: zend_prop_purpose,
) -> *mut HashTable {
    let mut row: *mut pdo_row_t = php_pdo_row_fetch_object(object);
    let mut stmt: *mut pdo_stmt_t = (*row).stmt;
    let mut props: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut i: ::core::ffi::c_int = 0;
    if purpose as ::core::ffi::c_uint
        != ZEND_PROP_PURPOSE_DEBUG as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return zend_std_get_properties_for(object, purpose);
    }
    props = zend_array_dup(zend_std_get_properties_ex(&raw mut (*stmt).std));
    i = 0 as ::core::ffi::c_int;
    while (i as int32_t) < (*stmt).column_count {
        if !zend_string_equals_cstr(
            (*(*stmt).columns.offset(i as isize)).name,
            b"queryString\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            let mut val: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            fetch_value(
                stmt,
                &raw mut val,
                i,
                ::core::ptr::null_mut::<pdo_param_type>(),
            );
            zend_hash_update(
                props,
                (*(*stmt).columns.offset(i as isize)).name as *mut zend_string,
                &raw mut val,
            );
        }
        i += 1;
    }
    return props;
}
unsafe extern "C" fn row_get_ctor(mut object: *mut zend_object) -> *mut zend_function {
    zend_throw_exception_ex(
        php_pdo_get_exception(),
        0 as zend_long,
        b"You may not create a PDORow manually\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return ::core::ptr::null_mut::<zend_function>();
}
unsafe extern "C" fn pdo_row_get_property_ptr_ptr(
    mut object: *mut zend_object,
    mut name: *mut zend_string,
    mut type_0: ::core::ffi::c_int,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
) -> *mut zval {
    ({
        let mut __x: *mut zend_object = object as *mut zend_object;
    });
    ({
        let mut __x: *mut zend_string = name as *mut zend_string;
    });
    ({
        let mut __x: ::core::ffi::c_int = type_0 as ::core::ffi::c_int;
    });
    if php_zend_type_core::ptr_is_present(cache_slot.is_null()) {
        let ref mut fresh0 = *cache_slot.offset(2 as ::core::ffi::c_int as isize);
        *fresh0 = NULL_0;
        let ref mut fresh1 = *cache_slot.offset(1 as ::core::ffi::c_int as isize);
        *fresh1 = *fresh0;
        let ref mut fresh2 = *cache_slot.offset(0 as ::core::ffi::c_int as isize);
        *fresh2 = *fresh1;
    }
    return ::core::ptr::null_mut::<zval>();
}
unsafe extern "C" fn pdo_row_free_storage(mut std: *mut zend_object) {
    let mut row: *mut pdo_row_t = php_pdo_row_fetch_object(std);
    if php_zend_type_core::ptr_is_present((*row).stmt.is_null()) {
        (*(*row).stmt).lazy_object_ref = ::core::ptr::null_mut::<zend_object>();
        zend_object_release(&raw mut (*(*row).stmt).std);
    }
    zend_object_std_dtor(std);
}
unsafe extern "C" fn pdo_row_new(mut ce: *mut zend_class_entry) -> *mut zend_object {
    let mut row: *mut pdo_row_t =
        zend_object_alloc(::core::mem::size_of::<pdo_row_t>() as size_t, ce) as *mut pdo_row_t;
    zend_object_std_init(&raw mut (*row).std, ce);
    object_properties_init(&raw mut (*row).std, ce);
    return &raw mut (*row).std;
}
#[no_mangle]
pub unsafe extern "C" fn pdo_stmt_init() {
    pdo_dbstmt_ce = register_class_PDOStatement(zend_ce_aggregate);
    (*pdo_dbstmt_ce).get_iterator = Some(
        pdo_stmt_iter_get
            as unsafe extern "C" fn(
                *mut zend_class_entry,
                *mut zval,
                ::core::ffi::c_int,
            ) -> *mut zend_object_iterator,
    )
        as Option<
            unsafe extern "C" fn(
                *mut zend_class_entry,
                *mut zval,
                ::core::ffi::c_int,
            ) -> *mut zend_object_iterator,
        >;
    (*pdo_dbstmt_ce).c2rust_unnamed_0.create_object =
        Some(pdo_dbstmt_new as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object)
            as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*pdo_dbstmt_ce).default_object_handlers = &raw mut pdo_dbstmt_object_handlers;
    memcpy(
        &raw mut pdo_dbstmt_object_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    pdo_dbstmt_object_handlers.offset = 160 as ::core::ffi::c_ulong as ::core::ffi::c_int;
    pdo_dbstmt_object_handlers.free_obj =
        Some(pdo_dbstmt_free_storage as unsafe extern "C" fn(*mut zend_object) -> ())
            as zend_object_free_obj_t;
    pdo_dbstmt_object_handlers.write_property = Some(
        dbstmt_prop_write
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zend_string,
                *mut zval,
                *mut *mut ::core::ffi::c_void,
            ) -> *mut zval,
    ) as zend_object_write_property_t;
    pdo_dbstmt_object_handlers.unset_property = Some(
        dbstmt_prop_delete
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zend_string,
                *mut *mut ::core::ffi::c_void,
            ) -> (),
    ) as zend_object_unset_property_t;
    pdo_dbstmt_object_handlers.get_method = Some(
        dbstmt_method_get
            as unsafe extern "C" fn(
                *mut *mut zend_object,
                *mut zend_string,
                *const zval,
            ) -> *mut zend_function,
    ) as zend_object_get_method_t;
    pdo_dbstmt_object_handlers.compare = Some(
        zend_objects_not_comparable
            as unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
    ) as zend_object_compare_t;
    pdo_dbstmt_object_handlers.clone_obj = None;
    pdo_dbstmt_object_handlers.get_gc = Some(
        dbstmt_get_gc
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut *mut zval,
                *mut ::core::ffi::c_int,
            ) -> *mut HashTable,
    ) as zend_object_get_gc_t;
    pdo_row_ce = register_class_PDORow();
    (*pdo_row_ce).c2rust_unnamed_0.create_object =
        Some(pdo_row_new as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object)
            as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*pdo_row_ce).default_object_handlers = &raw mut pdo_row_object_handlers;
    memcpy(
        &raw mut pdo_row_object_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    pdo_row_object_handlers.offset = 8 as ::core::ffi::c_ulong as ::core::ffi::c_int;
    pdo_row_object_handlers.free_obj =
        Some(pdo_row_free_storage as unsafe extern "C" fn(*mut zend_object) -> ())
            as zend_object_free_obj_t;
    pdo_row_object_handlers.clone_obj = None;
    pdo_row_object_handlers.get_property_ptr_ptr = Some(
        pdo_row_get_property_ptr_ptr
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zend_string,
                ::core::ffi::c_int,
                *mut *mut ::core::ffi::c_void,
            ) -> *mut zval,
    ) as zend_object_get_property_ptr_ptr_t;
    pdo_row_object_handlers.read_property = Some(
        row_prop_read
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zend_string,
                ::core::ffi::c_int,
                *mut *mut ::core::ffi::c_void,
                *mut zval,
            ) -> *mut zval,
    ) as zend_object_read_property_t;
    pdo_row_object_handlers.write_property = Some(
        row_prop_write
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zend_string,
                *mut zval,
                *mut *mut ::core::ffi::c_void,
            ) -> *mut zval,
    ) as zend_object_write_property_t;
    pdo_row_object_handlers.has_property = Some(
        row_prop_exists
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zend_string,
                ::core::ffi::c_int,
                *mut *mut ::core::ffi::c_void,
            ) -> ::core::ffi::c_int,
    ) as zend_object_has_property_t;
    pdo_row_object_handlers.unset_property = Some(
        row_prop_delete
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zend_string,
                *mut *mut ::core::ffi::c_void,
            ) -> (),
    ) as zend_object_unset_property_t;
    pdo_row_object_handlers.read_dimension = Some(
        row_dim_read
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zval,
                ::core::ffi::c_int,
                *mut zval,
            ) -> *mut zval,
    ) as zend_object_read_dimension_t;
    pdo_row_object_handlers.write_dimension =
        Some(row_dim_write as unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> ())
            as zend_object_write_dimension_t;
    pdo_row_object_handlers.has_dimension = Some(
        row_dim_exists
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zval,
                ::core::ffi::c_int,
            ) -> ::core::ffi::c_int,
    ) as zend_object_has_dimension_t;
    pdo_row_object_handlers.unset_dimension =
        Some(row_dim_delete as unsafe extern "C" fn(*mut zend_object, *mut zval) -> ())
            as zend_object_unset_dimension_t;
    pdo_row_object_handlers.get_properties_for = Some(
        row_get_properties_for
            as unsafe extern "C" fn(*mut zend_object, zend_prop_purpose) -> *mut HashTable,
    ) as zend_object_get_properties_for_t;
    pdo_row_object_handlers.get_constructor =
        Some(row_get_ctor as unsafe extern "C" fn(*mut zend_object) -> *mut zend_function)
            as zend_object_get_constructor_t;
    pdo_row_object_handlers.compare = Some(
        zend_objects_not_comparable
            as unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
    ) as zend_object_compare_t;
}
static mut arginfo_class_PDOStatement_bindColumn: [zend_internal_arg_info; 6] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 6];
static mut arginfo_class_PDOStatement_bindParam: [zend_internal_arg_info; 6] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 6];
static mut arginfo_class_PDOStatement_bindValue: [zend_internal_arg_info; 4] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 4];
static mut arginfo_class_PDOStatement_closeCursor: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_PDOStatement_columnCount: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_PDOStatement_debugDumpParams: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_PDOStatement_errorCode: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_PDOStatement_errorInfo: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_PDOStatement_execute: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_PDOStatement_fetch: [zend_internal_arg_info; 4] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 4];
static mut arginfo_class_PDOStatement_fetchAll: [zend_internal_arg_info; 3] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 3];
static mut arginfo_class_PDOStatement_fetchColumn: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_PDOStatement_fetchObject: [zend_internal_arg_info; 3] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 3];
static mut arginfo_class_PDOStatement_getAttribute: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_PDOStatement_getColumnMeta: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_PDOStatement_setAttribute: [zend_internal_arg_info; 3] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 3];
static mut arginfo_class_PDOStatement_setFetchMode: [zend_internal_arg_info; 3] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 3];
static mut arginfo_class_PDOStatement_getIterator: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut class_PDOStatement_methods: [zend_function_entry; 21] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 21];
unsafe extern "C" fn register_class_PDOStatement(
    mut class_entry_IteratorAggregate: *mut zend_class_entry,
) -> *mut zend_class_entry {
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
        b"PDOStatement\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"PDOStatement\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_PDOStatement_methods
        as *const zend_function_entry
        as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        ZEND_ACC_NOT_SERIALIZABLE as uint32_t,
    );
    zend_class_implements(
        class_entry,
        1 as ::core::ffi::c_int,
        class_entry_IteratorAggregate,
    );
    let mut property_queryString_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_queryString_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_queryString_name: *mut zend_string = zend_string_init(
        b"queryString\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_queryString_name,
        &raw mut property_queryString_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_queryString_name as *mut zend_string);
    return class_entry;
}
unsafe extern "C" fn register_class_PDORow() -> *mut zend_class_entry {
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
        b"PDORow\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"PDORow\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        (ZEND_ACC_FINAL | ZEND_ACC_NOT_SERIALIZABLE) as uint32_t,
    );
    let mut property_queryString_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_queryString_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_queryString_name: *mut zend_string = zend_string_init(
        b"queryString\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_queryString_name,
        &raw mut property_queryString_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_queryString_name as *mut zend_string);
    return class_entry;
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
unsafe extern "C" fn run_static_initializers() {
    class_PDOStatement_methods = [
        _zend_function_entry {
            fname: b"bindColumn\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDOStatement_bindColumn
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDOStatement_bindColumn
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"bindParam\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDOStatement_bindParam
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDOStatement_bindParam
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"bindValue\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDOStatement_bindValue
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDOStatement_bindValue
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"closeCursor\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDOStatement_closeCursor
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDOStatement_closeCursor
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"columnCount\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDOStatement_columnCount
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDOStatement_columnCount
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"debugDumpParams\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDOStatement_debugDumpParams
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDOStatement_debugDumpParams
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
                zim_PDOStatement_errorCode
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDOStatement_errorCode
                as *const _zend_internal_arg_info,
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
                zim_PDOStatement_errorInfo
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDOStatement_errorInfo
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"execute\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDOStatement_execute
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDOStatement_execute
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"fetch\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDOStatement_fetch
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDOStatement_fetch as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"fetchAll\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDOStatement_fetchAll
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDOStatement_fetchAll
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"fetchColumn\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDOStatement_fetchColumn
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDOStatement_fetchColumn
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"fetchObject\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDOStatement_fetchObject
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDOStatement_fetchObject
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getAttribute\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDOStatement_getAttribute
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDOStatement_getAttribute
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getColumnMeta\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDOStatement_getColumnMeta
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDOStatement_getColumnMeta
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"nextRowset\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDOStatement_nextRowset
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDOStatement_closeCursor
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"rowCount\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDOStatement_rowCount
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDOStatement_columnCount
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
                zim_PDOStatement_setAttribute
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDOStatement_setAttribute
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"setFetchMode\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDOStatement_setFetchMode
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDOStatement_setFetchMode
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getIterator\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PDOStatement_getIterator
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_PDOStatement_getIterator
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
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
    arginfo_class_PDOStatement_getIterator = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: b"Iterator\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
            type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    _ZEND_TYPE_NULLABLE_BIT as uint32_t
                } else {
                    0 as uint32_t
                })
                | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
    }];
    arginfo_class_PDOStatement_setFetchMode = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 3 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 3 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 3 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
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
            name: b"mode\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"args\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_PDOStatement_setAttribute = [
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
    arginfo_class_PDOStatement_columnCount = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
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
    arginfo_class_PDOStatement_closeCursor = [_zend_internal_arg_info {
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
    arginfo_class_PDOStatement_getColumnMeta = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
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
            name: b"column\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_PDOStatement_getAttribute = [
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
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_PDOStatement_fetchObject = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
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
            name: b"class\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"\"stdClass\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"constructorArgs\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_PDOStatement_fetchColumn = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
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
            name: b"column\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_PDOStatement_fetchAll = [
        _zend_internal_arg_info {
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
            name: b"mode\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"PDO::FETCH_DEFAULT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"args\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_PDOStatement_fetch = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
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
            name: b"mode\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"PDO::FETCH_DEFAULT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"cursorOrientation\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"PDO::FETCH_ORI_NEXT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"cursorOffset\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_PDOStatement_execute = [
        _zend_internal_arg_info {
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
            name: b"params\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_PDOStatement_errorInfo = [_zend_internal_arg_info {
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
    arginfo_class_PDOStatement_errorCode = [_zend_internal_arg_info {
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
    arginfo_class_PDOStatement_debugDumpParams = [_zend_internal_arg_info {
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
    arginfo_class_PDOStatement_bindValue = [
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
            name: b"param\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
                        }))) as uint32_t,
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
    arginfo_class_PDOStatement_bindParam = [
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
            name: b"param\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"var\0" as *const u8 as *const ::core::ffi::c_char,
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
                }) | ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
        _zend_internal_arg_info {
            name: b"maxLength\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"driverOptions\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_PDOStatement_bindColumn = [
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
            name: b"column\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"var\0" as *const u8 as *const ::core::ffi::c_char,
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
                }) | ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
        _zend_internal_arg_info {
            name: b"maxLength\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"driverOptions\0" as *const u8 as *const ::core::ffi::c_char,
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
