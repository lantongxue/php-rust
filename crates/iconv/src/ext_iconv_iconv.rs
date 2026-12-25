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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strpbrk(
        __s: *const ::core::ffi::c_char,
        __accept: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn _zend_bailout(filename: *const ::core::ffi::c_char, lineno: uint32_t) -> !;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_register_ini_entries_ex(
        ini_entry: *const zend_ini_entry_def,
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_unregister_ini_entries_ex(
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    );
    fn zend_alter_ini_entry(
        name: *mut zend_string,
        new_value: *mut zend_string,
        modify_type: ::core::ffi::c_int,
        stage: ::core::ffi::c_int,
    ) -> zend_result;
    fn display_ini_entries(module: *mut zend_module_entry);
    fn OnUpdateString(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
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
    fn add_next_index_stringl(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
        length: size_t,
    ) -> zend_result;
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _erealloc(
        ptr: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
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
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_realloc(
        p: *mut ::core::ffi::c_void,
        len: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    fn __sigsetjmp(
        __env: *mut __jmp_buf_tag,
        __savemask: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn zend_get_constant_str(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
    ) -> *mut zval;
    fn zend_register_long_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        lval: zend_long,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn zend_register_string_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        strval: *const ::core::ffi::c_char,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn php_get_internal_encoding() -> *const ::core::ffi::c_char;
    fn php_get_input_encoding() -> *const ::core::ffi::c_char;
    fn php_get_output_encoding() -> *const ::core::ffi::c_char;
    fn php_output_get_status() -> ::core::ffi::c_int;
    fn php_output_get_level() -> ::core::ffi::c_int;
    fn php_output_handler_create_internal(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        handler: php_output_handler_context_func_t,
        chunk_size: size_t,
        flags: ::core::ffi::c_int,
    ) -> *mut php_output_handler;
    fn php_output_handler_hook(
        type_0: php_output_handler_hook_t,
        arg: *mut ::core::ffi::c_void,
    ) -> zend_result;
    fn php_output_handler_conflict(
        handler_new: *const ::core::ffi::c_char,
        handler_new_len: size_t,
        handler_set: *const ::core::ffi::c_char,
        handler_set_len: size_t,
    ) -> bool;
    fn php_output_handler_conflict_register(
        handler_name: *const ::core::ffi::c_char,
        handler_name_len: size_t,
        check_func: php_output_handler_conflict_check_t,
    ) -> zend_result;
    fn php_output_handler_alias_register(
        handler_name: *const ::core::ffi::c_char,
        handler_name_len: size_t,
        func: php_output_handler_alias_ctor_t,
    ) -> zend_result;
    fn php_stream_bucket_new(
        stream: *const php_stream,
        buf: *mut ::core::ffi::c_char,
        buflen: size_t,
        own_buf: uint8_t,
        buf_persistent: uint8_t,
    ) -> *mut php_stream_bucket;
    fn php_stream_bucket_delref(bucket: *mut php_stream_bucket);
    fn php_stream_bucket_append(
        brigade: *mut php_stream_bucket_brigade,
        bucket: *mut php_stream_bucket,
    );
    fn php_stream_bucket_unlink(bucket: *mut php_stream_bucket);
    fn _php_stream_filter_alloc(
        fops: *const php_stream_filter_ops,
        abstract_0: *mut ::core::ffi::c_void,
        persistent: uint8_t,
    ) -> *mut php_stream_filter;
    fn php_stream_filter_register_factory(
        filterpattern: *const ::core::ffi::c_char,
        factory: *const php_stream_filter_factory,
    ) -> zend_result;
    fn php_stream_filter_unregister_factory(
        filterpattern: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    static mut sapi_globals: sapi_globals_struct;
    fn sapi_add_header_ex(
        header_line: *const ::core::ffi::c_char,
        header_line_len: size_t,
        duplicate: bool,
        replace: bool,
    ) -> ::core::ffi::c_int;
    fn iconv_close(__cd: iconv_t) -> ::core::ffi::c_int;
    fn iconv_open(
        __tocode: *const ::core::ffi::c_char,
        __fromcode: *const ::core::ffi::c_char,
    ) -> iconv_t;
    fn iconv(
        __cd: iconv_t,
        __inbuf: *mut *mut ::core::ffi::c_char,
        __inbytesleft: *mut size_t,
        __outbuf: *mut *mut ::core::ffi::c_char,
        __outbytesleft: *mut size_t,
    ) -> size_t;
    fn gnu_get_libc_version() -> *const ::core::ffi::c_char;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn php_base64_encode_ex(
        _: *const ::core::ffi::c_uchar,
        _: size_t,
        flags: zend_long,
    ) -> *mut zend_string;
    fn php_base64_decode_ex(
        _: *const ::core::ffi::c_uchar,
        _: size_t,
        _: bool,
    ) -> *mut zend_string;
    fn php_quot_print_decode(
        str: *const ::core::ffi::c_uchar,
        length: size_t,
        replace_us_by_ws: ::core::ffi::c_int,
    ) -> *mut zend_string;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_constant {
    pub value: zval,
    pub name: *mut zend_string,
    pub filename: *mut zend_string,
    pub attributes: *mut HashTable,
}
pub type zend_constant = _zend_constant;
pub type zend_function_entry = _zend_function_entry;
pub type _php_output_handler_hook_t = ::core::ffi::c_uint;
pub const PHP_OUTPUT_HANDLER_HOOK_LAST: _php_output_handler_hook_t = 5;
pub const PHP_OUTPUT_HANDLER_HOOK_DISABLE: _php_output_handler_hook_t = 4;
pub const PHP_OUTPUT_HANDLER_HOOK_IMMUTABLE: _php_output_handler_hook_t = 3;
pub const PHP_OUTPUT_HANDLER_HOOK_GET_LEVEL: _php_output_handler_hook_t = 2;
pub const PHP_OUTPUT_HANDLER_HOOK_GET_FLAGS: _php_output_handler_hook_t = 1;
pub const PHP_OUTPUT_HANDLER_HOOK_GET_OPAQ: _php_output_handler_hook_t = 0;
pub type php_output_handler_hook_t = _php_output_handler_hook_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_output_buffer {
    pub data: *mut ::core::ffi::c_char,
    pub size: size_t,
    pub used: size_t,
    pub free__reserved: [u8; 4],
    pub c2rust_padding: [u8; 4],
}
// Hand-written bitfield accessors (round 511): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_output_buffer {
    pub fn free(&self) -> u32 {
        ((u32::from_le_bytes(self.free__reserved) >> 0) & 1) as u32
    }
    pub fn set_free(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.free__reserved);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.free__reserved = bits.to_le_bytes();
    }
    pub fn _reserved(&self) -> u32 {
        ((u32::from_le_bytes(self.free__reserved) >> 1) & 2147483647) as u32
    }
    pub fn set__reserved(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.free__reserved);
        bits = (bits & !(2147483647 << 1)) | ((value & 2147483647) << 1);
        self.free__reserved = bits.to_le_bytes();
    }
}
pub type php_output_buffer = _php_output_buffer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_output_context {
    pub op: ::core::ffi::c_int,
    pub in_0: php_output_buffer,
    pub out: php_output_buffer,
}
pub type php_output_context = _php_output_context;
pub type php_output_handler_context_func_t = Option<
    unsafe extern "C" fn(
        *mut *mut ::core::ffi::c_void,
        *mut php_output_context,
    ) -> zend_result,
>;
pub type php_output_handler_conflict_check_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> zend_result,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_output_handler {
    pub name: *mut zend_string,
    pub flags: ::core::ffi::c_int,
    pub level: ::core::ffi::c_int,
    pub size: size_t,
    pub buffer: php_output_buffer,
    pub opaq: *mut ::core::ffi::c_void,
    pub dtor: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub func: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub user: *mut php_output_handler_user_func_t,
    pub internal: php_output_handler_context_func_t,
}
pub type php_output_handler_user_func_t = _php_output_handler_user_func_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_output_handler_user_func_t {
    pub fci: zend_fcall_info,
    pub fcc: zend_fcall_info_cache,
    pub zoh: zval,
}
pub type php_output_handler_alias_ctor_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_char,
        size_t,
        size_t,
        ::core::ffi::c_int,
    ) -> *mut _php_output_handler,
>;
pub type php_output_handler = _php_output_handler;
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
// Hand-written bitfield accessors (round 511): c2rust-bitfields derive dropped, layout mirrors C.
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
pub struct _php_stream_filter_factory {
    pub create_filter: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            *mut zval,
            uint8_t,
        ) -> *mut php_stream_filter,
    >,
}
pub type php_stream_filter_factory = _php_stream_filter_factory;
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
    pub options_cache: [C2RustUnnamed_16; 5],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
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
pub type zend_iconv_globals = _zend_iconv_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_iconv_globals {
    pub input_encoding: *mut ::core::ffi::c_char,
    pub internal_encoding: *mut ::core::ffi::c_char,
    pub output_encoding: *mut ::core::ffi::c_char,
}
pub type php_iconv_err_t = _php_iconv_err_t;
pub type _php_iconv_err_t = ::core::ffi::c_uint;
pub const PHP_ICONV_ERR_OUT_BY_BOUNDS: _php_iconv_err_t = 9;
pub const PHP_ICONV_ERR_ALLOC: _php_iconv_err_t = 8;
pub const PHP_ICONV_ERR_MALFORMED: _php_iconv_err_t = 7;
pub const PHP_ICONV_ERR_UNKNOWN: _php_iconv_err_t = 6;
pub const PHP_ICONV_ERR_ILLEGAL_CHAR: _php_iconv_err_t = 5;
pub const PHP_ICONV_ERR_ILLEGAL_SEQ: _php_iconv_err_t = 4;
pub const PHP_ICONV_ERR_TOO_BIG: _php_iconv_err_t = 3;
pub const PHP_ICONV_ERR_WRONG_CHARSET: _php_iconv_err_t = 2;
pub const PHP_ICONV_ERR_CONVERTER: _php_iconv_err_t = 1;
pub const PHP_ICONV_ERR_SUCCESS: _php_iconv_err_t = 0;
pub type php_iconv_stream_filter = _php_iconv_stream_filter;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_iconv_stream_filter {
    pub cd: iconv_t,
    pub persistent: ::core::ffi::c_int,
    pub to_charset: *mut ::core::ffi::c_char,
    pub to_charset_len: size_t,
    pub from_charset: *mut ::core::ffi::c_char,
    pub from_charset_len: size_t,
    pub stub: [::core::ffi::c_char; 128],
    pub stub_len: size_t,
}
pub type iconv_t = *mut ::core::ffi::c_void;
pub const PHP_ICONV_ENC_SCHEME_QPRINT: _php_iconv_enc_scheme_t = 1;
pub const PHP_ICONV_ENC_SCHEME_BASE64: _php_iconv_enc_scheme_t = 0;
pub type php_iconv_enc_scheme_t = _php_iconv_enc_scheme_t;
pub type _php_iconv_enc_scheme_t = ::core::ffi::c_uint;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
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
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_INI_USER: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_ACTIVATE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_RUNTIME: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn add_assoc_string(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
) {
    add_assoc_string_ex(arg, key, strlen(key), str);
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
#[inline(always)]
unsafe extern "C" fn zend_string_forget_hash_val(mut s: *mut zend_string) {
    (*s).h = 0 as zend_ulong;
    (*s).gc.u.type_info
        &= !(((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
            as uint32_t;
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
unsafe extern "C" fn zend_string_frealloc(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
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
            }) != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (if len < (*s).len { len } else { (*s).len }).wrapping_add(1 as size_t),
    );
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_realloc(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_frealloc(s, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_fextend(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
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
            }) != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*s).len.wrapping_add(1 as size_t),
    );
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_efree(mut s: *mut zend_string) {
    _efree(s as *mut ::core::ffi::c_void);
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
unsafe extern "C" fn zend_hash_find_deref(
    mut ht: *const HashTable,
    mut str: *mut zend_string,
) -> *mut zval {
    let mut zv: *mut zval = zend_hash_find(ht, str);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zv = &raw mut (*(*zv).value.ref_0).val;
        }
    }
    return zv;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_deref(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zval {
    let mut zv: *mut zval = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zv = &raw mut (*(*zv).value.ref_0).val;
        }
    }
    return zv;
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
pub const PHP_OUTPUT_HANDLER_START: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PHP_OUTPUT_HANDLER_CLEAN: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const PHP_OUTPUT_HANDLER_FINAL: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const PHP_OUTPUT_SENT: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const PSFS_FLAG_NORMAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SAPI_DEFAULT_MIMETYPE: [::core::ffi::c_char; 10] = unsafe {
    ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"text/html\0")
};
unsafe extern "C" fn get_iconv_version() -> *const ::core::ffi::c_char {
    let mut version: *const ::core::ffi::c_char = b"unknown\0" as *const u8
        as *const ::core::ffi::c_char;
    version = gnu_get_libc_version();
    return version;
}
pub const PHP_ICONV_MIME_DECODE_STRICT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const PHP_ICONV_MIME_DECODE_CONTINUE_ON_ERROR: ::core::ffi::c_int = (1
    as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut iconv_globals: zend_iconv_globals = _zend_iconv_globals {
    input_encoding: ::core::ptr::null::<::core::ffi::c_char>()
        as *mut ::core::ffi::c_char,
    internal_encoding: ::core::ptr::null::<::core::ffi::c_char>()
        as *mut ::core::ffi::c_char,
    output_encoding: ::core::ptr::null::<::core::ffi::c_char>()
        as *mut ::core::ffi::c_char,
};
#[no_mangle]
pub static mut iconv_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: ::core::ptr::null::<_zend_module_dep>(),
        name: b"iconv\0" as *const u8 as *const ::core::ffi::c_char,
        functions: &raw const ext_functions as *const _zend_function_entry,
        module_startup_func: Some(
            zm_startup_miconv
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        module_shutdown_func: Some(
            zm_shutdown_miconv
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        request_startup_func: None,
        request_shutdown_func: None,
        info_func: Some(
            zm_info_miconv as unsafe extern "C" fn(*mut zend_module_entry) -> (),
        ),
        version: PHP_ICONV_VERSION.as_ptr(),
        globals_size: ::core::mem::size_of::<zend_iconv_globals>() as size_t,
        globals_ptr: &raw const iconv_globals as *mut zend_iconv_globals
            as *mut ::core::ffi::c_void,
        globals_ctor: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_iconv_globals) -> ()>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        >(
            Some(
                zm_globals_ctor_iconv
                    as unsafe extern "C" fn(*mut zend_iconv_globals) -> (),
            ),
        ),
        globals_dtor: None,
        post_deactivate_func: None,
        module_started: 0 as ::core::ffi::c_int,
        type_0: 0 as ::core::ffi::c_uchar,
        handle: NULL_0,
        module_number: 0 as ::core::ffi::c_int,
        build_id: b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
pub unsafe extern "C" fn zm_globals_ctor_iconv(
    mut iconv_globals_0: *mut zend_iconv_globals,
) {
    (*iconv_globals_0).input_encoding = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*iconv_globals_0).output_encoding = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*iconv_globals_0).internal_encoding = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
}
static mut _generic_superset_name: [::core::ffi::c_char; 8] = ICONV_UCS4_ENCODING;
pub const GENERIC_SUPERSET_NBYTES: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
unsafe extern "C" fn OnUpdateInputEncoding(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if (*new_value).len >= ICONV_CSNMAXLEN as size_t {
        return FAILURE as ::core::ffi::c_int;
    }
    if stage & (PHP_INI_STAGE_ACTIVATE | PHP_INI_STAGE_RUNTIME) != 0 {
        php_error_docref(
            b"ref.iconv\0" as *const u8 as *const ::core::ffi::c_char,
            E_DEPRECATED,
            b"Use of iconv.input_encoding is deprecated\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    OnUpdateString(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateOutputEncoding(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if (*new_value).len >= ICONV_CSNMAXLEN as size_t {
        return FAILURE as ::core::ffi::c_int;
    }
    if stage & (PHP_INI_STAGE_ACTIVATE | PHP_INI_STAGE_RUNTIME) != 0 {
        php_error_docref(
            b"ref.iconv\0" as *const u8 as *const ::core::ffi::c_char,
            E_DEPRECATED,
            b"Use of iconv.output_encoding is deprecated\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    OnUpdateString(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateInternalEncoding(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if (*new_value).len >= ICONV_CSNMAXLEN as size_t {
        return FAILURE as ::core::ffi::c_int;
    }
    if stage & (PHP_INI_STAGE_ACTIVATE | PHP_INI_STAGE_RUNTIME) != 0 {
        php_error_docref(
            b"ref.iconv\0" as *const u8 as *const ::core::ffi::c_char,
            E_DEPRECATED,
            b"Use of iconv.internal_encoding is deprecated\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    OnUpdateString(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
    return SUCCESS as ::core::ffi::c_int;
}
pub static mut ini_entries: [zend_ini_entry_def; 4] = [_zend_ini_entry_def {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    on_modify: None,
    mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    value: ::core::ptr::null::<::core::ffi::c_char>(),
    displayer: None,
    value_length: 0,
    name_length: 0,
    modifiable: 0,
}; 4];
#[no_mangle]
pub unsafe extern "C" fn zm_startup_miconv(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    // Round 551: real startup (php-fpm/phpdbg) restores the
    // GINIT + REGISTER_INI_ENTRIES stripped for the harness
    // (harness INI_INIT registers this table Once instead);
    // without it the ini surface was 174 vs oracle 292.
    extern "C" {
        static PHP_C2RUST_REAL_STARTUP: bool;
    }
    if PHP_C2RUST_REAL_STARTUP {
        zm_globals_ctor_iconv(&raw mut iconv_globals);
        zend_register_ini_entries_ex(
            &raw const ini_entries as *const zend_ini_entry_def,
            module_number,
            type_0,
        );
    }
    if php_iconv_stream_filter_register_factory() as ::core::ffi::c_uint
        != PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return FAILURE;
    }
    register_iconv_symbols(module_number);
    php_output_handler_alias_register(
        b"ob_iconv_handler\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        Some(
            php_iconv_output_handler_init
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    size_t,
                    size_t,
                    ::core::ffi::c_int,
                ) -> *mut php_output_handler,
        ),
    );
    php_output_handler_conflict_register(
        b"ob_iconv_handler\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        Some(
            php_iconv_output_conflict
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> zend_result,
        ),
    );
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_shutdown_miconv(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    php_iconv_stream_filter_unregister_factory();
    zend_unregister_ini_entries_ex(module_number, type_0);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_info_miconv(mut zend_module: *mut zend_module_entry) {
    let mut iconv_impl: *const zval = ::core::ptr::null::<zval>();
    let mut iconv_ver: *const zval = ::core::ptr::null::<zval>();
    iconv_impl = zend_get_constant_str(
        b"ICONV_IMPL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    iconv_ver = zend_get_constant_str(
        b"ICONV_VERSION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"iconv support\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"iconv implementation\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*iconv_impl).value.str_0).val as *mut ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"iconv library version\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*iconv_ver).value.str_0).val as *mut ::core::ffi::c_char,
    );
    php_info_print_table_end();
    display_ini_entries(zend_module);
}
unsafe extern "C" fn get_internal_encoding() -> *const ::core::ffi::c_char {
    if php_zend_type_core::ptr_is_present(iconv_globals.internal_encoding.is_null())
        && *iconv_globals.internal_encoding.offset(0 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int != 0
    {
        return iconv_globals.internal_encoding;
    }
    return php_get_internal_encoding();
}
unsafe extern "C" fn get_input_encoding() -> *const ::core::ffi::c_char {
    if php_zend_type_core::ptr_is_present(iconv_globals.input_encoding.is_null())
        && *iconv_globals.input_encoding.offset(0 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int != 0
    {
        return iconv_globals.input_encoding;
    }
    return php_get_input_encoding();
}
unsafe extern "C" fn get_output_encoding() -> *const ::core::ffi::c_char {
    if php_zend_type_core::ptr_is_present(iconv_globals.output_encoding.is_null())
        && *iconv_globals.output_encoding.offset(0 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int != 0
    {
        return iconv_globals.output_encoding;
    }
    return php_get_output_encoding();
}
unsafe extern "C" fn php_iconv_output_conflict(
    mut handler_name: *const ::core::ffi::c_char,
    mut handler_name_len: size_t,
) -> zend_result {
    if php_output_get_level() != 0 {
        if php_output_handler_conflict(
            handler_name,
            handler_name_len,
            b"ob_iconv_handler\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
            || php_output_handler_conflict(
                handler_name,
                handler_name_len,
                b"mb_output_handler\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as ::core::ffi::c_int != 0
        {
            return FAILURE;
        }
    }
    return SUCCESS;
}
unsafe extern "C" fn php_iconv_output_handler_init(
    mut handler_name: *const ::core::ffi::c_char,
    mut handler_name_len: size_t,
    mut chunk_size: size_t,
    mut flags: ::core::ffi::c_int,
) -> *mut php_output_handler {
    return php_output_handler_create_internal(
        handler_name,
        handler_name_len,
        Some(
            php_iconv_output_handler
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *mut php_output_context,
                ) -> zend_result,
        ),
        chunk_size,
        flags,
    );
}
unsafe extern "C" fn php_iconv_output_handler(
    mut nothing: *mut *mut ::core::ffi::c_void,
    mut output_context: *mut php_output_context,
) -> zend_result {
    let mut content_type: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut mimetype: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::flags_any_set((*output_context).op, PHP_OUTPUT_HANDLER_START) {
        let mut output_status: ::core::ffi::c_int = php_output_get_status();
        if php_zend_type_core::flags_any_set(output_status, PHP_OUTPUT_SENT) {
            return FAILURE;
        }
        let mut mimetype_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if php_zend_type_core::ptr_is_present(sapi_globals.sapi_headers.mimetype.is_null())
            && strncasecmp(
                sapi_globals.sapi_headers.mimetype,
                b"text/\0" as *const u8 as *const ::core::ffi::c_char,
                5 as size_t,
            ) == 0
        {
            let mut s: *const ::core::ffi::c_char = strchr(
                sapi_globals.sapi_headers.mimetype,
                ';' as i32,
            );
            if php_zend_type_core::ptr_is_absent(s.is_null()) {
                mimetype = sapi_globals.sapi_headers.mimetype;
            } else {
                mimetype = sapi_globals.sapi_headers.mimetype;
                mimetype_len = s.offset_from(sapi_globals.sapi_headers.mimetype)
                    as ::core::ffi::c_long as ::core::ffi::c_int;
            }
        } else if php_zend_type_core::value_is_nonzero(sapi_globals.sapi_headers.send_default_content_type) {
            mimetype = (if php_zend_type_core::ptr_is_present(sapi_globals.default_mimetype.is_null()) {
                sapi_globals.default_mimetype as *const ::core::ffi::c_char
            } else {
                SAPI_DEFAULT_MIMETYPE.as_ptr()
            }) as *mut ::core::ffi::c_char;
        }
        if php_zend_type_core::ptr_is_present(mimetype.is_null())
            && (php_zend_type_core::flags_are_clear((*output_context).op, PHP_OUTPUT_HANDLER_CLEAN)
                || php_zend_type_core::flags_any_set((*output_context).op, PHP_OUTPUT_HANDLER_START)
                    && php_zend_type_core::flags_are_clear((*output_context).op, PHP_OUTPUT_HANDLER_FINAL))
        {
            let mut len: size_t = 0;
            let mut p: *const ::core::ffi::c_char = strstr(
                get_output_encoding(),
                b"//\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(p.is_null()) {
                len = zend_spprintf(
                    &raw mut content_type,
                    0 as size_t,
                    b"Content-Type:%.*s; charset=%.*s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    if php_zend_type_core::value_is_nonzero(mimetype_len) {
                        mimetype_len
                    } else {
                        strlen(mimetype) as ::core::ffi::c_int
                    },
                    mimetype,
                    p.offset_from(get_output_encoding()) as ::core::ffi::c_long
                        as ::core::ffi::c_int,
                    get_output_encoding(),
                );
            } else {
                len = zend_spprintf(
                    &raw mut content_type,
                    0 as size_t,
                    b"Content-Type:%.*s; charset=%s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    if php_zend_type_core::value_is_nonzero(mimetype_len) {
                        mimetype_len
                    } else {
                        strlen(mimetype) as ::core::ffi::c_int
                    },
                    mimetype,
                    get_output_encoding(),
                );
            }
            if php_zend_type_core::ptr_is_present(content_type.is_null())
                && SUCCESS as ::core::ffi::c_int
                    == sapi_add_header_ex(
                        content_type,
                        len,
                        0 as ::core::ffi::c_int != 0,
                        1 as ::core::ffi::c_int != 0,
                    )
            {
                sapi_globals.sapi_headers.send_default_content_type = 0
                    as ::core::ffi::c_uchar;
                php_output_handler_hook(PHP_OUTPUT_HANDLER_HOOK_IMMUTABLE, NULL_0);
            }
        }
    }
    if php_zend_type_core::value_is_nonzero((*output_context).in_0.used) {
        let mut out: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        (*output_context).out.set_free(1 as uint32_t as uint32_t);
        _php_iconv_show_error(
            php_iconv_string(
                (*output_context).in_0.data,
                (*output_context).in_0.used,
                &raw mut out,
                get_output_encoding(),
                get_internal_encoding(),
            ),
            get_output_encoding(),
            get_internal_encoding(),
        );
        if php_zend_type_core::ptr_is_present(out.is_null()) {
            (*output_context).out.data = _estrndup(
                &raw mut (*out).val as *mut ::core::ffi::c_char,
                (*out).len,
            );
            (*output_context).out.used = (*out).len;
            zend_string_efree(out as *mut zend_string);
        } else {
            (*output_context).out.data = ::core::ptr::null_mut::<::core::ffi::c_char>();
            (*output_context).out.used = 0 as size_t;
        }
    }
    return SUCCESS;
}
unsafe extern "C" fn _php_iconv_appendl(
    mut d: *mut smart_str,
    mut s: *const ::core::ffi::c_char,
    mut l: size_t,
    mut cd: iconv_t,
) -> php_iconv_err_t {
    let mut in_p: *const ::core::ffi::c_char = s;
    let mut in_left: size_t = l;
    let mut out_p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut out_left: size_t = 0 as size_t;
    let mut buf_growth: size_t = 128 as size_t;
    if php_zend_type_core::ptr_is_present(in_p.is_null()) {
        while php_zend_type_core::value_is_positive(in_left) {
            out_left = buf_growth;
            if (smart_str_falloc(
                d,
                out_left,
                0 as ::core::ffi::c_int != 0,
                1 as ::core::ffi::c_int != 0,
            ) == -(1 as ::core::ffi::c_int) as size_t) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                return PHP_ICONV_ERR_ALLOC;
            }
            out_p = (&raw mut (*(*d).s).val as *mut ::core::ffi::c_char)
                .offset((*(*d).s).len as isize);
            if iconv(
                cd,
                &raw mut in_p as *mut *mut ::core::ffi::c_char,
                &raw mut in_left,
                &raw mut out_p,
                &raw mut out_left,
            ) == -(1 as ::core::ffi::c_int) as size_t
            {
                match *__errno_location() {
                    EINVAL => return PHP_ICONV_ERR_ILLEGAL_CHAR,
                    EILSEQ => return PHP_ICONV_ERR_ILLEGAL_SEQ,
                    E2BIG => {}
                    _ => return PHP_ICONV_ERR_UNKNOWN,
                }
            }
            (*(*d).s).len = (*(*d).s)
                .len
                .wrapping_add(buf_growth.wrapping_sub(out_left));
            buf_growth <<= 1 as ::core::ffi::c_int;
        }
    } else {
        loop {
            out_left = buf_growth;
            if (smart_str_falloc(
                d,
                out_left,
                0 as ::core::ffi::c_int != 0,
                1 as ::core::ffi::c_int != 0,
            ) == -(1 as ::core::ffi::c_int) as size_t) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                return PHP_ICONV_ERR_ALLOC;
            }
            out_p = (&raw mut (*(*d).s).val as *mut ::core::ffi::c_char)
                .offset((*(*d).s).len as isize);
            if iconv(
                cd,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                ::core::ptr::null_mut::<size_t>(),
                &raw mut out_p,
                &raw mut out_left,
            ) == 0 as ::core::ffi::c_int as size_t
            {
                (*(*d).s).len = (*(*d).s)
                    .len
                    .wrapping_add(buf_growth.wrapping_sub(out_left));
                break;
            } else {
                if *__errno_location() != E2BIG {
                    return PHP_ICONV_ERR_UNKNOWN;
                }
                (*(*d).s).len = (*(*d).s)
                    .len
                    .wrapping_add(buf_growth.wrapping_sub(out_left));
                buf_growth <<= 1 as ::core::ffi::c_int;
            }
        }
    }
    return PHP_ICONV_ERR_SUCCESS;
}
unsafe extern "C" fn _php_iconv_appendc(
    mut d: *mut smart_str,
    c: ::core::ffi::c_char,
    mut cd: iconv_t,
) -> php_iconv_err_t {
    return _php_iconv_appendl(d, &raw const c, 1 as size_t, cd);
}
unsafe extern "C" fn _php_check_ignore(mut charset: *const ::core::ffi::c_char) -> bool {
    let mut clen: size_t = strlen(charset);
    if clen >= 9 as size_t
        && strcmp(
            b"//IGNORE\0" as *const u8 as *const ::core::ffi::c_char,
            charset.offset(clen as isize).offset(-(8 as ::core::ffi::c_int as isize)),
        ) == 0 as ::core::ffi::c_int
    {
        return true_0 != 0;
    }
    if clen >= 19 as size_t
        && strcmp(
            b"//IGNORE//TRANSLIT\0" as *const u8 as *const ::core::ffi::c_char,
            charset.offset(clen as isize).offset(-(18 as ::core::ffi::c_int as isize)),
        ) == 0 as ::core::ffi::c_int
    {
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_iconv_string(
    mut in_p: *const ::core::ffi::c_char,
    mut in_len: size_t,
    mut out: *mut *mut zend_string,
    mut out_charset: *const ::core::ffi::c_char,
    mut in_charset: *const ::core::ffi::c_char,
) -> php_iconv_err_t {
    let mut current_block: u64;
    let mut cd: iconv_t = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut in_left: size_t = 0;
    let mut out_size: size_t = 0;
    let mut out_left: size_t = 0;
    let mut out_p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut bsz: size_t = 0;
    let mut result: size_t = 0 as size_t;
    let mut retval: php_iconv_err_t = PHP_ICONV_ERR_SUCCESS;
    let mut out_buf: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ignore_ilseq: bool = _php_check_ignore(out_charset);
    *out = ::core::ptr::null_mut::<zend_string>();
    cd = iconv_open(out_charset, in_charset);
    if cd == -(1 as ::core::ffi::c_int) as iconv_t {
        if *__errno_location() == EINVAL {
            return PHP_ICONV_ERR_WRONG_CHARSET
        } else {
            return PHP_ICONV_ERR_CONVERTER
        }
    }
    in_left = in_len;
    out_left = in_len.wrapping_add(32 as size_t);
    out_size = 0 as size_t;
    bsz = out_left;
    let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
    let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: __sigset_t { __val: [0; 16] },
    }; 1];
    executor_globals.bailout = &raw mut __bailout;
    if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
        == 0 as ::core::ffi::c_int
    {
        out_buf = zend_string_falloc(bsz, 0 as ::core::ffi::c_int != 0, true_0 != 0)
            as *mut zend_string;
        if php_zend_type_core::ptr_is_absent(out_buf.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            result = -(1 as ::core::ffi::c_int) as size_t;
            *__errno_location() = 0 as ::core::ffi::c_int;
        } else {
            out_p = &raw mut (*out_buf).val as *mut ::core::ffi::c_char;
            loop {
                if !(php_zend_type_core::value_is_positive(in_left)) {
                    current_block = 7333393191927787629;
                    break;
                }
                result = iconv(
                    cd,
                    &raw mut in_p as *mut *mut ::core::ffi::c_char,
                    &raw mut in_left,
                    &raw mut out_p,
                    &raw mut out_left,
                );
                out_size = bsz.wrapping_sub(out_left);
                if !(result == -(1 as ::core::ffi::c_int) as size_t) {
                    current_block = 7333393191927787629;
                    break;
                }
                if php_zend_type_core::value_is_nonzero(ignore_ilseq as ::core::ffi::c_int)
                    && *__errno_location() == EILSEQ
                {
                    if in_left <= 1 as size_t {
                        result = 0 as size_t;
                    } else {
                        *__errno_location() = 0 as ::core::ffi::c_int;
                        in_p = in_p.offset(1);
                        in_left = in_left.wrapping_sub(1);
                        continue;
                    }
                }
                if !(*__errno_location() == E2BIG && php_zend_type_core::value_is_positive(in_left)) {
                    current_block = 7333393191927787629;
                    break;
                }
                bsz = bsz.wrapping_add(in_len);
                let mut grown: *mut zend_string = zend_string_fextend(
                    out_buf as *mut zend_string,
                    bsz,
                    0 as ::core::ffi::c_int != 0,
                    true_0 != 0,
                ) as *mut zend_string;
                if php_zend_type_core::ptr_is_absent(grown.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    result = -(1 as ::core::ffi::c_int) as size_t;
                    *__errno_location() = 0 as ::core::ffi::c_int;
                    current_block = 2500484646272006982;
                    break;
                } else {
                    out_buf = grown;
                    out_p = &raw mut (*out_buf).val as *mut ::core::ffi::c_char;
                    out_p = out_p.offset(out_size as isize);
                    out_left = bsz.wrapping_sub(out_size);
                }
            }
            match current_block {
                2500484646272006982 => {}
                _ => {
                    if result != -(1 as ::core::ffi::c_int) as size_t {
                        loop {
                            result = iconv(
                                cd,
                                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                                ::core::ptr::null_mut::<size_t>(),
                                &raw mut out_p,
                                &raw mut out_left,
                            );
                            out_size = bsz.wrapping_sub(out_left);
                            if result != -(1 as ::core::ffi::c_int) as size_t {
                                break;
                            }
                            if !(*__errno_location() == E2BIG) {
                                break;
                            }
                            bsz = bsz.wrapping_add(16 as size_t);
                            let mut grown_0: *mut zend_string = zend_string_fextend(
                                out_buf as *mut zend_string,
                                bsz,
                                0 as ::core::ffi::c_int != 0,
                                true_0 != 0,
                            ) as *mut zend_string;
                            if php_zend_type_core::ptr_is_absent(grown_0.is_null()) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                result = -(1 as ::core::ffi::c_int) as size_t;
                                *__errno_location() = 0 as ::core::ffi::c_int;
                                break;
                            } else {
                                out_buf = grown_0;
                                out_p = &raw mut (*out_buf).val as *mut ::core::ffi::c_char;
                                out_p = out_p.offset(out_size as isize);
                                out_left = bsz.wrapping_sub(out_size);
                            }
                        }
                    }
                }
            }
        }
        executor_globals.bailout = __orig_bailout;
        iconv_close(cd);
        if result == -(1 as ::core::ffi::c_int) as size_t {
            match *__errno_location() {
                EINVAL => {
                    retval = PHP_ICONV_ERR_ILLEGAL_CHAR;
                }
                EILSEQ => {
                    retval = PHP_ICONV_ERR_ILLEGAL_SEQ;
                }
                E2BIG => {
                    retval = PHP_ICONV_ERR_TOO_BIG;
                }
                _ => {
                    if php_zend_type_core::ptr_is_present(out_buf.is_null()) {
                        zend_string_efree(out_buf as *mut zend_string);
                    }
                    return PHP_ICONV_ERR_UNKNOWN;
                }
            }
        }
        *out_p = '\0' as i32 as ::core::ffi::c_char;
        (*out_buf).len = out_size;
        *out = out_buf;
        return retval;
    } else {
        executor_globals.bailout = __orig_bailout;
        iconv_close(cd);
        _zend_bailout(
            b"/home/hatch/workspace/php-src/ext/iconv/iconv.c\0" as *const u8
                as *const ::core::ffi::c_char,
            542 as uint32_t,
        );
    };
}
unsafe extern "C" fn _php_iconv_strlen(
    mut pretval: *mut size_t,
    mut str: *const ::core::ffi::c_char,
    mut nbytes: size_t,
    mut enc: *const ::core::ffi::c_char,
) -> php_iconv_err_t {
    let mut buf: [::core::ffi::c_char; 8] = [0; 8];
    let mut err: php_iconv_err_t = PHP_ICONV_ERR_SUCCESS;
    let mut cd: iconv_t = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut in_p: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut in_left: size_t = 0;
    let mut out_p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut out_left: size_t = 0;
    let mut cnt: size_t = 0;
    let mut more: bool = false;
    *pretval = -(1 as ::core::ffi::c_int) as size_t;
    cd = iconv_open(
        &raw const _generic_superset_name as *const ::core::ffi::c_char,
        enc,
    );
    if cd == -(1 as ::core::ffi::c_int) as iconv_t {
        if *__errno_location() == EINVAL {
            return PHP_ICONV_ERR_WRONG_CHARSET
        } else {
            return PHP_ICONV_ERR_CONVERTER
        }
    }
    *__errno_location() = 0 as ::core::ffi::c_int;
    out_left = 0 as size_t;
    more = php_zend_type_core::value_is_positive(nbytes);
    in_p = str;
    in_left = nbytes;
    cnt = 0 as size_t;
    while more {
        out_p = &raw mut buf as *mut ::core::ffi::c_char;
        out_left = ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize as size_t;
        more = php_zend_type_core::value_is_positive(in_left);
        iconv(
            cd,
            if php_zend_type_core::value_is_nonzero(more as ::core::ffi::c_int) {
                &raw mut in_p as *mut *mut ::core::ffi::c_char
            } else {
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>()
            },
            if php_zend_type_core::value_is_nonzero(more as ::core::ffi::c_int) {
                &raw mut in_left
            } else {
                ::core::ptr::null_mut::<size_t>()
            },
            &raw mut out_p,
            &raw mut out_left,
        );
        if out_left == ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize {
            break;
        }
        cnt = (cnt as ::core::ffi::c_ulong)
            .wrapping_add(
                (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                    .wrapping_sub(out_left as usize)
                    .wrapping_div(GENERIC_SUPERSET_NBYTES as usize)
                    as ::core::ffi::c_ulong,
            ) as size_t as size_t;
    }
    match *__errno_location() {
        EINVAL => {
            err = PHP_ICONV_ERR_ILLEGAL_CHAR;
        }
        EILSEQ => {
            err = PHP_ICONV_ERR_ILLEGAL_SEQ;
        }
        E2BIG | 0 => {
            *pretval = cnt;
        }
        _ => {
            err = PHP_ICONV_ERR_UNKNOWN;
        }
    }
    iconv_close(cd);
    return err;
}
unsafe extern "C" fn _php_iconv_substr(
    mut pretval: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut nbytes: size_t,
    mut offset: zend_long,
    mut len: zend_long,
    mut enc: *const ::core::ffi::c_char,
) -> php_iconv_err_t {
    let mut buf: [::core::ffi::c_char; 4] = [0; 4];
    let mut err: php_iconv_err_t = PHP_ICONV_ERR_SUCCESS;
    let mut cd1: iconv_t = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut cd2: iconv_t = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut in_p: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut in_left: size_t = 0;
    let mut out_p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut out_left: size_t = 0;
    let mut cnt: size_t = 0;
    let mut total_len: size_t = 0;
    let mut more: bool = false;
    err = _php_iconv_strlen(&raw mut total_len, str, nbytes, enc);
    if err as ::core::ffi::c_uint
        != PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return err;
    }
    if php_zend_type_core::value_is_negative(offset) {
        offset = (offset as size_t).wrapping_add(total_len) as zend_long as zend_long;
        if php_zend_type_core::value_is_negative(offset) {
            offset = 0 as zend_long;
        }
    } else if offset as size_t > total_len {
        offset = total_len as zend_long;
    }
    if php_zend_type_core::value_is_negative(len) {
        len = (len as size_t).wrapping_add(total_len.wrapping_sub(offset as size_t))
            as zend_long as zend_long;
        if php_zend_type_core::value_is_negative(len) {
            len = 0 as zend_long;
        }
    } else if len as size_t > total_len {
        len = total_len as zend_long;
    }
    if (offset + len) as size_t > total_len {
        len = total_len.wrapping_sub(offset as size_t) as zend_long;
    }
    if php_zend_type_core::value_is_zero(len) {
        smart_str_appendl(
            pretval,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            0 as size_t,
        );
        smart_str_0(pretval);
        return PHP_ICONV_ERR_SUCCESS;
    }
    cd1 = iconv_open(
        &raw const _generic_superset_name as *const ::core::ffi::c_char,
        enc,
    );
    if cd1 == -(1 as ::core::ffi::c_int) as iconv_t {
        if *__errno_location() == EINVAL {
            return PHP_ICONV_ERR_WRONG_CHARSET
        } else {
            return PHP_ICONV_ERR_CONVERTER
        }
    }
    cd2 = NULL_0;
    *__errno_location() = 0 as ::core::ffi::c_int;
    more = php_zend_type_core::value_is_positive(nbytes) && php_zend_type_core::value_is_positive(len);
    let mut bailout: bool = false_0 != 0;
    let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
    let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: __sigset_t { __val: [0; 16] },
    }; 1];
    executor_globals.bailout = &raw mut __bailout;
    if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
        == 0 as ::core::ffi::c_int
    {
        in_p = str;
        in_left = nbytes;
        cnt = 0 as size_t;
        while more {
            out_p = &raw mut buf as *mut ::core::ffi::c_char;
            out_left = ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize
                as size_t;
            more = php_zend_type_core::value_is_positive(in_left) && php_zend_type_core::value_is_positive(len);
            iconv(
                cd1,
                if php_zend_type_core::value_is_nonzero(more as ::core::ffi::c_int) {
                    &raw mut in_p as *mut *mut ::core::ffi::c_char
                } else {
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_char>()
                },
                if php_zend_type_core::value_is_nonzero(more as ::core::ffi::c_int) {
                    &raw mut in_left
                } else {
                    ::core::ptr::null_mut::<size_t>()
                },
                &raw mut out_p,
                &raw mut out_left,
            );
            if out_left == ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize {
                break;
            }
            if cnt as zend_long >= offset {
                if cd2 == NULL_0 {
                    cd2 = iconv_open(
                        enc,
                        &raw const _generic_superset_name as *const ::core::ffi::c_char,
                    );
                    if cd2 == -(1 as ::core::ffi::c_int) as iconv_t {
                        cd2 = NULL_0;
                        if *__errno_location() == EINVAL {
                            err = PHP_ICONV_ERR_WRONG_CHARSET;
                        } else {
                            err = PHP_ICONV_ERR_CONVERTER;
                        }
                        break;
                    }
                }
                if _php_iconv_appendl(
                    pretval,
                    &raw mut buf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t,
                    cd2,
                ) as ::core::ffi::c_uint
                    != PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    break;
                }
                len -= 1;
            }
            cnt = cnt.wrapping_add(1);
        }
        match *__errno_location() {
            EINVAL => {
                err = PHP_ICONV_ERR_ILLEGAL_CHAR;
            }
            EILSEQ => {
                err = PHP_ICONV_ERR_ILLEGAL_SEQ;
            }
            E2BIG | _ => {}
        }
        if err as ::core::ffi::c_uint
            == PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if cd2 != NULL_0 {
                _php_iconv_appendl(
                    pretval,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    0 as size_t,
                    cd2,
                );
            }
            smart_str_0(pretval);
        }
    } else {
        executor_globals.bailout = __orig_bailout;
        bailout = true_0 != 0;
    }
    executor_globals.bailout = __orig_bailout;
    if cd1 != NULL_0 {
        iconv_close(cd1);
    }
    if cd2 != NULL_0 {
        iconv_close(cd2);
    }
    if bailout {
        _zend_bailout(
            b"/home/hatch/workspace/php-src/ext/iconv/iconv.c\0" as *const u8
                as *const ::core::ffi::c_char,
            784 as uint32_t,
        );
    }
    return err;
}
unsafe extern "C" fn _php_iconv_strpos(
    mut pretval: *mut size_t,
    mut haystk: *const ::core::ffi::c_char,
    mut haystk_nbytes: size_t,
    mut ndl: *const ::core::ffi::c_char,
    mut ndl_nbytes: size_t,
    mut offset: size_t,
    mut enc: *const ::core::ffi::c_char,
    mut reverse: bool,
) -> php_iconv_err_t {
    let mut buf: [::core::ffi::c_char; 4] = [0; 4];
    let mut err: php_iconv_err_t = PHP_ICONV_ERR_SUCCESS;
    let mut cd: iconv_t = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut in_p: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut in_left: size_t = 0;
    let mut out_p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut out_left: size_t = 0;
    let mut cnt: size_t = 0;
    let mut ndl_buf: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ndl_buf_p: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut ndl_buf_left: size_t = 0;
    let mut match_ofs: size_t = 0;
    let mut more: bool = false;
    *pretval = -(1 as ::core::ffi::c_int) as size_t;
    err = php_iconv_string(
        ndl,
        ndl_nbytes,
        &raw mut ndl_buf,
        &raw const _generic_superset_name as *const ::core::ffi::c_char,
        enc,
    );
    if err as ::core::ffi::c_uint
        != PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_present(ndl_buf.is_null()) {
            zend_string_efree(ndl_buf as *mut zend_string);
        }
        return err;
    }
    cd = iconv_open(
        &raw const _generic_superset_name as *const ::core::ffi::c_char,
        enc,
    );
    if cd == -(1 as ::core::ffi::c_int) as iconv_t {
        if php_zend_type_core::ptr_is_present(ndl_buf.is_null()) {
            zend_string_efree(ndl_buf as *mut zend_string);
        }
        if *__errno_location() == EINVAL {
            return PHP_ICONV_ERR_WRONG_CHARSET
        } else {
            return PHP_ICONV_ERR_CONVERTER
        }
    }
    ndl_buf_p = &raw mut (*ndl_buf).val as *mut ::core::ffi::c_char;
    ndl_buf_left = (*ndl_buf).len;
    match_ofs = -(1 as ::core::ffi::c_int) as size_t;
    more = php_zend_type_core::value_is_positive(haystk_nbytes);
    in_p = haystk;
    in_left = haystk_nbytes;
    cnt = 0 as size_t;
    while more {
        out_p = &raw mut buf as *mut ::core::ffi::c_char;
        out_left = ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize as size_t;
        more = php_zend_type_core::value_is_positive(in_left);
        let mut iconv_ret: size_t = iconv(
            cd,
            if php_zend_type_core::value_is_nonzero(more as ::core::ffi::c_int) {
                &raw mut in_p as *mut *mut ::core::ffi::c_char
            } else {
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>()
            },
            if php_zend_type_core::value_is_nonzero(more as ::core::ffi::c_int) {
                &raw mut in_left
            } else {
                ::core::ptr::null_mut::<size_t>()
            },
            &raw mut out_p,
            &raw mut out_left,
        );
        if out_left == ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize {
            break;
        }
        if iconv_ret == -(1 as ::core::ffi::c_int) as size_t {
            match *__errno_location() {
                EINVAL => {
                    err = PHP_ICONV_ERR_ILLEGAL_CHAR;
                }
                EILSEQ => {
                    err = PHP_ICONV_ERR_ILLEGAL_SEQ;
                }
                E2BIG => {}
                _ => {
                    err = PHP_ICONV_ERR_UNKNOWN;
                }
            }
        }
        if cnt >= offset {
            if memcmp(
                &raw mut buf as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                ndl_buf_p as *const ::core::ffi::c_void,
                ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t,
            ) == 0 as ::core::ffi::c_int
            {
                if match_ofs == -(1 as ::core::ffi::c_int) as size_t {
                    match_ofs = cnt;
                }
                ndl_buf_p = ndl_buf_p.offset(GENERIC_SUPERSET_NBYTES as isize);
                ndl_buf_left = ndl_buf_left
                    .wrapping_sub(GENERIC_SUPERSET_NBYTES as size_t);
                if php_zend_type_core::value_is_zero(ndl_buf_left) {
                    *pretval = match_ofs;
                    if !reverse {
                        break;
                    }
                    ndl_buf_p = &raw mut (*ndl_buf).val as *mut ::core::ffi::c_char;
                    ndl_buf_left = (*ndl_buf).len;
                    match_ofs = -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut i: size_t = 0;
                let mut j: size_t = 0;
                let mut lim: size_t = 0;
                i = 0 as size_t;
                j = GENERIC_SUPERSET_NBYTES as size_t;
                lim = ndl_buf_p
                    .offset_from(&raw mut (*ndl_buf).val as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as size_t;
                while j < lim {
                    if memcmp(
                        (&raw mut (*ndl_buf).val as *mut ::core::ffi::c_char)
                            .offset(j as isize) as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        (&raw mut (*ndl_buf).val as *mut ::core::ffi::c_char)
                            .offset(i as isize) as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        4 as size_t,
                    ) == 0 as ::core::ffi::c_int
                    {
                        i = i.wrapping_add(GENERIC_SUPERSET_NBYTES as size_t);
                    } else {
                        j = j.wrapping_sub(i);
                        i = 0 as size_t;
                    }
                    j = j.wrapping_add(GENERIC_SUPERSET_NBYTES as size_t);
                }
                if memcmp(
                    &raw mut buf as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    (&raw mut (*ndl_buf).val as *mut ::core::ffi::c_char)
                        .offset(i as isize) as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t,
                ) == 0 as ::core::ffi::c_int
                {
                    match_ofs = match_ofs
                        .wrapping_add(
                            lim
                                .wrapping_sub(i)
                                .wrapping_div(GENERIC_SUPERSET_NBYTES as size_t),
                        );
                    i = i.wrapping_add(GENERIC_SUPERSET_NBYTES as size_t);
                    ndl_buf_p = (&raw mut (*ndl_buf).val as *mut ::core::ffi::c_char)
                        .offset(i as isize) as *mut ::core::ffi::c_char;
                    ndl_buf_left = (*ndl_buf).len.wrapping_sub(i);
                } else {
                    match_ofs = -(1 as ::core::ffi::c_int) as size_t;
                    ndl_buf_p = &raw mut (*ndl_buf).val as *mut ::core::ffi::c_char;
                    ndl_buf_left = (*ndl_buf).len;
                }
            }
        }
        cnt = cnt.wrapping_add(1);
    }
    if php_zend_type_core::ptr_is_present(ndl_buf.is_null()) {
        zend_string_efree(ndl_buf as *mut zend_string);
    }
    iconv_close(cd);
    if err as ::core::ffi::c_uint
        == PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
        && offset > cnt
    {
        return PHP_ICONV_ERR_OUT_BY_BOUNDS;
    }
    return err;
}
unsafe extern "C" fn _php_iconv_mime_encode(
    mut pretval: *mut smart_str,
    mut fname: *const ::core::ffi::c_char,
    mut fname_nbytes: size_t,
    mut fval: *const ::core::ffi::c_char,
    mut fval_nbytes: size_t,
    mut max_line_len: size_t,
    mut lfchars: *const ::core::ffi::c_char,
    mut enc_scheme: php_iconv_enc_scheme_t,
    mut out_charset: *const ::core::ffi::c_char,
    mut enc: *const ::core::ffi::c_char,
) -> php_iconv_err_t {
    let mut current_block: u64;
    let mut err: php_iconv_err_t = PHP_ICONV_ERR_SUCCESS;
    let mut cd: iconv_t = -(1 as ::core::ffi::c_int) as iconv_t;
    let mut cd_pl: iconv_t = -(1 as ::core::ffi::c_int) as iconv_t;
    let mut bailout: bool = false_0 != 0;
    let mut char_cnt: size_t = 0 as size_t;
    let mut out_charset_len: size_t = 0;
    let mut lfchars_len: size_t = 0;
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut in_p: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut in_left: size_t = 0;
    let mut out_p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut out_left: size_t = 0;
    let mut encoded: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    static mut qp_table: [::core::ffi::c_int; 256] = [
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
    ];
    out_charset_len = strlen(out_charset);
    lfchars_len = strlen(lfchars);
    if fname_nbytes.wrapping_add(2 as size_t) >= max_line_len
        || out_charset_len.wrapping_add(12 as size_t) >= max_line_len
    {
        err = PHP_ICONV_ERR_TOO_BIG;
    } else {
        cd_pl = iconv_open(ICONV_ASCII_ENCODING.as_ptr(), enc);
        if cd_pl == -(1 as ::core::ffi::c_int) as iconv_t {
            if *__errno_location() == EINVAL {
                err = PHP_ICONV_ERR_WRONG_CHARSET;
            } else {
                err = PHP_ICONV_ERR_CONVERTER;
            }
        } else {
            cd = iconv_open(out_charset, enc);
            if cd == -(1 as ::core::ffi::c_int) as iconv_t {
                if *__errno_location() == EINVAL {
                    err = PHP_ICONV_ERR_WRONG_CHARSET;
                } else {
                    err = PHP_ICONV_ERR_CONVERTER;
                }
            } else {
                let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
                let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
                    __jmpbuf: [0; 8],
                    __mask_was_saved: 0,
                    __saved_mask: __sigset_t { __val: [0; 16] },
                }; 1];
                executor_globals.bailout = &raw mut __bailout;
                if __sigsetjmp(
                    &raw mut __bailout as *mut __jmp_buf_tag,
                    0 as ::core::ffi::c_int,
                ) == 0 as ::core::ffi::c_int
                {
                    buf = (if 1 as ::core::ffi::c_int != 0 {
                        _safe_femalloc(1 as size_t, max_line_len, 5 as size_t)
                    } else {
                        _safe_emalloc(1 as size_t, max_line_len, 5 as size_t)
                    }) as *mut ::core::ffi::c_char;
                    if php_zend_type_core::ptr_is_absent(buf.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        err = PHP_ICONV_ERR_ALLOC;
                    } else {
                        char_cnt = max_line_len;
                        _php_iconv_appendl(pretval, fname, fname_nbytes, cd_pl);
                        char_cnt = char_cnt.wrapping_sub(fname_nbytes);
                        smart_str_appendl(
                            pretval,
                            b": \0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        );
                        char_cnt = char_cnt.wrapping_sub(2 as size_t);
                        in_p = fval;
                        in_left = fval_nbytes;
                        's_153: loop {
                            let mut prev_in_left: size_t = 0;
                            let mut out_size: size_t = 0;
                            let mut encoded_word_min_len: size_t = (::core::mem::size_of::<
                                [::core::ffi::c_char; 8],
                            >() as size_t)
                                .wrapping_sub(1 as size_t)
                                .wrapping_add(out_charset_len)
                                .wrapping_add(
                                    (if enc_scheme as ::core::ffi::c_uint
                                        == PHP_ICONV_ENC_SCHEME_BASE64 as ::core::ffi::c_int
                                            as ::core::ffi::c_uint
                                    {
                                        4 as ::core::ffi::c_int
                                    } else {
                                        3 as ::core::ffi::c_int
                                    }) as size_t,
                                );
                            if char_cnt
                                < encoded_word_min_len
                                    .wrapping_add(lfchars_len)
                                    .wrapping_add(1 as size_t)
                            {
                                smart_str_appendl(pretval, lfchars, lfchars_len);
                                smart_str_appendc(
                                    pretval,
                                    ' ' as i32 as ::core::ffi::c_char,
                                );
                                char_cnt = max_line_len.wrapping_sub(1 as size_t);
                            }
                            smart_str_appendl(
                                pretval,
                                b"=?\0" as *const u8 as *const ::core::ffi::c_char,
                                (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                    as size_t)
                                    .wrapping_sub(1 as size_t),
                            );
                            char_cnt = char_cnt.wrapping_sub(2 as size_t);
                            smart_str_appendl(pretval, out_charset, out_charset_len);
                            char_cnt = char_cnt.wrapping_sub(out_charset_len);
                            smart_str_appendc(
                                pretval,
                                '?' as i32 as ::core::ffi::c_char,
                            );
                            char_cnt = char_cnt.wrapping_sub(1);
                            match enc_scheme as ::core::ffi::c_uint {
                                0 => {
                                    let mut ini_in_left: size_t = 0;
                                    let mut ini_in_p: *const ::core::ffi::c_char = ::core::ptr::null::<
                                        ::core::ffi::c_char,
                                    >();
                                    let mut out_reserved: size_t = 4 as size_t;
                                    smart_str_appendc(
                                        pretval,
                                        'B' as i32 as ::core::ffi::c_char,
                                    );
                                    char_cnt = char_cnt.wrapping_sub(1);
                                    smart_str_appendc(
                                        pretval,
                                        '?' as i32 as ::core::ffi::c_char,
                                    );
                                    char_cnt = char_cnt.wrapping_sub(1);
                                    ini_in_left = in_left;
                                    prev_in_left = ini_in_left;
                                    ini_in_p = in_p;
                                    out_size = char_cnt
                                        .wrapping_sub(2 as size_t)
                                        .wrapping_div(4 as size_t)
                                        .wrapping_mul(3 as size_t);
                                    loop {
                                        out_p = buf;
                                        if out_size <= out_reserved {
                                            err = PHP_ICONV_ERR_TOO_BIG;
                                            current_block = 6584656659744957450;
                                            break 's_153;
                                        } else {
                                            out_left = out_size.wrapping_sub(out_reserved);
                                            if iconv(
                                                cd,
                                                &raw mut in_p as *mut *mut ::core::ffi::c_char,
                                                &raw mut in_left,
                                                &raw mut out_p,
                                                &raw mut out_left,
                                            ) == -(1 as ::core::ffi::c_int) as size_t
                                            {
                                                match *__errno_location() {
                                                    EINVAL => {
                                                        err = PHP_ICONV_ERR_ILLEGAL_CHAR;
                                                        current_block = 6584656659744957450;
                                                        break 's_153;
                                                    }
                                                    EILSEQ => {
                                                        err = PHP_ICONV_ERR_ILLEGAL_SEQ;
                                                        current_block = 6584656659744957450;
                                                        break 's_153;
                                                    }
                                                    E2BIG => {
                                                        if prev_in_left == in_left {
                                                            err = PHP_ICONV_ERR_TOO_BIG;
                                                            current_block = 6584656659744957450;
                                                            break 's_153;
                                                        }
                                                    }
                                                    _ => {
                                                        err = PHP_ICONV_ERR_UNKNOWN;
                                                        current_block = 6584656659744957450;
                                                        break 's_153;
                                                    }
                                                }
                                            }
                                            out_left = out_left.wrapping_add(out_reserved);
                                            if !(iconv(
                                                cd,
                                                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                                                ::core::ptr::null_mut::<size_t>(),
                                                &raw mut out_p,
                                                &raw mut out_left,
                                            ) == -(1 as ::core::ffi::c_int) as size_t)
                                            {
                                                break;
                                            }
                                            if *__errno_location() != E2BIG {
                                                err = PHP_ICONV_ERR_UNKNOWN;
                                                current_block = 6584656659744957450;
                                                break 's_153;
                                            } else if iconv(
                                                cd,
                                                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                                                ::core::ptr::null_mut::<size_t>(),
                                                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                                                ::core::ptr::null_mut::<size_t>(),
                                            ) == -(1 as ::core::ffi::c_int) as size_t
                                            {
                                                err = PHP_ICONV_ERR_UNKNOWN;
                                                current_block = 6584656659744957450;
                                                break 's_153;
                                            } else {
                                                out_reserved = out_reserved.wrapping_add(4 as size_t);
                                                in_left = ini_in_left;
                                                in_p = ini_in_p;
                                            }
                                        }
                                    }
                                    prev_in_left = in_left;
                                    encoded = php_base64_encode(
                                        buf as *mut ::core::ffi::c_uchar,
                                        out_size.wrapping_sub(out_left),
                                    );
                                    if char_cnt < (*encoded).len {
                                        err = PHP_ICONV_ERR_UNKNOWN;
                                        current_block = 6584656659744957450;
                                        break;
                                    } else {
                                        smart_str_appendl(
                                            pretval,
                                            &raw mut (*encoded).val as *mut ::core::ffi::c_char,
                                            (*encoded).len,
                                        );
                                        char_cnt = char_cnt.wrapping_sub((*encoded).len);
                                        smart_str_appendl(
                                            pretval,
                                            b"?=\0" as *const u8 as *const ::core::ffi::c_char,
                                            (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                                as size_t)
                                                .wrapping_sub(1 as size_t),
                                        );
                                        char_cnt = char_cnt.wrapping_sub(2 as size_t);
                                        zend_string_release_ex(
                                            encoded as *mut zend_string,
                                            0 as ::core::ffi::c_int != 0,
                                        );
                                        encoded = ::core::ptr::null_mut::<zend_string>();
                                    }
                                }
                                1 => {
                                    let mut ini_in_left_0: size_t = 0;
                                    let mut ini_in_p_0: *const ::core::ffi::c_char = ::core::ptr::null::<
                                        ::core::ffi::c_char,
                                    >();
                                    let mut p: *const ::core::ffi::c_uchar = ::core::ptr::null::<
                                        ::core::ffi::c_uchar,
                                    >();
                                    let mut nbytes_required: size_t = 0;
                                    smart_str_appendc(
                                        pretval,
                                        'Q' as i32 as ::core::ffi::c_char,
                                    );
                                    char_cnt = char_cnt.wrapping_sub(1);
                                    smart_str_appendc(
                                        pretval,
                                        '?' as i32 as ::core::ffi::c_char,
                                    );
                                    char_cnt = char_cnt.wrapping_sub(1);
                                    ini_in_left_0 = in_left;
                                    prev_in_left = ini_in_left_0;
                                    ini_in_p_0 = in_p;
                                    out_size = char_cnt.wrapping_sub(2 as size_t);
                                    while php_zend_type_core::value_is_positive(out_size) {
                                        nbytes_required = 0 as size_t;
                                        out_p = buf;
                                        out_left = out_size;
                                        if iconv(
                                            cd,
                                            &raw mut in_p as *mut *mut ::core::ffi::c_char,
                                            &raw mut in_left,
                                            &raw mut out_p,
                                            &raw mut out_left,
                                        ) == -(1 as ::core::ffi::c_int) as size_t
                                        {
                                            match *__errno_location() {
                                                EINVAL => {
                                                    err = PHP_ICONV_ERR_ILLEGAL_CHAR;
                                                    current_block = 6584656659744957450;
                                                    break 's_153;
                                                }
                                                EILSEQ => {
                                                    err = PHP_ICONV_ERR_ILLEGAL_SEQ;
                                                    current_block = 6584656659744957450;
                                                    break 's_153;
                                                }
                                                E2BIG => {
                                                    if prev_in_left == in_left {
                                                        err = PHP_ICONV_ERR_UNKNOWN;
                                                        current_block = 6584656659744957450;
                                                        break 's_153;
                                                    }
                                                }
                                                _ => {
                                                    err = PHP_ICONV_ERR_UNKNOWN;
                                                    current_block = 6584656659744957450;
                                                    break 's_153;
                                                }
                                            }
                                        }
                                        if iconv(
                                            cd,
                                            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                                            ::core::ptr::null_mut::<size_t>(),
                                            &raw mut out_p,
                                            &raw mut out_left,
                                        ) == -(1 as ::core::ffi::c_int) as size_t
                                        {
                                            if *__errno_location() != E2BIG {
                                                err = PHP_ICONV_ERR_UNKNOWN;
                                                current_block = 6584656659744957450;
                                                break 's_153;
                                            }
                                        }
                                        p = buf as *mut ::core::ffi::c_uchar;
                                        while p
                                            < out_p as *mut ::core::ffi::c_uchar
                                                as *const ::core::ffi::c_uchar
                                        {
                                            nbytes_required = nbytes_required
                                                .wrapping_add(qp_table[*p as usize] as size_t);
                                            p = p.offset(1);
                                        }
                                        if nbytes_required <= char_cnt.wrapping_sub(2 as size_t) {
                                            break;
                                        }
                                        out_size = out_size
                                            .wrapping_sub(
                                                nbytes_required
                                                    .wrapping_sub(char_cnt.wrapping_sub(2 as size_t))
                                                    .wrapping_add(2 as size_t)
                                                    .wrapping_div(3 as size_t),
                                            );
                                        in_left = ini_in_left_0;
                                        in_p = ini_in_p_0;
                                    }
                                    p = buf as *mut ::core::ffi::c_uchar;
                                    while p
                                        < out_p as *mut ::core::ffi::c_uchar
                                            as *const ::core::ffi::c_uchar
                                    {
                                        if qp_table[*p as usize] == 1 as ::core::ffi::c_int {
                                            smart_str_appendc(
                                                pretval,
                                                *(p as *mut ::core::ffi::c_char),
                                            );
                                            char_cnt = char_cnt.wrapping_sub(1);
                                        } else {
                                            static mut qp_digits: [::core::ffi::c_char; 17] = unsafe {
                                                ::core::mem::transmute::<
                                                    [u8; 17],
                                                    [::core::ffi::c_char; 17],
                                                >(*b"0123456789ABCDEF\0")
                                            };
                                            smart_str_appendc(
                                                pretval,
                                                '=' as i32 as ::core::ffi::c_char,
                                            );
                                            smart_str_appendc(
                                                pretval,
                                                qp_digits[(*p as ::core::ffi::c_int
                                                    >> 4 as ::core::ffi::c_int & 0xf as ::core::ffi::c_int)
                                                    as usize],
                                            );
                                            smart_str_appendc(
                                                pretval,
                                                qp_digits[(*p as ::core::ffi::c_int
                                                    & 0xf as ::core::ffi::c_int) as usize],
                                            );
                                            char_cnt = char_cnt.wrapping_sub(3 as size_t);
                                        }
                                        p = p.offset(1);
                                    }
                                    smart_str_appendl(
                                        pretval,
                                        b"?=\0" as *const u8 as *const ::core::ffi::c_char,
                                        (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                            as size_t)
                                            .wrapping_sub(1 as size_t),
                                    );
                                    char_cnt = char_cnt.wrapping_sub(2 as size_t);
                                    if iconv(
                                        cd,
                                        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                                        ::core::ptr::null_mut::<size_t>(),
                                        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                                        ::core::ptr::null_mut::<size_t>(),
                                    ) == -(1 as ::core::ffi::c_int) as size_t
                                    {
                                        err = PHP_ICONV_ERR_UNKNOWN;
                                        current_block = 6584656659744957450;
                                        break;
                                    }
                                }
                                _ => {}
                            }
                            if !(php_zend_type_core::value_is_positive(in_left)
                                && (executor_globals.delayed_oom.state
                                    as ::core::ffi::c_uint
                                    != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint) as ::core::ffi::c_int
                                    as ::core::ffi::c_long == 0)
                            {
                                current_block = 13014351284863956202;
                                break;
                            }
                        }
                        match current_block {
                            6584656659744957450 => {}
                            _ => {
                                smart_str_0(pretval);
                            }
                        }
                    }
                } else {
                    executor_globals.bailout = __orig_bailout;
                    bailout = true_0 != 0;
                }
                executor_globals.bailout = __orig_bailout;
            }
        }
    }
    if cd != -(1 as ::core::ffi::c_int) as iconv_t {
        iconv_close(cd);
    }
    if cd_pl != -(1 as ::core::ffi::c_int) as iconv_t {
        iconv_close(cd_pl);
    }
    if php_zend_type_core::ptr_is_present(encoded.is_null()) {
        zend_string_release_ex(
            encoded as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
    if php_zend_type_core::ptr_is_present(buf.is_null()) {
        _efree(buf as *mut ::core::ffi::c_void);
    }
    if bailout {
        _zend_bailout(
            b"/home/hatch/workspace/php-src/ext/iconv/iconv.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1238 as uint32_t,
        );
    }
    return err;
}
unsafe extern "C" fn _php_iconv_mime_decode(
    mut pretval: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut str_nbytes: size_t,
    mut enc: *const ::core::ffi::c_char,
    mut next_pos: *mut *const ::core::ffi::c_char,
    mut mode: ::core::ffi::c_int,
) -> php_iconv_err_t {
    let mut current_block: u64;
    let mut err: php_iconv_err_t = PHP_ICONV_ERR_SUCCESS;
    let mut bailout: bool = false_0 != 0;
    let mut cd: iconv_t = -(1 as ::core::ffi::c_int) as iconv_t;
    let mut cd_pl: iconv_t = -(1 as ::core::ffi::c_int) as iconv_t;
    let mut p1: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut str_left: size_t = 0;
    let mut scan_stat: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut csname: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut csname_len: size_t = 0;
    let mut encoded_text: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut encoded_text_len: size_t = 0 as size_t;
    let mut encoded_word: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut spaces: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut enc_scheme: php_iconv_enc_scheme_t = PHP_ICONV_ENC_SCHEME_BASE64;
    if php_zend_type_core::ptr_is_present(next_pos.is_null()) {
        *next_pos = ::core::ptr::null::<::core::ffi::c_char>();
    }
    cd_pl = iconv_open(enc, ICONV_ASCII_ENCODING.as_ptr());
    if cd_pl == -(1 as ::core::ffi::c_int) as iconv_t {
        if *__errno_location() == EINVAL {
            err = PHP_ICONV_ERR_WRONG_CHARSET;
        } else {
            err = PHP_ICONV_ERR_CONVERTER;
        }
    } else {
        p1 = str;
        let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
        let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
            __jmpbuf: [0; 8],
            __mask_was_saved: 0,
            __saved_mask: __sigset_t { __val: [0; 16] },
        }; 1];
        executor_globals.bailout = &raw mut __bailout;
        if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
            == 0 as ::core::ffi::c_int
        {
            str_left = str_nbytes;
            loop {
                if !(php_zend_type_core::value_is_positive(str_left)) {
                    current_block = 4050268373526174;
                    break;
                }
                let mut eos: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                match scan_stat {
                    0 => {
                        match *p1 as ::core::ffi::c_int {
                            13 => {
                                scan_stat = 7 as ::core::ffi::c_uint;
                            }
                            10 => {
                                scan_stat = 8 as ::core::ffi::c_uint;
                            }
                            61 => {
                                encoded_word = p1;
                                scan_stat = 1 as ::core::ffi::c_uint;
                            }
                            32 | 9 => {
                                spaces = p1;
                                scan_stat = 11 as ::core::ffi::c_uint;
                            }
                            _ => {
                                err = _php_iconv_appendc(pretval, *p1, cd_pl);
                                if err as ::core::ffi::c_uint
                                    != PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int
                                        as ::core::ffi::c_uint
                                {
                                    if !(php_zend_type_core::flags_any_set(mode, PHP_ICONV_MIME_DECODE_CONTINUE_ON_ERROR)) {
                                        current_block = 3760002206039831082;
                                        break;
                                    }
                                    err = PHP_ICONV_ERR_SUCCESS;
                                }
                                encoded_word = ::core::ptr::null::<::core::ffi::c_char>();
                                if php_zend_type_core::flags_any_set(mode, PHP_ICONV_MIME_DECODE_STRICT) {
                                    scan_stat = 12 as ::core::ffi::c_uint;
                                }
                            }
                        }
                        current_block = 15652330335145281839;
                    }
                    1 => {
                        if *p1 as ::core::ffi::c_int != '?' as i32 {
                            if *p1 as ::core::ffi::c_int == '\r' as i32
                                || *p1 as ::core::ffi::c_int == '\n' as i32
                            {
                                p1 = p1.offset(-1);
                            }
                            err = _php_iconv_appendl(
                                pretval,
                                encoded_word,
                                p1
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    .offset_from(encoded_word) as ::core::ffi::c_long as size_t,
                                cd_pl,
                            );
                            if err as ::core::ffi::c_uint
                                != PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                            {
                                current_block = 3760002206039831082;
                                break;
                            }
                            encoded_word = ::core::ptr::null::<::core::ffi::c_char>();
                            if php_zend_type_core::flags_any_set(mode, PHP_ICONV_MIME_DECODE_STRICT) {
                                scan_stat = 12 as ::core::ffi::c_uint;
                            } else {
                                scan_stat = 0 as ::core::ffi::c_uint;
                            }
                        } else {
                            csname = p1.offset(1 as ::core::ffi::c_int as isize);
                            scan_stat = 2 as ::core::ffi::c_uint;
                        }
                        current_block = 15652330335145281839;
                    }
                    2 => {
                        match *p1 as ::core::ffi::c_int {
                            63 => {
                                scan_stat = 3 as ::core::ffi::c_uint;
                                current_block = 14001958660280927786;
                            }
                            42 => {
                                scan_stat = 10 as ::core::ffi::c_uint;
                                current_block = 14001958660280927786;
                            }
                            13 | 10 => {
                                p1 = p1.offset(-1);
                                _php_iconv_appendc(
                                    pretval,
                                    '=' as i32 as ::core::ffi::c_char,
                                    cd_pl,
                                );
                                _php_iconv_appendc(
                                    pretval,
                                    '?' as i32 as ::core::ffi::c_char,
                                    cd_pl,
                                );
                                err = _php_iconv_appendl(
                                    pretval,
                                    csname,
                                    p1
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        .offset_from(csname) as ::core::ffi::c_long as size_t,
                                    cd_pl,
                                );
                                if err as ::core::ffi::c_uint
                                    != PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int
                                        as ::core::ffi::c_uint
                                {
                                    current_block = 3760002206039831082;
                                    break;
                                }
                                csname = ::core::ptr::null::<::core::ffi::c_char>();
                                if php_zend_type_core::flags_any_set(mode, PHP_ICONV_MIME_DECODE_STRICT) {
                                    scan_stat = 12 as ::core::ffi::c_uint;
                                } else {
                                    scan_stat = 0 as ::core::ffi::c_uint;
                                }
                                current_block = 15652330335145281839;
                            }
                            _ => {
                                current_block = 14001958660280927786;
                            }
                        }
                        match current_block {
                            15652330335145281839 => {}
                            _ => {
                                if scan_stat != 2 as ::core::ffi::c_uint {
                                    let mut tmpbuf: [::core::ffi::c_char; 80] = [0; 80];
                                    if php_zend_type_core::ptr_is_absent(csname.is_null()) {
                                        err = PHP_ICONV_ERR_MALFORMED;
                                        current_block = 3760002206039831082;
                                        break;
                                    } else {
                                        csname_len = p1.offset_from(csname) as ::core::ffi::c_long
                                            as size_t;
                                        if csname_len
                                            > (::core::mem::size_of::<[::core::ffi::c_char; 80]>()
                                                as usize)
                                                .wrapping_sub(1 as usize)
                                        {
                                            if php_zend_type_core::flags_any_set(mode, PHP_ICONV_MIME_DECODE_CONTINUE_ON_ERROR) {
                                                err = _php_iconv_appendl(
                                                    pretval,
                                                    encoded_word,
                                                    p1
                                                        .offset(1 as ::core::ffi::c_int as isize)
                                                        .offset_from(encoded_word) as ::core::ffi::c_long as size_t,
                                                    cd_pl,
                                                );
                                                if err as ::core::ffi::c_uint
                                                    != PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int
                                                        as ::core::ffi::c_uint
                                                {
                                                    current_block = 3760002206039831082;
                                                    break;
                                                }
                                                encoded_word = ::core::ptr::null::<::core::ffi::c_char>();
                                                if php_zend_type_core::flags_any_set(mode, PHP_ICONV_MIME_DECODE_STRICT) {
                                                    scan_stat = 12 as ::core::ffi::c_uint;
                                                } else {
                                                    scan_stat = 0 as ::core::ffi::c_uint;
                                                }
                                            } else {
                                                err = PHP_ICONV_ERR_MALFORMED;
                                                current_block = 3760002206039831082;
                                                break;
                                            }
                                        } else {
                                            memcpy(
                                                &raw mut tmpbuf as *mut ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_void,
                                                csname as *const ::core::ffi::c_void,
                                                csname_len,
                                            );
                                            tmpbuf[csname_len as usize] = '\0' as i32
                                                as ::core::ffi::c_char;
                                            if cd != -(1 as ::core::ffi::c_int) as iconv_t {
                                                iconv_close(cd);
                                            }
                                            cd = iconv_open(
                                                enc,
                                                &raw mut tmpbuf as *mut ::core::ffi::c_char,
                                            );
                                            if cd == -(1 as ::core::ffi::c_int) as iconv_t {
                                                if php_zend_type_core::flags_any_set(mode, PHP_ICONV_MIME_DECODE_CONTINUE_ON_ERROR) {
                                                    let mut qmarks: ::core::ffi::c_int = 2
                                                        as ::core::ffi::c_int;
                                                    while qmarks > 0 as ::core::ffi::c_int
                                                        && str_left > 1 as size_t
                                                    {
                                                        p1 = p1.offset(1);
                                                        if *p1 as ::core::ffi::c_int == '?' as i32 {
                                                            qmarks -= 1;
                                                        }
                                                        str_left = str_left.wrapping_sub(1);
                                                    }
                                                    if *p1.offset(1 as ::core::ffi::c_int as isize)
                                                        as ::core::ffi::c_int == '=' as i32
                                                    {
                                                        p1 = p1.offset(1);
                                                        if str_left > 1 as size_t {
                                                            str_left = str_left.wrapping_sub(1);
                                                        }
                                                    }
                                                    err = _php_iconv_appendl(
                                                        pretval,
                                                        encoded_word,
                                                        p1
                                                            .offset(1 as ::core::ffi::c_int as isize)
                                                            .offset_from(encoded_word) as ::core::ffi::c_long as size_t,
                                                        cd_pl,
                                                    );
                                                    if err as ::core::ffi::c_uint
                                                        != PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int
                                                            as ::core::ffi::c_uint
                                                    {
                                                        current_block = 3760002206039831082;
                                                        break;
                                                    }
                                                    scan_stat = 12 as ::core::ffi::c_uint;
                                                } else {
                                                    if *__errno_location() == EINVAL {
                                                        err = PHP_ICONV_ERR_WRONG_CHARSET;
                                                    } else {
                                                        err = PHP_ICONV_ERR_CONVERTER;
                                                    }
                                                    current_block = 3760002206039831082;
                                                    break;
                                                }
                                            }
                                        }
                                    }
                                    current_block = 15652330335145281839;
                                } else {
                                    current_block = 15652330335145281839;
                                }
                            }
                        }
                    }
                    3 => {
                        match *p1 as ::core::ffi::c_int {
                            98 | 66 => {
                                enc_scheme = PHP_ICONV_ENC_SCHEME_BASE64;
                                scan_stat = 4 as ::core::ffi::c_uint;
                            }
                            113 | 81 => {
                                enc_scheme = PHP_ICONV_ENC_SCHEME_QPRINT;
                                scan_stat = 4 as ::core::ffi::c_uint;
                            }
                            _ => {
                                if php_zend_type_core::flags_any_set(mode, PHP_ICONV_MIME_DECODE_CONTINUE_ON_ERROR) {
                                    err = _php_iconv_appendl(
                                        pretval,
                                        encoded_word,
                                        p1
                                            .offset(1 as ::core::ffi::c_int as isize)
                                            .offset_from(encoded_word) as ::core::ffi::c_long as size_t,
                                        cd_pl,
                                    );
                                    if err as ::core::ffi::c_uint
                                        != PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int
                                            as ::core::ffi::c_uint
                                    {
                                        current_block = 3760002206039831082;
                                        break;
                                    }
                                    encoded_word = ::core::ptr::null::<::core::ffi::c_char>();
                                    if php_zend_type_core::flags_any_set(mode, PHP_ICONV_MIME_DECODE_STRICT) {
                                        scan_stat = 12 as ::core::ffi::c_uint;
                                    } else {
                                        scan_stat = 0 as ::core::ffi::c_uint;
                                    }
                                } else {
                                    err = PHP_ICONV_ERR_MALFORMED;
                                    current_block = 3760002206039831082;
                                    break;
                                }
                            }
                        }
                        current_block = 15652330335145281839;
                    }
                    4 => {
                        if *p1 as ::core::ffi::c_int != '?' as i32 {
                            if php_zend_type_core::flags_any_set(mode, PHP_ICONV_MIME_DECODE_CONTINUE_ON_ERROR) {
                                err = _php_iconv_appendl(
                                    pretval,
                                    encoded_word,
                                    p1
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        .offset_from(encoded_word) as ::core::ffi::c_long as size_t,
                                    cd_pl,
                                );
                                if err as ::core::ffi::c_uint
                                    != PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int
                                        as ::core::ffi::c_uint
                                {
                                    current_block = 3760002206039831082;
                                    break;
                                }
                                encoded_word = ::core::ptr::null::<::core::ffi::c_char>();
                                if php_zend_type_core::flags_any_set(mode, PHP_ICONV_MIME_DECODE_STRICT) {
                                    scan_stat = 12 as ::core::ffi::c_uint;
                                } else {
                                    scan_stat = 0 as ::core::ffi::c_uint;
                                }
                            } else {
                                err = PHP_ICONV_ERR_MALFORMED;
                                current_block = 3760002206039831082;
                                break;
                            }
                        } else {
                            encoded_text = p1.offset(1 as ::core::ffi::c_int as isize);
                            scan_stat = 5 as ::core::ffi::c_uint;
                        }
                        current_block = 15652330335145281839;
                    }
                    5 => {
                        if *p1 as ::core::ffi::c_int == '?' as i32 {
                            encoded_text_len = p1.offset_from(encoded_text)
                                as ::core::ffi::c_long as size_t;
                            scan_stat = 6 as ::core::ffi::c_uint;
                        }
                        current_block = 15652330335145281839;
                    }
                    7 => {
                        if *p1 as ::core::ffi::c_int == '\n' as i32 {
                            scan_stat = 8 as ::core::ffi::c_uint;
                        } else {
                            _php_iconv_appendc(
                                pretval,
                                '\r' as i32 as ::core::ffi::c_char,
                                cd_pl,
                            );
                            _php_iconv_appendc(pretval, *p1, cd_pl);
                            scan_stat = 0 as ::core::ffi::c_uint;
                        }
                        current_block = 15652330335145281839;
                    }
                    8 => {
                        if *p1 as ::core::ffi::c_int != ' ' as i32
                            && *p1 as ::core::ffi::c_int != '\t' as i32
                        {
                            p1 = p1.offset(-1);
                            str_left = 1 as size_t;
                        } else {
                            if php_zend_type_core::ptr_is_absent(encoded_word.is_null()) {
                                _php_iconv_appendc(
                                    pretval,
                                    ' ' as i32 as ::core::ffi::c_char,
                                    cd_pl,
                                );
                            }
                            spaces = ::core::ptr::null::<::core::ffi::c_char>();
                            scan_stat = 11 as ::core::ffi::c_uint;
                        }
                        current_block = 15652330335145281839;
                    }
                    6 => {
                        if *p1 as ::core::ffi::c_int != '=' as i32 {
                            if php_zend_type_core::flags_any_set(mode, PHP_ICONV_MIME_DECODE_CONTINUE_ON_ERROR) {
                                err = _php_iconv_appendl(
                                    pretval,
                                    encoded_word,
                                    p1
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        .offset_from(encoded_word) as ::core::ffi::c_long as size_t,
                                    cd_pl,
                                );
                                if err as ::core::ffi::c_uint
                                    != PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int
                                        as ::core::ffi::c_uint
                                {
                                    current_block = 3760002206039831082;
                                    break;
                                }
                                encoded_word = ::core::ptr::null::<::core::ffi::c_char>();
                                if php_zend_type_core::flags_any_set(mode, PHP_ICONV_MIME_DECODE_STRICT) {
                                    scan_stat = 12 as ::core::ffi::c_uint;
                                } else {
                                    scan_stat = 0 as ::core::ffi::c_uint;
                                }
                            } else {
                                err = PHP_ICONV_ERR_MALFORMED;
                                current_block = 3760002206039831082;
                                break;
                            }
                            current_block = 15652330335145281839;
                        } else {
                            scan_stat = 9 as ::core::ffi::c_uint;
                            if php_zend_type_core::value_is_one(str_left) {
                                eos = 1 as ::core::ffi::c_int;
                                current_block = 3765905844736281521;
                            } else {
                                current_block = 15652330335145281839;
                            }
                        }
                    }
                    9 => {
                        current_block = 3765905844736281521;
                    }
                    10 => {
                        if *p1 as ::core::ffi::c_int == '?' as i32 {
                            scan_stat = 3 as ::core::ffi::c_uint;
                        }
                        current_block = 15652330335145281839;
                    }
                    11 => {
                        match *p1 as ::core::ffi::c_int {
                            13 => {
                                scan_stat = 7 as ::core::ffi::c_uint;
                            }
                            10 => {
                                scan_stat = 8 as ::core::ffi::c_uint;
                            }
                            61 => {
                                if php_zend_type_core::ptr_is_present(spaces.is_null()) && php_zend_type_core::ptr_is_absent(encoded_word.is_null()) {
                                    _php_iconv_appendl(
                                        pretval,
                                        spaces,
                                        p1.offset_from(spaces) as ::core::ffi::c_long as size_t,
                                        cd_pl,
                                    );
                                    spaces = ::core::ptr::null::<::core::ffi::c_char>();
                                }
                                encoded_word = p1;
                                scan_stat = 1 as ::core::ffi::c_uint;
                            }
                            32 | 9 => {}
                            _ => {
                                if php_zend_type_core::ptr_is_present(spaces.is_null()) {
                                    _php_iconv_appendl(
                                        pretval,
                                        spaces,
                                        p1.offset_from(spaces) as ::core::ffi::c_long as size_t,
                                        cd_pl,
                                    );
                                    spaces = ::core::ptr::null::<::core::ffi::c_char>();
                                }
                                _php_iconv_appendc(pretval, *p1, cd_pl);
                                encoded_word = ::core::ptr::null::<::core::ffi::c_char>();
                                if php_zend_type_core::flags_any_set(mode, PHP_ICONV_MIME_DECODE_STRICT) {
                                    scan_stat = 12 as ::core::ffi::c_uint;
                                } else {
                                    scan_stat = 0 as ::core::ffi::c_uint;
                                }
                            }
                        }
                        current_block = 15652330335145281839;
                    }
                    12 => {
                        let mut current_block_197: u64;
                        match *p1 as ::core::ffi::c_int {
                            13 => {
                                scan_stat = 7 as ::core::ffi::c_uint;
                                current_block_197 = 3900570890416583712;
                            }
                            10 => {
                                scan_stat = 8 as ::core::ffi::c_uint;
                                current_block_197 = 3900570890416583712;
                            }
                            32 | 9 => {
                                spaces = p1;
                                scan_stat = 11 as ::core::ffi::c_uint;
                                current_block_197 = 3900570890416583712;
                            }
                            61 => {
                                if php_zend_type_core::flags_are_clear(mode, PHP_ICONV_MIME_DECODE_STRICT) {
                                    encoded_word = p1;
                                    scan_stat = 1 as ::core::ffi::c_uint;
                                    current_block_197 = 3900570890416583712;
                                } else {
                                    current_block_197 = 6315280472686564029;
                                }
                            }
                            _ => {
                                current_block_197 = 6315280472686564029;
                            }
                        }
                        match current_block_197 {
                            6315280472686564029 => {
                                _php_iconv_appendc(pretval, *p1, cd_pl);
                            }
                            _ => {}
                        }
                        current_block = 15652330335145281839;
                    }
                    _ => {
                        current_block = 15652330335145281839;
                    }
                }
                match current_block {
                    3765905844736281521 => {
                        match *p1 as ::core::ffi::c_int {
                            13 | 10 | 32 | 9 => {
                                current_block = 8466485602140941539;
                            }
                            _ => {
                                if php_zend_type_core::value_is_zero(eos) {
                                    if php_zend_type_core::flags_any_set(mode, PHP_ICONV_MIME_DECODE_STRICT) {
                                        err = _php_iconv_appendl(
                                            pretval,
                                            encoded_word,
                                            p1
                                                .offset(1 as ::core::ffi::c_int as isize)
                                                .offset_from(encoded_word) as ::core::ffi::c_long as size_t,
                                            cd_pl,
                                        );
                                        if err as ::core::ffi::c_uint
                                            != PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int
                                                as ::core::ffi::c_uint
                                        {
                                            current_block = 3760002206039831082;
                                            break;
                                        }
                                        scan_stat = 12 as ::core::ffi::c_uint;
                                        current_block = 15652330335145281839;
                                    } else {
                                        current_block = 8466485602140941539;
                                    }
                                } else {
                                    current_block = 8466485602140941539;
                                }
                            }
                        }
                        match current_block {
                            15652330335145281839 => {}
                            _ => {
                                let mut decoded_text: *mut zend_string = ::core::ptr::null_mut::<
                                    zend_string,
                                >();
                                match enc_scheme as ::core::ffi::c_uint {
                                    0 => {
                                        decoded_text = php_base64_decode(
                                            encoded_text as *mut ::core::ffi::c_uchar,
                                            encoded_text_len,
                                        );
                                    }
                                    1 => {
                                        decoded_text = php_quot_print_decode(
                                            encoded_text as *mut ::core::ffi::c_uchar,
                                            encoded_text_len,
                                            1 as ::core::ffi::c_int,
                                        );
                                    }
                                    _ => {
                                        decoded_text = ::core::ptr::null_mut::<zend_string>();
                                    }
                                }
                                if php_zend_type_core::ptr_is_absent(decoded_text.is_null()) {
                                    if php_zend_type_core::flags_any_set(mode, PHP_ICONV_MIME_DECODE_CONTINUE_ON_ERROR) {
                                        err = _php_iconv_appendl(
                                            pretval,
                                            encoded_word,
                                            p1
                                                .offset(1 as ::core::ffi::c_int as isize)
                                                .offset_from(encoded_word) as ::core::ffi::c_long as size_t,
                                            cd_pl,
                                        );
                                        if err as ::core::ffi::c_uint
                                            != PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int
                                                as ::core::ffi::c_uint
                                        {
                                            current_block = 3760002206039831082;
                                            break;
                                        }
                                        encoded_word = ::core::ptr::null::<::core::ffi::c_char>();
                                        if php_zend_type_core::flags_any_set(mode, PHP_ICONV_MIME_DECODE_STRICT) {
                                            scan_stat = 12 as ::core::ffi::c_uint;
                                        } else {
                                            scan_stat = 0 as ::core::ffi::c_uint;
                                        }
                                    } else {
                                        err = PHP_ICONV_ERR_UNKNOWN;
                                        current_block = 3760002206039831082;
                                        break;
                                    }
                                } else {
                                    err = _php_iconv_appendl(
                                        pretval,
                                        &raw mut (*decoded_text).val as *mut ::core::ffi::c_char,
                                        (*decoded_text).len,
                                        cd,
                                    );
                                    if err as ::core::ffi::c_uint
                                        == PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int
                                            as ::core::ffi::c_uint
                                    {
                                        err = _php_iconv_appendl(
                                            pretval,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                            0 as size_t,
                                            cd,
                                        );
                                    }
                                    zend_string_release_ex(
                                        decoded_text as *mut zend_string,
                                        0 as ::core::ffi::c_int != 0,
                                    );
                                    if err as ::core::ffi::c_uint
                                        != PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int
                                            as ::core::ffi::c_uint
                                    {
                                        if !(php_zend_type_core::flags_any_set(mode, PHP_ICONV_MIME_DECODE_CONTINUE_ON_ERROR)) {
                                            current_block = 3760002206039831082;
                                            break;
                                        }
                                        err = _php_iconv_appendl(
                                            pretval,
                                            encoded_word,
                                            p1.offset_from(encoded_word) as ::core::ffi::c_long
                                                as size_t,
                                            cd_pl,
                                        );
                                        encoded_word = ::core::ptr::null::<::core::ffi::c_char>();
                                        if err as ::core::ffi::c_uint
                                            != PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int
                                                as ::core::ffi::c_uint
                                        {
                                            current_block = 15652330335145281839;
                                        } else {
                                            current_block = 8412687842335742373;
                                        }
                                    } else {
                                        current_block = 8412687842335742373;
                                    }
                                    match current_block {
                                        15652330335145281839 => {}
                                        _ => {
                                            if php_zend_type_core::value_is_nonzero(eos) {
                                                scan_stat = 0 as ::core::ffi::c_uint;
                                            } else {
                                                match *p1 as ::core::ffi::c_int {
                                                    13 => {
                                                        scan_stat = 7 as ::core::ffi::c_uint;
                                                    }
                                                    10 => {
                                                        scan_stat = 8 as ::core::ffi::c_uint;
                                                    }
                                                    61 => {
                                                        scan_stat = 1 as ::core::ffi::c_uint;
                                                    }
                                                    32 | 9 => {
                                                        spaces = p1;
                                                        scan_stat = 11 as ::core::ffi::c_uint;
                                                    }
                                                    _ => {
                                                        _php_iconv_appendc(pretval, *p1, cd_pl);
                                                        scan_stat = 12 as ::core::ffi::c_uint;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    _ => {}
                }
                str_left = str_left.wrapping_sub(1);
                p1 = p1.offset(1);
            }
            match current_block {
                3760002206039831082 => {}
                _ => {
                    match scan_stat {
                        0 | 8 | 11 | 12 => {
                            current_block = 13419727033115386574;
                        }
                        _ => {
                            if php_zend_type_core::flags_any_set(mode, PHP_ICONV_MIME_DECODE_CONTINUE_ON_ERROR) {
                                if scan_stat == 1 as ::core::ffi::c_uint {
                                    _php_iconv_appendc(
                                        pretval,
                                        '=' as i32 as ::core::ffi::c_char,
                                        cd_pl,
                                    );
                                }
                                err = PHP_ICONV_ERR_SUCCESS;
                                current_block = 13419727033115386574;
                            } else {
                                err = PHP_ICONV_ERR_MALFORMED;
                                current_block = 3760002206039831082;
                            }
                        }
                    }
                    match current_block {
                        3760002206039831082 => {}
                        _ => {
                            if php_zend_type_core::ptr_is_present(next_pos.is_null()) {
                                *next_pos = p1;
                            }
                            smart_str_0(pretval);
                        }
                    }
                }
            }
        } else {
            executor_globals.bailout = __orig_bailout;
            bailout = true_0 != 0;
        }
        executor_globals.bailout = __orig_bailout;
    }
    if cd != -(1 as ::core::ffi::c_int) as iconv_t {
        iconv_close(cd);
    }
    if cd_pl != -(1 as ::core::ffi::c_int) as iconv_t {
        iconv_close(cd_pl);
    }
    if bailout {
        _zend_bailout(
            b"/home/hatch/workspace/php-src/ext/iconv/iconv.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1800 as uint32_t,
        );
    }
    return err;
}
unsafe extern "C" fn _php_iconv_show_error(
    mut err: php_iconv_err_t,
    mut out_charset: *const ::core::ffi::c_char,
    mut in_charset: *const ::core::ffi::c_char,
) {
    match err as ::core::ffi::c_uint {
        0 => {}
        1 => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Cannot open converter\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        2 => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Wrong encoding, conversion from \"%s\" to \"%s\" is not allowed\0"
                    as *const u8 as *const ::core::ffi::c_char,
                in_charset,
                out_charset,
            );
        }
        5 => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_NOTICE,
                b"Detected an incomplete multibyte character in input string\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
        4 => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_NOTICE,
                b"Detected an illegal character in input string\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        3 => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Buffer length exceeded\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        7 => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Malformed string\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        9 => {
            zend_argument_value_error(
                3 as uint32_t,
                b"must be contained in argument #1 ($haystack)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        _ => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_NOTICE,
                b"Unknown error (%d)\0" as *const u8 as *const ::core::ffi::c_char,
                *__errno_location(),
            );
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_iconv_strlen(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut charset: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut charset_len: size_t = 0;
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut err: php_iconv_err_t = PHP_ICONV_ERR_SUCCESS;
    let mut retval: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S|s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut str,
        &raw mut charset,
        &raw mut charset_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(charset.is_null()) {
        charset = get_internal_encoding();
    } else if charset_len >= ICONV_CSNMAXLEN as size_t {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Encoding parameter exceeds the maximum allowed length of %d characters\0"
                as *const u8 as *const ::core::ffi::c_char,
            ICONV_CSNMAXLEN,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    err = _php_iconv_strlen(
        &raw mut retval,
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len,
        charset,
    );
    _php_iconv_show_error(
        err,
        &raw const _generic_superset_name as *const ::core::ffi::c_char,
        charset,
    );
    if err as ::core::ffi::c_uint
        == PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = retval as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_iconv_substr(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut charset: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut charset_len: size_t = 0;
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut offset: zend_long = 0;
    let mut length: zend_long = 0 as zend_long;
    let mut len_is_null: bool = 1 as ::core::ffi::c_int != 0;
    let mut err: php_iconv_err_t = PHP_ICONV_ERR_SUCCESS;
    let mut retval: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Sl|l!s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut str,
        &raw mut offset,
        &raw mut length,
        &raw mut len_is_null,
        &raw mut charset,
        &raw mut charset_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(charset.is_null()) {
        charset = get_internal_encoding();
    } else if charset_len >= ICONV_CSNMAXLEN as size_t {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Encoding parameter exceeds the maximum allowed length of %d characters\0"
                as *const u8 as *const ::core::ffi::c_char,
            ICONV_CSNMAXLEN,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if len_is_null {
        length = (*str).len as zend_long;
    }
    err = _php_iconv_substr(
        &raw mut retval,
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len,
        offset,
        length,
        charset,
    );
    _php_iconv_show_error(
        err,
        &raw const _generic_superset_name as *const ::core::ffi::c_char,
        charset,
    );
    if err as ::core::ffi::c_uint
        == PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::ptr_is_present(retval.s.is_null())
    {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = smart_str_extract(&raw mut retval);
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
        return;
    }
    smart_str_free(&raw mut retval);
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_iconv_strpos(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut charset: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut charset_len: size_t = 0;
    let mut haystk_len: size_t = 0;
    let mut haystk: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ndl: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut offset: zend_long = 0 as zend_long;
    let mut err: php_iconv_err_t = PHP_ICONV_ERR_SUCCESS;
    let mut retval: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"SS|ls!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut haystk,
        &raw mut ndl,
        &raw mut offset,
        &raw mut charset,
        &raw mut charset_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(charset.is_null()) {
        charset = get_internal_encoding();
    } else if charset_len >= ICONV_CSNMAXLEN as size_t {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Encoding parameter exceeds the maximum allowed length of %d characters\0"
                as *const u8 as *const ::core::ffi::c_char,
            ICONV_CSNMAXLEN,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::value_is_negative(offset) {
        err = _php_iconv_strlen(
            &raw mut haystk_len,
            &raw mut (*haystk).val as *mut ::core::ffi::c_char,
            (*haystk).len,
            charset,
        );
        if err as ::core::ffi::c_uint
            != PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            _php_iconv_show_error(
                err,
                &raw const _generic_superset_name as *const ::core::ffi::c_char,
                charset,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        offset = (offset as size_t).wrapping_add(haystk_len) as zend_long as zend_long;
        if php_zend_type_core::value_is_negative(offset) {
            zend_argument_value_error(
                3 as uint32_t,
                b"must be contained in argument #1 ($haystack)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    if (*ndl).len < 1 as size_t {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    err = _php_iconv_strpos(
        &raw mut retval,
        &raw mut (*haystk).val as *mut ::core::ffi::c_char,
        (*haystk).len,
        &raw mut (*ndl).val as *mut ::core::ffi::c_char,
        (*ndl).len,
        offset as size_t,
        charset,
        false_0 != 0,
    );
    _php_iconv_show_error(
        err,
        &raw const _generic_superset_name as *const ::core::ffi::c_char,
        charset,
    );
    if err as ::core::ffi::c_uint
        == PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
        && retval != -(1 as ::core::ffi::c_int) as size_t
    {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = retval as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_iconv_strrpos(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut charset: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut charset_len: size_t = 0;
    let mut haystk: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ndl: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut err: php_iconv_err_t = PHP_ICONV_ERR_SUCCESS;
    let mut retval: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"SS|s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut haystk,
        &raw mut ndl,
        &raw mut charset,
        &raw mut charset_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if (*ndl).len < 1 as size_t {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_absent(charset.is_null()) {
        charset = get_internal_encoding();
    } else if charset_len >= ICONV_CSNMAXLEN as size_t {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Encoding parameter exceeds the maximum allowed length of %d characters\0"
                as *const u8 as *const ::core::ffi::c_char,
            ICONV_CSNMAXLEN,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    err = _php_iconv_strpos(
        &raw mut retval,
        &raw mut (*haystk).val as *mut ::core::ffi::c_char,
        (*haystk).len,
        &raw mut (*ndl).val as *mut ::core::ffi::c_char,
        (*ndl).len,
        0 as size_t,
        charset,
        true_0 != 0,
    );
    _php_iconv_show_error(
        err,
        &raw const _generic_superset_name as *const ::core::ffi::c_char,
        charset,
    );
    if err as ::core::ffi::c_uint
        == PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
        && retval != -(1 as ::core::ffi::c_int) as size_t
    {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = retval as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_iconv_mime_encode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut field_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut field_value: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut tmp_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut pref: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut retval: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut err: php_iconv_err_t = PHP_ICONV_ERR_SUCCESS;
    let mut in_charset: *const ::core::ffi::c_char = get_internal_encoding();
    let mut out_charset: *const ::core::ffi::c_char = in_charset;
    let mut line_len: zend_long = 76 as zend_long;
    let mut lfchars: *const ::core::ffi::c_char = b"\r\n\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut scheme_id: php_iconv_enc_scheme_t = PHP_ICONV_ENC_SCHEME_BASE64;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"SS|a\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut field_name,
        &raw mut field_value,
        &raw mut pref,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(pref.is_null()) {
        let mut pzval: *mut zval = ::core::ptr::null_mut::<zval>();
        pzval = zend_hash_find_deref(
            (*pref).value.arr,
            *zend_known_strings.offset(ZEND_STR_SCHEME as ::core::ffi::c_int as isize),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(pzval.is_null()) {
            if zval_get_type(pzval) as ::core::ffi::c_int == IS_STRING
                && (*(*pzval).value.str_0).len > 0 as size_t
            {
                match *(&raw mut (*(*pzval).value.str_0).val as *mut ::core::ffi::c_char)
                    .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                {
                    66 | 98 => {
                        scheme_id = PHP_ICONV_ENC_SCHEME_BASE64;
                    }
                    81 | 113 => {
                        scheme_id = PHP_ICONV_ENC_SCHEME_QPRINT;
                    }
                    _ => {}
                }
            }
        }
        pzval = zend_hash_str_find_deref(
            (*pref).value.arr,
            b"input-charset\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(pzval.is_null()) && zval_get_type(pzval) as ::core::ffi::c_int == IS_STRING {
            if (*(*pzval).value.str_0).len >= ICONV_CSNMAXLEN as size_t {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Encoding parameter exceeds the maximum allowed length of %d characters\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    ICONV_CSNMAXLEN,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            if (*(*pzval).value.str_0).len > 0 as size_t {
                in_charset = &raw mut (*(*pzval).value.str_0).val
                    as *mut ::core::ffi::c_char;
            }
        }
        pzval = zend_hash_str_find_deref(
            (*pref).value.arr,
            b"output-charset\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(pzval.is_null()) && zval_get_type(pzval) as ::core::ffi::c_int == IS_STRING {
            if (*(*pzval).value.str_0).len >= ICONV_CSNMAXLEN as size_t {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Encoding parameter exceeds the maximum allowed length of %d characters\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    ICONV_CSNMAXLEN,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            if (*(*pzval).value.str_0).len > 0 as size_t {
                out_charset = &raw mut (*(*pzval).value.str_0).val
                    as *mut ::core::ffi::c_char;
            }
        }
        pzval = zend_hash_str_find_deref(
            (*pref).value.arr,
            b"line-length\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(pzval.is_null()) {
            line_len = zval_get_long(pzval);
            if php_zend_type_core::value_is_negative(line_len) {
                line_len = 0 as zend_long;
            }
        }
        pzval = zend_hash_str_find_deref(
            (*pref).value.arr,
            b"line-break-chars\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(pzval.is_null()) {
            if zval_get_type(pzval) as ::core::ffi::c_int != IS_STRING {
                tmp_str = zval_try_get_string_func(pzval as *mut zval);
                if php_zend_type_core::ptr_is_absent(tmp_str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    return;
                }
                lfchars = &raw mut (*tmp_str).val as *mut ::core::ffi::c_char;
            } else {
                lfchars = &raw mut (*(*pzval).value.str_0).val
                    as *mut ::core::ffi::c_char;
            }
        }
    }
    err = _php_iconv_mime_encode(
        &raw mut retval,
        &raw mut (*field_name).val as *mut ::core::ffi::c_char,
        (*field_name).len,
        &raw mut (*field_value).val as *mut ::core::ffi::c_char,
        (*field_value).len,
        line_len as size_t,
        lfchars,
        scheme_id,
        out_charset,
        in_charset,
    );
    _php_iconv_show_error(err, out_charset, in_charset);
    if err as ::core::ffi::c_uint
        == PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = smart_str_extract(&raw mut retval);
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    } else {
        smart_str_free(&raw mut retval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    }
    if php_zend_type_core::ptr_is_present(tmp_str.is_null()) {
        zend_string_release_ex(
            tmp_str as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_iconv_mime_decode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut encoded_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut charset: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut charset_len: size_t = 0;
    let mut mode: zend_long = 0 as zend_long;
    let mut retval: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut err: php_iconv_err_t = PHP_ICONV_ERR_SUCCESS;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S|ls!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut encoded_str,
        &raw mut mode,
        &raw mut charset,
        &raw mut charset_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(charset.is_null()) {
        charset = get_internal_encoding();
    } else if charset_len >= ICONV_CSNMAXLEN as size_t {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Encoding parameter exceeds the maximum allowed length of %d characters\0"
                as *const u8 as *const ::core::ffi::c_char,
            ICONV_CSNMAXLEN,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    err = _php_iconv_mime_decode(
        &raw mut retval,
        &raw mut (*encoded_str).val as *mut ::core::ffi::c_char,
        (*encoded_str).len,
        charset,
        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
        mode as ::core::ffi::c_int,
    );
    _php_iconv_show_error(
        err,
        charset,
        b"???\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if err as ::core::ffi::c_uint
        == PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = smart_str_extract(&raw mut retval);
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    } else {
        smart_str_free(&raw mut retval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_iconv_mime_decode_headers(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut encoded_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut charset: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut charset_len: size_t = 0;
    let mut mode: zend_long = 0 as zend_long;
    let mut enc_str_tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut enc_str_len_tmp: size_t = 0;
    let mut err: php_iconv_err_t = PHP_ICONV_ERR_SUCCESS;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S|ls!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut encoded_str,
        &raw mut mode,
        &raw mut charset,
        &raw mut charset_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(charset.is_null()) {
        charset = get_internal_encoding();
    } else if charset_len >= ICONV_CSNMAXLEN as size_t {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Encoding parameter exceeds the maximum allowed length of %d characters\0"
                as *const u8 as *const ::core::ffi::c_char,
            ICONV_CSNMAXLEN,
        );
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
    enc_str_tmp = &raw mut (*encoded_str).val as *mut ::core::ffi::c_char;
    enc_str_len_tmp = (*encoded_str).len;
    while php_zend_type_core::value_is_positive(enc_str_len_tmp)
        && (executor_globals.delayed_oom.state as ::core::ffi::c_uint
            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long == 0
    {
        let mut decoded_header: smart_str = smart_str {
            s: ::core::ptr::null_mut::<zend_string>(),
            a: 0,
        };
        let mut header_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut header_name_len: size_t = 0 as size_t;
        let mut header_value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut header_value_len: size_t = 0 as size_t;
        let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut limit: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut next_pos: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        err = _php_iconv_mime_decode(
            &raw mut decoded_header,
            enc_str_tmp,
            enc_str_len_tmp,
            charset,
            &raw mut next_pos,
            mode as ::core::ffi::c_int,
        );
        if PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
            != err as ::core::ffi::c_uint
        {
            smart_str_free(&raw mut decoded_header);
            break;
        } else {
            if php_zend_type_core::ptr_is_absent(decoded_header.s.is_null()) {
                break;
            }
            limit = (&raw mut (*decoded_header.s).val as *mut ::core::ffi::c_char)
                .offset((*decoded_header.s).len as isize);
            p = &raw mut (*decoded_header.s).val as *mut ::core::ffi::c_char;
            while p < limit {
                if *p as ::core::ffi::c_int == ':' as i32 {
                    *p = '\0' as i32 as ::core::ffi::c_char;
                    header_name = &raw mut (*decoded_header.s).val
                        as *mut ::core::ffi::c_char;
                    header_name_len = p
                        .offset_from(
                            &raw mut (*decoded_header.s).val as *mut ::core::ffi::c_char,
                        ) as ::core::ffi::c_long as size_t;
                    loop {
                        p = p.offset(1);
                        if !(p < limit) {
                            break;
                        }
                        if *p as ::core::ffi::c_int != ' ' as i32
                            && *p as ::core::ffi::c_int != '\t' as i32
                        {
                            break;
                        }
                    }
                    header_value = p;
                    header_value_len = limit.offset_from(p) as ::core::ffi::c_long
                        as size_t;
                    break;
                } else {
                    p = p.offset(1);
                }
            }
            if php_zend_type_core::ptr_is_present(header_name.is_null()) {
                let mut elem: *mut zval = ::core::ptr::null_mut::<zval>();
                elem = zend_hash_str_find(
                    (*return_value).value.arr,
                    header_name,
                    header_name_len,
                ) as *mut zval;
                if php_zend_type_core::ptr_is_present(elem.is_null()) {
                    if zval_get_type(elem) as ::core::ffi::c_int != IS_ARRAY {
                        let mut new_elem: zval = _zval_struct {
                            value: _zend_value { lval: 0 },
                            u1: C2RustUnnamed_0 { type_info: 0 },
                            u2: C2RustUnnamed { next: 0 },
                        };
                        let mut __arr_0: *mut zend_array = if 0 != 0 {
                            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                                _zend_new_array_0() as *mut zend_array
                            } else {
                                _zend_new_array(0 as uint32_t) as *mut zend_array
                            }
                        } else {
                            _zend_new_array(0 as uint32_t) as *mut zend_array
                        };
                        let mut __z_0: *mut zval = &raw mut new_elem;
                        (*__z_0).value.arr = __arr_0 as *mut zend_array;
                        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                        zval_addref_p(elem as *mut zval);
                        add_next_index_zval(&raw mut new_elem, elem);
                        elem = zend_hash_str_update(
                            (*return_value).value.arr as *mut HashTable,
                            header_name,
                            header_name_len,
                            &raw mut new_elem,
                        ) as *mut zval;
                    }
                    add_next_index_stringl(elem, header_value, header_value_len);
                } else {
                    add_assoc_stringl_ex(
                        return_value,
                        header_name,
                        header_name_len,
                        header_value,
                        header_value_len,
                    );
                }
            }
            enc_str_len_tmp = enc_str_len_tmp
                .wrapping_sub(
                    next_pos.offset_from(enc_str_tmp) as ::core::ffi::c_long as size_t,
                );
            enc_str_tmp = next_pos as *mut ::core::ffi::c_char;
            smart_str_free(&raw mut decoded_header);
        }
    }
    if err as ::core::ffi::c_uint
        != PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        _php_iconv_show_error(
            err,
            charset,
            b"???\0" as *const u8 as *const ::core::ffi::c_char,
        );
        zend_array_destroy((*return_value).value.arr as *mut HashTable);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_iconv(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut in_charset: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut out_charset: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut in_buffer: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut in_charset_len: size_t = 0 as size_t;
    let mut out_charset_len: size_t = 0 as size_t;
    let mut err: php_iconv_err_t = PHP_ICONV_ERR_SUCCESS;
    let mut out_buffer: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ssS\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut in_charset,
        &raw mut in_charset_len,
        &raw mut out_charset,
        &raw mut out_charset_len,
        &raw mut in_buffer,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if in_charset_len >= ICONV_CSNMAXLEN as size_t
        || out_charset_len >= ICONV_CSNMAXLEN as size_t
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Encoding parameter exceeds the maximum allowed length of %d characters\0"
                as *const u8 as *const ::core::ffi::c_char,
            ICONV_CSNMAXLEN,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    err = php_iconv_string(
        &raw mut (*in_buffer).val as *mut ::core::ffi::c_char,
        (*in_buffer).len,
        &raw mut out_buffer,
        out_charset,
        in_charset,
    );
    _php_iconv_show_error(err, out_charset, in_charset);
    if err as ::core::ffi::c_uint
        == PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::ptr_is_present(out_buffer.is_null())
    {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = out_buffer;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        if php_zend_type_core::ptr_is_present(out_buffer.is_null()) {
            zend_string_efree(out_buffer as *mut zend_string);
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_iconv_set_encoding(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut type_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut charset: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut retval: zend_result = SUCCESS;
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"SS\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut type_0,
        &raw mut charset,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if (*charset).len >= ICONV_CSNMAXLEN as size_t {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Encoding parameter exceeds the maximum allowed length of %d characters\0"
                as *const u8 as *const ::core::ffi::c_char,
            ICONV_CSNMAXLEN,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if (*type_0).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*type_0).val as *mut ::core::ffi::c_char,
            (*type_0).len,
            b"input_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        name = zend_string_init(
            b"iconv.input_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"iconv.input_encoding\0" as *const u8 as *const ::core::ffi::c_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    } else if (*type_0).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*type_0).val as *mut ::core::ffi::c_char,
            (*type_0).len,
            b"output_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        name = zend_string_init(
            b"iconv.output_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(
                b"iconv.output_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            ),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    } else if (*type_0).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*type_0).val as *mut ::core::ffi::c_char,
            (*type_0).len,
            b"internal_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        name = zend_string_init(
            b"iconv.internal_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(
                b"iconv.internal_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            ),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    retval = zend_alter_ini_entry(name, charset, PHP_INI_USER, PHP_INI_STAGE_RUNTIME);
    zend_string_release_ex(name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    (*return_value).u1.type_info = (if retval as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_iconv_get_encoding(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut type_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|S\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut type_0,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(type_0.is_null())
        || (*type_0).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*type_0).val as *mut ::core::ffi::c_char,
                (*type_0).len,
                b"all\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
    {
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
        add_assoc_string(
            return_value,
            b"input_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            get_input_encoding(),
        );
        add_assoc_string(
            return_value,
            b"output_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            get_output_encoding(),
        );
        add_assoc_string(
            return_value,
            b"internal_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            get_internal_encoding(),
        );
    } else if (*type_0).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*type_0).val as *mut ::core::ffi::c_char,
            (*type_0).len,
            b"input_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        let mut _s: *const ::core::ffi::c_char = get_input_encoding();
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    } else if (*type_0).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*type_0).val as *mut ::core::ffi::c_char,
            (*type_0).len,
            b"output_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        let mut _s_0: *const ::core::ffi::c_char = get_output_encoding();
        let mut __z_1: *mut zval = return_value;
        let mut __s_0: *mut zend_string = zend_string_init(
            _s_0,
            strlen(_s_0),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_1).value.str_0 = __s_0 as *mut zend_string;
        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
    } else if (*type_0).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*type_0).val as *mut ::core::ffi::c_char,
            (*type_0).len,
            b"internal_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        let mut _s_1: *const ::core::ffi::c_char = get_internal_encoding();
        let mut __z_2: *mut zval = return_value;
        let mut __s_1: *mut zend_string = zend_string_init(
            _s_1,
            strlen(_s_1),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_2).value.str_0 = __s_1 as *mut zend_string;
        (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
unsafe extern "C" fn php_iconv_stream_filter_dtor(
    mut self_0: *mut php_iconv_stream_filter,
) {
    iconv_close((*self_0).cd);
    if php_zend_type_core::value_is_nonzero((*self_0).persistent) {
        free((*self_0).to_charset as *mut ::core::ffi::c_void);
    } else {
        _efree((*self_0).to_charset as *mut ::core::ffi::c_void);
    };
    if php_zend_type_core::value_is_nonzero((*self_0).persistent) {
        free((*self_0).from_charset as *mut ::core::ffi::c_void);
    } else {
        _efree((*self_0).from_charset as *mut ::core::ffi::c_void);
    };
}
unsafe extern "C" fn php_iconv_stream_filter_ctor(
    mut self_0: *mut php_iconv_stream_filter,
    mut to_charset: *const ::core::ffi::c_char,
    mut to_charset_len: size_t,
    mut from_charset: *const ::core::ffi::c_char,
    mut from_charset_len: size_t,
    mut persistent: ::core::ffi::c_int,
) -> php_iconv_err_t {
    (*self_0).to_charset = (if php_zend_type_core::value_is_nonzero(persistent) {
        __zend_malloc(to_charset_len.wrapping_add(1 as size_t))
    } else if 0 != 0 {
        if to_charset_len.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if to_charset_len.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if to_charset_len.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(to_charset_len.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(to_charset_len.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(to_charset_len.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    (*self_0).to_charset_len = to_charset_len;
    (*self_0).from_charset = (if php_zend_type_core::value_is_nonzero(persistent) {
        __zend_malloc(from_charset_len.wrapping_add(1 as size_t))
    } else if 0 != 0 {
        if from_charset_len.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if from_charset_len.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if from_charset_len.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(from_charset_len.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(from_charset_len.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(from_charset_len.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    (*self_0).from_charset_len = from_charset_len;
    memcpy(
        (*self_0).to_charset as *mut ::core::ffi::c_void,
        to_charset as *const ::core::ffi::c_void,
        to_charset_len,
    );
    *(*self_0).to_charset.offset(to_charset_len as isize) = '\0' as i32
        as ::core::ffi::c_char;
    memcpy(
        (*self_0).from_charset as *mut ::core::ffi::c_void,
        from_charset as *const ::core::ffi::c_void,
        from_charset_len,
    );
    *(*self_0).from_charset.offset(from_charset_len as isize) = '\0' as i32
        as ::core::ffi::c_char;
    (*self_0).cd = iconv_open((*self_0).to_charset, (*self_0).from_charset);
    if -(1 as ::core::ffi::c_int) as iconv_t == (*self_0).cd {
        if php_zend_type_core::value_is_nonzero(persistent) {
            free((*self_0).from_charset as *mut ::core::ffi::c_void);
        } else {
            _efree((*self_0).from_charset as *mut ::core::ffi::c_void);
        };
        if php_zend_type_core::value_is_nonzero(persistent) {
            free((*self_0).to_charset as *mut ::core::ffi::c_void);
        } else {
            _efree((*self_0).to_charset as *mut ::core::ffi::c_void);
        };
        return PHP_ICONV_ERR_UNKNOWN;
    }
    (*self_0).persistent = persistent;
    (*self_0).stub_len = 0 as size_t;
    return PHP_ICONV_ERR_SUCCESS;
}
unsafe extern "C" fn php_iconv_stream_filter_append_bucket(
    mut self_0: *mut php_iconv_stream_filter,
    mut stream: *mut php_stream,
    mut filter: *mut php_stream_filter,
    mut buckets_out: *mut php_stream_bucket_brigade,
    mut ps: *const ::core::ffi::c_char,
    mut buf_len: size_t,
    mut consumed: *mut size_t,
    mut persistent: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut new_bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<
        php_stream_bucket,
    >();
    let mut out_buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut out_buf_size: size_t = 0;
    let mut pd: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pt: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ocnt: size_t = 0;
    let mut prev_ocnt: size_t = 0;
    let mut icnt: size_t = 0;
    let mut tcnt: size_t = 0;
    let mut initial_out_buf_size: size_t = 0;
    if php_zend_type_core::ptr_is_absent(ps.is_null()) {
        initial_out_buf_size = 64 as size_t;
        icnt = 1 as size_t;
    } else {
        initial_out_buf_size = buf_len;
        icnt = buf_len;
    }
    prev_ocnt = initial_out_buf_size;
    ocnt = prev_ocnt;
    out_buf_size = ocnt;
    out_buf = (if php_zend_type_core::value_is_nonzero(persistent) {
        __zend_malloc(out_buf_size)
    } else if 0 != 0 {
        if out_buf_size <= 8 as size_t {
            _emalloc_8()
        } else if out_buf_size <= 16 as size_t {
            _emalloc_16()
        } else if out_buf_size <= 24 as size_t {
            _emalloc_24()
        } else if out_buf_size <= 32 as size_t {
            _emalloc_32()
        } else if out_buf_size <= 40 as size_t {
            _emalloc_40()
        } else if out_buf_size <= 48 as size_t {
            _emalloc_48()
        } else if out_buf_size <= 56 as size_t {
            _emalloc_56()
        } else if out_buf_size <= 64 as size_t {
            _emalloc_64()
        } else if out_buf_size <= 80 as size_t {
            _emalloc_80()
        } else if out_buf_size <= 96 as size_t {
            _emalloc_96()
        } else if out_buf_size <= 112 as size_t {
            _emalloc_112()
        } else if out_buf_size <= 128 as size_t {
            _emalloc_128()
        } else if out_buf_size <= 160 as size_t {
            _emalloc_160()
        } else if out_buf_size <= 192 as size_t {
            _emalloc_192()
        } else if out_buf_size <= 224 as size_t {
            _emalloc_224()
        } else if out_buf_size <= 256 as size_t {
            _emalloc_256()
        } else if out_buf_size <= 320 as size_t {
            _emalloc_320()
        } else if out_buf_size <= 384 as size_t {
            _emalloc_384()
        } else if out_buf_size <= 448 as size_t {
            _emalloc_448()
        } else if out_buf_size <= 512 as size_t {
            _emalloc_512()
        } else if out_buf_size <= 640 as size_t {
            _emalloc_640()
        } else if out_buf_size <= 768 as size_t {
            _emalloc_768()
        } else if out_buf_size <= 896 as size_t {
            _emalloc_896()
        } else if out_buf_size <= 1024 as size_t {
            _emalloc_1024()
        } else if out_buf_size <= 1280 as size_t {
            _emalloc_1280()
        } else if out_buf_size <= 1536 as size_t {
            _emalloc_1536()
        } else if out_buf_size <= 1792 as size_t {
            _emalloc_1792()
        } else if out_buf_size <= 2048 as size_t {
            _emalloc_2048()
        } else if out_buf_size <= 2560 as size_t {
            _emalloc_2560()
        } else if out_buf_size <= 3072 as size_t {
            _emalloc_3072()
        } else if out_buf_size <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(out_buf_size)
        } else {
            _emalloc_huge(out_buf_size)
        }
    } else {
        _emalloc(out_buf_size)
    }) as *mut ::core::ffi::c_char;
    pd = out_buf;
    if php_zend_type_core::value_is_positive((*self_0).stub_len) {
        pt = &raw mut (*self_0).stub as *mut ::core::ffi::c_char;
        tcnt = (*self_0).stub_len;
        loop {
            if !(php_zend_type_core::value_is_positive(tcnt)) {
                current_block = 572715077006366937;
                break;
            }
            if iconv(
                (*self_0).cd,
                &raw mut pt,
                &raw mut tcnt,
                &raw mut pd,
                &raw mut ocnt,
            ) == -(1 as ::core::ffi::c_int) as size_t
            {
                match *__errno_location() {
                    EILSEQ => {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"iconv stream filter (\"%s\"=>\"%s\"): invalid multibyte sequence\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*self_0).from_charset,
                            (*self_0).to_charset,
                        );
                        current_block = 2674539069772660071;
                        break;
                    }
                    EINVAL => {
                        if php_zend_type_core::ptr_is_present(ps.is_null()) {
                            if php_zend_type_core::value_is_positive(icnt) {
                                if (*self_0).stub_len
                                    >= ::core::mem::size_of::<[::core::ffi::c_char; 128]>()
                                        as usize
                                {
                                    php_error_docref(
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                        E_WARNING,
                                        b"iconv stream filter (\"%s\"=>\"%s\"): insufficient buffer\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        (*self_0).from_charset,
                                        (*self_0).to_charset,
                                    );
                                    current_block = 2674539069772660071;
                                    break;
                                } else {
                                    let fresh0 = ps;
                                    ps = ps.offset(1);
                                    let fresh1 = (*self_0).stub_len;
                                    (*self_0).stub_len = (*self_0).stub_len.wrapping_add(1);
                                    (*self_0).stub[fresh1 as usize] = *fresh0;
                                    icnt = icnt.wrapping_sub(1);
                                    pt = &raw mut (*self_0).stub as *mut ::core::ffi::c_char;
                                    tcnt = (*self_0).stub_len;
                                }
                            } else {
                                tcnt = 0 as size_t;
                            }
                        } else {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"iconv stream filter (\"%s\"=>\"%s\"): invalid multibyte sequence\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*self_0).from_charset,
                                (*self_0).to_charset,
                            );
                            current_block = 2674539069772660071;
                            break;
                        }
                    }
                    E2BIG => {
                        let mut new_out_buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                            ::core::ffi::c_char,
                        >();
                        let mut new_out_buf_size: size_t = 0;
                        new_out_buf_size = out_buf_size << 1 as ::core::ffi::c_int;
                        if new_out_buf_size < out_buf_size {
                            new_bucket = php_stream_bucket_new(
                                stream,
                                out_buf,
                                out_buf_size.wrapping_sub(ocnt),
                                1 as uint8_t,
                                persistent as uint8_t,
                            );
                            if php_zend_type_core::ptr_is_absent(new_bucket.is_null()) {
                                current_block = 2674539069772660071;
                                break;
                            }
                            php_stream_bucket_append(buckets_out, new_bucket);
                            ocnt = initial_out_buf_size;
                            out_buf_size = ocnt;
                            out_buf = (if php_zend_type_core::value_is_nonzero(persistent) {
                                __zend_malloc(out_buf_size)
                            } else if 0 != 0 {
                                if out_buf_size <= 8 as size_t {
                                    _emalloc_8()
                                } else if out_buf_size <= 16 as size_t {
                                    _emalloc_16()
                                } else if out_buf_size <= 24 as size_t {
                                    _emalloc_24()
                                } else if out_buf_size <= 32 as size_t {
                                    _emalloc_32()
                                } else if out_buf_size <= 40 as size_t {
                                    _emalloc_40()
                                } else if out_buf_size <= 48 as size_t {
                                    _emalloc_48()
                                } else if out_buf_size <= 56 as size_t {
                                    _emalloc_56()
                                } else if out_buf_size <= 64 as size_t {
                                    _emalloc_64()
                                } else if out_buf_size <= 80 as size_t {
                                    _emalloc_80()
                                } else if out_buf_size <= 96 as size_t {
                                    _emalloc_96()
                                } else if out_buf_size <= 112 as size_t {
                                    _emalloc_112()
                                } else if out_buf_size <= 128 as size_t {
                                    _emalloc_128()
                                } else if out_buf_size <= 160 as size_t {
                                    _emalloc_160()
                                } else if out_buf_size <= 192 as size_t {
                                    _emalloc_192()
                                } else if out_buf_size <= 224 as size_t {
                                    _emalloc_224()
                                } else if out_buf_size <= 256 as size_t {
                                    _emalloc_256()
                                } else if out_buf_size <= 320 as size_t {
                                    _emalloc_320()
                                } else if out_buf_size <= 384 as size_t {
                                    _emalloc_384()
                                } else if out_buf_size <= 448 as size_t {
                                    _emalloc_448()
                                } else if out_buf_size <= 512 as size_t {
                                    _emalloc_512()
                                } else if out_buf_size <= 640 as size_t {
                                    _emalloc_640()
                                } else if out_buf_size <= 768 as size_t {
                                    _emalloc_768()
                                } else if out_buf_size <= 896 as size_t {
                                    _emalloc_896()
                                } else if out_buf_size <= 1024 as size_t {
                                    _emalloc_1024()
                                } else if out_buf_size <= 1280 as size_t {
                                    _emalloc_1280()
                                } else if out_buf_size <= 1536 as size_t {
                                    _emalloc_1536()
                                } else if out_buf_size <= 1792 as size_t {
                                    _emalloc_1792()
                                } else if out_buf_size <= 2048 as size_t {
                                    _emalloc_2048()
                                } else if out_buf_size <= 2560 as size_t {
                                    _emalloc_2560()
                                } else if out_buf_size <= 3072 as size_t {
                                    _emalloc_3072()
                                } else if out_buf_size <= ZEND_MM_MAX_LARGE_SIZE {
                                    _emalloc_large(out_buf_size)
                                } else {
                                    _emalloc_huge(out_buf_size)
                                }
                            } else {
                                _emalloc(out_buf_size)
                            }) as *mut ::core::ffi::c_char;
                            pd = out_buf;
                        } else {
                            new_out_buf = (if php_zend_type_core::value_is_nonzero(persistent) {
                                __zend_realloc(
                                    out_buf as *mut ::core::ffi::c_void,
                                    new_out_buf_size,
                                )
                            } else {
                                _erealloc(
                                    out_buf as *mut ::core::ffi::c_void,
                                    new_out_buf_size,
                                )
                            }) as *mut ::core::ffi::c_char;
                            pd = new_out_buf
                                .offset(
                                    pd.offset_from(out_buf) as ::core::ffi::c_long as isize,
                                );
                            ocnt = ocnt
                                .wrapping_add(new_out_buf_size.wrapping_sub(out_buf_size));
                            out_buf = new_out_buf;
                            out_buf_size = new_out_buf_size;
                        }
                    }
                    _ => {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"iconv stream filter (\"%s\"=>\"%s\"): unknown error\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*self_0).from_charset,
                            (*self_0).to_charset,
                        );
                        current_block = 2674539069772660071;
                        break;
                    }
                }
            }
            prev_ocnt = ocnt;
        }
        match current_block {
            2674539069772660071 => {}
            _ => {
                memmove(
                    &raw mut (*self_0).stub as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                    pt as *const ::core::ffi::c_void,
                    tcnt,
                );
                (*self_0).stub_len = tcnt;
                current_block = 12997042908615822766;
            }
        }
    } else {
        current_block = 12997042908615822766;
    }
    loop {
        match current_block {
            2674539069772660071 => {
                if php_zend_type_core::value_is_nonzero(persistent) {
                    free(out_buf as *mut ::core::ffi::c_void);
                } else {
                    _efree(out_buf as *mut ::core::ffi::c_void);
                };
                return FAILURE as ::core::ffi::c_int;
            }
            _ => {
                if php_zend_type_core::value_is_positive(icnt) {
                    if (if php_zend_type_core::ptr_is_absent(ps.is_null()) {
                        iconv(
                            (*self_0).cd,
                            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                            ::core::ptr::null_mut::<size_t>(),
                            &raw mut pd,
                            &raw mut ocnt,
                        )
                    } else {
                        iconv(
                            (*self_0).cd,
                            &raw mut ps as *mut *mut ::core::ffi::c_char,
                            &raw mut icnt,
                            &raw mut pd,
                            &raw mut ocnt,
                        )
                    }) == -(1 as ::core::ffi::c_int) as size_t
                    {
                        match *__errno_location() {
                            EILSEQ => {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"iconv stream filter (\"%s\"=>\"%s\"): invalid multibyte sequence\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    (*self_0).from_charset,
                                    (*self_0).to_charset,
                                );
                                current_block = 2674539069772660071;
                                continue;
                            }
                            EINVAL => {
                                if php_zend_type_core::ptr_is_present(ps.is_null()) {
                                    if icnt
                                        > ::core::mem::size_of::<[::core::ffi::c_char; 128]>()
                                            as usize
                                    {
                                        php_error_docref(
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                            E_WARNING,
                                            b"iconv stream filter (\"%s\"=>\"%s\"): insufficient buffer\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            (*self_0).from_charset,
                                            (*self_0).to_charset,
                                        );
                                        current_block = 2674539069772660071;
                                        continue;
                                    } else {
                                        memcpy(
                                            &raw mut (*self_0).stub as *mut ::core::ffi::c_char
                                                as *mut ::core::ffi::c_void,
                                            ps as *const ::core::ffi::c_void,
                                            icnt,
                                        );
                                        (*self_0).stub_len = icnt;
                                        ps = ps.offset(icnt as isize);
                                        icnt = 0 as size_t;
                                    }
                                } else {
                                    php_error_docref(
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                        E_WARNING,
                                        b"iconv stream filter (\"%s\"=>\"%s\"): unexpected octet values\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        (*self_0).from_charset,
                                        (*self_0).to_charset,
                                    );
                                    current_block = 2674539069772660071;
                                    continue;
                                }
                            }
                            E2BIG => {
                                let mut new_out_buf_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                    ::core::ffi::c_char,
                                >();
                                let mut new_out_buf_size_0: size_t = 0;
                                new_out_buf_size_0 = out_buf_size
                                    << 1 as ::core::ffi::c_int;
                                if new_out_buf_size_0 < out_buf_size {
                                    new_bucket = php_stream_bucket_new(
                                        stream,
                                        out_buf,
                                        out_buf_size.wrapping_sub(ocnt),
                                        1 as uint8_t,
                                        persistent as uint8_t,
                                    );
                                    if php_zend_type_core::ptr_is_absent(new_bucket.is_null()) {
                                        current_block = 2674539069772660071;
                                        continue;
                                    }
                                    php_stream_bucket_append(buckets_out, new_bucket);
                                    ocnt = initial_out_buf_size;
                                    out_buf_size = ocnt;
                                    out_buf = (if php_zend_type_core::value_is_nonzero(persistent) {
                                        __zend_malloc(out_buf_size)
                                    } else if 0 != 0 {
                                        if out_buf_size <= 8 as size_t {
                                            _emalloc_8()
                                        } else if out_buf_size <= 16 as size_t {
                                            _emalloc_16()
                                        } else if out_buf_size <= 24 as size_t {
                                            _emalloc_24()
                                        } else if out_buf_size <= 32 as size_t {
                                            _emalloc_32()
                                        } else if out_buf_size <= 40 as size_t {
                                            _emalloc_40()
                                        } else if out_buf_size <= 48 as size_t {
                                            _emalloc_48()
                                        } else if out_buf_size <= 56 as size_t {
                                            _emalloc_56()
                                        } else if out_buf_size <= 64 as size_t {
                                            _emalloc_64()
                                        } else if out_buf_size <= 80 as size_t {
                                            _emalloc_80()
                                        } else if out_buf_size <= 96 as size_t {
                                            _emalloc_96()
                                        } else if out_buf_size <= 112 as size_t {
                                            _emalloc_112()
                                        } else if out_buf_size <= 128 as size_t {
                                            _emalloc_128()
                                        } else if out_buf_size <= 160 as size_t {
                                            _emalloc_160()
                                        } else if out_buf_size <= 192 as size_t {
                                            _emalloc_192()
                                        } else if out_buf_size <= 224 as size_t {
                                            _emalloc_224()
                                        } else if out_buf_size <= 256 as size_t {
                                            _emalloc_256()
                                        } else if out_buf_size <= 320 as size_t {
                                            _emalloc_320()
                                        } else if out_buf_size <= 384 as size_t {
                                            _emalloc_384()
                                        } else if out_buf_size <= 448 as size_t {
                                            _emalloc_448()
                                        } else if out_buf_size <= 512 as size_t {
                                            _emalloc_512()
                                        } else if out_buf_size <= 640 as size_t {
                                            _emalloc_640()
                                        } else if out_buf_size <= 768 as size_t {
                                            _emalloc_768()
                                        } else if out_buf_size <= 896 as size_t {
                                            _emalloc_896()
                                        } else if out_buf_size <= 1024 as size_t {
                                            _emalloc_1024()
                                        } else if out_buf_size <= 1280 as size_t {
                                            _emalloc_1280()
                                        } else if out_buf_size <= 1536 as size_t {
                                            _emalloc_1536()
                                        } else if out_buf_size <= 1792 as size_t {
                                            _emalloc_1792()
                                        } else if out_buf_size <= 2048 as size_t {
                                            _emalloc_2048()
                                        } else if out_buf_size <= 2560 as size_t {
                                            _emalloc_2560()
                                        } else if out_buf_size <= 3072 as size_t {
                                            _emalloc_3072()
                                        } else if out_buf_size <= ZEND_MM_MAX_LARGE_SIZE {
                                            _emalloc_large(out_buf_size)
                                        } else {
                                            _emalloc_huge(out_buf_size)
                                        }
                                    } else {
                                        _emalloc(out_buf_size)
                                    }) as *mut ::core::ffi::c_char;
                                    pd = out_buf;
                                } else {
                                    new_out_buf_0 = (if php_zend_type_core::value_is_nonzero(persistent) {
                                        __zend_realloc(
                                            out_buf as *mut ::core::ffi::c_void,
                                            new_out_buf_size_0,
                                        )
                                    } else {
                                        _erealloc(
                                            out_buf as *mut ::core::ffi::c_void,
                                            new_out_buf_size_0,
                                        )
                                    }) as *mut ::core::ffi::c_char;
                                    pd = new_out_buf_0
                                        .offset(
                                            pd.offset_from(out_buf) as ::core::ffi::c_long as isize,
                                        );
                                    ocnt = ocnt
                                        .wrapping_add(
                                            new_out_buf_size_0.wrapping_sub(out_buf_size),
                                        );
                                    out_buf = new_out_buf_0;
                                    out_buf_size = new_out_buf_size_0;
                                }
                            }
                            _ => {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"iconv stream filter (\"%s\"=>\"%s\"): unknown error\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    (*self_0).from_charset,
                                    (*self_0).to_charset,
                                );
                                current_block = 2674539069772660071;
                                continue;
                            }
                        }
                        current_block = 5684854171168229155;
                    } else if php_zend_type_core::ptr_is_absent(ps.is_null()) {
                        current_block = 16029476503615101993;
                    } else {
                        current_block = 5684854171168229155;
                    }
                    match current_block {
                        16029476503615101993 => {}
                        _ => {
                            prev_ocnt = ocnt;
                            current_block = 12997042908615822766;
                            continue;
                        }
                    }
                }
                if out_buf_size > ocnt {
                    new_bucket = php_stream_bucket_new(
                        stream,
                        out_buf,
                        out_buf_size.wrapping_sub(ocnt),
                        1 as uint8_t,
                        persistent as uint8_t,
                    );
                    if php_zend_type_core::ptr_is_absent(new_bucket.is_null()) {
                        current_block = 2674539069772660071;
                        continue;
                    }
                    php_stream_bucket_append(buckets_out, new_bucket);
                    break;
                } else {
                    if php_zend_type_core::value_is_nonzero(persistent) {
                        free(out_buf as *mut ::core::ffi::c_void);
                    } else {
                        _efree(out_buf as *mut ::core::ffi::c_void);
                    };
                    break;
                }
            }
        }
    }
    *consumed = (*consumed).wrapping_add(buf_len.wrapping_sub(icnt));
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_iconv_stream_filter_do_filter(
    mut stream: *mut php_stream,
    mut filter: *mut php_stream_filter,
    mut buckets_in: *mut php_stream_bucket_brigade,
    mut buckets_out: *mut php_stream_bucket_brigade,
    mut bytes_consumed: *mut size_t,
    mut flags: ::core::ffi::c_int,
) -> php_stream_filter_status_t {
    let mut bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<
        php_stream_bucket,
    >();
    let mut consumed: size_t = 0 as size_t;
    let mut self_0: *mut php_iconv_stream_filter = (*filter).abstract_0.value.ptr
        as *mut php_iconv_stream_filter;
    while php_zend_type_core::ptr_is_present((*buckets_in).head.is_null()) {
        bucket = (*buckets_in).head;
        php_stream_bucket_unlink(bucket);
        if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long == 0
            && php_iconv_stream_filter_append_bucket(
                self_0,
                stream,
                filter,
                buckets_out,
                (*bucket).buf,
                (*bucket).buflen,
                &raw mut consumed,
                (*stream).is_persistent() as ::core::ffi::c_int,
            ) != SUCCESS as ::core::ffi::c_int
        {
            php_stream_bucket_delref(bucket);
            return PSFS_ERR_FATAL;
        }
        php_stream_bucket_delref(bucket);
    }
    if flags != PSFS_FLAG_NORMAL {
        if php_iconv_stream_filter_append_bucket(
            self_0,
            stream,
            filter,
            buckets_out,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            &raw mut consumed,
            (*stream).is_persistent() as ::core::ffi::c_int,
        ) != SUCCESS as ::core::ffi::c_int
        {
            return PSFS_ERR_FATAL;
        }
    }
    if php_zend_type_core::ptr_is_present(bytes_consumed.is_null()) {
        *bytes_consumed = consumed;
    }
    return PSFS_PASS_ON;
}
unsafe extern "C" fn php_iconv_stream_filter_cleanup(
    mut filter: *mut php_stream_filter,
) {
    php_iconv_stream_filter_dtor(
        (*filter).abstract_0.value.ptr as *mut php_iconv_stream_filter,
    );
    if (*((*filter).abstract_0.value.ptr as *mut php_iconv_stream_filter)).persistent
        != 0
    {
        free((*filter).abstract_0.value.ptr);
    } else {
        _efree((*filter).abstract_0.value.ptr);
    };
}
static mut php_iconv_stream_filter_ops: php_stream_filter_ops = unsafe {
    _php_stream_filter_ops {
        filter: Some(
            php_iconv_stream_filter_do_filter
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_filter,
                    *mut php_stream_bucket_brigade,
                    *mut php_stream_bucket_brigade,
                    *mut size_t,
                    ::core::ffi::c_int,
                ) -> php_stream_filter_status_t,
        ),
        dtor: Some(
            php_iconv_stream_filter_cleanup
                as unsafe extern "C" fn(*mut php_stream_filter) -> (),
        ),
        label: b"convert.iconv.*\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
unsafe extern "C" fn php_iconv_stream_filter_factory_create(
    mut name: *const ::core::ffi::c_char,
    mut params: *mut zval,
    mut persistent: uint8_t,
) -> *mut php_stream_filter {
    let mut inst: *mut php_iconv_stream_filter = ::core::ptr::null_mut::<
        php_iconv_stream_filter,
    >();
    let mut from_charset: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut to_charset: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut from_charset_len: size_t = 0;
    let mut to_charset_len: size_t = 0;
    from_charset = strchr(name, '.' as i32);
    if php_zend_type_core::ptr_is_absent(from_charset.is_null()) {
        return ::core::ptr::null_mut::<php_stream_filter>();
    }
    from_charset = from_charset.offset(1);
    from_charset = strchr(from_charset, '.' as i32);
    if php_zend_type_core::ptr_is_absent(from_charset.is_null()) {
        return ::core::ptr::null_mut::<php_stream_filter>();
    }
    from_charset = from_charset.offset(1);
    to_charset = strpbrk(
        from_charset,
        b"/.\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent(to_charset.is_null()) {
        return ::core::ptr::null_mut::<php_stream_filter>();
    }
    from_charset_len = to_charset.offset_from(from_charset) as ::core::ffi::c_long
        as size_t;
    to_charset = to_charset.offset(1);
    to_charset_len = strlen(to_charset);
    if from_charset_len >= ICONV_CSNMAXLEN as size_t
        || to_charset_len >= ICONV_CSNMAXLEN as size_t
    {
        return ::core::ptr::null_mut::<php_stream_filter>();
    }
    inst = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(::core::mem::size_of::<php_iconv_stream_filter>() as size_t)
    } else if 0 != 0 {
        if ::core::mem::size_of::<php_iconv_stream_filter>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 16 as usize
        {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 24 as usize
        {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 32 as usize
        {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 40 as usize
        {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 48 as usize
        {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 56 as usize
        {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 64 as usize
        {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 80 as usize
        {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 96 as usize
        {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 112 as usize
        {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 128 as usize
        {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 160 as usize
        {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 192 as usize
        {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 224 as usize
        {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 256 as usize
        {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 320 as usize
        {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 384 as usize
        {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 448 as usize
        {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 512 as usize
        {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 640 as usize
        {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 768 as usize
        {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 896 as usize
        {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 1024 as usize
        {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 1280 as usize
        {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 1536 as usize
        {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 1792 as usize
        {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 2048 as usize
        {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 2560 as usize
        {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= 3072 as usize
        {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_iconv_stream_filter>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<php_iconv_stream_filter>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<php_iconv_stream_filter>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<php_iconv_stream_filter>() as size_t)
    }) as *mut php_iconv_stream_filter;
    if php_iconv_stream_filter_ctor(
        inst,
        to_charset,
        to_charset_len,
        from_charset,
        from_charset_len,
        persistent as ::core::ffi::c_int,
    ) as ::core::ffi::c_uint
        != PHP_ICONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free(inst as *mut ::core::ffi::c_void);
        } else {
            _efree(inst as *mut ::core::ffi::c_void);
        };
        return ::core::ptr::null_mut::<php_stream_filter>();
    }
    return _php_stream_filter_alloc(
        &raw const php_iconv_stream_filter_ops,
        inst as *mut ::core::ffi::c_void,
        persistent,
    );
}
unsafe extern "C" fn php_iconv_stream_filter_register_factory() -> php_iconv_err_t {
    static mut filter_factory: php_stream_filter_factory = unsafe {
        _php_stream_filter_factory {
            create_filter: Some(
                php_iconv_stream_filter_factory_create
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        *mut zval,
                        uint8_t,
                    ) -> *mut php_stream_filter,
            ),
        }
    };
    if FAILURE as ::core::ffi::c_int
        == php_stream_filter_register_factory(
            php_iconv_stream_filter_ops.label,
            &raw const filter_factory,
        ) as ::core::ffi::c_int
    {
        return PHP_ICONV_ERR_UNKNOWN;
    }
    return PHP_ICONV_ERR_SUCCESS;
}
unsafe extern "C" fn php_iconv_stream_filter_unregister_factory() -> php_iconv_err_t {
    if FAILURE as ::core::ffi::c_int
        == php_stream_filter_unregister_factory(php_iconv_stream_filter_ops.label)
            as ::core::ffi::c_int
    {
        return PHP_ICONV_ERR_UNKNOWN;
    }
    return PHP_ICONV_ERR_SUCCESS;
}
pub const PHP_ICONV_VERSION: [::core::ffi::c_char; 11] = PHP_VERSION;
pub const ICONV_ASCII_ENCODING: [::core::ffi::c_char; 6] = unsafe {
    ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"ASCII\0")
};
pub const ICONV_UCS4_ENCODING: [::core::ffi::c_char; 8] = unsafe {
    ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"UCS-4LE\0")
};
pub const ICONV_CSNMAXLEN: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 16534319865647914400;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 16534319865647914400;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        16534319865647914400 => {
            if persistent {
                let mut success: bool = smart_str_frealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut success_0: bool = smart_str_ferealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success_0
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            }
        }
        _ => {}
    }
    return len;
}
#[inline(always)]
unsafe extern "C" fn smart_str_alloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
) -> size_t {
    let mut result: size_t = smart_str_falloc(str, len, persistent, false_0 != 0);
    return result;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free_ex(mut str: *mut smart_str, mut persistent: bool) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        zend_string_release_ex((*str).s as *mut zend_string, persistent);
        (*str).s = ::core::ptr::null_mut::<zend_string>();
    }
    (*str).a = 0 as size_t;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free(mut str: *mut smart_str) {
    smart_str_free_ex(str, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char)
            .offset((*(*str).s).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_trim_to_size_ex(
    mut str: *mut smart_str,
    mut persistent: bool,
) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) && (*str).a > (*(*str).s).len {
        (*str).s = zend_string_realloc(
            (*str).s as *mut zend_string,
            (*(*str).s).len,
            persistent,
        ) as *mut zend_string;
        (*str).a = (*(*str).s).len;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_extract_ex(
    mut str: *mut smart_str,
    mut persistent: bool,
) -> *mut zend_string {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        let mut res: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        smart_str_0(str);
        smart_str_trim_to_size_ex(str, persistent);
        res = (*str).s;
        (*str).s = ::core::ptr::null_mut::<zend_string>();
        return res;
    } else {
        return zend_empty_string as *mut zend_string
    };
}
#[inline(always)]
unsafe extern "C" fn smart_str_extract(mut dest: *mut smart_str) -> *mut zend_string {
    return smart_str_extract_ex(dest, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc_ex(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
    mut persistent: bool,
) {
    let mut new_len: size_t = smart_str_alloc(dest, 1 as size_t, persistent);
    *(&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
        .offset(new_len.wrapping_sub(1 as size_t) as isize) = ch;
    (*(*dest).s).len = new_len;
}
#[inline(always)]
unsafe extern "C" fn smart_str_fappendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> bool {
    let mut new_len: size_t = smart_str_falloc(dest, len, persistent, fallible);
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return false_0 != 0;
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
            .offset((*(*dest).s).len as isize) as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*(*dest).s).len = new_len;
    return true_0 != 0;
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    smart_str_fappendl_ex(dest, str, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    smart_str_appendl_ex(dest, src, length, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
pub const PHP_INI_USER: ::core::ffi::c_int = ZEND_INI_USER;
pub const PHP_INI_STAGE_ACTIVATE: ::core::ffi::c_int = ZEND_INI_STAGE_ACTIVATE;
pub const PHP_INI_STAGE_RUNTIME: ::core::ffi::c_int = ZEND_INI_STAGE_RUNTIME;
#[inline]
unsafe extern "C" fn php_base64_encode(
    mut str: *const ::core::ffi::c_uchar,
    mut len: size_t,
) -> *mut zend_string {
    return php_base64_encode_ex(str, len, 0 as zend_long);
}
#[inline]
unsafe extern "C" fn php_base64_decode(
    mut str: *const ::core::ffi::c_uchar,
    mut len: size_t,
) -> *mut zend_string {
    return php_base64_decode_ex(str, len, 0 as ::core::ffi::c_int != 0);
}
static mut arginfo_iconv_strlen: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_iconv_substr: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_iconv_strpos: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_iconv_strrpos: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_iconv_mime_encode: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_iconv_mime_decode: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_iconv_mime_decode_headers: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_iconv: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_iconv_set_encoding: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_iconv_get_encoding: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
pub static mut ext_functions: [zend_function_entry; 11] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 11];
unsafe extern "C" fn register_iconv_symbols(mut module_number: ::core::ffi::c_int) {
    zend_register_string_constant(
        b"ICONV_IMPL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"glibc\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"ICONV_VERSION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        get_iconv_version(),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"ICONV_MIME_DECODE_STRICT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"ICONV_MIME_DECODE_CONTINUE_ON_ERROR\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as size_t)
            .wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
}
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
pub const EILSEQ: ::core::ffi::c_int = 84;
pub const E2BIG: ::core::ffi::c_int = 7;
pub const EINVAL: ::core::ffi::c_int = 22;
pub const PHP_VERSION: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"8.5.15-dev\0")
};
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_long;
unsafe extern "C" fn run_static_initializers() {
    ini_entries = [
        _zend_ini_entry_def {
            name: b"iconv.input_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateInputEncoding
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: &raw mut iconv_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"iconv.output_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateOutputEncoding
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 16 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut iconv_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"iconv.internal_encoding\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateInternalEncoding
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 8 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut iconv_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            on_modify: None,
            mh_arg1: NULL_0,
            mh_arg2: NULL_0,
            mh_arg3: NULL_0,
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: 0 as uint32_t,
            name_length: 0 as uint16_t,
            modifiable: 0 as uint8_t,
        },
    ];
    ext_functions = [
        _zend_function_entry {
            fname: b"iconv_strlen\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_iconv_strlen
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_iconv_strlen as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"iconv_substr\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_iconv_substr
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_iconv_substr as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"iconv_strpos\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_iconv_strpos
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_iconv_strpos as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"iconv_strrpos\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_iconv_strrpos
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_iconv_strrpos as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"iconv_mime_encode\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_iconv_mime_encode
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_iconv_mime_encode
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"iconv_mime_decode\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_iconv_mime_decode
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_iconv_mime_decode
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"iconv_mime_decode_headers\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_iconv_mime_decode_headers
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_iconv_mime_decode_headers
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"iconv\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_iconv
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_iconv as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"iconv_set_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_iconv_set_encoding
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_iconv_set_encoding
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"iconv_get_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_iconv_get_encoding
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_iconv_get_encoding
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_iconv_get_encoding = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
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
            name: b"type\0" as *const u8 as *const ::core::ffi::c_char,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"\"all\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_iconv_set_encoding = [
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        },
        _zend_internal_arg_info {
            name: b"type\0" as *const u8 as *const ::core::ffi::c_char,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        },
        _zend_internal_arg_info {
            name: b"encoding\0" as *const u8 as *const ::core::ffi::c_char,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        },
    ];
    arginfo_iconv = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"from_encoding\0" as *const u8 as *const ::core::ffi::c_char,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        },
        _zend_internal_arg_info {
            name: b"to_encoding\0" as *const u8 as *const ::core::ffi::c_char,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        },
    ];
    arginfo_iconv_mime_decode_headers = [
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
            name: b"headers\0" as *const u8 as *const ::core::ffi::c_char,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"encoding\0" as *const u8 as *const ::core::ffi::c_char,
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
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_iconv_mime_decode = [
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"encoding\0" as *const u8 as *const ::core::ffi::c_char,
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
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_iconv_mime_encode = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"field_name\0" as *const u8 as *const ::core::ffi::c_char,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        },
        _zend_internal_arg_info {
            name: b"field_value\0" as *const u8 as *const ::core::ffi::c_char,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"[]\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_iconv_strrpos = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"haystack\0" as *const u8 as *const ::core::ffi::c_char,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        },
        _zend_internal_arg_info {
            name: b"needle\0" as *const u8 as *const ::core::ffi::c_char,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        },
        _zend_internal_arg_info {
            name: b"encoding\0" as *const u8 as *const ::core::ffi::c_char,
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
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_iconv_strpos = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"haystack\0" as *const u8 as *const ::core::ffi::c_char,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        },
        _zend_internal_arg_info {
            name: b"needle\0" as *const u8 as *const ::core::ffi::c_char,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        },
        _zend_internal_arg_info {
            name: b"offset\0" as *const u8 as *const ::core::ffi::c_char,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"encoding\0" as *const u8 as *const ::core::ffi::c_char,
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
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_iconv_substr = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        },
        _zend_internal_arg_info {
            name: b"offset\0" as *const u8 as *const ::core::ffi::c_char,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        },
        _zend_internal_arg_info {
            name: b"length\0" as *const u8 as *const ::core::ffi::c_char,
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
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"encoding\0" as *const u8 as *const ::core::ffi::c_char,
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
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_iconv_strlen = [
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        },
        _zend_internal_arg_info {
            name: b"encoding\0" as *const u8 as *const ::core::ffi::c_char,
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
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
