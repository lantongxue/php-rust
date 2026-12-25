// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strncpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn strcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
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
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn sscanf(
        __s: *const ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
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
    fn add_index_bool(arg: *mut zval, index: zend_ulong, b: bool);
    fn add_index_str(arg: *mut zval, index: zend_ulong, str: *mut zend_string);
    fn add_index_stringl(
        arg: *mut zval,
        index: zend_ulong,
        str: *const ::core::ffi::c_char,
        length: size_t,
    );
    fn _call_user_function_impl(
        object: *mut zval,
        function_name: *mut zval,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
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
    fn _safe_malloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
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
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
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
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn zend_hash_update(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_update(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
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
    fn convert_to_null(op: *mut zval);
    static mut executor_globals: zend_executor_globals;
    fn zend_fetch_resource_ex(
        res: *mut zval,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn zend_fetch_resource2_ex(
        res: *mut zval,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
        resource_type2: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn php_le_stream_context() -> ::core::ffi::c_int;
    fn php_stream_context_alloc() -> *mut php_stream_context;
    fn php_stream_context_get_option(
        context: *const php_stream_context,
        wrappername: *const ::core::ffi::c_char,
        optionname: *const ::core::ffi::c_char,
    ) -> *mut zval;
    fn php_stream_context_set_option(
        context: *mut php_stream_context,
        wrappername: *const ::core::ffi::c_char,
        optionname: *const ::core::ffi::c_char,
        optionvalue: *mut zval,
    );
    fn php_file_le_stream() -> ::core::ffi::c_int;
    fn php_file_le_pstream() -> ::core::ffi::c_int;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_read(
        stream: *mut php_stream,
        buf: *mut ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
    fn _php_stream_write(
        stream: *mut php_stream,
        buf: *const ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
    fn _php_stream_eof(stream: *mut php_stream) -> bool;
    fn _php_stream_getc(stream: *mut php_stream) -> ::core::ffi::c_int;
    fn _php_stream_get_line(
        stream: *mut php_stream,
        buf: *mut ::core::ffi::c_char,
        maxlen: size_t,
        returned_len: *mut size_t,
    ) -> *mut ::core::ffi::c_char;
    fn php_stream_locate_url_wrapper(
        path: *const ::core::ffi::c_char,
        path_for_open: *mut *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
    ) -> *mut php_stream_wrapper;
    fn _php_stream_xport_create(
        name: *const ::core::ffi::c_char,
        namelen: size_t,
        options: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        persistent_id: *const ::core::ffi::c_char,
        timeout: *mut timeval,
        context: *mut php_stream_context,
        error_string: *mut *mut zend_string,
        error_code: *mut ::core::ffi::c_int,
    ) -> *mut php_stream;
    fn php_stream_xport_crypto_setup(
        stream: *mut php_stream,
        crypto_method: php_stream_xport_crypt_method_t,
        session_stream: *mut php_stream,
    ) -> ::core::ffi::c_int;
    fn php_stream_xport_crypto_enable(
        stream: *mut php_stream,
        activate: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut core_globals: _php_core_globals;
    fn php_random_bytes(
        bytes: *mut ::core::ffi::c_void,
        size: size_t,
        should_throw: bool,
    ) -> zend_result;
    fn php_base64_encode_ex(
        _: *const ::core::ffi::c_uchar,
        _: size_t,
        flags: zend_long,
    ) -> *mut zend_string;
    fn make_digest(
        md5str: *mut ::core::ffi::c_char,
        digest: *const ::core::ffi::c_uchar,
    );
    fn PHP_MD5InitArgs(context: *mut PHP_MD5_CTX, args: *mut HashTable);
    fn PHP_MD5Update(
        ctx: *mut PHP_MD5_CTX,
        data: *const ::core::ffi::c_void,
        size: size_t,
    );
    fn PHP_MD5Final(result: *mut ::core::ffi::c_uchar, ctx: *mut PHP_MD5_CTX);
    static mut file_globals: php_file_globals;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn php_uri_get_parser(uri_parser_name: *mut zend_string) -> *const php_uri_parser;
    fn php_uri_parse_to_struct(
        uri_parser: *const php_uri_parser,
        uri_str: *const ::core::ffi::c_char,
        uri_str_len: size_t,
        read_mode: php_uri_component_read_mode,
        silent: bool,
    ) -> *mut php_uri;
    fn php_uri_struct_free(uri: *mut php_uri);
    static mut soap_lang_en: *mut zend_string;
    static mut soap_url_class_entry: *mut zend_class_entry;
    fn add_soap_fault(
        obj: *mut zval,
        fault_code: *mut ::core::ffi::c_char,
        fault_string: *mut ::core::ffi::c_char,
        fault_actor: *mut ::core::ffi::c_char,
        fault_detail: *mut zval,
        lang: *mut zend_string,
    );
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
pub type __suseconds_t = ::core::ffi::c_long;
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
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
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
// Hand-written bitfield accessors (round 531, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
pub struct php_uri_parser {
    pub name: *const ::core::ffi::c_char,
    pub parse: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            size_t,
            *const ::core::ffi::c_void,
            *mut zval,
            bool,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub clone: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void,
    >,
    pub to_string: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            php_uri_recomposition_mode,
            bool,
        ) -> *mut zend_string,
    >,
    pub destroy: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub property_handler: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub scheme: php_uri_property_handler,
    pub username: php_uri_property_handler,
    pub password: php_uri_property_handler,
    pub host: php_uri_property_handler,
    pub port: php_uri_property_handler,
    pub path: php_uri_property_handler,
    pub query: php_uri_property_handler,
    pub fragment: php_uri_property_handler,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_uri_property_handler {
    pub read: php_uri_property_handler_read,
    pub write: php_uri_property_handler_write,
}
pub type php_uri_property_handler_write = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut zval, *mut zval) -> zend_result,
>;
pub type php_uri_property_handler_read = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        php_uri_component_read_mode,
        *mut zval,
    ) -> zend_result,
>;
pub type php_uri_component_read_mode = ::core::ffi::c_uint;
pub const PHP_URI_COMPONENT_READ_MODE_NORMALIZED_UNICODE: php_uri_component_read_mode = 2;
pub const PHP_URI_COMPONENT_READ_MODE_NORMALIZED_ASCII: php_uri_component_read_mode = 1;
pub const PHP_URI_COMPONENT_READ_MODE_RAW: php_uri_component_read_mode = 0;
pub type php_uri_recomposition_mode = ::core::ffi::c_uint;
pub const PHP_URI_RECOMPOSITION_MODE_NORMALIZED_UNICODE: php_uri_recomposition_mode = 3;
pub const PHP_URI_RECOMPOSITION_MODE_NORMALIZED_ASCII: php_uri_recomposition_mode = 2;
pub const PHP_URI_RECOMPOSITION_MODE_RAW_UNICODE: php_uri_recomposition_mode = 1;
pub const PHP_URI_RECOMPOSITION_MODE_RAW_ASCII: php_uri_recomposition_mode = 0;
pub type php_stream_xport_crypt_method_t = ::core::ffi::c_uint;
pub const STREAM_CRYPTO_METHOD_ANY_SERVER: php_stream_xport_crypt_method_t = 126;
pub const STREAM_CRYPTO_METHOD_TLS_ANY_SERVER: php_stream_xport_crypt_method_t = 120;
pub const STREAM_CRYPTO_METHOD_TLS_SERVER: php_stream_xport_crypt_method_t = 120;
pub const STREAM_CRYPTO_METHOD_TLSv1_3_SERVER: php_stream_xport_crypt_method_t = 64;
pub const STREAM_CRYPTO_METHOD_TLSv1_2_SERVER: php_stream_xport_crypt_method_t = 32;
pub const STREAM_CRYPTO_METHOD_TLSv1_1_SERVER: php_stream_xport_crypt_method_t = 16;
pub const STREAM_CRYPTO_METHOD_TLSv1_0_SERVER: php_stream_xport_crypt_method_t = 8;
pub const STREAM_CRYPTO_METHOD_SSLv23_SERVER: php_stream_xport_crypt_method_t = 120;
pub const STREAM_CRYPTO_METHOD_SSLv3_SERVER: php_stream_xport_crypt_method_t = 4;
pub const STREAM_CRYPTO_METHOD_SSLv2_SERVER: php_stream_xport_crypt_method_t = 2;
pub const STREAM_CRYPTO_METHOD_ANY_CLIENT: php_stream_xport_crypt_method_t = 127;
pub const STREAM_CRYPTO_METHOD_TLS_ANY_CLIENT: php_stream_xport_crypt_method_t = 121;
pub const STREAM_CRYPTO_METHOD_TLS_CLIENT: php_stream_xport_crypt_method_t = 121;
pub const STREAM_CRYPTO_METHOD_TLSv1_3_CLIENT: php_stream_xport_crypt_method_t = 65;
pub const STREAM_CRYPTO_METHOD_TLSv1_2_CLIENT: php_stream_xport_crypt_method_t = 33;
pub const STREAM_CRYPTO_METHOD_TLSv1_1_CLIENT: php_stream_xport_crypt_method_t = 17;
pub const STREAM_CRYPTO_METHOD_TLSv1_0_CLIENT: php_stream_xport_crypt_method_t = 9;
pub const STREAM_CRYPTO_METHOD_SSLv23_CLIENT: php_stream_xport_crypt_method_t = 57;
pub const STREAM_CRYPTO_METHOD_SSLv3_CLIENT: php_stream_xport_crypt_method_t = 5;
pub const STREAM_CRYPTO_METHOD_SSLv2_CLIENT: php_stream_xport_crypt_method_t = 3;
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
pub struct PHP_MD5_CTX {
    pub lo: uint32_t,
    pub hi: uint32_t,
    pub a: uint32_t,
    pub b: uint32_t,
    pub c: uint32_t,
    pub d: uint32_t,
    pub buffer: [::core::ffi::c_uchar; 64],
    pub block: [uint32_t; 16],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hostent {
    pub h_name: *mut ::core::ffi::c_char,
    pub h_aliases: *mut *mut ::core::ffi::c_char,
    pub h_addrtype: ::core::ffi::c_int,
    pub h_length: ::core::ffi::c_int,
    pub h_addr_list: *mut *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_file_globals {
    pub pclose_ret: ::core::ffi::c_int,
    pub def_chunk_size: size_t,
    pub auto_detect_line_endings: bool,
    pub default_socket_timeout: zend_long,
    pub user_agent: *mut ::core::ffi::c_char,
    pub from_address: *mut ::core::ffi::c_char,
    pub user_stream_current_filename: *const ::core::ffi::c_char,
    pub default_context: *mut php_stream_context,
    pub stream_wrappers: *mut HashTable,
    pub stream_filters: *mut HashTable,
    pub wrapper_errors: *mut HashTable,
    pub pclose_wait: ::core::ffi::c_int,
    pub tmp_host_info: hostent,
    pub tmp_host_buf: *mut ::core::ffi::c_char,
    pub tmp_host_buf_len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_uri {
    pub scheme: *mut zend_string,
    pub user: *mut zend_string,
    pub password: *mut zend_string,
    pub host: *mut zend_string,
    pub port: zend_long,
    pub path: *mut zend_string,
    pub query: *mut zend_string,
    pub fragment: *mut zend_string,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct soap_url_object {
    pub uri: *mut php_uri,
    pub std: zend_object,
}
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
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
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_RESOURCE_EX: ::core::ffi::c_int = IS_RESOURCE
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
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
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
pub const ZSTR_MAX_OVERHEAD: size_t = (24 as size_t)
    .wrapping_add(1 as size_t)
    .wrapping_add(ZEND_MM_ALIGNMENT)
    .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK;
pub const ZSTR_MAX_LEN: size_t = (SIZE_MAX as size_t).wrapping_sub(ZSTR_MAX_OVERHEAD);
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
unsafe extern "C" fn zend_string_safe_frealloc(
    mut s: *mut zend_string,
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t {
            ret = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
                _safe_realloc(
                    s as *mut ::core::ffi::c_void,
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
                _safe_ferealloc(
                    s as *mut ::core::ffi::c_void,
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
                _safe_erealloc(
                    s as *mut ::core::ffi::c_void,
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
            }) != 0 && php_zend_type_core::ptr_is_absent(ret.is_null())
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = n.wrapping_mul(m).wrapping_add(l);
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_safe_falloc(n, m, l, persistent, fallible);
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null())
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (if n.wrapping_mul(m).wrapping_add(l) < (*s).len {
            n.wrapping_mul(m).wrapping_add(l)
        } else {
            (*s).len
        })
            .wrapping_add(1 as size_t),
    );
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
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
unsafe extern "C" fn zend_string_equals_cstr(
    mut s1: *const zend_string,
    mut s2: *const ::core::ffi::c_char,
    mut s2_length: size_t,
) -> bool {
    return (*s1).len == s2_length
        && memcmp(
            &raw const (*s1).val as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0;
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
unsafe extern "C" fn zend_hash_index_exists(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> bool {
    return !zend_hash_index_find(ht, h).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn _zend_handle_numeric_str(
    mut key: *const ::core::ffi::c_char,
    mut length: size_t,
    mut idx: *mut zend_ulong,
) -> bool {
    let mut tmp: *const ::core::ffi::c_char = key;
    if (*tmp as ::core::ffi::c_int > '9' as i32) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return 0 as ::core::ffi::c_int != 0
    } else if (*tmp as ::core::ffi::c_int) < '0' as i32 {
        if *tmp as ::core::ffi::c_int != '-' as i32 {
            return 0 as ::core::ffi::c_int != 0;
        }
        tmp = tmp.offset(1);
        if *tmp as ::core::ffi::c_int > '9' as i32
            || (*tmp as ::core::ffi::c_int) < '0' as i32
        {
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
        return zend_hash_index_update(ht, idx, pData)
    } else {
        return zend_hash_update(ht, key, pData)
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
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL_0 };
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
unsafe extern "C" fn zend_print_ulong_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_ulong,
) -> *mut ::core::ffi::c_char {
    // pure-Rust line: logic in forbid php-zend-numeric-core.
    let (buf_digits, start) = php_zend_numeric_core::print_ulong_to_buf(num);
    let len = 21 - start;
    let res = buf.offset(-((len - 1) as isize));
    ::core::ptr::copy_nonoverlapping(buf_digits[start..].as_ptr(), res as *mut u8, len);
    return res;
}
#[inline(always)]
unsafe extern "C" fn zend_print_long_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_long,
) -> *mut ::core::ffi::c_char {
    // pure-Rust line: logic in forbid php-zend-numeric-core.
    let (buf_digits, start) = php_zend_numeric_core::print_long_to_buf(num);
    let len = 21 - start;
    let res = buf.offset(-((len - 1) as isize));
    ::core::ptr::copy_nonoverlapping(buf_digits[start..].as_ptr(), res as *mut u8, len);
    return res;
}
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int = PHP_STREAM_FREE_CALL_DTOR
    | PHP_STREAM_FREE_RELEASE_STREAM;
pub const STREAM_LOCATE_WRAPPERS_ONLY: ::core::ffi::c_int = 0x40 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn php_random_bytes_throw(
    mut bytes: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> zend_result {
    return php_random_bytes(bytes, size, true_0 != 0);
}
#[inline]
unsafe extern "C" fn php_base64_encode(
    mut str: *const ::core::ffi::c_uchar,
    mut len: size_t,
) -> *mut zend_string {
    return php_base64_encode_ex(str, len, 0 as zend_long);
}
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 9439422952634714499;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 9439422952634714499;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        9439422952634714499 => {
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
unsafe extern "C" fn smart_str_append_ex(
    mut dest: *mut smart_str,
    mut src: *const zend_string,
    mut persistent: bool,
) {
    smart_str_appendl_ex(
        dest,
        &raw const (*src).val as *const ::core::ffi::c_char,
        (*src).len,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_smart_str_ex(
    mut dest: *mut smart_str,
    mut src: *const smart_str,
    mut persistent: bool,
) {
    if php_zend_type_core::ptr_is_present((*src).s.is_null()) && (*(*src).s).len != 0 {
        smart_str_append_ex(dest, (*src).s, persistent);
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_long_ex(
    mut dest: *mut smart_str,
    mut num: zend_long,
    mut persistent: bool,
) {
    let mut buf: [::core::ffi::c_char; 32] = [0; 32];
    let mut result: *mut ::core::ffi::c_char = zend_print_long_to_buf(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize)),
        num,
    );
    smart_str_appendl_ex(
        dest,
        result,
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize))
            .offset_from(result) as ::core::ffi::c_long as size_t,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_long(
    mut dest: *mut smart_str,
    mut num: zend_long,
) {
    smart_str_append_long_ex(dest, num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_unsigned_ex(
    mut dest: *mut smart_str,
    mut num: zend_ulong,
    mut persistent: bool,
) {
    let mut buf: [::core::ffi::c_char; 32] = [0; 32];
    let mut result: *mut ::core::ffi::c_char = zend_print_ulong_to_buf(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize)),
        num,
    );
    smart_str_appendl_ex(
        dest,
        result,
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize))
            .offset_from(result) as ::core::ffi::c_long as size_t,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_unsigned(
    mut dest: *mut smart_str,
    mut num: zend_ulong,
) {
    smart_str_append_unsigned_ex(dest, num, false_0 != 0);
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
unsafe extern "C" fn smart_str_appends(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
) {
    smart_str_appendl_ex(dest, src, strlen(src), false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_append(
    mut dest: *mut smart_str,
    mut src: *const zend_string,
) {
    smart_str_append_ex(dest, src, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_smart_str(
    mut dest: *mut smart_str,
    mut src: *const smart_str,
) {
    smart_str_append_smart_str_ex(dest, src, false_0 != 0);
}
pub const TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const FALSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SOAP_1_2: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SOAP_COMPRESSION_ACCEPT: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const SOAP_COMPRESSION_DEFLATE: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const SOAP_SSL_METHOD_TLS: zend_long = 0 as zend_long;
pub const SOAP_SSL_METHOD_SSLv2: zend_long = 1 as zend_long;
pub const SOAP_SSL_METHOD_SSLv3: zend_long = 2 as zend_long;
pub const SOAP_SSL_METHOD_SSLv23: zend_long = 3 as zend_long;
#[inline]
unsafe extern "C" fn soap_url_object_fetch(
    mut obj: *mut zend_object,
) -> *mut soap_url_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(8 as ::core::ffi::c_ulong as isize)) as *mut soap_url_object;
}
#[no_mangle]
pub unsafe extern "C" fn proxy_authentication(
    mut this_ptr: *mut zval,
    mut soap_headers: *mut smart_str,
) -> ::core::ffi::c_int {
    let mut login: *mut zval = (&raw mut (*(*this_ptr).value.obj).properties_table
        as *mut zval)
        .offset(16 as ::core::ffi::c_int as isize) as *mut zval;
    if zval_get_type(login) as ::core::ffi::c_int == IS_STRING {
        let mut auth: smart_str = smart_str {
            s: ::core::ptr::null_mut::<zend_string>(),
            a: 0,
        };
        smart_str_append(&raw mut auth, (*login).value.str_0);
        smart_str_appendc(&raw mut auth, ':' as i32 as ::core::ffi::c_char);
        let mut password: *mut zval = (&raw mut (*(*this_ptr).value.obj).properties_table
            as *mut zval)
            .offset(17 as ::core::ffi::c_int as isize) as *mut zval;
        if zval_get_type(password) as ::core::ffi::c_int == IS_STRING {
            smart_str_append(&raw mut auth, (*password).value.str_0);
        }
        smart_str_0(&raw mut auth);
        let mut buf: *mut zend_string = php_base64_encode(
            &raw mut (*auth.s).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
            (*auth.s).len,
        );
        smart_str_appendl(
            soap_headers,
            b"Proxy-Authorization: Basic \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        smart_str_append(soap_headers, buf);
        smart_str_appendl(
            soap_headers,
            b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        zend_string_release_ex(buf as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        smart_str_free(&raw mut auth);
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn basic_authentication(
    mut this_ptr: *mut zval,
    mut soap_headers: *mut smart_str,
) -> ::core::ffi::c_int {
    let mut login: *mut zval = (&raw mut (*(*this_ptr).value.obj).properties_table
        as *mut zval)
        .offset(10 as ::core::ffi::c_int as isize) as *mut zval;
    let mut use_digest: *mut zval = (&raw mut (*(*this_ptr).value.obj).properties_table
        as *mut zval)
        .offset(12 as ::core::ffi::c_int as isize) as *mut zval;
    if zval_get_type(login) as ::core::ffi::c_int == IS_STRING
        && zval_get_type(use_digest) as ::core::ffi::c_int != IS_TRUE
    {
        let mut auth: smart_str = smart_str {
            s: ::core::ptr::null_mut::<zend_string>(),
            a: 0,
        };
        smart_str_append(&raw mut auth, (*login).value.str_0);
        smart_str_appendc(&raw mut auth, ':' as i32 as ::core::ffi::c_char);
        let mut password: *mut zval = (&raw mut (*(*this_ptr).value.obj).properties_table
            as *mut zval)
            .offset(11 as ::core::ffi::c_int as isize) as *mut zval;
        if zval_get_type(password) as ::core::ffi::c_int == IS_STRING {
            smart_str_append(&raw mut auth, (*password).value.str_0);
        }
        smart_str_0(&raw mut auth);
        let mut buf: *mut zend_string = php_base64_encode(
            &raw mut (*auth.s).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
            (*auth.s).len,
        );
        smart_str_appendl(
            soap_headers,
            b"Authorization: Basic \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        smart_str_append(soap_headers, buf);
        smart_str_appendl(
            soap_headers,
            b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        zend_string_release_ex(buf as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        smart_str_free(&raw mut auth);
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn http_context_add_header(
    mut s: *const ::core::ffi::c_char,
    mut has_authorization: bool,
    mut has_proxy_authorization: bool,
    mut has_cookies: bool,
    mut soap_headers: *mut smart_str,
) {
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut name_len: ::core::ffi::c_int = 0;
    while *s != 0 {
        while *s as ::core::ffi::c_int == ' ' as i32
            || *s as ::core::ffi::c_int == '\t' as i32
            || *s as ::core::ffi::c_int == '\r' as i32
            || *s as ::core::ffi::c_int == '\n' as i32
        {
            s = s.offset(1);
        }
        p = s;
        name_len = -(1 as ::core::ffi::c_int);
        while *p != 0 {
            if *p as ::core::ffi::c_int == ':' as i32 {
                if name_len < 0 as ::core::ffi::c_int {
                    name_len = p.offset_from(s) as ::core::ffi::c_long
                        as ::core::ffi::c_int;
                }
                break;
            } else {
                if *p as ::core::ffi::c_int == ' ' as i32
                    || *p as ::core::ffi::c_int == '\t' as i32
                {
                    if name_len < 0 as ::core::ffi::c_int {
                        name_len = p.offset_from(s) as ::core::ffi::c_long
                            as ::core::ffi::c_int;
                    }
                } else if *p as ::core::ffi::c_int == '\r' as i32
                    || *p as ::core::ffi::c_int == '\n' as i32
                {
                    break;
                }
                p = p.offset(1);
            }
        }
        if *p as ::core::ffi::c_int == ':' as i32 {
            while php_zend_type_core::value_is_nonzero(*p as ::core::ffi::c_int)
                && *p as ::core::ffi::c_int != '\r' as i32
                && *p as ::core::ffi::c_int != '\n' as i32
            {
                p = p.offset(1);
            }
            if (name_len as usize
                != (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                    .wrapping_sub(1 as usize)
                || strncasecmp(
                    s,
                    b"host\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) != 0 as ::core::ffi::c_int)
                && (name_len as usize
                    != (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                        .wrapping_sub(1 as usize)
                    || strncasecmp(
                        s,
                        b"connection\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) != 0 as ::core::ffi::c_int)
                && (name_len as usize
                    != (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                        .wrapping_sub(1 as usize)
                    || strncasecmp(
                        s,
                        b"user-agent\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) != 0 as ::core::ffi::c_int)
                && (name_len as usize
                    != (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                        .wrapping_sub(1 as usize)
                    || strncasecmp(
                        s,
                        b"content-length\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) != 0 as ::core::ffi::c_int)
                && (name_len as usize
                    != (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                        .wrapping_sub(1 as usize)
                    || strncasecmp(
                        s,
                        b"content-type\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) != 0 as ::core::ffi::c_int)
                && (!has_cookies
                    || name_len as usize
                        != (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                            .wrapping_sub(1 as usize)
                    || strncasecmp(
                        s,
                        b"cookie\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) != 0 as ::core::ffi::c_int)
                && (!has_authorization
                    || name_len as usize
                        != (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                            .wrapping_sub(1 as usize)
                    || strncasecmp(
                        s,
                        b"authorization\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) != 0 as ::core::ffi::c_int)
                && (!has_proxy_authorization
                    || name_len as usize
                        != (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                            .wrapping_sub(1 as usize)
                    || strncasecmp(
                        s,
                        b"proxy-authorization\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) != 0 as ::core::ffi::c_int)
            {
                smart_str_appendl(
                    soap_headers,
                    s,
                    p.offset_from(s) as ::core::ffi::c_long as size_t,
                );
                smart_str_appendl(
                    soap_headers,
                    b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
            }
        }
        s = if php_zend_type_core::value_is_nonzero(*p as ::core::ffi::c_int) {
            p.offset(1 as ::core::ffi::c_int as isize)
        } else {
            p
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn http_context_headers(
    mut context: *mut php_stream_context,
    mut has_authorization: bool,
    mut has_proxy_authorization: bool,
    mut has_cookies: bool,
    mut soap_headers: *mut smart_str,
) {
    let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
    if php_zend_type_core::ptr_is_present(context.is_null())
        && {
            tmp = php_stream_context_get_option(
                context,
                b"http\0" as *const u8 as *const ::core::ffi::c_char,
                b"header\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(tmp.is_null())
        }
    {
        if zval_get_type(tmp) as ::core::ffi::c_int == IS_STRING
            && (*(*tmp).value.str_0).len != 0
        {
            http_context_add_header(
                &raw mut (*(*tmp).value.str_0).val as *mut ::core::ffi::c_char,
                has_authorization,
                has_proxy_authorization,
                has_cookies,
                soap_headers,
            );
        } else if zval_get_type(tmp) as ::core::ffi::c_int == IS_ARRAY {
            let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut __ht: *const HashTable = (*tmp).value.arr;
            let mut _count: uint32_t = (*__ht).nNumUsed;
            let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                        .wrapping_mul(
                            (::core::mem::size_of::<Bucket>() as size_t)
                                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                .wrapping_div(HASH_FLAG_PACKED as size_t),
                        ),
                );
            let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
            while php_zend_type_core::value_is_positive(_count) {
                if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0)
                {
                    value = _z;
                    if zval_get_type(value) as ::core::ffi::c_int == IS_STRING
                        && (*(*value).value.str_0).len != 0
                    {
                        http_context_add_header(
                            &raw mut (*(*value).value.str_0).val
                                as *mut ::core::ffi::c_char,
                            has_authorization,
                            has_proxy_authorization,
                            has_cookies,
                            soap_headers,
                        );
                    }
                }
                _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                    as *mut zval;
                _count = _count.wrapping_sub(1);
            }
        }
    }
}
unsafe extern "C" fn http_connect(
    mut this_ptr: *mut zval,
    mut uri: *mut php_uri,
    mut use_ssl: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
    mut use_proxy: *mut ::core::ffi::c_int,
) -> *mut php_stream {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ssl_proxy_peer_name: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut host: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut protocol: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut namelen: zend_long = 0;
    let mut port: ::core::ffi::c_int = 0;
    let mut old_error_reporting: ::core::ffi::c_int = 0;
    let mut tv: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    let mut timeout: *mut timeval = ::core::ptr::null_mut::<timeval>();
    let mut proxy_host: *mut zval = (&raw mut (*(*this_ptr).value.obj).properties_table
        as *mut zval)
        .offset(14 as ::core::ffi::c_int as isize) as *mut zval;
    let mut proxy_port: *mut zval = (&raw mut (*(*this_ptr).value.obj).properties_table
        as *mut zval)
        .offset(15 as ::core::ffi::c_int as isize) as *mut zval;
    if zval_get_type(proxy_host) as ::core::ffi::c_int == IS_STRING
        && zval_get_type(proxy_port) as ::core::ffi::c_int == IS_LONG
    {
        host = &raw mut (*(*proxy_host).value.str_0).val as *mut ::core::ffi::c_char;
        port = (*proxy_port).value.lval as ::core::ffi::c_int;
        *use_proxy = 1 as ::core::ffi::c_int;
    } else {
        host = &raw mut (*(*uri).host).val as *mut ::core::ffi::c_char;
        port = (*uri).port as ::core::ffi::c_int;
    }
    tmp = (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
        .offset(22 as ::core::ffi::c_int as isize) as *mut zval as *mut zval;
    if zval_get_type(tmp) as ::core::ffi::c_int == IS_LONG
        && php_zend_type_core::value_is_positive((*tmp).value.lval)
    {
        tv.tv_sec = (*tmp).value.lval as __time_t;
        tv.tv_usec = 0 as __suseconds_t;
        timeout = &raw mut tv;
    }
    old_error_reporting = executor_globals.error_reporting;
    executor_globals.error_reporting
        &= !(E_WARNING | E_NOTICE | E_USER_WARNING | E_USER_NOTICE);
    if php_zend_type_core::value_is_nonzero(use_ssl) && *use_proxy == 0 {
        tmp = (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
            .offset(26 as ::core::ffi::c_int as isize) as *mut zval as *mut zval;
        if zval_get_type(tmp) as ::core::ffi::c_int == IS_LONG {
            match (*tmp).value.lval {
                0 => {
                    protocol = b"tls\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                }
                1 => {
                    protocol = b"sslv2\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                }
                2 => {
                    protocol = b"sslv3\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                }
                3 => {
                    protocol = b"ssl\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                }
                _ => {
                    protocol = b"ssl\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                }
            }
        } else {
            protocol = b"ssl\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
    } else {
        protocol = b"tcp\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    }
    namelen = zend_spprintf(
        &raw mut name,
        0 as size_t,
        b"%s://%s:%d\0" as *const u8 as *const ::core::ffi::c_char,
        protocol,
        host,
        port,
    ) as zend_long;
    stream = _php_stream_xport_create(
        name,
        namelen as size_t,
        0x8 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int | 2 as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
        timeout,
        context,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    );
    _efree(name as *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_present(stream.is_null()) && *use_proxy != 0 && php_zend_type_core::value_is_nonzero(use_ssl) {
        let mut soap_headers: smart_str = smart_str {
            s: ::core::ptr::null_mut::<zend_string>(),
            a: 0,
        };
        if php_zend_type_core::ptr_is_absent(context.is_null())
            || {
                tmp = php_stream_context_get_option(
                    context,
                    b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                    b"peer_name\0" as *const u8 as *const ::core::ffi::c_char,
                );
                php_zend_type_core::ptr_is_absent(tmp.is_null())
            }
        {
            let mut __z: *mut zval = &raw mut ssl_proxy_peer_name;
            let mut __s: *mut zend_string = (*uri).host;
            (*__z).value.str_0 = __s as *mut zend_string;
            if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            } else {
                zend_gc_addref(&raw mut (*__s).gc);
                (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            }
            php_stream_context_set_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_1 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"peer_name\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut ssl_proxy_peer_name,
            );
            zval_ptr_dtor(&raw mut ssl_proxy_peer_name);
        }
        smart_str_appendl(
            &raw mut soap_headers,
            b"CONNECT \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        smart_str_appends(
            &raw mut soap_headers,
            &raw mut (*(*uri).host).val as *mut ::core::ffi::c_char,
        );
        smart_str_appendc(&raw mut soap_headers, ':' as i32 as ::core::ffi::c_char);
        smart_str_append_unsigned(&raw mut soap_headers, (*uri).port as zend_ulong);
        smart_str_appendl(
            &raw mut soap_headers,
            b" HTTP/1.1\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        smart_str_appendl(
            &raw mut soap_headers,
            b"Host: \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        smart_str_appends(
            &raw mut soap_headers,
            &raw mut (*(*uri).host).val as *mut ::core::ffi::c_char,
        );
        if (*uri).port != 80 as zend_long {
            smart_str_appendc(&raw mut soap_headers, ':' as i32 as ::core::ffi::c_char);
            smart_str_append_unsigned(&raw mut soap_headers, (*uri).port as zend_ulong);
        }
        smart_str_appendl(
            &raw mut soap_headers,
            b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        proxy_authentication(this_ptr, &raw mut soap_headers);
        smart_str_appendl(
            &raw mut soap_headers,
            b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        if _php_stream_write(
            stream,
            &raw mut (*soap_headers.s).val as *mut ::core::ffi::c_char,
            (*soap_headers.s).len,
        ) as size_t != (*soap_headers.s).len
        {
            _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
            stream = ::core::ptr::null_mut::<php_stream>();
        }
        smart_str_free(&raw mut soap_headers);
        if php_zend_type_core::ptr_is_present(stream.is_null()) {
            let mut http_headers: *mut zend_string = get_http_headers(stream);
            if php_zend_type_core::ptr_is_present(http_headers.is_null()) {
                zend_string_free(http_headers as *mut zend_string);
            } else {
                _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                stream = ::core::ptr::null_mut::<php_stream>();
            }
        }
        if php_zend_type_core::ptr_is_present(stream.is_null()) {
            let mut crypto_method: ::core::ffi::c_int = STREAM_CRYPTO_METHOD_SSLv23_CLIENT
                as ::core::ffi::c_int;
            tmp = (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                .offset(26 as ::core::ffi::c_int as isize) as *mut zval as *mut zval;
            if zval_get_type(tmp) as ::core::ffi::c_int == IS_LONG {
                match (*tmp).value.lval {
                    0 => {
                        crypto_method = STREAM_CRYPTO_METHOD_TLS_CLIENT
                            as ::core::ffi::c_int;
                    }
                    1 => {
                        crypto_method = STREAM_CRYPTO_METHOD_SSLv2_CLIENT
                            as ::core::ffi::c_int;
                    }
                    2 => {
                        crypto_method = STREAM_CRYPTO_METHOD_SSLv3_CLIENT
                            as ::core::ffi::c_int;
                    }
                    3 => {
                        crypto_method = STREAM_CRYPTO_METHOD_SSLv23_CLIENT
                            as ::core::ffi::c_int;
                    }
                    _ => {
                        crypto_method = STREAM_CRYPTO_METHOD_TLS_CLIENT
                            as ::core::ffi::c_int;
                    }
                }
            }
            if php_stream_xport_crypto_setup(
                stream,
                crypto_method as php_stream_xport_crypt_method_t,
                ::core::ptr::null_mut::<php_stream>(),
            ) < 0 as ::core::ffi::c_int
                || php_stream_xport_crypto_enable(stream, 1 as ::core::ffi::c_int)
                    < 0 as ::core::ffi::c_int
            {
                _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                stream = ::core::ptr::null_mut::<php_stream>();
            }
        }
    }
    executor_globals.error_reporting = old_error_reporting;
    return stream;
}
unsafe extern "C" fn in_domain(
    mut host: *const zend_string,
    mut domain: *const zend_string,
) -> bool {
    if *(&raw const (*domain).val as *const ::core::ffi::c_char)
        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '.' as i32
    {
        if (*host).len > (*domain).len {
            return strcmp(
                (&raw const (*host).val as *const ::core::ffi::c_char)
                    .offset((*host).len as isize)
                    .offset(-((*domain).len as isize)),
                &raw const (*domain).val as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
        } else {
            return 0 as ::core::ffi::c_int != 0
        }
    } else {
        return zend_string_equals(
            host as *const zend_string,
            domain as *const zend_string,
        )
    };
}
#[no_mangle]
pub unsafe extern "C" fn make_http_soap_request(
    mut this_ptr: *mut zval,
    mut buf: *mut zend_string,
    mut location: *mut zend_string,
    mut soapaction: *mut ::core::ffi::c_char,
    mut soap_version: ::core::ffi::c_int,
    mut uri_parser_class: *mut zend_string,
    mut return_value: *mut zval,
) -> ::core::ffi::c_int {
    let mut client_trace: bool = false;
    let mut digest_0: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut login_0: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut password_0: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut auth_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut current_block: u64;
    let mut request: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut soap_headers: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut soap_headers_z: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut err: size_t = 0;
    let mut uri: *mut php_uri = ::core::ptr::null_mut::<php_uri>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut use_proxy: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut use_ssl: ::core::ffi::c_int = 0;
    let mut http_body: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut content_type: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut http_version: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cookie_itt: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cookie_len: size_t = 0;
    let mut http_close: ::core::ffi::c_int = 0;
    let mut http_headers: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut connection: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut http_1_1: ::core::ffi::c_int = 0;
    let mut http_status: ::core::ffi::c_int = 0;
    let mut content_type_xml: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut redirect_max: zend_long = 20 as zend_long;
    let mut content_encoding: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut http_msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut old_allow_url_fopen: bool = false;
    let mut context: *mut php_stream_context = ::core::ptr::null_mut::<
        php_stream_context,
    >();
    let mut has_authorization: bool = 0 as ::core::ffi::c_int != 0;
    let mut has_proxy_authorization: bool = 0 as ::core::ffi::c_int != 0;
    let mut has_cookies: bool = 0 as ::core::ffi::c_int != 0;
    if php_zend_type_core::ptr_is_absent(this_ptr.is_null()) || zval_get_type(this_ptr) as ::core::ffi::c_int != IS_OBJECT {
        return FALSE;
    }
    request = buf;
    tmp = (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
        .offset(5 as ::core::ffi::c_int as isize) as *mut zval as *mut zval;
    if zval_get_type(tmp) as ::core::ffi::c_int == IS_LONG {
        let mut level: ::core::ffi::c_int = ((*tmp).value.lval & 0xf as zend_long)
            as ::core::ffi::c_int;
        let mut kind: ::core::ffi::c_int = ((*tmp).value.lval
            & SOAP_COMPRESSION_DEFLATE as zend_long) as ::core::ffi::c_int;
        if level > 9 as ::core::ffi::c_int {
            level = 9 as ::core::ffi::c_int;
        }
        if php_zend_type_core::flags_any_set((*tmp).value.lval, SOAP_COMPRESSION_ACCEPT as zend_long) {
            smart_str_appendl(
                &raw mut soap_headers_z,
                b"Accept-Encoding: gzip, deflate\r\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
        }
        if level > 0 as ::core::ffi::c_int {
            let mut func: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut retval: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut params: [zval; 3] = [_zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            }; 3];
            let mut n: ::core::ffi::c_int = 0;
            let mut __z: *mut zval = (&raw mut params as *mut zval)
                .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
            let mut __s: *mut zend_string = buf;
            (*__z).value.str_0 = __s as *mut zend_string;
            if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            } else {
                zend_gc_addref(&raw mut (*__s).gc);
                (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            }
            let mut __z_0: *mut zval = (&raw mut params as *mut zval)
                .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
            (*__z_0).value.lval = level as zend_long;
            (*__z_0).u1.type_info = IS_LONG as uint32_t;
            if kind == SOAP_COMPRESSION_DEFLATE {
                n = 2 as ::core::ffi::c_int;
                let mut _s: *const ::core::ffi::c_char = b"gzcompress\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut __z_1: *mut zval = &raw mut func;
                let mut __s_0: *mut zend_string = zend_string_init(
                    _s,
                    strlen(_s),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_1).value.str_0 = __s_0 as *mut zend_string;
                (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
                smart_str_appendl(
                    &raw mut soap_headers_z,
                    b"Content-Encoding: deflate\r\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
            } else {
                n = 3 as ::core::ffi::c_int;
                let mut _s_0: *const ::core::ffi::c_char = b"gzencode\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut __z_2: *mut zval = &raw mut func;
                let mut __s_1: *mut zend_string = zend_string_init(
                    _s_0,
                    strlen(_s_0),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_2).value.str_0 = __s_1 as *mut zend_string;
                (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
                smart_str_appendl(
                    &raw mut soap_headers_z,
                    b"Content-Encoding: gzip\r\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
                let mut __z_3: *mut zval = (&raw mut params as *mut zval)
                    .offset(2 as ::core::ffi::c_int as isize) as *mut zval;
                (*__z_3).value.lval = 0x1f as zend_long;
                (*__z_3).u1.type_info = IS_LONG as uint32_t;
            }
            if _call_user_function_impl(
                ::core::ptr::null_mut::<::core::ffi::c_void>() as *mut zval,
                &raw mut func,
                &raw mut retval,
                n as uint32_t,
                &raw mut params as *mut zval,
                ::core::ptr::null_mut::<HashTable>(),
            ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
                && zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_STRING
            {
                zval_ptr_dtor(
                    (&raw mut params as *mut zval)
                        .offset(0 as ::core::ffi::c_int as isize) as *mut zval,
                );
                zval_ptr_dtor(&raw mut func);
                request = retval.value.str_0 as *mut zend_string;
            } else {
                zval_ptr_dtor(
                    (&raw mut params as *mut zval)
                        .offset(0 as ::core::ffi::c_int as isize) as *mut zval,
                );
                zval_ptr_dtor(&raw mut func);
                zval_ptr_dtor(&raw mut retval);
                if request != buf {
                    zend_string_release_ex(
                        request as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
                smart_str_free(&raw mut soap_headers_z);
                return FALSE;
            }
        }
    }
    tmp = (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
        .offset(8 as ::core::ffi::c_int as isize) as *mut zval as *mut zval;
    if zval_get_type(tmp) as ::core::ffi::c_int == IS_RESOURCE {
        stream = zend_fetch_resource2_ex(
            tmp,
            b"stream\0" as *const u8 as *const ::core::ffi::c_char,
            php_file_le_stream(),
            php_file_le_pstream(),
        ) as *mut php_stream;
        tmp = (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
            .offset(28 as ::core::ffi::c_int as isize) as *mut zval as *mut zval;
        if zval_get_type(tmp) as ::core::ffi::c_int == IS_LONG {
            use_proxy = (*tmp).value.lval as ::core::ffi::c_int;
        }
    } else {
        stream = ::core::ptr::null_mut::<php_stream>();
    }
    if php_zend_type_core::ptr_is_present(location.is_null())
        && *(&raw mut (*location).val as *mut ::core::ffi::c_char)
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '\0' as i32
    {
        let mut uri_parser: *const php_uri_parser = php_uri_get_parser(uri_parser_class);
        if php_zend_type_core::ptr_is_absent(uri_parser.is_null()) {
            zend_argument_value_error(
                6 as uint32_t,
                b"must be a valid URI parser name\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FALSE;
        }
        uri = php_uri_parse_to_struct(
            uri_parser,
            &raw mut (*location).val as *mut ::core::ffi::c_char,
            (*location).len,
            PHP_URI_COMPONENT_READ_MODE_RAW,
            true_0 != 0,
        );
    }
    tmp = (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
        .offset(23 as ::core::ffi::c_int as isize) as *mut zval as *mut zval;
    if zval_get_type(tmp) as ::core::ffi::c_int == IS_RESOURCE {
        context = (if php_zend_type_core::ptr_is_present(tmp.is_null()) {
            zend_fetch_resource_ex(
                tmp,
                b"Stream-Context\0" as *const u8 as *const ::core::ffi::c_char,
                php_le_stream_context(),
            )
        } else {
            (if 0 as ::core::ffi::c_int != 0 {
                ::core::ptr::null_mut::<php_stream_context>()
            } else if php_zend_type_core::ptr_is_present(file_globals.default_context.is_null()) {
                file_globals.default_context
            } else {
                file_globals.default_context = php_stream_context_alloc();
                file_globals.default_context
            }) as *mut ::core::ffi::c_void
        }) as *mut php_stream_context;
    }
    if php_zend_type_core::ptr_is_present(context.is_null())
        && {
            tmp = php_stream_context_get_option(
                context,
                b"http\0" as *const u8 as *const ::core::ffi::c_char,
                b"max_redirects\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(tmp.is_null())
        }
    {
        if zval_get_type(tmp) as ::core::ffi::c_int != IS_STRING
            || is_numeric_string(
                &raw mut (*(*tmp).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*tmp).value.str_0).len,
                &raw mut redirect_max,
                ::core::ptr::null_mut::<::core::ffi::c_double>(),
                1 as ::core::ffi::c_int != 0,
            ) == 0
        {
            if zval_get_type(tmp) as ::core::ffi::c_int == IS_LONG {
                redirect_max = (*tmp).value.lval;
            }
        }
    }
    loop {
        if php_zend_type_core::ptr_is_absent(uri.is_null()) || php_zend_type_core::ptr_is_absent((*uri).host.is_null()) {
            if php_zend_type_core::ptr_is_present(uri.is_null()) {
                php_uri_struct_free(uri);
            }
            if request != buf {
                zend_string_release_ex(
                    request as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
            }
            add_soap_fault(
                this_ptr,
                b"HTTP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                b"Unable to parse URL\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                ::core::ptr::null_mut::<zval>(),
                soap_lang_en,
            );
            smart_str_free(&raw mut soap_headers_z);
            _efree(http_msg as *mut ::core::ffi::c_void);
            return FALSE;
        }
        use_ssl = 0 as ::core::ffi::c_int;
        if php_zend_type_core::ptr_is_present((*uri).scheme.is_null())
            && zend_string_equals_cstr(
                (*uri).scheme,
                b"https\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as ::core::ffi::c_int != 0
        {
            use_ssl = 1 as ::core::ffi::c_int;
        } else if php_zend_type_core::ptr_is_absent((*uri).scheme.is_null())
            || !zend_string_equals_cstr(
                (*uri).scheme,
                b"http\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
            )
        {
            php_uri_struct_free(uri);
            if request != buf {
                zend_string_release_ex(
                    request as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
            }
            add_soap_fault(
                this_ptr,
                b"HTTP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                b"Unknown protocol. Only http and https are allowed.\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                ::core::ptr::null_mut::<zval>(),
                soap_lang_en,
            );
            smart_str_free(&raw mut soap_headers_z);
            _efree(http_msg as *mut ::core::ffi::c_void);
            return FALSE;
        }
        old_allow_url_fopen = core_globals.allow_url_fopen;
        core_globals.allow_url_fopen = 1 as ::core::ffi::c_int != 0;
        if php_zend_type_core::value_is_nonzero(use_ssl)
            && php_stream_locate_url_wrapper(
                    b"https://\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
                    STREAM_LOCATE_WRAPPERS_ONLY,
                )
                .is_null()
        {
            php_uri_struct_free(uri);
            if request != buf {
                zend_string_release_ex(
                    request as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
            }
            add_soap_fault(
                this_ptr,
                b"HTTP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                b"SSL support is not available in this build\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                ::core::ptr::null_mut::<zval>(),
                soap_lang_en,
            );
            core_globals.allow_url_fopen = old_allow_url_fopen;
            smart_str_free(&raw mut soap_headers_z);
            _efree(http_msg as *mut ::core::ffi::c_void);
            return FALSE;
        }
        if php_zend_type_core::value_is_zero((*uri).port) {
            (*uri).port = (if php_zend_type_core::value_is_nonzero(use_ssl) {
                443 as ::core::ffi::c_int
            } else {
                80 as ::core::ffi::c_int
            }) as zend_long;
        }
        if php_zend_type_core::ptr_is_present(stream.is_null()) {
            let mut orig: *mut php_uri = ::core::ptr::null_mut::<php_uri>();
            tmp = (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                .offset(9 as ::core::ffi::c_int as isize) as *mut zval as *mut zval;
            if !(zval_get_type(tmp) as ::core::ffi::c_int == IS_OBJECT
                && instanceof_function((*(*tmp).value.obj).ce, soap_url_class_entry)
                    as ::core::ffi::c_int != 0
                && {
                    orig = (*soap_url_object_fetch((*tmp).value.obj as *mut zend_object))
                        .uri;
                    php_zend_type_core::ptr_is_present(orig.is_null())
                }
                && (php_zend_type_core::value_is_nonzero(use_proxy) && php_zend_type_core::value_is_zero(use_ssl)
                    || (php_zend_type_core::value_is_nonzero(use_ssl) && php_zend_type_core::ptr_is_present((*orig).scheme.is_null())
                        && zend_string_equals_cstr(
                            (*orig).scheme,
                            b"https\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 6]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as ::core::ffi::c_int != 0
                        || php_zend_type_core::value_is_zero(use_ssl) && php_zend_type_core::ptr_is_absent((*orig).scheme.is_null())
                        || php_zend_type_core::value_is_zero(use_ssl)
                            && !zend_string_equals_cstr(
                                (*orig).scheme,
                                b"https\0" as *const u8 as *const ::core::ffi::c_char,
                                (::core::mem::size_of::<[::core::ffi::c_char; 6]>()
                                    as size_t)
                                    .wrapping_sub(1 as size_t),
                            ))
                        && zend_string_equals((*orig).host, (*uri).host)
                            as ::core::ffi::c_int != 0 && (*orig).port == (*uri).port))
            {
                (*(&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                    .offset(8 as ::core::ffi::c_int as isize))
                    .u1
                    .type_info = IS_NULL as uint32_t;
                _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                convert_to_null(
                    (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                        .offset(9 as ::core::ffi::c_int as isize) as *mut zval,
                );
                (*(&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                    .offset(28 as ::core::ffi::c_int as isize))
                    .u1
                    .type_info = IS_NULL as uint32_t;
                stream = ::core::ptr::null_mut::<php_stream>();
                use_proxy = 0 as ::core::ffi::c_int;
            }
        }
        if php_zend_type_core::ptr_is_present(stream.is_null()) && php_zend_type_core::value_is_nonzero(_php_stream_eof(stream) as ::core::ffi::c_int) {
            (*(&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                .offset(8 as ::core::ffi::c_int as isize))
                .u1
                .type_info = IS_NULL as uint32_t;
            _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
            convert_to_null(
                (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                    .offset(9 as ::core::ffi::c_int as isize) as *mut zval,
            );
            (*(&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                .offset(28 as ::core::ffi::c_int as isize))
                .u1
                .type_info = IS_NULL as uint32_t;
            stream = ::core::ptr::null_mut::<php_stream>();
            use_proxy = 0 as ::core::ffi::c_int;
        }
        if php_zend_type_core::ptr_is_absent(stream.is_null()) {
            stream = http_connect(this_ptr, uri, use_ssl, context, &raw mut use_proxy);
            if php_zend_type_core::ptr_is_present(stream.is_null()) {
                let mut __z_4: *mut zval = (&raw mut (*(*this_ptr).value.obj)
                    .properties_table as *mut zval)
                    .offset(8 as ::core::ffi::c_int as isize) as *mut zval;
                (*__z_4).value.res = (*stream).res;
                (*__z_4).u1.type_info = IS_RESOURCE_EX as uint32_t;
                (*stream).set___exposed(1 as uint16_t as uint16_t);
                let mut __z_5: *mut zval = (&raw mut (*(*this_ptr).value.obj)
                    .properties_table as *mut zval)
                    .offset(28 as ::core::ffi::c_int as isize) as *mut zval;
                (*__z_5).value.lval = use_proxy as zend_long;
                (*__z_5).u1.type_info = IS_LONG as uint32_t;
            } else {
                php_uri_struct_free(uri);
                if request != buf {
                    zend_string_release_ex(
                        request as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
                add_soap_fault(
                    this_ptr,
                    b"HTTP\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    b"Could not connect to host\0" as *const u8
                        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    ::core::ptr::null_mut::<zval>(),
                    soap_lang_en,
                );
                core_globals.allow_url_fopen = old_allow_url_fopen;
                smart_str_free(&raw mut soap_headers_z);
                _efree(http_msg as *mut ::core::ffi::c_void);
                return FALSE;
            }
        }
        core_globals.allow_url_fopen = old_allow_url_fopen;
        client_trace = zval_get_type(
            (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                .offset(4 as ::core::ffi::c_int as isize) as *mut zval,
        ) as ::core::ffi::c_int == IS_TRUE;
        if php_zend_type_core::ptr_is_present(stream.is_null()) {
            let mut cookies: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut login: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut password: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut url_zval: *mut zval = (&raw mut (*(*this_ptr).value.obj)
                .properties_table as *mut zval)
                .offset(9 as ::core::ffi::c_int as isize) as *mut zval;
            if zval_get_type(url_zval) as ::core::ffi::c_int == IS_OBJECT {
                zval_ptr_dtor(url_zval as *mut zval);
            }
            object_init_ex(url_zval, soap_url_class_entry);
            let mut url_obj: *mut soap_url_object = soap_url_object_fetch(
                (*url_zval).value.obj as *mut zend_object,
            );
            (*url_obj).uri = uri;
            if php_zend_type_core::ptr_is_present(context.is_null())
                && {
                    tmp = php_stream_context_get_option(
                        context,
                        b"http\0" as *const u8 as *const ::core::ffi::c_char,
                        b"protocol_version\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    php_zend_type_core::ptr_is_present(tmp.is_null())
                } && zval_get_type(tmp) as ::core::ffi::c_int == IS_DOUBLE
                && (*tmp).value.dval == 1.0f64
            {
                http_1_1 = 0 as ::core::ffi::c_int;
            } else {
                http_1_1 = 1 as ::core::ffi::c_int;
            }
            smart_str_appendl(
                &raw mut soap_headers,
                b"POST \0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            if php_zend_type_core::value_is_nonzero(use_proxy) && php_zend_type_core::value_is_zero(use_ssl) {
                smart_str_appends(
                    &raw mut soap_headers,
                    &raw mut (*(*uri).scheme).val as *mut ::core::ffi::c_char,
                );
                smart_str_appendl(
                    &raw mut soap_headers,
                    b"://\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
                smart_str_appends(
                    &raw mut soap_headers,
                    &raw mut (*(*uri).host).val as *mut ::core::ffi::c_char,
                );
                smart_str_appendc(
                    &raw mut soap_headers,
                    ':' as i32 as ::core::ffi::c_char,
                );
                smart_str_append_unsigned(
                    &raw mut soap_headers,
                    (*uri).port as zend_ulong,
                );
            }
            if php_zend_type_core::ptr_is_present((*uri).path.is_null()) {
                smart_str_appends(
                    &raw mut soap_headers,
                    &raw mut (*(*uri).path).val as *mut ::core::ffi::c_char,
                );
            } else {
                smart_str_appendc(
                    &raw mut soap_headers,
                    '/' as i32 as ::core::ffi::c_char,
                );
            }
            if php_zend_type_core::ptr_is_present((*uri).query.is_null()) {
                smart_str_appendc(
                    &raw mut soap_headers,
                    '?' as i32 as ::core::ffi::c_char,
                );
                smart_str_appends(
                    &raw mut soap_headers,
                    &raw mut (*(*uri).query).val as *mut ::core::ffi::c_char,
                );
            }
            if php_zend_type_core::ptr_is_present((*uri).fragment.is_null()) {
                smart_str_appendc(
                    &raw mut soap_headers,
                    '#' as i32 as ::core::ffi::c_char,
                );
                smart_str_appends(
                    &raw mut soap_headers,
                    &raw mut (*(*uri).fragment).val as *mut ::core::ffi::c_char,
                );
            }
            if php_zend_type_core::value_is_nonzero(http_1_1) {
                smart_str_appendl(
                    &raw mut soap_headers,
                    b" HTTP/1.1\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
            } else {
                smart_str_appendl(
                    &raw mut soap_headers,
                    b" HTTP/1.0\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
            }
            smart_str_appendl(
                &raw mut soap_headers,
                b"Host: \0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            smart_str_appends(
                &raw mut soap_headers,
                &raw mut (*(*uri).host).val as *mut ::core::ffi::c_char,
            );
            if (*uri).port
                != (if php_zend_type_core::value_is_nonzero(use_ssl) {
                    443 as ::core::ffi::c_int
                } else {
                    80 as ::core::ffi::c_int
                }) as zend_long
            {
                smart_str_appendc(
                    &raw mut soap_headers,
                    ':' as i32 as ::core::ffi::c_char,
                );
                smart_str_append_unsigned(
                    &raw mut soap_headers,
                    (*uri).port as zend_ulong,
                );
            }
            if php_zend_type_core::value_is_zero(http_1_1)
                || zval_get_type(
                    (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                        .offset(25 as ::core::ffi::c_int as isize) as *mut zval,
                ) as ::core::ffi::c_int == IS_FALSE
            {
                smart_str_appendl(
                    &raw mut soap_headers,
                    b"\r\nConnection: close\r\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
            } else {
                smart_str_appendl(
                    &raw mut soap_headers,
                    b"\r\nConnection: Keep-Alive\r\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
            }
            tmp = (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                .offset(24 as ::core::ffi::c_int as isize) as *mut zval as *mut zval;
            if zval_get_type(tmp) as ::core::ffi::c_int == IS_STRING {
                if (*(*tmp).value.str_0).len > 0 as size_t {
                    smart_str_appendl(
                        &raw mut soap_headers,
                        b"User-Agent: \0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                    smart_str_appendl(
                        &raw mut soap_headers,
                        &raw mut (*(*tmp).value.str_0).val as *mut ::core::ffi::c_char,
                        (*(*tmp).value.str_0).len,
                    );
                    smart_str_appendl(
                        &raw mut soap_headers,
                        b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                }
            } else if php_zend_type_core::ptr_is_present(context.is_null())
                && {
                    tmp = php_stream_context_get_option(
                        context,
                        b"http\0" as *const u8 as *const ::core::ffi::c_char,
                        b"user_agent\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    php_zend_type_core::ptr_is_present(tmp.is_null())
                } && zval_get_type(tmp) as ::core::ffi::c_int == IS_STRING
            {
                if (*(*tmp).value.str_0).len > 0 as size_t {
                    smart_str_appendl(
                        &raw mut soap_headers,
                        b"User-Agent: \0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                    smart_str_appendl(
                        &raw mut soap_headers,
                        &raw mut (*(*tmp).value.str_0).val as *mut ::core::ffi::c_char,
                        (*(*tmp).value.str_0).len,
                    );
                    smart_str_appendl(
                        &raw mut soap_headers,
                        b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                }
            } else if php_zend_type_core::ptr_is_present(file_globals.user_agent.is_null()) {
                smart_str_appendl(
                    &raw mut soap_headers,
                    b"User-Agent: \0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
                smart_str_appends(&raw mut soap_headers, file_globals.user_agent);
                smart_str_appendl(
                    &raw mut soap_headers,
                    b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
            } else {
                smart_str_appendl(
                    &raw mut soap_headers,
                    b"User-Agent: PHP-SOAP/8.5.15-dev\r\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
            }
            smart_str_append_smart_str(&raw mut soap_headers, &raw mut soap_headers_z);
            if soap_version == SOAP_1_2 {
                if php_zend_type_core::ptr_is_present(context.is_null())
                    && {
                        tmp = php_stream_context_get_option(
                            context,
                            b"http\0" as *const u8 as *const ::core::ffi::c_char,
                            b"content_type\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        php_zend_type_core::ptr_is_present(tmp.is_null())
                    } && zval_get_type(tmp) as ::core::ffi::c_int == IS_STRING
                    && (*(*tmp).value.str_0).len > 0 as size_t
                {
                    smart_str_appendl(
                        &raw mut soap_headers,
                        b"Content-Type: \0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                    smart_str_appendl(
                        &raw mut soap_headers,
                        &raw mut (*(*tmp).value.str_0).val as *mut ::core::ffi::c_char,
                        (*(*tmp).value.str_0).len,
                    );
                } else {
                    smart_str_appendl(
                        &raw mut soap_headers,
                        b"Content-Type: application/soap+xml; charset=utf-8\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 50]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                }
                if php_zend_type_core::ptr_is_present(soapaction.is_null()) {
                    smart_str_appendl(
                        &raw mut soap_headers,
                        b"; action=\"\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                    smart_str_appends(&raw mut soap_headers, soapaction);
                    smart_str_appendl(
                        &raw mut soap_headers,
                        b"\"\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                }
                smart_str_appendl(
                    &raw mut soap_headers,
                    b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
            } else {
                if php_zend_type_core::ptr_is_present(context.is_null())
                    && {
                        tmp = php_stream_context_get_option(
                            context,
                            b"http\0" as *const u8 as *const ::core::ffi::c_char,
                            b"content_type\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        php_zend_type_core::ptr_is_present(tmp.is_null())
                    } && zval_get_type(tmp) as ::core::ffi::c_int == IS_STRING
                    && (*(*tmp).value.str_0).len > 0 as size_t
                {
                    smart_str_appendl(
                        &raw mut soap_headers,
                        b"Content-Type: \0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                    smart_str_appendl(
                        &raw mut soap_headers,
                        &raw mut (*(*tmp).value.str_0).val as *mut ::core::ffi::c_char,
                        (*(*tmp).value.str_0).len,
                    );
                    smart_str_appendl(
                        &raw mut soap_headers,
                        b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                } else {
                    smart_str_appendl(
                        &raw mut soap_headers,
                        b"Content-Type: text/xml; charset=utf-8\r\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 40]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                }
                if php_zend_type_core::ptr_is_present(soapaction.is_null()) {
                    smart_str_appendl(
                        &raw mut soap_headers,
                        b"SOAPAction: \"\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                    smart_str_appends(&raw mut soap_headers, soapaction);
                    smart_str_appendl(
                        &raw mut soap_headers,
                        b"\"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                }
            }
            smart_str_appendl(
                &raw mut soap_headers,
                b"Content-Length: \0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            smart_str_append_long(&raw mut soap_headers, (*request).len as zend_long);
            smart_str_appendl(
                &raw mut soap_headers,
                b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            login = (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                .offset(10 as ::core::ffi::c_int as isize) as *mut zval as *mut zval;
            if zval_get_type(login) as ::core::ffi::c_int == IS_STRING {
                let mut digest: *mut zval = (&raw mut (*(*this_ptr).value.obj)
                    .properties_table as *mut zval)
                    .offset(13 as ::core::ffi::c_int as isize) as *mut zval;
                has_authorization = 1 as ::core::ffi::c_int != 0;
                if zval_get_type(digest) as ::core::ffi::c_int == IS_ARRAY {
                    let mut HA1: [::core::ffi::c_char; 33] = [0; 33];
                    let mut HA2: [::core::ffi::c_char; 33] = [0; 33];
                    let mut response: [::core::ffi::c_char; 33] = [0; 33];
                    let mut cnonce: [::core::ffi::c_char; 33] = [0; 33];
                    let mut nc: [::core::ffi::c_char; 9] = [0; 9];
                    let mut nonce: [::core::ffi::c_uchar; 16] = [0; 16];
                    let mut md5ctx: PHP_MD5_CTX = PHP_MD5_CTX {
                        lo: 0,
                        hi: 0,
                        a: 0,
                        b: 0,
                        c: 0,
                        d: 0,
                        buffer: [0; 64],
                        block: [0; 16],
                    };
                    let mut hash: [::core::ffi::c_uchar; 16] = [0; 16];
                    if (php_random_bytes_throw(
                        &raw mut nonce as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<[::core::ffi::c_uchar; 16]>() as size_t,
                    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        (*(&raw mut (*(*this_ptr).value.obj).properties_table
                            as *mut zval)
                            .offset(8 as ::core::ffi::c_int as isize))
                            .u1
                            .type_info = IS_NULL as uint32_t;
                        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                        convert_to_null(
                            (&raw mut (*(*this_ptr).value.obj).properties_table
                                as *mut zval)
                                .offset(9 as ::core::ffi::c_int as isize) as *mut zval,
                        );
                        (*(&raw mut (*(*this_ptr).value.obj).properties_table
                            as *mut zval)
                            .offset(28 as ::core::ffi::c_int as isize))
                            .u1
                            .type_info = IS_NULL as uint32_t;
                        smart_str_free(&raw mut soap_headers_z);
                        smart_str_free(&raw mut soap_headers);
                        _efree(http_msg as *mut ::core::ffi::c_void);
                        return FALSE;
                    }
                    php_hash_bin2hex(
                        &raw mut cnonce as *mut ::core::ffi::c_char,
                        &raw mut nonce as *mut ::core::ffi::c_uchar,
                        ::core::mem::size_of::<[::core::ffi::c_uchar; 16]>() as size_t,
                    );
                    cnonce[32 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_char;
                    tmp = zend_hash_str_find(
                        (*digest).value.arr,
                        b"nc\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(tmp.is_null())
                        && zval_get_type(tmp) as ::core::ffi::c_int == IS_LONG
                    {
                        (*tmp).value.lval += 1;
                        ap_php_snprintf(
                            &raw mut nc as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                            b"%08ld\0" as *const u8 as *const ::core::ffi::c_char,
                            (*tmp).value.lval,
                        );
                    } else {
                        add_assoc_long(
                            digest,
                            b"nc\0" as *const u8 as *const ::core::ffi::c_char,
                            1 as zend_long,
                        );
                        strcpy(
                            &raw mut nc as *mut ::core::ffi::c_char,
                            b"00000001\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    PHP_MD5InitArgs(
                        &raw mut md5ctx,
                        ::core::ptr::null_mut::<HashTable>(),
                    );
                    PHP_MD5Update(
                        &raw mut md5ctx,
                        &raw mut (*(*login).value.str_0).val as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                        (*(*login).value.str_0).len,
                    );
                    PHP_MD5Update(
                        &raw mut md5ctx,
                        b":\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                        1 as size_t,
                    );
                    tmp = zend_hash_str_find(
                        (*digest).value.arr,
                        b"realm\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(tmp.is_null())
                        && zval_get_type(tmp) as ::core::ffi::c_int == IS_STRING
                    {
                        PHP_MD5Update(
                            &raw mut md5ctx,
                            &raw mut (*(*tmp).value.str_0).val
                                as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar
                                as *const ::core::ffi::c_void,
                            (*(*tmp).value.str_0).len,
                        );
                    }
                    PHP_MD5Update(
                        &raw mut md5ctx,
                        b":\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                        1 as size_t,
                    );
                    password = (&raw mut (*(*this_ptr).value.obj).properties_table
                        as *mut zval)
                        .offset(11 as ::core::ffi::c_int as isize) as *mut zval
                        as *mut zval;
                    if zval_get_type(password) as ::core::ffi::c_int == IS_STRING {
                        PHP_MD5Update(
                            &raw mut md5ctx,
                            &raw mut (*(*password).value.str_0).val
                                as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar
                                as *const ::core::ffi::c_void,
                            (*(*password).value.str_0).len,
                        );
                    }
                    PHP_MD5Final(
                        &raw mut hash as *mut ::core::ffi::c_uchar,
                        &raw mut md5ctx,
                    );
                    make_digest(
                        &raw mut HA1 as *mut ::core::ffi::c_char,
                        &raw mut hash as *mut ::core::ffi::c_uchar,
                    );
                    tmp = zend_hash_str_find(
                        (*digest).value.arr,
                        b"algorithm\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(tmp.is_null())
                        && zval_get_type(tmp) as ::core::ffi::c_int == IS_STRING
                        && (*(*tmp).value.str_0).len
                            == (::core::mem::size_of::<[::core::ffi::c_char; 9]>()
                                as usize)
                                .wrapping_sub(1 as usize)
                        && strcasecmp(
                            &raw mut (*(*tmp).value.str_0).val
                                as *mut ::core::ffi::c_char,
                            b"md5-sess\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0 as ::core::ffi::c_int
                    {
                        PHP_MD5InitArgs(
                            &raw mut md5ctx,
                            ::core::ptr::null_mut::<HashTable>(),
                        );
                        PHP_MD5Update(
                            &raw mut md5ctx,
                            &raw mut HA1 as *mut ::core::ffi::c_char
                                as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                            32 as size_t,
                        );
                        PHP_MD5Update(
                            &raw mut md5ctx,
                            b":\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                            1 as size_t,
                        );
                        tmp = zend_hash_str_find(
                            (*digest).value.arr,
                            b"nonce\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 6]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_present(tmp.is_null())
                            && zval_get_type(tmp) as ::core::ffi::c_int == IS_STRING
                        {
                            PHP_MD5Update(
                                &raw mut md5ctx,
                                &raw mut (*(*tmp).value.str_0).val
                                    as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar
                                    as *const ::core::ffi::c_void,
                                (*(*tmp).value.str_0).len,
                            );
                        }
                        PHP_MD5Update(
                            &raw mut md5ctx,
                            b":\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                            1 as size_t,
                        );
                        PHP_MD5Update(
                            &raw mut md5ctx,
                            &raw mut cnonce as *mut ::core::ffi::c_char
                                as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                            8 as size_t,
                        );
                        PHP_MD5Final(
                            &raw mut hash as *mut ::core::ffi::c_uchar,
                            &raw mut md5ctx,
                        );
                        make_digest(
                            &raw mut HA1 as *mut ::core::ffi::c_char,
                            &raw mut hash as *mut ::core::ffi::c_uchar,
                        );
                    }
                    PHP_MD5InitArgs(
                        &raw mut md5ctx,
                        ::core::ptr::null_mut::<HashTable>(),
                    );
                    PHP_MD5Update(
                        &raw mut md5ctx,
                        b"POST:\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                    if php_zend_type_core::ptr_is_present((*uri).path.is_null()) {
                        PHP_MD5Update(
                            &raw mut md5ctx,
                            &raw mut (*(*uri).path).val as *mut ::core::ffi::c_char
                                as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                            (*(*uri).path).len,
                        );
                    } else {
                        PHP_MD5Update(
                            &raw mut md5ctx,
                            b"/\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                            1 as size_t,
                        );
                    }
                    if php_zend_type_core::ptr_is_present((*uri).query.is_null()) {
                        PHP_MD5Update(
                            &raw mut md5ctx,
                            b"?\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                            1 as size_t,
                        );
                        PHP_MD5Update(
                            &raw mut md5ctx,
                            &raw mut (*(*uri).query).val as *mut ::core::ffi::c_char
                                as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                            (*(*uri).query).len,
                        );
                    }
                    PHP_MD5Final(
                        &raw mut hash as *mut ::core::ffi::c_uchar,
                        &raw mut md5ctx,
                    );
                    make_digest(
                        &raw mut HA2 as *mut ::core::ffi::c_char,
                        &raw mut hash as *mut ::core::ffi::c_uchar,
                    );
                    PHP_MD5InitArgs(
                        &raw mut md5ctx,
                        ::core::ptr::null_mut::<HashTable>(),
                    );
                    PHP_MD5Update(
                        &raw mut md5ctx,
                        &raw mut HA1 as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                        32 as size_t,
                    );
                    PHP_MD5Update(
                        &raw mut md5ctx,
                        b":\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                        1 as size_t,
                    );
                    tmp = zend_hash_str_find(
                        (*digest).value.arr,
                        b"nonce\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(tmp.is_null())
                        && zval_get_type(tmp) as ::core::ffi::c_int == IS_STRING
                    {
                        PHP_MD5Update(
                            &raw mut md5ctx,
                            &raw mut (*(*tmp).value.str_0).val
                                as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar
                                as *const ::core::ffi::c_void,
                            (*(*tmp).value.str_0).len,
                        );
                    }
                    PHP_MD5Update(
                        &raw mut md5ctx,
                        b":\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                        1 as size_t,
                    );
                    tmp = zend_hash_str_find(
                        (*digest).value.arr,
                        b"qop\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(tmp.is_null())
                        && zval_get_type(tmp) as ::core::ffi::c_int == IS_STRING
                    {
                        PHP_MD5Update(
                            &raw mut md5ctx,
                            &raw mut nc as *mut ::core::ffi::c_char
                                as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                            8 as size_t,
                        );
                        PHP_MD5Update(
                            &raw mut md5ctx,
                            b":\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                            1 as size_t,
                        );
                        PHP_MD5Update(
                            &raw mut md5ctx,
                            &raw mut cnonce as *mut ::core::ffi::c_char
                                as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                            8 as size_t,
                        );
                        PHP_MD5Update(
                            &raw mut md5ctx,
                            b":\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                            1 as size_t,
                        );
                        PHP_MD5Update(
                            &raw mut md5ctx,
                            b"auth\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                            (::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        );
                        PHP_MD5Update(
                            &raw mut md5ctx,
                            b":\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                            1 as size_t,
                        );
                    }
                    PHP_MD5Update(
                        &raw mut md5ctx,
                        &raw mut HA2 as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                        32 as size_t,
                    );
                    PHP_MD5Final(
                        &raw mut hash as *mut ::core::ffi::c_uchar,
                        &raw mut md5ctx,
                    );
                    make_digest(
                        &raw mut response as *mut ::core::ffi::c_char,
                        &raw mut hash as *mut ::core::ffi::c_uchar,
                    );
                    smart_str_appendl(
                        &raw mut soap_headers,
                        b"Authorization: Digest username=\"\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                    smart_str_appendl(
                        &raw mut soap_headers,
                        &raw mut (*(*login).value.str_0).val as *mut ::core::ffi::c_char,
                        (*(*login).value.str_0).len,
                    );
                    tmp = zend_hash_str_find(
                        (*digest).value.arr,
                        b"realm\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(tmp.is_null())
                        && zval_get_type(tmp) as ::core::ffi::c_int == IS_STRING
                    {
                        smart_str_appendl(
                            &raw mut soap_headers,
                            b"\", realm=\"\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 11]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        );
                        smart_str_appendl(
                            &raw mut soap_headers,
                            &raw mut (*(*tmp).value.str_0).val
                                as *mut ::core::ffi::c_char,
                            (*(*tmp).value.str_0).len,
                        );
                    }
                    tmp = zend_hash_str_find(
                        (*digest).value.arr,
                        b"nonce\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(tmp.is_null())
                        && zval_get_type(tmp) as ::core::ffi::c_int == IS_STRING
                    {
                        smart_str_appendl(
                            &raw mut soap_headers,
                            b"\", nonce=\"\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 11]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        );
                        smart_str_appendl(
                            &raw mut soap_headers,
                            &raw mut (*(*tmp).value.str_0).val
                                as *mut ::core::ffi::c_char,
                            (*(*tmp).value.str_0).len,
                        );
                    }
                    smart_str_appendl(
                        &raw mut soap_headers,
                        b"\", uri=\"\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                    if php_zend_type_core::ptr_is_present((*uri).path.is_null()) {
                        smart_str_appends(
                            &raw mut soap_headers,
                            &raw mut (*(*uri).path).val as *mut ::core::ffi::c_char,
                        );
                    } else {
                        smart_str_appendc(
                            &raw mut soap_headers,
                            '/' as i32 as ::core::ffi::c_char,
                        );
                    }
                    if php_zend_type_core::ptr_is_present((*uri).query.is_null()) {
                        smart_str_appendc(
                            &raw mut soap_headers,
                            '?' as i32 as ::core::ffi::c_char,
                        );
                        smart_str_appends(
                            &raw mut soap_headers,
                            &raw mut (*(*uri).query).val as *mut ::core::ffi::c_char,
                        );
                    }
                    if php_zend_type_core::ptr_is_present((*uri).fragment.is_null()) {
                        smart_str_appendc(
                            &raw mut soap_headers,
                            '#' as i32 as ::core::ffi::c_char,
                        );
                        smart_str_appends(
                            &raw mut soap_headers,
                            &raw mut (*(*uri).fragment).val as *mut ::core::ffi::c_char,
                        );
                    }
                    tmp = zend_hash_str_find(
                        (*digest).value.arr,
                        b"qop\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(tmp.is_null())
                        && zval_get_type(tmp) as ::core::ffi::c_int == IS_STRING
                    {
                        smart_str_appendl(
                            &raw mut soap_headers,
                            b"\", qop=auth\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        );
                        smart_str_appendl(
                            &raw mut soap_headers,
                            b", nc=\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 6]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        );
                        smart_str_appendl(
                            &raw mut soap_headers,
                            &raw mut nc as *mut ::core::ffi::c_char,
                            8 as size_t,
                        );
                        smart_str_appendl(
                            &raw mut soap_headers,
                            b", cnonce=\"\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 11]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        );
                        smart_str_appendl(
                            &raw mut soap_headers,
                            &raw mut cnonce as *mut ::core::ffi::c_char,
                            8 as size_t,
                        );
                    }
                    smart_str_appendl(
                        &raw mut soap_headers,
                        b"\", response=\"\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                    smart_str_appendl(
                        &raw mut soap_headers,
                        &raw mut response as *mut ::core::ffi::c_char,
                        32 as size_t,
                    );
                    tmp = zend_hash_str_find(
                        (*digest).value.arr,
                        b"opaque\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(tmp.is_null())
                        && zval_get_type(tmp) as ::core::ffi::c_int == IS_STRING
                    {
                        smart_str_appendl(
                            &raw mut soap_headers,
                            b"\", opaque=\"\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        );
                        smart_str_appendl(
                            &raw mut soap_headers,
                            &raw mut (*(*tmp).value.str_0).val
                                as *mut ::core::ffi::c_char,
                            (*(*tmp).value.str_0).len,
                        );
                    }
                    tmp = zend_hash_str_find(
                        (*digest).value.arr,
                        b"algorithm\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(tmp.is_null())
                        && zval_get_type(tmp) as ::core::ffi::c_int == IS_STRING
                    {
                        smart_str_appendl(
                            &raw mut soap_headers,
                            b"\", algorithm=\"\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 15]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        );
                        smart_str_appendl(
                            &raw mut soap_headers,
                            &raw mut (*(*tmp).value.str_0).val
                                as *mut ::core::ffi::c_char,
                            (*(*tmp).value.str_0).len,
                        );
                    }
                    smart_str_appendl(
                        &raw mut soap_headers,
                        b"\"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                } else {
                    let mut buf_0: *mut zend_string = ::core::ptr::null_mut::<
                        zend_string,
                    >();
                    let mut auth: smart_str = smart_str {
                        s: ::core::ptr::null_mut::<zend_string>(),
                        a: 0,
                    };
                    smart_str_append(&raw mut auth, (*login).value.str_0);
                    smart_str_appendc(&raw mut auth, ':' as i32 as ::core::ffi::c_char);
                    password = (&raw mut (*(*this_ptr).value.obj).properties_table
                        as *mut zval)
                        .offset(11 as ::core::ffi::c_int as isize) as *mut zval
                        as *mut zval;
                    if zval_get_type(password) as ::core::ffi::c_int == IS_STRING {
                        smart_str_append(&raw mut auth, (*password).value.str_0);
                    }
                    smart_str_0(&raw mut auth);
                    buf_0 = php_base64_encode(
                        &raw mut (*auth.s).val as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_uchar,
                        (*auth.s).len,
                    );
                    smart_str_appendl(
                        &raw mut soap_headers,
                        b"Authorization: Basic \0" as *const u8
                            as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                    smart_str_append(&raw mut soap_headers, buf_0);
                    smart_str_appendl(
                        &raw mut soap_headers,
                        b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                    zend_string_release_ex(
                        buf_0 as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    smart_str_free(&raw mut auth);
                }
            }
            if php_zend_type_core::value_is_nonzero(use_proxy) && php_zend_type_core::value_is_zero(use_ssl) {
                has_proxy_authorization = proxy_authentication(
                    this_ptr,
                    &raw mut soap_headers,
                ) != 0;
            }
            cookies = (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                .offset(29 as ::core::ffi::c_int as isize) as *mut zval as *mut zval;
            if zend_hash_num_elements((*cookies).value.arr) != 0 as uint32_t
                && !(php_zend_type_core::flags_any_set((*(*cookies).value.arr).u.flags, HASH_FLAG_PACKED as uint32_t))
            {
                let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
                let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                has_cookies = 1 as ::core::ffi::c_int != 0;
                let mut first_cookie: bool = true_0 != 0;
                smart_str_appendl(
                    &raw mut soap_headers,
                    b"Cookie: \0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
                let mut __ht: *const HashTable = (*cookies).value.arr;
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
                    if 0 as ::core::ffi::c_int != 0
                        && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z = (*_z).value.zv as *mut zval;
                    }
                    if !((zval_get_type(_z) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        key = (*_p).key as *mut zend_string;
                        data = _z;
                        if php_zend_type_core::ptr_is_present(key.is_null())
                            && zval_get_type(data) as ::core::ffi::c_int == IS_ARRAY
                        {
                            let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
                            value = zend_hash_index_find(
                                (*data).value.arr,
                                0 as zend_ulong,
                            ) as *mut zval;
                            if php_zend_type_core::ptr_is_present(value.is_null())
                                && zval_get_type(value) as ::core::ffi::c_int == IS_STRING
                            {
                                let mut tmp_0: *mut zval = ::core::ptr::null_mut::<zval>();
                                tmp_0 = zend_hash_index_find(
                                    (*data).value.arr,
                                    1 as zend_ulong,
                                ) as *mut zval;
                                if (php_zend_type_core::ptr_is_absent(tmp_0.is_null())
                                    || zval_get_type(tmp_0) as ::core::ffi::c_int != IS_STRING
                                    || strncmp(
                                        (if php_zend_type_core::ptr_is_present((*uri).path.is_null()) {
                                            &raw mut (*(*uri).path).val as *mut ::core::ffi::c_char
                                                as *const ::core::ffi::c_char
                                        } else {
                                            b"/\0" as *const u8 as *const ::core::ffi::c_char
                                        }),
                                        &raw mut (*(*tmp_0).value.str_0).val
                                            as *mut ::core::ffi::c_char,
                                        (*(*tmp_0).value.str_0).len,
                                    ) == 0 as ::core::ffi::c_int)
                                    && {
                                        tmp_0 = zend_hash_index_find(
                                            (*data).value.arr,
                                            2 as zend_ulong,
                                        ) as *mut zval;
                                        php_zend_type_core::ptr_is_absent(tmp_0.is_null())
                                            || zval_get_type(tmp_0) as ::core::ffi::c_int != IS_STRING
                                            || in_domain((*uri).host, (*tmp_0).value.str_0)
                                                as ::core::ffi::c_int != 0
                                    }
                                    && (php_zend_type_core::value_is_nonzero(use_ssl)
                                        || {
                                            tmp_0 = zend_hash_index_find(
                                                (*data).value.arr,
                                                3 as zend_ulong,
                                            ) as *mut zval;
                                            php_zend_type_core::ptr_is_absent(tmp_0.is_null())
                                        })
                                {
                                    if !first_cookie {
                                        smart_str_appends(
                                            &raw mut soap_headers,
                                            b"; \0" as *const u8 as *const ::core::ffi::c_char,
                                        );
                                    }
                                    first_cookie = false_0 != 0;
                                    smart_str_append(&raw mut soap_headers, key);
                                    smart_str_appendc(
                                        &raw mut soap_headers,
                                        '=' as i32 as ::core::ffi::c_char,
                                    );
                                    smart_str_append(
                                        &raw mut soap_headers,
                                        (*value).value.str_0,
                                    );
                                }
                            }
                        }
                    }
                    _p = _p.offset(1);
                }
                smart_str_appendl(
                    &raw mut soap_headers,
                    b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
            }
            http_context_headers(
                context,
                has_authorization,
                has_proxy_authorization,
                has_cookies,
                &raw mut soap_headers,
            );
            smart_str_appendl(
                &raw mut soap_headers,
                b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            smart_str_0(&raw mut soap_headers);
            if client_trace {
                zval_ptr_dtor(
                    (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                        .offset(34 as ::core::ffi::c_int as isize) as *mut zval,
                );
                let mut __z_6: *mut zval = (&raw mut (*(*this_ptr).value.obj)
                    .properties_table as *mut zval)
                    .offset(34 as ::core::ffi::c_int as isize) as *mut zval;
                let mut __s_2: *mut zend_string = zend_string_init(
                    &raw mut (*soap_headers.s).val as *mut ::core::ffi::c_char,
                    (*soap_headers.s).len,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_6).value.str_0 = __s_2 as *mut zend_string;
                (*__z_6).u1.type_info = IS_STRING_EX as uint32_t;
            }
            smart_str_appendl(
                &raw mut soap_headers,
                &raw mut (*request).val as *mut ::core::ffi::c_char,
                (*request).len,
            );
            smart_str_0(&raw mut soap_headers);
            err = _php_stream_write(
                stream,
                &raw mut (*soap_headers.s).val as *mut ::core::ffi::c_char,
                (*soap_headers.s).len,
            ) as size_t;
            if err != (*soap_headers.s).len {
                if request != buf {
                    zend_string_release_ex(
                        request as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
                (*(&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                    .offset(8 as ::core::ffi::c_int as isize))
                    .u1
                    .type_info = IS_NULL as uint32_t;
                _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                convert_to_null(
                    (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                        .offset(9 as ::core::ffi::c_int as isize) as *mut zval,
                );
                (*(&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                    .offset(28 as ::core::ffi::c_int as isize))
                    .u1
                    .type_info = IS_NULL as uint32_t;
                add_soap_fault(
                    this_ptr,
                    b"HTTP\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    b"Failed Sending HTTP SOAP request\0" as *const u8
                        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    ::core::ptr::null_mut::<zval>(),
                    soap_lang_en,
                );
                smart_str_free(&raw mut soap_headers_z);
                _efree(http_msg as *mut ::core::ffi::c_void);
                return FALSE;
            }
            smart_str_free(&raw mut soap_headers);
        } else {
            add_soap_fault(
                this_ptr,
                b"HTTP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                b"Failed to create stream??\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                ::core::ptr::null_mut::<zval>(),
                soap_lang_en,
            );
            smart_str_free(&raw mut soap_headers_z);
            _efree(http_msg as *mut ::core::ffi::c_void);
            return FALSE;
        }
        http_headers = ::core::ptr::null_mut::<zend_string>();
        if php_zend_type_core::ptr_is_present(return_value.is_null()) || php_zend_type_core::value_is_nonzero(client_trace as ::core::ffi::c_int) {
            loop {
                http_headers = get_http_headers(stream);
                if php_zend_type_core::ptr_is_absent(http_headers.is_null()) {
                    if request != buf {
                        zend_string_release_ex(
                            request as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                    }
                    (*(&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                        .offset(8 as ::core::ffi::c_int as isize))
                        .u1
                        .type_info = IS_NULL as uint32_t;
                    _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                    (*(&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                        .offset(28 as ::core::ffi::c_int as isize))
                        .u1
                        .type_info = IS_NULL as uint32_t;
                    add_soap_fault(
                        this_ptr,
                        b"HTTP\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        b"Error Fetching http headers\0" as *const u8
                            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        ::core::ptr::null_mut::<zval>(),
                        soap_lang_en,
                    );
                    smart_str_free(&raw mut soap_headers_z);
                    _efree(http_msg as *mut ::core::ffi::c_void);
                    return FALSE;
                }
                if client_trace {
                    zval_ptr_dtor(
                        (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                            .offset(35 as ::core::ffi::c_int as isize) as *mut zval,
                    );
                    let mut __z_7: *mut zval = (&raw mut (*(*this_ptr).value.obj)
                        .properties_table as *mut zval)
                        .offset(35 as ::core::ffi::c_int as isize) as *mut zval;
                    let mut __s_3: *mut zend_string = http_headers;
                    (*__z_7).value.str_0 = __s_3 as *mut zend_string;
                    if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_3).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                    {
                        (*__z_7).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                    } else {
                        zend_gc_addref(&raw mut (*__s_3).gc);
                        (*__z_7).u1.type_info = IS_STRING_EX as uint32_t;
                    }
                }
                http_1_1 = 0 as ::core::ffi::c_int;
                http_status = 0 as ::core::ffi::c_int;
                http_version = get_http_header_value(
                    &raw mut (*http_headers).val as *mut ::core::ffi::c_char,
                    b"HTTP/\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                );
                if php_zend_type_core::ptr_is_present(http_version.is_null()) {
                    let mut tmp_1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    if strncmp(
                        http_version,
                        b"1.1\0" as *const u8 as *const ::core::ffi::c_char,
                        3 as size_t,
                    ) == 0
                    {
                        http_1_1 = 1 as ::core::ffi::c_int;
                    }
                    tmp_1 = strstr(
                        http_version,
                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    if php_zend_type_core::ptr_is_present(tmp_1.is_null()) {
                        tmp_1 = tmp_1.offset(1);
                        http_status = atoi(tmp_1);
                        tmp_1 = strstr(
                            tmp_1,
                            b" \0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        if php_zend_type_core::ptr_is_present(tmp_1.is_null()) {
                            tmp_1 = tmp_1.offset(1);
                            if php_zend_type_core::ptr_is_present(http_msg.is_null()) {
                                _efree(http_msg as *mut ::core::ffi::c_void);
                            }
                            http_msg = _estrdup(tmp_1);
                        }
                    }
                    _efree(http_version as *mut ::core::ffi::c_void);
                    if http_status == 100 as ::core::ffi::c_int {
                        zend_string_release_ex(
                            http_headers as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                    }
                }
                if !(http_status == 100 as ::core::ffi::c_int) {
                    break;
                }
            }
        }
        if php_zend_type_core::ptr_is_absent(return_value.is_null()) {
            if request != buf {
                zend_string_release_ex(
                    request as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
            }
            (*(&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                .offset(8 as ::core::ffi::c_int as isize))
                .u1
                .type_info = IS_NULL as uint32_t;
            _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
            if php_zend_type_core::ptr_is_present(http_headers.is_null()) {
                zend_string_release_ex(
                    http_headers as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
            }
            (*(&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                .offset(28 as ::core::ffi::c_int as isize))
                .u1
                .type_info = IS_NULL as uint32_t;
            if php_zend_type_core::ptr_is_present(http_msg.is_null()) {
                _efree(http_msg as *mut ::core::ffi::c_void);
            }
            smart_str_free(&raw mut soap_headers_z);
            return true_0;
        }
        cookie_itt = &raw mut (*http_headers).val as *mut ::core::ffi::c_char;
        loop {
            cookie_itt = get_http_header_value_nodup(
                cookie_itt,
                b"Set-Cookie:\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                &raw mut cookie_len,
            );
            if php_zend_type_core::ptr_is_absent(cookie_itt.is_null()) {
                break;
            }
            let mut cookies_0: *mut zval = (&raw mut (*(*this_ptr).value.obj)
                .properties_table as *mut zval)
                .offset(29 as ::core::ffi::c_int as isize) as *mut zval;
            let mut __zv: *mut zval = cookies_0;
            let mut _arr: *mut zend_array = (*__zv).value.arr as *mut zend_array;
            if (zend_gc_refcount(&raw mut (*_arr).gc) > 1 as uint32_t)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                let mut __arr: *mut zend_array = zend_array_dup(_arr) as *mut zend_array;
                let mut __z_8: *mut zval = __zv;
                (*__z_8).value.arr = __arr as *mut zend_array;
                (*__z_8).u1.type_info = IS_ARRAY_EX as uint32_t;
                zend_gc_try_delref(&raw mut (*_arr).gc);
            }
            let mut cookie: *mut ::core::ffi::c_char = _estrndup(cookie_itt, cookie_len);
            let mut eqpos: *mut ::core::ffi::c_char = strstr(
                cookie,
                b"=\0" as *const u8 as *const ::core::ffi::c_char,
            );
            let mut sempos: *mut ::core::ffi::c_char = strstr(
                cookie,
                b";\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(eqpos.is_null()) && (php_zend_type_core::ptr_is_absent(sempos.is_null()) || sempos > eqpos) {
                let mut name: smart_str = smart_str {
                    s: ::core::ptr::null_mut::<zend_string>(),
                    a: 0,
                };
                let mut zcookie: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut cookie_value_len: size_t = 0;
                if php_zend_type_core::ptr_is_present(sempos.is_null()) {
                    cookie_value_len = sempos
                        .offset_from(eqpos.offset(1 as ::core::ffi::c_int as isize))
                        as ::core::ffi::c_long as size_t;
                } else {
                    cookie_value_len = strlen(cookie)
                        .wrapping_sub(
                            eqpos.offset_from(cookie) as ::core::ffi::c_long as size_t,
                        )
                        .wrapping_sub(1 as size_t);
                }
                smart_str_appendl(
                    &raw mut name,
                    cookie,
                    eqpos.offset_from(cookie) as ::core::ffi::c_long as size_t,
                );
                smart_str_0(&raw mut name);
                let mut __arr_0: *mut zend_array = if 0 != 0 {
                    if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                };
                let mut __z_9: *mut zval = &raw mut zcookie;
                (*__z_9).value.arr = __arr_0 as *mut zend_array;
                (*__z_9).u1.type_info = IS_ARRAY_EX as uint32_t;
                add_index_stringl(
                    &raw mut zcookie,
                    0 as zend_ulong,
                    eqpos.offset(1 as ::core::ffi::c_int as isize),
                    cookie_value_len,
                );
                if php_zend_type_core::ptr_is_present(sempos.is_null()) {
                    let mut options: *mut ::core::ffi::c_char = sempos
                        .offset(1 as ::core::ffi::c_int as isize);
                    while *options != 0 {
                        while *options as ::core::ffi::c_int == ' ' as i32 {
                            options = options.offset(1);
                        }
                        sempos = strstr(
                            options,
                            b";\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        if strstr(
                            options,
                            b"path=\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == options
                        {
                            eqpos = options
                                .offset(
                                    ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize
                                        as isize,
                                )
                                .offset(-(1 as ::core::ffi::c_int as isize));
                            add_index_stringl(
                                &raw mut zcookie,
                                1 as zend_ulong,
                                eqpos,
                                if php_zend_type_core::ptr_is_present(sempos.is_null()) {
                                    sempos.offset_from(eqpos) as ::core::ffi::c_long as size_t
                                } else {
                                    strlen(eqpos)
                                },
                            );
                        } else if strstr(
                            options,
                            b"domain=\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == options
                        {
                            eqpos = options
                                .offset(
                                    ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize
                                        as isize,
                                )
                                .offset(-(1 as ::core::ffi::c_int as isize));
                            add_index_stringl(
                                &raw mut zcookie,
                                2 as zend_ulong,
                                eqpos,
                                if php_zend_type_core::ptr_is_present(sempos.is_null()) {
                                    sempos.offset_from(eqpos) as ::core::ffi::c_long as size_t
                                } else {
                                    strlen(eqpos)
                                },
                            );
                        } else if strstr(
                            options,
                            b"secure\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == options
                        {
                            add_index_bool(
                                &raw mut zcookie,
                                3 as zend_ulong,
                                1 as ::core::ffi::c_int != 0,
                            );
                        }
                        if php_zend_type_core::ptr_is_absent(sempos.is_null()) {
                            break;
                        }
                        options = sempos.offset(1 as ::core::ffi::c_int as isize);
                    }
                }
                if !zend_hash_index_exists(zcookie.value.arr, 1 as zend_ulong) {
                    let mut t: *mut ::core::ffi::c_char = (if php_zend_type_core::ptr_is_present((*uri).path.is_null()) {
                        &raw mut (*(*uri).path).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_char
                    } else {
                        b"/\0" as *const u8 as *const ::core::ffi::c_char
                    }) as *mut ::core::ffi::c_char;
                    let mut c: *mut ::core::ffi::c_char = strrchr(t, '/' as i32);
                    if php_zend_type_core::ptr_is_present(c.is_null()) {
                        add_index_stringl(
                            &raw mut zcookie,
                            1 as zend_ulong,
                            t,
                            c.offset_from(t) as ::core::ffi::c_long as size_t,
                        );
                    }
                }
                if !zend_hash_index_exists(zcookie.value.arr, 2 as zend_ulong) {
                    add_index_str(&raw mut zcookie, 2 as zend_ulong, (*uri).host);
                    zend_gc_addref(&raw mut (*(*uri).host).gc);
                }
                zend_symtable_update(
                    (*cookies_0).value.arr as *mut HashTable,
                    name.s as *mut zend_string,
                    &raw mut zcookie,
                );
                smart_str_free(&raw mut name);
            }
            cookie_itt = cookie_itt.offset(cookie_len as isize);
            _efree(cookie as *mut ::core::ffi::c_void);
        }
        if php_zend_type_core::value_is_nonzero(http_1_1) {
            http_close = FALSE;
            if php_zend_type_core::value_is_nonzero(use_proxy) && php_zend_type_core::value_is_zero(use_ssl) {
                connection = get_http_header_value(
                    &raw mut (*http_headers).val as *mut ::core::ffi::c_char,
                    b"Proxy-Connection:\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                );
                if php_zend_type_core::ptr_is_present(connection.is_null()) {
                    if strncasecmp(
                        connection,
                        b"close\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0 as ::core::ffi::c_int
                    {
                        http_close = TRUE;
                    }
                    _efree(connection as *mut ::core::ffi::c_void);
                }
            }
            if http_close == FALSE {
                connection = get_http_header_value(
                    &raw mut (*http_headers).val as *mut ::core::ffi::c_char,
                    b"Connection:\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                );
                if php_zend_type_core::ptr_is_present(connection.is_null()) {
                    if strncasecmp(
                        connection,
                        b"close\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0 as ::core::ffi::c_int
                    {
                        http_close = TRUE;
                    }
                    _efree(connection as *mut ::core::ffi::c_void);
                }
            }
        } else {
            http_close = TRUE;
            if php_zend_type_core::value_is_nonzero(use_proxy) && php_zend_type_core::value_is_zero(use_ssl) {
                connection = get_http_header_value(
                    &raw mut (*http_headers).val as *mut ::core::ffi::c_char,
                    b"Proxy-Connection:\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                );
                if php_zend_type_core::ptr_is_present(connection.is_null()) {
                    if strncasecmp(
                        connection,
                        b"Keep-Alive\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0 as ::core::ffi::c_int
                    {
                        http_close = FALSE;
                    }
                    _efree(connection as *mut ::core::ffi::c_void);
                }
            }
            if http_close == TRUE {
                connection = get_http_header_value(
                    &raw mut (*http_headers).val as *mut ::core::ffi::c_char,
                    b"Connection:\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                );
                if php_zend_type_core::ptr_is_present(connection.is_null()) {
                    if strncasecmp(
                        connection,
                        b"Keep-Alive\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0 as ::core::ffi::c_int
                    {
                        http_close = FALSE;
                    }
                    _efree(connection as *mut ::core::ffi::c_void);
                }
            }
        }
        http_body = get_http_body(
            stream,
            http_close,
            &raw mut (*http_headers).val as *mut ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_absent(http_body.is_null()) {
            if request != buf {
                zend_string_release_ex(
                    request as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
            }
            (*(&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                .offset(8 as ::core::ffi::c_int as isize))
                .u1
                .type_info = IS_NULL as uint32_t;
            _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
            zend_string_release_ex(
                http_headers as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            (*(&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                .offset(28 as ::core::ffi::c_int as isize))
                .u1
                .type_info = IS_NULL as uint32_t;
            add_soap_fault(
                this_ptr,
                b"HTTP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                b"Error Fetching http body, No Content-Length, connection closed or chunked data\0"
                    as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                ::core::ptr::null_mut::<zval>(),
                soap_lang_en,
            );
            if php_zend_type_core::ptr_is_present(http_msg.is_null()) {
                _efree(http_msg as *mut ::core::ffi::c_void);
            }
            smart_str_free(&raw mut soap_headers_z);
            return FALSE;
        }
        if request != buf {
            zend_string_release_ex(
                request as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
        if php_zend_type_core::value_is_nonzero(http_close) {
            (*(&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                .offset(8 as ::core::ffi::c_int as isize))
                .u1
                .type_info = IS_NULL as uint32_t;
            _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
            (*(&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                .offset(28 as ::core::ffi::c_int as isize))
                .u1
                .type_info = IS_NULL as uint32_t;
            stream = ::core::ptr::null_mut::<php_stream>();
        }
        if http_status >= 300 as ::core::ffi::c_int
            && http_status < 400 as ::core::ffi::c_int
        {
            let mut loc: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            loc = get_http_header_value(
                &raw mut (*http_headers).val as *mut ::core::ffi::c_char,
                b"Location:\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_absent(loc.is_null()) {
                current_block = 13855218471844217277;
                break;
            }
            let mut uri_parser_0: *const php_uri_parser = php_uri_get_parser(
                uri_parser_class,
            );
            if php_zend_type_core::ptr_is_absent(uri_parser_0.is_null()) {
                _efree(loc as *mut ::core::ffi::c_void);
                zend_argument_value_error(
                    6 as uint32_t,
                    b"must be a valid URI parser name\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return FALSE;
            }
            let mut new_uri: *mut php_uri = php_uri_parse_to_struct(
                uri_parser_0,
                loc,
                strlen(loc),
                PHP_URI_COMPONENT_READ_MODE_RAW,
                true_0 != 0,
            );
            _efree(loc as *mut ::core::ffi::c_void);
            if php_zend_type_core::ptr_is_absent(new_uri.is_null()) {
                current_block = 13855218471844217277;
                break;
            }
            zend_string_release_ex(
                http_headers as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            zend_string_release_ex(
                http_body as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            if php_zend_type_core::ptr_is_absent((*new_uri).scheme.is_null()) && php_zend_type_core::ptr_is_present((*new_uri).path.is_null()) {
                (*new_uri).scheme = (if php_zend_type_core::ptr_is_present((*uri).scheme.is_null()) {
                    zend_string_copy((*uri).scheme as *mut zend_string)
                } else {
                    ::core::ptr::null_mut::<zend_string>()
                }) as *mut zend_string;
                if php_zend_type_core::ptr_is_absent((*new_uri).host.is_null()) {
                    (*new_uri).host = (if php_zend_type_core::ptr_is_present((*uri).host.is_null()) {
                        zend_string_copy((*uri).host as *mut zend_string)
                    } else {
                        ::core::ptr::null_mut::<zend_string>()
                    }) as *mut zend_string;
                    (*new_uri).port = (*uri).port;
                }
                if php_zend_type_core::ptr_is_present((*new_uri).path.is_null())
                    && *(&raw mut (*(*new_uri).path).val as *mut ::core::ffi::c_char)
                        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        != '/' as i32
                {
                    if php_zend_type_core::ptr_is_present((*uri).path.is_null()) {
                        let mut t_0: *mut ::core::ffi::c_char = &raw mut (*(*uri).path)
                            .val as *mut ::core::ffi::c_char;
                        let mut p: *mut ::core::ffi::c_char = strrchr(t_0, '/' as i32);
                        if php_zend_type_core::ptr_is_present(p.is_null()) {
                            let mut s: *mut zend_string = zend_string_safe_alloc(
                                1 as size_t,
                                p.offset_from(t_0) as ::core::ffi::c_long as size_t,
                                (*(*new_uri).path).len.wrapping_add(2 as size_t),
                                0 as ::core::ffi::c_int != 0,
                            ) as *mut zend_string;
                            strncpy(
                                &raw mut (*s).val as *mut ::core::ffi::c_char,
                                t_0,
                                (p.offset_from(t_0) as ::core::ffi::c_long
                                    + 1 as ::core::ffi::c_long) as size_t,
                            );
                            *(&raw mut (*s).val as *mut ::core::ffi::c_char)
                                .offset(
                                    (p.offset_from(t_0) as ::core::ffi::c_long
                                        + 1 as ::core::ffi::c_long) as isize,
                                ) = 0 as ::core::ffi::c_char;
                            strcat(
                                &raw mut (*s).val as *mut ::core::ffi::c_char,
                                &raw mut (*(*new_uri).path).val as *mut ::core::ffi::c_char,
                            );
                            zend_string_release_ex(
                                (*new_uri).path as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                            (*new_uri).path = s;
                        }
                    } else {
                        let mut s_0: *mut zend_string = zend_string_alloc(
                            (*(*new_uri).path).len.wrapping_add(2 as size_t),
                            0 as ::core::ffi::c_int != 0,
                        ) as *mut zend_string;
                        *(&raw mut (*s_0).val as *mut ::core::ffi::c_char)
                            .offset(0 as ::core::ffi::c_int as isize) = '/' as i32
                            as ::core::ffi::c_char;
                        *(&raw mut (*s_0).val as *mut ::core::ffi::c_char)
                            .offset(1 as ::core::ffi::c_int as isize) = 0
                            as ::core::ffi::c_char;
                        strcat(
                            &raw mut (*s_0).val as *mut ::core::ffi::c_char,
                            &raw mut (*(*new_uri).path).val as *mut ::core::ffi::c_char,
                        );
                        zend_string_release_ex(
                            (*new_uri).path as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        (*new_uri).path = s_0;
                    }
                }
            }
            uri = new_uri;
            redirect_max -= 1;
            if redirect_max < 1 as zend_long {
                add_soap_fault(
                    this_ptr,
                    b"HTTP\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    b"Redirection limit reached, aborting\0" as *const u8
                        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    ::core::ptr::null_mut::<zval>(),
                    soap_lang_en,
                );
                smart_str_free(&raw mut soap_headers_z);
                _efree(http_msg as *mut ::core::ffi::c_void);
                return FALSE;
            }
        } else {
            if !(http_status == 401 as ::core::ffi::c_int) {
                current_block = 13855218471844217277;
                break;
            }
            digest_0 = (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                .offset(13 as ::core::ffi::c_int as isize) as *mut zval;
            login_0 = (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                .offset(10 as ::core::ffi::c_int as isize) as *mut zval;
            password_0 = (&raw mut (*(*this_ptr).value.obj).properties_table
                as *mut zval)
                .offset(11 as ::core::ffi::c_int as isize) as *mut zval;
            auth_0 = get_http_header_value(
                &raw mut (*http_headers).val as *mut ::core::ffi::c_char,
                b"WWW-Authenticate:\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
            if !(php_zend_type_core::ptr_is_present(auth_0.is_null())
                && strstr(auth_0, b"Digest\0" as *const u8 as *const ::core::ffi::c_char)
                    == auth_0
                && zval_get_type(digest_0) as ::core::ffi::c_int != IS_ARRAY
                && zval_get_type(login_0) as ::core::ffi::c_int == IS_STRING
                && zval_get_type(password_0) as ::core::ffi::c_int == IS_STRING)
            {
                current_block = 15252348835226488810;
                break;
            }
            let mut s_1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut digest_1: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            digest_1.u1.type_info = IS_UNDEF as uint32_t;
            s_1 = auth_0
                .offset(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize as isize,
                )
                .offset(-(1 as ::core::ffi::c_int as isize));
            while *s_1 as ::core::ffi::c_int != '\0' as i32 {
                let mut name_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                let mut val: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                while *s_1 as ::core::ffi::c_int == ' ' as i32 {
                    s_1 = s_1.offset(1);
                }
                name_0 = s_1;
                while *s_1 as ::core::ffi::c_int != '\0' as i32
                    && *s_1 as ::core::ffi::c_int != '=' as i32
                {
                    s_1 = s_1.offset(1);
                }
                if *s_1 as ::core::ffi::c_int == '=' as i32 {
                    *s_1 = '\0' as i32 as ::core::ffi::c_char;
                    s_1 = s_1.offset(1);
                    if *s_1 as ::core::ffi::c_int == '"' as i32 {
                        s_1 = s_1.offset(1);
                        val = s_1;
                        while *s_1 as ::core::ffi::c_int != '\0' as i32
                            && *s_1 as ::core::ffi::c_int != '"' as i32
                        {
                            s_1 = s_1.offset(1);
                        }
                    } else {
                        val = s_1;
                        while *s_1 as ::core::ffi::c_int != '\0' as i32
                            && *s_1 as ::core::ffi::c_int != ' ' as i32
                            && *s_1 as ::core::ffi::c_int != ',' as i32
                        {
                            s_1 = s_1.offset(1);
                        }
                    }
                    if *s_1 as ::core::ffi::c_int != '\0' as i32 {
                        if *s_1 as ::core::ffi::c_int != ',' as i32 {
                            *s_1 = '\0' as i32 as ::core::ffi::c_char;
                            s_1 = s_1.offset(1);
                            while *s_1 as ::core::ffi::c_int != '\0' as i32
                                && *s_1 as ::core::ffi::c_int != ',' as i32
                            {
                                s_1 = s_1.offset(1);
                            }
                            if *s_1 as ::core::ffi::c_int != '\0' as i32 {
                                s_1 = s_1.offset(1);
                            }
                        } else {
                            *s_1 = '\0' as i32 as ::core::ffi::c_char;
                            s_1 = s_1.offset(1);
                        }
                    }
                    if zval_get_type(&raw mut digest_1) as ::core::ffi::c_int == IS_UNDEF
                    {
                        let mut __arr_1: *mut zend_array = if 0 != 0 {
                            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                                _zend_new_array_0() as *mut zend_array
                            } else {
                                _zend_new_array(0 as uint32_t) as *mut zend_array
                            }
                        } else {
                            _zend_new_array(0 as uint32_t) as *mut zend_array
                        };
                        let mut __z_10: *mut zval = &raw mut digest_1;
                        (*__z_10).value.arr = __arr_1 as *mut zend_array;
                        (*__z_10).u1.type_info = IS_ARRAY_EX as uint32_t;
                    }
                    add_assoc_string(&raw mut digest_1, name_0, val);
                }
            }
            if !(zval_get_type(&raw mut digest_1) as ::core::ffi::c_int != IS_UNDEF) {
                current_block = 15252348835226488810;
                break;
            }
            let mut new_uri_0: *mut php_uri = (if 0 != 0 {
                if ::core::mem::size_of::<php_uri>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 1024 as usize {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 1280 as usize {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 1536 as usize {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 1792 as usize {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 2048 as usize {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 2560 as usize {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<php_uri>() as usize <= 3072 as usize {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<php_uri>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<php_uri>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<php_uri>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<php_uri>() as size_t)
            }) as *mut php_uri;
            zval_ptr_dtor(
                (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                    .offset(13 as ::core::ffi::c_int as isize) as *mut zval,
            );
            let mut _z1: *mut zval = (&raw mut (*(*this_ptr).value.obj).properties_table
                as *mut zval)
                .offset(13 as ::core::ffi::c_int as isize) as *mut zval;
            let mut _z2: *const zval = &raw mut digest_1;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            *new_uri_0 = *uri;
            if php_zend_type_core::ptr_is_present((*uri).scheme.is_null()) {
                (*uri).scheme = zend_string_copy((*uri).scheme as *mut zend_string)
                    as *mut zend_string;
            }
            if php_zend_type_core::ptr_is_present((*uri).user.is_null()) {
                (*uri).user = zend_string_copy((*uri).user as *mut zend_string)
                    as *mut zend_string;
            }
            if php_zend_type_core::ptr_is_present((*uri).password.is_null()) {
                (*uri).password = zend_string_copy((*uri).password as *mut zend_string)
                    as *mut zend_string;
            }
            if php_zend_type_core::ptr_is_present((*uri).host.is_null()) {
                (*uri).host = zend_string_copy((*uri).host as *mut zend_string)
                    as *mut zend_string;
            }
            if php_zend_type_core::ptr_is_present((*uri).path.is_null()) {
                (*uri).path = zend_string_copy((*uri).path as *mut zend_string)
                    as *mut zend_string;
            }
            if php_zend_type_core::ptr_is_present((*uri).query.is_null()) {
                (*uri).query = zend_string_copy((*uri).query as *mut zend_string)
                    as *mut zend_string;
            }
            if php_zend_type_core::ptr_is_present((*uri).fragment.is_null()) {
                (*uri).fragment = zend_string_copy((*uri).fragment as *mut zend_string)
                    as *mut zend_string;
            }
            uri = new_uri_0;
            _efree(auth_0 as *mut ::core::ffi::c_void);
            zend_string_release_ex(
                http_headers as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            zend_string_release_ex(
                http_body as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
    }
    match current_block {
        15252348835226488810 => {
            if php_zend_type_core::ptr_is_present(auth_0.is_null()) {
                _efree(auth_0 as *mut ::core::ffi::c_void);
            }
        }
        _ => {}
    }
    smart_str_free(&raw mut soap_headers_z);
    content_type = get_http_header_value(
        &raw mut (*http_headers).val as *mut ::core::ffi::c_char,
        b"Content-Type:\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_present(content_type.is_null()) {
        let mut pos: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut cmplen: ::core::ffi::c_int = 0;
        pos = strstr(content_type, b";\0" as *const u8 as *const ::core::ffi::c_char);
        if php_zend_type_core::ptr_is_present(pos.is_null()) {
            cmplen = pos.offset_from(content_type) as ::core::ffi::c_long
                as ::core::ffi::c_int;
        } else {
            cmplen = strlen(content_type) as ::core::ffi::c_int;
        }
        if strncmp(
            content_type,
            b"text/xml\0" as *const u8 as *const ::core::ffi::c_char,
            cmplen as size_t,
        ) == 0 as ::core::ffi::c_int
            || strncmp(
                content_type,
                b"application/soap+xml\0" as *const u8 as *const ::core::ffi::c_char,
                cmplen as size_t,
            ) == 0 as ::core::ffi::c_int
        {
            content_type_xml = 1 as ::core::ffi::c_int;
        }
        _efree(content_type as *mut ::core::ffi::c_void);
    }
    content_encoding = get_http_header_value(
        &raw mut (*http_headers).val as *mut ::core::ffi::c_char,
        b"Content-Encoding:\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_present(content_encoding.is_null()) {
        let mut retval_0: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut params_0: [zval; 1] = [_zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        }; 1];
        let mut decompression_fn: *mut zend_function = ::core::ptr::null_mut::<
            zend_function,
        >();
        if (strcmp(
            content_encoding,
            b"gzip\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
            || strcmp(
                content_encoding,
                b"x-gzip\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int)
            && {
                decompression_fn = zend_hash_str_find_ptr(
                    executor_globals.function_table,
                    b"gzdecode\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as *mut zend_function;
                php_zend_type_core::ptr_is_present(decompression_fn.is_null())
            }
        {
            let mut __z_11: *mut zval = (&raw mut params_0 as *mut zval)
                .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
            let mut __s_4: *mut zend_string = http_body;
            (*__z_11).value.str_0 = __s_4 as *mut zend_string;
            (*__z_11).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_4).gc.u.type_info), IS_STR_INTERNED as uint32_t)
            {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        } else if strcmp(
            content_encoding,
            b"deflate\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
            && {
                decompression_fn = zend_hash_str_find_ptr(
                    executor_globals.function_table,
                    b"gzuncompress\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as *mut zend_function;
                php_zend_type_core::ptr_is_present(decompression_fn.is_null())
            }
        {
            let mut __z_12: *mut zval = (&raw mut params_0 as *mut zval)
                .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
            let mut __s_5: *mut zend_string = http_body;
            (*__z_12).value.str_0 = __s_5 as *mut zend_string;
            (*__z_12).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_5).gc.u.type_info), IS_STR_INTERNED as uint32_t)
            {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        } else {
            _efree(content_encoding as *mut ::core::ffi::c_void);
            zend_string_release_ex(
                http_headers as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            zend_string_release_ex(
                http_body as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            if php_zend_type_core::ptr_is_present(http_msg.is_null()) {
                _efree(http_msg as *mut ::core::ffi::c_void);
            }
            add_soap_fault(
                this_ptr,
                b"HTTP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                b"Unknown Content-Encoding\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                ::core::ptr::null_mut::<zval>(),
                soap_lang_en,
            );
            return FALSE;
        }
        zend_call_known_function(
            decompression_fn,
            ::core::ptr::null_mut::<zend_object>(),
            ::core::ptr::null_mut::<zend_class_entry>(),
            &raw mut retval_0,
            1 as uint32_t,
            &raw mut params_0 as *mut zval,
            ::core::ptr::null_mut::<HashTable>(),
        );
        if zval_get_type(&raw mut retval_0) as ::core::ffi::c_int == IS_STRING {
            zend_string_release_ex(
                http_body as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            let mut _z1_0: *mut zval = return_value;
            let mut _z2_0: *const zval = &raw mut retval_0;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
        } else {
            zval_ptr_dtor(&raw mut retval_0);
            _efree(content_encoding as *mut ::core::ffi::c_void);
            zend_string_release_ex(
                http_headers as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            zend_string_release_ex(
                http_body as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            add_soap_fault(
                this_ptr,
                b"HTTP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                b"Can't uncompress compressed response\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                ::core::ptr::null_mut::<zval>(),
                soap_lang_en,
            );
            if php_zend_type_core::ptr_is_present(http_msg.is_null()) {
                _efree(http_msg as *mut ::core::ffi::c_void);
            }
            return FALSE;
        }
        _efree(content_encoding as *mut ::core::ffi::c_void);
    } else {
        let mut __z_13: *mut zval = return_value;
        let mut __s_6: *mut zend_string = http_body;
        (*__z_13).value.str_0 = __s_6 as *mut zend_string;
        (*__z_13).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_6).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    }
    zend_string_release_ex(
        http_headers as *mut zend_string,
        0 as ::core::ffi::c_int != 0,
    );
    if http_status >= 400 as ::core::ffi::c_int {
        let mut error: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if (*(*return_value).value.str_0).len == 0 as size_t {
            error = 1 as ::core::ffi::c_int;
        } else if (*(*return_value).value.str_0).len > 0 as size_t {
            if php_zend_type_core::value_is_zero(content_type_xml) {
                let mut s_2: *mut ::core::ffi::c_char = &raw mut (*(*return_value)
                    .value
                    .str_0)
                    .val as *mut ::core::ffi::c_char;
                while *s_2 as ::core::ffi::c_int != '\0' as i32
                    && (*s_2 as ::core::ffi::c_int) < ' ' as i32
                {
                    s_2 = s_2.offset(1);
                }
                if strncmp(
                    s_2,
                    b"<?xml\0" as *const u8 as *const ::core::ffi::c_char,
                    5 as size_t,
                ) != 0
                {
                    error = 1 as ::core::ffi::c_int;
                }
            }
        }
        if php_zend_type_core::value_is_nonzero(error) {
            zval_ptr_dtor(return_value as *mut zval);
            (*return_value).u1.type_info = IS_UNDEF as uint32_t;
            add_soap_fault(
                this_ptr,
                b"HTTP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                http_msg,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                ::core::ptr::null_mut::<zval>(),
                soap_lang_en,
            );
            _efree(http_msg as *mut ::core::ffi::c_void);
            return FALSE;
        }
    }
    if php_zend_type_core::ptr_is_present(http_msg.is_null()) {
        _efree(http_msg as *mut ::core::ffi::c_void);
    }
    return TRUE;
}
unsafe extern "C" fn get_http_header_value_nodup(
    mut headers: *mut ::core::ffi::c_char,
    mut type_0: *mut ::core::ffi::c_char,
    mut len: *mut size_t,
) -> *mut ::core::ffi::c_char {
    let mut pos: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut typelen: ::core::ffi::c_int = 0;
    let mut headerslen: ::core::ffi::c_int = 0;
    typelen = strlen(type_0) as ::core::ffi::c_int;
    headerslen = strlen(headers) as ::core::ffi::c_int;
    pos = headers;
    loop {
        if strncasecmp(pos, type_0, typelen as size_t) == 0 as ::core::ffi::c_int {
            let mut eol: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            tmp = pos.offset(typelen as isize);
            while *tmp as ::core::ffi::c_int == ' ' as i32
                || *tmp as ::core::ffi::c_int == '\t' as i32
            {
                tmp = tmp.offset(1);
            }
            eol = strchr(tmp, '\n' as i32);
            if php_zend_type_core::ptr_is_absent(eol.is_null()) {
                eol = headers.offset(headerslen as isize);
            } else if eol > tmp {
                if *eol.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                    == '\r' as i32
                {
                    eol = eol.offset(-1);
                }
                while eol > tmp
                    && (*eol.offset(-(1 as ::core::ffi::c_int as isize))
                        as ::core::ffi::c_int == ' ' as i32
                        || *eol.offset(-(1 as ::core::ffi::c_int as isize))
                            as ::core::ffi::c_int == '\t' as i32)
                {
                    eol = eol.offset(-1);
                }
            }
            *len = eol.offset_from(tmp) as ::core::ffi::c_long as size_t;
            return tmp;
        }
        pos = strchr(pos, '\n' as i32);
        if php_zend_type_core::ptr_is_present(pos.is_null()) {
            pos = pos.offset(1);
        }
        if php_zend_type_core::ptr_is_absent(pos.is_null()) {
            break;
        }
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn get_http_header_value(
    mut headers: *mut ::core::ffi::c_char,
    mut type_0: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut len: size_t = 0;
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    value = get_http_header_value_nodup(headers, type_0, &raw mut len);
    if php_zend_type_core::ptr_is_present(value.is_null()) {
        return _estrndup(value, len);
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn get_http_body(
    mut stream: *mut php_stream,
    mut close: ::core::ffi::c_int,
    mut headers: *mut ::core::ffi::c_char,
) -> *mut zend_string {
    let mut http_buf: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut header: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut header_close: ::core::ffi::c_int = close;
    let mut header_chunked: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut header_length: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut http_buf_size: size_t = 0 as size_t;
    if php_zend_type_core::value_is_zero(close) {
        header = get_http_header_value(
            headers,
            b"Connection:\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(header.is_null()) {
            if strncasecmp(
                header,
                b"close\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
            {
                header_close = 1 as ::core::ffi::c_int;
            }
            _efree(header as *mut ::core::ffi::c_void);
        }
    }
    header = get_http_header_value(
        headers,
        b"Transfer-Encoding:\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_present(header.is_null()) {
        if strncasecmp(
            header,
            b"chunked\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
        {
            header_chunked = 1 as ::core::ffi::c_int;
        }
        _efree(header as *mut ::core::ffi::c_void);
    }
    header = get_http_header_value(
        headers,
        b"Content-Length:\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_present(header.is_null()) {
        header_length = atoi(header);
        _efree(header as *mut ::core::ffi::c_void);
        if php_zend_type_core::value_is_zero(header_length) && php_zend_type_core::value_is_zero(header_chunked) {
            return zend_empty_string as *mut zend_string;
        }
    }
    if php_zend_type_core::value_is_nonzero(header_chunked) {
        let mut ch: ::core::ffi::c_char = 0;
        let mut done: ::core::ffi::c_char = 0;
        let mut headerbuf: [::core::ffi::c_char; 8192] = [0; 8192];
        done = FALSE as ::core::ffi::c_char;
        while php_zend_type_core::value_is_zero(done) {
            let mut buf_size: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
            _php_stream_get_line(
                stream,
                &raw mut headerbuf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 8192]>() as size_t,
                ::core::ptr::null_mut::<size_t>(),
            );
            if sscanf(
                &raw mut headerbuf as *mut ::core::ffi::c_char,
                b"%x\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut buf_size,
            ) > 0 as ::core::ffi::c_int
            {
                if buf_size > 0 as ::core::ffi::c_uint {
                    let mut len_size: size_t = 0 as size_t;
                    if buf_size as size_t >= ZSTR_MAX_LEN.wrapping_sub(http_buf_size) {
                        if php_zend_type_core::ptr_is_present(http_buf.is_null()) {
                            zend_string_release_ex(
                                http_buf as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                        }
                        return ::core::ptr::null_mut::<zend_string>();
                    }
                    if php_zend_type_core::ptr_is_present(http_buf.is_null()) {
                        let mut new_http_buf: *mut zend_string = zend_string_safe_frealloc(
                            http_buf as *mut zend_string,
                            1 as size_t,
                            http_buf_size,
                            buf_size as size_t,
                            false_0 != 0,
                            true_0 != 0,
                        ) as *mut zend_string;
                        if php_zend_type_core::ptr_is_absent(new_http_buf.is_null()) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            zend_string_release_ex(
                                http_buf as *mut zend_string,
                                false_0 != 0,
                            );
                            return ::core::ptr::null_mut::<zend_string>();
                        }
                        http_buf = new_http_buf;
                    } else {
                        http_buf = zend_string_falloc(
                            buf_size as size_t,
                            false_0 != 0,
                            true_0 != 0,
                        ) as *mut zend_string;
                        if php_zend_type_core::ptr_is_absent(http_buf.is_null()) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            return ::core::ptr::null_mut::<zend_string>();
                        }
                    }
                    while len_size < buf_size as size_t {
                        let mut len_read: ssize_t = _php_stream_read(
                            stream,
                            (&raw mut (*http_buf).val as *mut ::core::ffi::c_char)
                                .offset(http_buf_size as isize),
                            (buf_size as size_t).wrapping_sub(len_size),
                        );
                        if php_zend_type_core::value_is_nonpositive(len_read) {
                            done = TRUE as ::core::ffi::c_char;
                            break;
                        } else {
                            len_size = len_size.wrapping_add(len_read as size_t);
                            http_buf_size = http_buf_size
                                .wrapping_add(len_read as size_t);
                        }
                    }
                    ch = _php_stream_getc(stream) as ::core::ffi::c_char;
                    if ch as ::core::ffi::c_int == '\r' as i32 {
                        ch = _php_stream_getc(stream) as ::core::ffi::c_char;
                    }
                    if ch as ::core::ffi::c_int != '\n' as i32 {
                        if php_zend_type_core::ptr_is_present(http_buf.is_null()) {
                            zend_string_release_ex(
                                http_buf as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                        }
                        return ::core::ptr::null_mut::<zend_string>();
                    }
                }
            } else {
                if php_zend_type_core::ptr_is_present(http_buf.is_null()) {
                    zend_string_release_ex(
                        http_buf as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
                return ::core::ptr::null_mut::<zend_string>();
            }
            if buf_size == 0 as ::core::ffi::c_uint {
                done = TRUE as ::core::ffi::c_char;
            }
        }
        while !_php_stream_get_line(
                stream,
                &raw mut headerbuf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 8192]>() as size_t,
                ::core::ptr::null_mut::<size_t>(),
            )
            .is_null()
        {
            if headerbuf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                == '\r' as i32
                && headerbuf[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                    == '\n' as i32
                || headerbuf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                    == '\n' as i32
            {
                break;
            }
        }
        if php_zend_type_core::ptr_is_absent(http_buf.is_null()) {
            return zend_empty_string as *mut zend_string;
        }
    } else if php_zend_type_core::value_is_nonzero(header_length) {
        if header_length < 0 as ::core::ffi::c_int
            || header_length as size_t >= ZSTR_MAX_LEN
        {
            return ::core::ptr::null_mut::<zend_string>();
        }
        http_buf = zend_string_falloc(header_length as size_t, false_0 != 0, true_0 != 0)
            as *mut zend_string;
        if php_zend_type_core::ptr_is_absent(http_buf.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return ::core::ptr::null_mut::<zend_string>();
        }
        while http_buf_size < header_length as size_t {
            let mut len_read_0: ssize_t = _php_stream_read(
                stream,
                (&raw mut (*http_buf).val as *mut ::core::ffi::c_char)
                    .offset(http_buf_size as isize),
                (header_length as size_t).wrapping_sub(http_buf_size),
            );
            if php_zend_type_core::value_is_nonpositive(len_read_0) {
                break;
            }
            http_buf_size = http_buf_size.wrapping_add(len_read_0 as size_t);
        }
    } else if php_zend_type_core::value_is_nonzero(header_close) {
        loop {
            let mut len_read_1: ssize_t = 0;
            if php_zend_type_core::ptr_is_present(http_buf.is_null()) {
                if (http_buf_size
                    >= (18446744073709551615 as size_t)
                        .wrapping_sub(
                            (24 as size_t)
                                .wrapping_add(1 as size_t)
                                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                                .wrapping_sub(1 as size_t)
                                & !(8 as ::core::ffi::c_int as size_t)
                                    .wrapping_sub(1 as size_t),
                        )
                        .wrapping_sub(4096 as size_t)) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_string_efree(http_buf as *mut zend_string);
                    return ::core::ptr::null_mut::<zend_string>();
                }
                let mut new_http_buf_0: *mut zend_string = zend_string_safe_frealloc(
                    http_buf as *mut zend_string,
                    1 as size_t,
                    http_buf_size,
                    4096 as size_t,
                    false_0 != 0,
                    true_0 != 0,
                ) as *mut zend_string;
                if php_zend_type_core::ptr_is_absent(new_http_buf_0.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zend_string_release_ex(http_buf as *mut zend_string, false_0 != 0);
                    return ::core::ptr::null_mut::<zend_string>();
                }
                http_buf = new_http_buf_0;
            } else {
                http_buf = zend_string_alloc(
                    4096 as size_t,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
            }
            len_read_1 = _php_stream_read(
                stream,
                (&raw mut (*http_buf).val as *mut ::core::ffi::c_char)
                    .offset(http_buf_size as isize),
                4096 as size_t,
            );
            if php_zend_type_core::value_is_positive(len_read_1) {
                http_buf_size = http_buf_size.wrapping_add(len_read_1 as size_t);
            }
            if _php_stream_eof(stream) {
                break;
            }
        }
    } else {
        return ::core::ptr::null_mut::<zend_string>()
    }
    *(&raw mut (*http_buf).val as *mut ::core::ffi::c_char)
        .offset(http_buf_size as isize) = '\0' as i32 as ::core::ffi::c_char;
    (*http_buf).len = http_buf_size;
    return http_buf;
}
unsafe extern "C" fn get_http_headers(mut stream: *mut php_stream) -> *mut zend_string {
    let mut tmp_response: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut headerbuf: [::core::ffi::c_char; 8192] = [0; 8192];
    while !_php_stream_get_line(
            stream,
            &raw mut headerbuf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 8192]>() as size_t,
            ::core::ptr::null_mut::<size_t>(),
        )
        .is_null()
    {
        if headerbuf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
            == '\r' as i32
            && headerbuf[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                == '\n' as i32
            || headerbuf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                == '\n' as i32
        {
            smart_str_0(&raw mut tmp_response);
            return tmp_response.s;
        }
        smart_str_appends(
            &raw mut tmp_response,
            &raw mut headerbuf as *mut ::core::ffi::c_char,
        );
        if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            break;
        }
    }
    smart_str_free(&raw mut tmp_response);
    return ::core::ptr::null_mut::<zend_string>();
}
#[inline]
unsafe extern "C" fn php_hash_bin2hex(
    mut out: *mut ::core::ffi::c_char,
    mut in_0: *const ::core::ffi::c_uchar,
    mut in_len: size_t,
) {
    static mut hexits: [::core::ffi::c_char; 17] = unsafe {
        ::core::mem::transmute::<
            [u8; 17],
            [::core::ffi::c_char; 17],
        >(*b"0123456789abcdef\0")
    };
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < in_len {
        *out.offset(i.wrapping_mul(2 as size_t) as isize) = hexits[(*in_0
            .offset(i as isize) as ::core::ffi::c_int >> 4 as ::core::ffi::c_int)
            as usize];
        *out.offset(i.wrapping_mul(2 as size_t).wrapping_add(1 as size_t) as isize) = hexits[(*in_0
            .offset(i as isize) as ::core::ffi::c_int & 0xf as ::core::ffi::c_int)
            as usize];
        i = i.wrapping_add(1);
    }
}
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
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
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_long;
pub const E_USER_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 9 as ::core::ffi::c_long;
pub const E_USER_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 10 as ::core::ffi::c_long;
