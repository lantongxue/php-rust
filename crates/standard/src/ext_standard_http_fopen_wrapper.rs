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
pub struct php_unserialize_data {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct php_serialize_data {
    _private: [u8; 0],
}

extern "C" {
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn strtoull(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_ulonglong;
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
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strrchr(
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
    fn strlcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> size_t;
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
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_set_local_var_str(
        name: *const ::core::ffi::c_char,
        len: size_t,
        value: *mut zval,
        force: bool,
    ) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _erealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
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
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_get_double_func(op: *const zval) -> ::core::ffi::c_double;
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_str_tolower(str: *mut ::core::ffi::c_char, length: size_t);
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    fn get_active_function_name() -> *const ::core::ffi::c_char;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn ap_php_slprintf(
        buf: *mut ::core::ffi::c_char,
        len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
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
    fn php_stream_context_unset_option(
        context: *mut php_stream_context,
        wrappername: *const ::core::ffi::c_char,
        optionname: *const ::core::ffi::c_char,
    );
    fn php_stream_context_get_uri_parser(
        wrappername: *const ::core::ffi::c_char,
        context: *mut php_stream_context,
    ) -> *const php_uri_parser;
    fn php_stream_notification_notify(
        context: *mut php_stream_context,
        notifycode: ::core::ffi::c_int,
        severity: ::core::ffi::c_int,
        xmsg: *mut ::core::ffi::c_char,
        xcode: ::core::ffi::c_int,
        bytes_sofar: size_t,
        bytes_max: size_t,
        ptr: *mut ::core::ffi::c_void,
    );
    fn php_stream_context_set(
        stream: *mut php_stream,
        context: *mut php_stream_context,
    ) -> *mut php_stream_context;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_write(
        stream: *mut php_stream,
        buf: *const ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
    fn _php_stream_eof(stream: *mut php_stream) -> bool;
    fn _php_stream_get_line(
        stream: *mut php_stream,
        buf: *mut ::core::ffi::c_char,
        maxlen: size_t,
        returned_len: *mut size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _php_stream_set_option(
        stream: *mut php_stream,
        option: ::core::ffi::c_int,
        value: ::core::ffi::c_int,
        ptrparam: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn php_stream_wrapper_log_error(
        wrapper: *const php_stream_wrapper,
        options: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn _php_stream_filter_append(
        chain: *mut php_stream_filter_chain,
        filter: *mut php_stream_filter,
    );
    fn php_stream_filter_free(filter: *mut php_stream_filter);
    fn php_stream_filter_create(
        filtername: *const ::core::ffi::c_char,
        filterparams: *mut zval,
        persistent: uint8_t,
    ) -> *mut php_stream_filter;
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
    static mut basic_globals: php_basic_globals;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_append_printf(dest: *mut smart_str, format: *const ::core::ffi::c_char, ...);
    fn php_uri_parse_to_struct(
        uri_parser: *const php_uri_parser,
        uri_str: *const ::core::ffi::c_char,
        uri_str_len: size_t,
        read_mode: php_uri_component_read_mode,
        silent: bool,
    ) -> *mut php_uri;
    fn php_uri_struct_free(uri: *mut php_uri);
    fn php_trim(
        str: *mut zend_string,
        what: *const ::core::ffi::c_char,
        what_len: size_t,
        mode: ::core::ffi::c_int,
    ) -> *mut zend_string;
    fn php_base64_encode_ex(
        _: *const ::core::ffi::c_uchar,
        _: size_t,
        flags: zend_long,
    ) -> *mut zend_string;
    static mut file_globals: php_file_globals;
    fn php_url_decode_ex(
        dest: *mut ::core::ffi::c_char,
        src: *const ::core::ffi::c_char,
        src_len: size_t,
    ) -> size_t;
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
pub type time_t = __time_t;
pub type int64_t = __int64_t;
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
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_15 = 8;
pub const _ISpunct: C2RustUnnamed_15 = 4;
pub const _IScntrl: C2RustUnnamed_15 = 2;
pub const _ISblank: C2RustUnnamed_15 = 1;
pub const _ISgraph: C2RustUnnamed_15 = 32768;
pub const _ISprint: C2RustUnnamed_15 = 16384;
pub const _ISspace: C2RustUnnamed_15 = 8192;
pub const _ISxdigit: C2RustUnnamed_15 = 4096;
pub const _ISdigit: C2RustUnnamed_15 = 2048;
pub const _ISalpha: C2RustUnnamed_15 = 1024;
pub const _ISlower: C2RustUnnamed_15 = 512;
pub const _ISupper: C2RustUnnamed_15 = 256;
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

// Hand-written bitfield accessors (round 11): the c2rust-bitfields
// derive was dropped (the crate is not a dependency). Bit layout
// mirrors main/php_streams.h; the storage field holds the u16
// little-endian.
impl _php_stream {
    pub fn is_persistent(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1
    }
    pub fn set_is_persistent(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn in_free(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 1) & 3
    }
    pub fn set_in_free(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 1)) | ((value & 3) << 1);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn eof(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 3) & 1
    }
    pub fn set_eof(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn __exposed(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 4) & 1
    }
    pub fn set___exposed(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 5) & 3
    }
    pub fn set_fclose_stdiocast(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 5)) | ((value & 3) << 5);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn has_buffered_data(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 7) & 1
    }
    pub fn set_has_buffered_data(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast_flush_in_progress(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 8) & 1
    }
    pub fn set_fclose_stdiocast_flush_in_progress(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fatal_error(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 9) & 1
    }
    pub fn set_fatal_error(&mut self, value: u16) {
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
    pub clone: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void>,
    pub to_string: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            php_uri_recomposition_mode,
            bool,
        ) -> *mut zend_string,
    >,
    pub destroy: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub property_handler: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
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
pub type php_uri_property_handler_write =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut zval, *mut zval) -> zend_result>;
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
pub struct hostent {
    pub h_name: *mut ::core::ffi::c_char,
    pub h_aliases: *mut *mut ::core::ffi::c_char,
    pub h_addrtype: ::core::ffi::c_int,
    pub h_length: ::core::ffi::c_int,
    pub h_addr_list: *mut *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct url_adapt_state_ex_t {
    pub tag: smart_str,
    pub arg: smart_str,
    pub val: smart_str,
    pub buf: smart_str,
    pub result: smart_str,
    pub form_app: smart_str,
    pub url_app: smart_str,
    pub active: ::core::ffi::c_int,
    pub lookup_data: *mut ::core::ffi::c_char,
    pub state: ::core::ffi::c_int,
    pub type_0: ::core::ffi::c_int,
    pub attr_val: smart_str,
    pub tag_type: ::core::ffi::c_int,
    pub attr_type: ::core::ffi::c_int,
    pub tags: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_basic_globals {
    pub user_shutdown_function_names: *mut HashTable,
    pub putenv_ht: HashTable,
    pub strtok_string: *mut zend_string,
    pub ctype_string: *mut zend_string,
    pub locale_changed: bool,
    pub strtok_last: *mut ::core::ffi::c_char,
    pub strtok_table: [::core::ffi::c_char; 256],
    pub strtok_len: size_t,
    pub user_compare_fci: zend_fcall_info,
    pub user_compare_fci_cache: zend_fcall_info_cache,
    pub user_tick_functions: *mut zend_llist,
    pub active_ini_file_section: zval,
    pub last_http_headers: zval,
    pub page_uid: zend_long,
    pub page_gid: zend_long,
    pub page_inode: zend_long,
    pub page_mtime: time_t,
    pub CurrentStatFile: *mut zend_string,
    pub CurrentLStatFile: *mut zend_string,
    pub ssb: php_stream_statbuf,
    pub lssb: php_stream_statbuf,
    pub syslog_device: *mut ::core::ffi::c_char,
    pub serialize_lock: ::core::ffi::c_uint,
    pub serialize: C2RustUnnamed_18,
    pub unserialize: C2RustUnnamed_17,
    pub url_adapt_session_ex: url_adapt_state_ex_t,
    pub url_adapt_session_hosts_ht: HashTable,
    pub url_adapt_output_ex: url_adapt_state_ex_t,
    pub url_adapt_output_hosts_ht: HashTable,
    pub user_filter_map: *mut HashTable,
    pub umask: ::core::ffi::c_int,
    pub unserialize_max_depth: zend_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub data: *mut php_unserialize_data,
    pub level: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub data: *mut php_serialize_data,
    pub level: ::core::ffi::c_uint,
}
pub type php_basic_globals = _php_basic_globals;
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
pub type php_stream_http_response_header_info = _php_stream_http_response_header_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_http_response_header_info {
    pub transfer_encoding: *mut php_stream_filter,
    pub file_size: size_t,
    pub error: bool,
    pub follow_location: bool,
    pub location: *mut ::core::ffi::c_char,
    pub location_len: size_t,
}
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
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
    return zend_string_falloc(len, persistent, php_zend_type_core::value_is_nonzero(false_0));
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
unsafe extern "C" fn zend_string_frealloc(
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
    return zend_string_frealloc(s, len, persistent, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn zend_string_free(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
#[inline(always)]
unsafe extern "C" fn zend_string_efree(mut s: *mut zend_string) {
    _efree(s as *mut ::core::ffi::c_void);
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_long(mut op: *const zval) -> zend_long {
    return if (zval_get_type(op) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        (*op).value.lval
    } else {
        zval_get_long_func(op, php_zend_type_core::value_is_nonzero(false_0))
    };
}
#[inline(always)]
unsafe extern "C" fn zval_get_double(mut op: *const zval) -> ::core::ffi::c_double {
    return if (zval_get_type(op) as ::core::ffi::c_int == 5 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        (*op).value.dval
    } else {
        zval_get_double_func(op)
    };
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
pub const PHP_STREAM_NOTIFIER_PROGRESS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_NOTIFY_FILE_SIZE_IS: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const PHP_STREAM_NOTIFY_PROGRESS: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const PHP_STREAM_NOTIFY_SEVERITY_INFO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_NOTIFY_SEVERITY_ERR: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_DETECT_EOL: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_EOL_MAC: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int =
    PHP_STREAM_FREE_CALL_DTOR | PHP_STREAM_FREE_RELEASE_STREAM;
pub const PHP_STREAM_OPTION_SET_CHUNK_SIZE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const STREAM_WILL_CAST: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const STREAM_ONLY_GET_HEADERS: ::core::ffi::c_int = 0x200 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 10203894193424659763;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 10203894193424659763;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        10203894193424659763 => {
            if persistent {
                let mut success: bool = smart_str_frealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0
                    && !success
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut success_0: bool = smart_str_ferealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0
                    && !success_0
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
    let mut result: size_t = smart_str_falloc(str, len, persistent, php_zend_type_core::value_is_nonzero(false_0));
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
    smart_str_free_ex(str, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char).offset((*(*str).s).len as isize) =
            '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_trim_to_size_ex(mut str: *mut smart_str, mut persistent: bool) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) && (*str).a > (*(*str).s).len {
        (*str).s = zend_string_realloc((*str).s as *mut zend_string, (*(*str).s).len, persistent)
            as *mut zend_string;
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
        return zend_empty_string as *mut zend_string;
    };
}
#[inline(always)]
unsafe extern "C" fn smart_str_extract(mut dest: *mut smart_str) -> *mut zend_string {
    return smart_str_extract_ex(dest, php_zend_type_core::value_is_nonzero(false_0));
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
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return php_zend_type_core::value_is_nonzero(false_0);
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char).offset((*(*dest).s).len as isize)
            as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*(*dest).s).len = new_len;
    return php_zend_type_core::value_is_nonzero(true_0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    smart_str_fappendl_ex(dest, str, len, persistent, php_zend_type_core::value_is_nonzero(false_0));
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
unsafe extern "C" fn smart_str_append_unsigned_ex(
    mut dest: *mut smart_str,
    mut num: zend_ulong,
    mut persistent: bool,
) {
    let mut buf: [::core::ffi::c_char; 32] = [0; 32];
    let mut result: *mut ::core::ffi::c_char = zend_print_ulong_to_buf(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize)
            .offset(-(1 as ::core::ffi::c_int as isize)),
        num,
    );
    smart_str_appendl_ex(
        dest,
        result,
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize)
            .offset(-(1 as ::core::ffi::c_int as isize))
            .offset_from(result) as ::core::ffi::c_long as size_t,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_unsigned(mut dest: *mut smart_str, mut num: zend_ulong) {
    smart_str_append_unsigned_ex(dest, num, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    smart_str_appendl_ex(dest, src, length, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_appends(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
) {
    smart_str_appendl_ex(dest, src, strlen(src), php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_append(mut dest: *mut smart_str, mut src: *const zend_string) {
    smart_str_append_ex(dest, src, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(mut dest: *mut smart_str, mut ch: ::core::ffi::c_char) {
    smart_str_appendc_ex(dest, ch, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline]
unsafe extern "C" fn php_base64_encode(
    mut str: *const ::core::ffi::c_uchar,
    mut len: size_t,
) -> *mut zend_string {
    return php_base64_encode_ex(str, len, 0 as zend_long);
}
pub const PHP_TIMEOUT_ULL_MAX: ::core::ffi::c_ulonglong = ULLONG_MAX;
pub const HTTP_HEADER_MAX_LOCATION_SIZE: ::core::ffi::c_int = 8182 as ::core::ffi::c_int;
pub const PHP_URL_REDIRECT_MAX: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const HTTP_HEADER_USER_AGENT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const HTTP_HEADER_HOST: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const HTTP_HEADER_AUTH: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const HTTP_HEADER_FROM: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const HTTP_HEADER_CONTENT_LENGTH: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const HTTP_HEADER_TYPE: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const HTTP_HEADER_CONNECTION: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const HTTP_WRAPPER_HEADER_INIT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const HTTP_WRAPPER_REDIRECTED: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const HTTP_WRAPPER_KEEP_METHOD: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const HTTP_WRAPPER_STRIP_AUTH: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
unsafe extern "C" fn next_header_line(
    mut line: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    while *line as ::core::ffi::c_int != '\0' as i32
        && *line as ::core::ffi::c_int != '\r' as i32
        && *line as ::core::ffi::c_int != '\n' as i32
    {
        line = line.offset(1);
    }
    if *line as ::core::ffi::c_int == '\r' as i32 {
        line = line.offset(1);
    }
    if *line as ::core::ffi::c_int == '\n' as i32 {
        line = line.offset(1);
    }
    return line;
}
#[inline]
unsafe extern "C" fn strip_header(
    mut header_bag: *mut ::core::ffi::c_char,
    mut lc_header_bag: *mut ::core::ffi::c_char,
    mut lc_header_name: *const ::core::ffi::c_char,
) {
    let mut name_len: size_t = strlen(lc_header_name);
    let mut lc_line: *mut ::core::ffi::c_char = lc_header_bag;
    while *lc_line as ::core::ffi::c_int != '\0' as i32 {
        if strncmp(lc_line, lc_header_name, name_len) != 0 as ::core::ffi::c_int {
            lc_line = next_header_line(lc_line);
        } else {
            let mut lc_colon: *const ::core::ffi::c_char = lc_line.offset(name_len as isize);
            while *lc_colon as ::core::ffi::c_int == ' ' as i32
                || *lc_colon as ::core::ffi::c_int == '\t' as i32
            {
                lc_colon = lc_colon.offset(1);
            }
            if *lc_colon as ::core::ffi::c_int != ':' as i32 {
                lc_line = next_header_line(lc_line);
            } else {
                let mut lc_next: *mut ::core::ffi::c_char = next_header_line(lc_line);
                while *lc_next as ::core::ffi::c_int == ' ' as i32
                    || *lc_next as ::core::ffi::c_int == '\t' as i32
                {
                    lc_next = next_header_line(lc_next);
                }
                if *lc_next as ::core::ffi::c_int == '\0' as i32 {
                    while lc_line > lc_header_bag
                        && (*lc_line.offset(-(1 as ::core::ffi::c_int as isize))
                            as ::core::ffi::c_int
                            == '\r' as i32
                            || *lc_line.offset(-(1 as ::core::ffi::c_int as isize))
                                as ::core::ffi::c_int
                                == '\n' as i32)
                    {
                        lc_line = lc_line.offset(-1);
                    }
                }
                let mut tail_len: size_t = strlen(lc_next).wrapping_add(1 as size_t);
                let mut line: *mut ::core::ffi::c_char = header_bag
                    .offset(lc_line.offset_from(lc_header_bag) as ::core::ffi::c_long as isize);
                memmove(
                    line as *mut ::core::ffi::c_void,
                    header_bag
                        .offset(lc_next.offset_from(lc_header_bag) as ::core::ffi::c_long as isize)
                        as *const ::core::ffi::c_void,
                    tail_len,
                );
                memmove(
                    lc_line as *mut ::core::ffi::c_void,
                    lc_next as *const ::core::ffi::c_void,
                    tail_len,
                );
            }
        }
    }
}
unsafe extern "C" fn check_has_header(
    mut headers: *const ::core::ffi::c_char,
    mut header: *const ::core::ffi::c_char,
) -> bool {
    let mut s: *const ::core::ffi::c_char = headers;
    loop {
        s = strstr(s, header);
        if php_zend_type_core::ptr_is_absent(s.is_null()) {
            break;
        }
        if s == headers
            || *s.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int == '\n' as i32
                && *s.offset(-(2 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                    == '\r' as i32
        {
            return 1 as ::core::ffi::c_int != 0;
        }
        s = s.offset(1);
    }
    return 0 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn php_stream_http_url_decode(
    mut component: *const zend_string,
) -> *mut zend_string {
    let mut decoded: *mut zend_string =
        zend_string_alloc((*component).len, php_zend_type_core::value_is_nonzero(false_0)) as *mut zend_string;
    (*decoded).len = php_url_decode_ex(
        &raw mut (*decoded).val as *mut ::core::ffi::c_char,
        &raw const (*component).val as *const ::core::ffi::c_char,
        (*component).len,
    );
    return decoded;
}
unsafe extern "C" fn php_stream_http_url_component_has_cntrl(
    mut component: *const zend_string,
) -> bool {
    if php_zend_type_core::ptr_is_absent(component.is_null()) {
        return php_zend_type_core::value_is_nonzero(false_0);
    }
    let mut decoded: *mut zend_string = php_stream_http_url_decode(component);
    let mut has_cntrl: bool = php_zend_type_core::value_is_nonzero(false_0);
    let mut i: size_t = 0 as size_t;
    while i < (*decoded).len {
        if *(*__ctype_b_loc()).offset(
            *(&raw mut (*decoded).val as *mut ::core::ffi::c_char).offset(i as isize)
                as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
        ) as ::core::ffi::c_int
            & _IScntrl as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
        {
            has_cntrl = php_zend_type_core::value_is_nonzero(true_0);
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }
    zend_string_efree(decoded as *mut zend_string);
    return has_cntrl;
}
unsafe extern "C" fn php_stream_handle_proxy_authorization_header(
    mut s: *const ::core::ffi::c_char,
    mut header: *mut smart_str,
) -> zend_result {
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    loop {
        while *s as ::core::ffi::c_int == ' ' as i32 || *s as ::core::ffi::c_int == '\t' as i32 {
            s = s.offset(1);
        }
        p = s;
        while php_zend_type_core::value_is_nonzero(*p as ::core::ffi::c_int)
            && *p as ::core::ffi::c_int != ':' as i32
            && *p as ::core::ffi::c_int != '\r' as i32
            && *p as ::core::ffi::c_int != '\n' as i32
        {
            p = p.offset(1);
        }
        if *p as ::core::ffi::c_int == ':' as i32 {
            p = p.offset(1);
            if p.offset_from(s) as ::core::ffi::c_long as usize
                == (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                    .wrapping_sub(1 as usize)
                && zend_binary_strcasecmp(
                    s,
                    (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                        .wrapping_sub(1 as size_t),
                    b"Proxy-Authorization:\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0 as ::core::ffi::c_int
            {
                while php_zend_type_core::value_is_nonzero(*p as ::core::ffi::c_int)
                    && *p as ::core::ffi::c_int != '\r' as i32
                    && *p as ::core::ffi::c_int != '\n' as i32
                {
                    p = p.offset(1);
                }
                smart_str_appendl(header, s, p.offset_from(s) as ::core::ffi::c_long as size_t);
                smart_str_appendl(
                    header,
                    b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
                return SUCCESS;
            } else {
                while php_zend_type_core::value_is_nonzero(*p as ::core::ffi::c_int)
                    && *p as ::core::ffi::c_int != '\r' as i32
                    && *p as ::core::ffi::c_int != '\n' as i32
                {
                    p = p.offset(1);
                }
            }
        }
        s = p;
        while *s as ::core::ffi::c_int == '\r' as i32 || *s as ::core::ffi::c_int == '\n' as i32 {
            s = s.offset(1);
        }
        if !(php_zend_type_core::value_is_nonzero(*s as ::core::ffi::c_int)) {
            break;
        }
    }
    return FAILURE;
}
unsafe extern "C" fn php_stream_http_response_header_info_init(
    mut header_info: *mut php_stream_http_response_header_info,
) {
    memset(
        header_info as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stream_http_response_header_info>() as size_t,
    );
    (*header_info).follow_location = 1 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn php_stream_http_response_header_trim(
    mut http_header_line: *mut ::core::ffi::c_char,
    mut http_header_line_length: *mut size_t,
) -> bool {
    let mut http_header_line_end: *mut ::core::ffi::c_char = http_header_line
        .offset(*http_header_line_length as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    while http_header_line_end >= http_header_line
        && (*http_header_line_end as ::core::ffi::c_int == '\n' as i32
            || *http_header_line_end as ::core::ffi::c_int == '\r' as i32)
    {
        http_header_line_end = http_header_line_end.offset(-1);
    }
    let mut space_trim: bool = *http_header_line_end as ::core::ffi::c_int == ' ' as i32
        || *http_header_line_end as ::core::ffi::c_int == '\t' as i32;
    if space_trim {
        loop {
            http_header_line_end = http_header_line_end.offset(-1);
            if !(http_header_line_end >= http_header_line
                && (*http_header_line_end as ::core::ffi::c_int == ' ' as i32
                    || *http_header_line_end as ::core::ffi::c_int == '\t' as i32))
            {
                break;
            }
        }
    }
    http_header_line_end = http_header_line_end.offset(1);
    *http_header_line_end = '\0' as i32 as ::core::ffi::c_char;
    *http_header_line_length =
        http_header_line_end.offset_from(http_header_line) as ::core::ffi::c_long as size_t;
    return space_trim;
}
unsafe extern "C" fn php_stream_http_response_headers_parse(
    mut wrapper: *mut php_stream_wrapper,
    mut stream: *mut php_stream,
    mut context: *mut php_stream_context,
    mut options: ::core::ffi::c_int,
    mut last_header: *mut smart_str,
    mut header_line: *mut ::core::ffi::c_char,
    mut header_line_length: *mut size_t,
    mut response_code: ::core::ffi::c_int,
    mut response_header: *mut zval,
    mut header_info: *mut php_stream_http_response_header_info,
) -> bool {
    if php_zend_type_core::ptr_is_present(header_line.is_null())
        && (*header_line as ::core::ffi::c_int != '\n' as i32
            && *header_line as ::core::ffi::c_int != '\r' as i32)
    {
        if php_stream_http_response_header_trim(header_line, header_line_length)
            as ::core::ffi::c_int
            != 0
            && *header_line_length == 0 as size_t
        {
            return php_zend_type_core::value_is_nonzero(true_0);
        }
        if php_zend_type_core::ptr_is_present(header_line.is_null())
            && (*header_line as ::core::ffi::c_int == ' ' as i32
                || *header_line as ::core::ffi::c_int == '\t' as i32)
        {
            let mut http_folded_header_line: *mut ::core::ffi::c_char = header_line;
            let mut http_folded_header_line_length: size_t = *header_line_length;
            while *http_folded_header_line as ::core::ffi::c_int == ' ' as i32
                || *http_folded_header_line as ::core::ffi::c_int == '\t' as i32
            {
                http_folded_header_line = http_folded_header_line.offset(1);
                http_folded_header_line_length = http_folded_header_line_length.wrapping_sub(1);
            }
            smart_str_appendc(last_header, ' ' as i32 as ::core::ffi::c_char);
            smart_str_appendl(
                last_header,
                http_folded_header_line,
                http_folded_header_line_length,
            );
            return php_zend_type_core::value_is_nonzero(true_0);
        }
    }
    let mut last_header_line_str: *mut zend_string = smart_str_extract(last_header);
    let mut last_header_line: *mut ::core::ffi::c_char =
        &raw mut (*last_header_line_str).val as *mut ::core::ffi::c_char;
    let mut last_header_line_length: size_t = (*last_header_line_str).len;
    let mut last_header_line_end: *mut ::core::ffi::c_char = (&raw mut (*last_header_line_str).val
        as *mut ::core::ffi::c_char)
        .offset((*last_header_line_str).len as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    let mut last_header_value: *mut ::core::ffi::c_char = memchr(
        last_header_line as *const ::core::ffi::c_void,
        ':' as i32,
        last_header_line_length,
    ) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(last_header_value.is_null()) {
        let mut last_header_name: *mut ::core::ffi::c_char =
            last_header_line.offset(1 as ::core::ffi::c_int as isize);
        while last_header_name < last_header_value {
            if *last_header_name as ::core::ffi::c_int == ' ' as i32
                || *last_header_name as ::core::ffi::c_int == '\t' as i32
            {
                (*header_info).error = php_zend_type_core::value_is_nonzero(true_0);
                php_stream_wrapper_log_error(
                    wrapper,
                    options,
                    b"HTTP invalid response format (space in header name)!\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                zend_string_efree(last_header_line_str as *mut zend_string);
                return php_zend_type_core::value_is_nonzero(false_0);
            }
            last_header_name = last_header_name.offset(1);
        }
        last_header_value = last_header_value.offset(1);
        while last_header_value < last_header_line_end
            && (*last_header_value as ::core::ffi::c_int == ' ' as i32
                || *last_header_value as ::core::ffi::c_int == '\t' as i32)
        {
            last_header_value = last_header_value.offset(1);
        }
    } else {
        (*header_info).error = php_zend_type_core::value_is_nonzero(true_0);
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"HTTP invalid response format (no colon in header line)!\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zend_string_efree(last_header_line_str as *mut zend_string);
        return php_zend_type_core::value_is_nonzero(false_0);
    }
    let mut store_header: bool = php_zend_type_core::value_is_nonzero(true_0);
    let mut tmpzval: *mut zval = ::core::ptr::null_mut::<zval>();
    if strncasecmp(
        last_header_line,
        b"Location:\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t).wrapping_sub(1 as size_t),
    ) == 0
    {
        if php_zend_type_core::ptr_is_present(context.is_null()) && {
            tmpzval = php_stream_context_get_option(
                context,
                b"http\0" as *const u8 as *const ::core::ffi::c_char,
                b"follow_location\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(tmpzval.is_null())
        } {
            (*header_info).follow_location = zend_is_true(tmpzval);
        } else if !(response_code >= 300 as ::core::ffi::c_int
            && response_code < 304 as ::core::ffi::c_int
            || 307 as ::core::ffi::c_int == response_code
            || 308 as ::core::ffi::c_int == response_code)
        {
            (*header_info).follow_location = 0 as ::core::ffi::c_int != 0;
        }
        let mut last_header_value_len: size_t = strlen(last_header_value);
        if last_header_value_len > HTTP_HEADER_MAX_LOCATION_SIZE as size_t {
            (*header_info).error = php_zend_type_core::value_is_nonzero(true_0);
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"HTTP Location header size is over the limit of %d bytes\0" as *const u8
                    as *const ::core::ffi::c_char,
                HTTP_HEADER_MAX_LOCATION_SIZE,
            );
            zend_string_efree(last_header_line_str as *mut zend_string);
            return php_zend_type_core::value_is_nonzero(false_0);
        }
        if php_zend_type_core::ptr_is_absent((*header_info).location.is_null()) {
            (*header_info).location = (if 0 != 0 {
                if last_header_value_len.wrapping_add(1 as size_t) <= 8 as size_t {
                    _emalloc_8()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 16 as size_t {
                    _emalloc_16()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 24 as size_t {
                    _emalloc_24()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 32 as size_t {
                    _emalloc_32()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 40 as size_t {
                    _emalloc_40()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 48 as size_t {
                    _emalloc_48()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 56 as size_t {
                    _emalloc_56()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 64 as size_t {
                    _emalloc_64()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 80 as size_t {
                    _emalloc_80()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 96 as size_t {
                    _emalloc_96()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 112 as size_t {
                    _emalloc_112()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 128 as size_t {
                    _emalloc_128()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 160 as size_t {
                    _emalloc_160()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 192 as size_t {
                    _emalloc_192()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 224 as size_t {
                    _emalloc_224()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 256 as size_t {
                    _emalloc_256()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 320 as size_t {
                    _emalloc_320()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 384 as size_t {
                    _emalloc_384()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 448 as size_t {
                    _emalloc_448()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 512 as size_t {
                    _emalloc_512()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 640 as size_t {
                    _emalloc_640()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 768 as size_t {
                    _emalloc_768()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 896 as size_t {
                    _emalloc_896()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 1024 as size_t {
                    _emalloc_1024()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 1280 as size_t {
                    _emalloc_1280()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 1536 as size_t {
                    _emalloc_1536()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 1792 as size_t {
                    _emalloc_1792()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 2048 as size_t {
                    _emalloc_2048()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 2560 as size_t {
                    _emalloc_2560()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= 3072 as size_t {
                    _emalloc_3072()
                } else if last_header_value_len.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(last_header_value_len.wrapping_add(1 as size_t))
                } else {
                    _emalloc_huge(last_header_value_len.wrapping_add(1 as size_t))
                }
            } else {
                _emalloc(last_header_value_len.wrapping_add(1 as size_t))
            }) as *mut ::core::ffi::c_char;
        } else if (*header_info).location_len <= last_header_value_len {
            (*header_info).location = _erealloc(
                (*header_info).location as *mut ::core::ffi::c_void,
                last_header_value_len.wrapping_add(1 as size_t),
            ) as *mut ::core::ffi::c_char;
        }
        (*header_info).location_len = last_header_value_len;
        memcpy(
            (*header_info).location as *mut ::core::ffi::c_void,
            last_header_value as *const ::core::ffi::c_void,
            last_header_value_len.wrapping_add(1 as size_t),
        );
    } else if strncasecmp(
        last_header_line,
        b"Content-Type:\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t).wrapping_sub(1 as size_t),
    ) == 0
    {
        if php_zend_type_core::ptr_is_present(context.is_null()) && php_zend_type_core::ptr_is_present((*context).notifier.is_null()) {
            php_stream_notification_notify(
                context,
                4 as ::core::ffi::c_int,
                PHP_STREAM_NOTIFY_SEVERITY_INFO,
                last_header_value,
                0 as ::core::ffi::c_int,
                0 as size_t,
                0 as size_t,
                NULL_1,
            );
        }
    } else if strncasecmp(
        last_header_line,
        b"Content-Length:\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t).wrapping_sub(1 as size_t),
    ) == 0
    {
        let mut ptr: *const ::core::ffi::c_char = last_header_value;
        if *ptr as ::core::ffi::c_int >= '0' as i32 && *ptr as ::core::ffi::c_int <= '9' as i32 {
            let mut endptr: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut parsed: size_t =
                strtoull(ptr, &raw mut endptr, 10 as ::core::ffi::c_int) as size_t;
            if php_zend_type_core::ptr_is_present(endptr.is_null()) && *endptr == 0 {
                (*header_info).file_size =
                    if parsed < i64::MAX as size_t {
                        parsed
                    } else {
                        i64::MAX as size_t
                    };
                if php_zend_type_core::ptr_is_present(context.is_null()) && php_zend_type_core::ptr_is_present((*context).notifier.is_null()) {
                    php_stream_notification_notify(
                        context,
                        PHP_STREAM_NOTIFY_FILE_SIZE_IS,
                        PHP_STREAM_NOTIFY_SEVERITY_INFO,
                        last_header_line,
                        0 as ::core::ffi::c_int,
                        0 as size_t,
                        (*header_info).file_size,
                        NULL_1,
                    );
                }
            }
        }
    } else if strncasecmp(
        last_header_line,
        b"Transfer-Encoding:\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t).wrapping_sub(1 as size_t),
    ) == 0
        && strncasecmp(
            last_header_value,
            b"Chunked\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        if php_zend_type_core::flags_are_clear(options, STREAM_ONLY_GET_HEADERS) {
            let mut decode: bool = php_zend_type_core::value_is_nonzero(true_0);
            if php_zend_type_core::ptr_is_present(context.is_null()) && {
                tmpzval = php_stream_context_get_option(
                    context,
                    b"http\0" as *const u8 as *const ::core::ffi::c_char,
                    b"auto_decode\0" as *const u8 as *const ::core::ffi::c_char,
                );
                php_zend_type_core::ptr_is_present(tmpzval.is_null())
            } {
                decode = zend_is_true(tmpzval);
            }
            if decode {
                if php_zend_type_core::ptr_is_present((*header_info).transfer_encoding.is_null()) {
                    php_stream_filter_free((*header_info).transfer_encoding);
                }
                (*header_info).transfer_encoding = php_stream_filter_create(
                    b"dechunk\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null_mut::<zval>(),
                    (*stream).is_persistent() as uint8_t,
                );
                if php_zend_type_core::ptr_is_present((*header_info).transfer_encoding.is_null()) {
                    store_header = php_zend_type_core::value_is_nonzero(false_0);
                }
            }
        }
    }
    if store_header {
        let mut http_header: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __z: *mut zval = &raw mut http_header;
        let mut __s: *mut zend_string = last_header_line_str;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        zend_hash_next_index_insert(
            (*response_header).value.arr as *mut HashTable,
            &raw mut http_header,
        );
    } else {
        zend_string_efree(last_header_line_str as *mut zend_string);
    }
    return php_zend_type_core::value_is_nonzero(false_0);
}
unsafe extern "C" fn php_stream_url_wrap_http_ex(
    mut wrapper: *mut php_stream_wrapper,
    mut path: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut opened_path: *mut *mut zend_string,
    mut context: *mut php_stream_context,
    mut redirect_max: ::core::ffi::c_int,
    mut flags: ::core::ffi::c_int,
    mut response_header: *mut zval,
) -> *mut php_stream {
    let mut current_block: u64;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut resource: *mut php_uri = ::core::ptr::null_mut::<php_uri>();
    let mut use_ssl: ::core::ffi::c_int = 0;
    let mut use_proxy: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut tmp: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ua_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ua_zval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tmpzval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ssl_proxy_peer_name: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut reqok: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut http_header_line: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut last_header: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut header_info: php_stream_http_response_header_info =
        _php_stream_http_response_header_info {
            transfer_encoding: ::core::ptr::null_mut::<php_stream_filter>(),
            file_size: 0,
            error: false,
            follow_location: false,
            location: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            location_len: 0,
        };
    let mut tmp_line: [::core::ffi::c_char; 128] = [0; 128];
    let mut chunk_size: size_t = 0 as size_t;
    let mut eol_detect: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut transport_string: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut errstr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut have_header: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut request_fulluri: bool = php_zend_type_core::value_is_nonzero(false_0);
    let mut ignore_errors: bool = php_zend_type_core::value_is_nonzero(false_0);
    let mut timeout: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut user_headers: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut header_init: ::core::ffi::c_int =
        (php_zend_type_core::flags_any_set(flags, HTTP_WRAPPER_HEADER_INIT)) as ::core::ffi::c_int;
    let mut redirected: ::core::ffi::c_int =
        (php_zend_type_core::flags_any_set(flags, HTTP_WRAPPER_REDIRECTED)) as ::core::ffi::c_int;
    let mut redirect_keep_method: ::core::ffi::c_int =
        (php_zend_type_core::flags_any_set(flags, HTTP_WRAPPER_KEEP_METHOD)) as ::core::ffi::c_int;
    let mut response_code: ::core::ffi::c_int = 0;
    let mut req_buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut custom_request_method: bool = false;
    tmp_line[0 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
    if redirect_max < 1 as ::core::ffi::c_int {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"Redirection limit reached, aborting\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<php_stream>();
    }
    let mut uri_parser: *const php_uri_parser = php_stream_context_get_uri_parser(
        b"http\0" as *const u8 as *const ::core::ffi::c_char,
        context,
    ) as *const php_uri_parser;
    if php_zend_type_core::ptr_is_absent(uri_parser.is_null()) {
        zend_value_error(
            b"%s(): Provided stream context has invalid value for the \"uri_parser_class\" option\0"
                as *const u8 as *const ::core::ffi::c_char,
            get_active_function_name(),
        );
        return ::core::ptr::null_mut::<php_stream>();
    }
    resource = php_uri_parse_to_struct(
        uri_parser,
        path,
        strlen(path),
        PHP_URI_COMPONENT_READ_MODE_RAW,
        php_zend_type_core::value_is_nonzero(true_0),
    );
    if php_zend_type_core::ptr_is_absent(resource.is_null()) {
        return ::core::ptr::null_mut::<php_stream>();
    }
    if !((*(*resource).scheme).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize).wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*(*resource).scheme).val as *mut ::core::ffi::c_char,
            (*(*resource).scheme).len,
            b"http\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0)
        && !((*(*resource).scheme).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*(*resource).scheme).val as *mut ::core::ffi::c_char,
                (*(*resource).scheme).len,
                b"https\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0)
    {
        if php_zend_type_core::ptr_is_absent(context.is_null())
            || {
                tmpzval = php_stream_context_get_option(
                    context,
                    (*(*wrapper).wops).label,
                    b"proxy\0" as *const u8 as *const ::core::ffi::c_char,
                );
                php_zend_type_core::ptr_is_absent(tmpzval.is_null())
            }
            || zval_get_type(tmpzval) as ::core::ffi::c_int != IS_STRING
            || (*(*tmpzval).value.str_0).len == 0 as size_t
        {
            php_uri_struct_free(resource);
            return _php_stream_open_wrapper_ex(
                path,
                mode,
                0x8 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<*mut zend_string>(),
                context,
            );
        }
        request_fulluri = php_zend_type_core::value_is_nonzero(true_0);
        use_ssl = 0 as ::core::ffi::c_int;
        use_proxy = 1 as ::core::ffi::c_int;
        transport_string =
            zend_string_copy((*tmpzval).value.str_0 as *mut zend_string) as *mut zend_string;
    } else {
        if !strpbrk(mode, b"awx+\0" as *const u8 as *const ::core::ffi::c_char).is_null() {
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"HTTP wrapper does not support writeable connections\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            php_uri_struct_free(resource);
            return ::core::ptr::null_mut::<php_stream>();
        }
        if php_zend_type_core::ptr_is_present(context.is_null()) && {
            tmpzval = php_stream_context_get_option(
                context,
                b"http\0" as *const u8 as *const ::core::ffi::c_char,
                b"request_fulluri\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(tmpzval.is_null())
        } {
            request_fulluri = zend_is_true(tmpzval);
        }
        use_ssl = ((*(*resource).scheme).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*(*resource).scheme).val as *mut ::core::ffi::c_char,
                (*(*resource).scheme).len,
                b"https\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0) as ::core::ffi::c_int;
        if php_zend_type_core::value_is_nonzero(use_ssl) && php_zend_type_core::value_is_zero((*resource).port) {
            (*resource).port = 443 as zend_long;
        } else if php_zend_type_core::value_is_zero((*resource).port) {
            (*resource).port = 80 as zend_long;
        }
        if php_zend_type_core::ptr_is_present(context.is_null())
            && {
                tmpzval = php_stream_context_get_option(
                    context,
                    (*(*wrapper).wops).label,
                    b"proxy\0" as *const u8 as *const ::core::ffi::c_char,
                );
                php_zend_type_core::ptr_is_present(tmpzval.is_null())
            }
            && zval_get_type(tmpzval) as ::core::ffi::c_int == IS_STRING
            && (*(*tmpzval).value.str_0).len > 0 as size_t
        {
            use_proxy = 1 as ::core::ffi::c_int;
            transport_string =
                zend_string_copy((*tmpzval).value.str_0 as *mut zend_string) as *mut zend_string;
        } else {
            transport_string = zend_strpprintf(
                0 as size_t,
                b"%s://%s:%ld\0" as *const u8 as *const ::core::ffi::c_char,
                if php_zend_type_core::value_is_nonzero(use_ssl) {
                    b"ssl\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"tcp\0" as *const u8 as *const ::core::ffi::c_char
                },
                &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
                (*resource).port,
            );
        }
    }
    if php_zend_type_core::value_is_nonzero(request_fulluri as ::core::ffi::c_int)
        && (!strchr(path, '\n' as i32).is_null() || !strchr(path, '\r' as i32).is_null())
    {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"HTTP wrapper full URI path does not allow CR or LF characters\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_uri_struct_free(resource);
        zend_string_release(transport_string as *mut zend_string);
        return ::core::ptr::null_mut::<php_stream>();
    }
    if php_zend_type_core::ptr_is_present(context.is_null()) && {
        tmpzval = php_stream_context_get_option(
            context,
            (*(*wrapper).wops).label,
            b"timeout\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_zend_type_core::ptr_is_present(tmpzval.is_null())
    } {
        let mut d: ::core::ffi::c_double = zval_get_double(tmpzval);
        let timeoutmax: ::core::ffi::c_double =
            PHP_TIMEOUT_ULL_MAX as ::core::ffi::c_double / 1000000.0f64;
        if d > timeoutmax {
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"timeout must be lower than %lu\0" as *const u8 as *const ::core::ffi::c_char,
                timeoutmax as zend_ulong,
            );
            zend_string_release(transport_string as *mut zend_string);
            php_uri_struct_free(resource);
            return ::core::ptr::null_mut::<php_stream>();
        }
        timeout.tv_sec = d as time_t as __time_t;
        timeout.tv_usec = ((d - timeout.tv_sec as ::core::ffi::c_double)
            * 1000000 as ::core::ffi::c_int as ::core::ffi::c_double)
            as size_t as __suseconds_t;
    } else {
        timeout.tv_sec = file_globals.default_socket_timeout as __time_t;
        timeout.tv_usec = 0 as __suseconds_t;
    }
    stream = _php_stream_xport_create(
        &raw mut (*transport_string).val as *mut ::core::ffi::c_char,
        (*transport_string).len,
        options,
        0 as ::core::ffi::c_int | 2 as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
        &raw mut timeout,
        context,
        &raw mut errstr,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    );
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        _php_stream_set_option(
            stream,
            4 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            &raw mut timeout as *mut ::core::ffi::c_void,
        );
    }
    if php_zend_type_core::ptr_is_present(errstr.is_null()) {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*errstr).val as *mut ::core::ffi::c_char,
        );
        zend_string_release_ex(errstr as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        errstr = ::core::ptr::null_mut::<zend_string>();
    }
    zend_string_release(transport_string as *mut zend_string);
    if php_zend_type_core::ptr_is_present(stream.is_null()) && php_zend_type_core::value_is_nonzero(use_proxy) && php_zend_type_core::value_is_nonzero(use_ssl) {
        let mut header: smart_str = smart_str {
            s: ::core::ptr::null_mut::<zend_string>(),
            a: 0,
        };
        let mut reset_ssl_peer_name: bool = php_zend_type_core::value_is_nonzero(false_0);
        if php_zend_type_core::ptr_is_absent(context.is_null()) || {
            tmpzval = php_stream_context_get_option(
                context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"peer_name\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_absent(tmpzval.is_null())
        } {
            let mut __z: *mut zval = &raw mut ssl_proxy_peer_name;
            let mut __s: *mut zend_string = (*resource).host;
            (*__z).value.str_0 = __s as *mut zend_string;
            if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            } else {
                zend_gc_addref(&raw mut (*__s).gc);
                (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            }
            php_stream_context_set_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                    (*(*stream).ctx).ptr
                } else {
                    NULL_1
                }) as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"peer_name\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut ssl_proxy_peer_name,
            );
            zval_ptr_dtor(&raw mut ssl_proxy_peer_name);
            reset_ssl_peer_name = php_zend_type_core::value_is_nonzero(true_0);
        }
        smart_str_appendl(
            &raw mut header,
            b"CONNECT \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        smart_str_appends(
            &raw mut header,
            &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
        );
        smart_str_appendc(&raw mut header, ':' as i32 as ::core::ffi::c_char);
        smart_str_append_unsigned(&raw mut header, (*resource).port as zend_ulong);
        smart_str_appendl(
            &raw mut header,
            b" HTTP/1.0\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        if php_zend_type_core::ptr_is_present(context.is_null()) && {
            tmpzval = php_stream_context_get_option(
                context,
                b"http\0" as *const u8 as *const ::core::ffi::c_char,
                b"header\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(tmpzval.is_null())
        } {
            let mut s: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
            if zval_get_type(tmpzval) as ::core::ffi::c_int == IS_ARRAY {
                let mut tmpheader: *mut zval = ::core::ptr::null_mut::<zval>();
                let mut __ht: *const HashTable = (*tmpzval).value.arr;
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
                        tmpheader = _z;
                        if zval_get_type(tmpheader) as ::core::ffi::c_int == IS_STRING {
                            s = &raw mut (*(*tmpheader).value.str_0).val
                                as *mut ::core::ffi::c_char;
                            if php_stream_handle_proxy_authorization_header(s, &raw mut header)
                                as ::core::ffi::c_int
                                == SUCCESS as ::core::ffi::c_int
                            {
                                break;
                            }
                        }
                    }
                    _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
                    _count = _count.wrapping_sub(1);
                }
            } else if zval_get_type(tmpzval) as ::core::ffi::c_int == IS_STRING
                && (*(*tmpzval).value.str_0).len != 0
            {
                s = &raw mut (*(*tmpzval).value.str_0).val as *mut ::core::ffi::c_char;
                php_stream_handle_proxy_authorization_header(s, &raw mut header)
                    as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int;
            }
        }
        smart_str_appendl(
            &raw mut header,
            b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        if _php_stream_write(
            stream,
            &raw mut (*header.s).val as *mut ::core::ffi::c_char,
            (*header.s).len,
        ) as size_t
            != (*header.s).len
        {
            if reset_ssl_peer_name {
                php_stream_context_unset_option(
                    (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                        (*(*stream).ctx).ptr
                    } else {
                        NULL_1
                    }) as *mut php_stream_context,
                    b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                    b"peer_name\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"Cannot connect to HTTPS server through proxy\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
            stream = ::core::ptr::null_mut::<php_stream>();
        }
        smart_str_free(&raw mut header);
        if php_zend_type_core::ptr_is_present(stream.is_null()) {
            let mut header_line: [::core::ffi::c_char; 1024] = [0; 1024];
            while !_php_stream_get_line(
                stream,
                &raw mut header_line as *mut ::core::ffi::c_char,
                (1024 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                ::core::ptr::null_mut::<size_t>(),
            )
            .is_null()
            {
                if header_line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                    == '\n' as i32
                    || header_line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                        == '\r' as i32
                    || header_line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                        == '\0' as i32
                {
                    break;
                }
            }
        }
        if php_zend_type_core::ptr_is_present(stream.is_null()) {
            let mut old_context: *mut php_stream_context = (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                (*(*stream).ctx).ptr
            } else {
                NULL_1
            })
                as *mut php_stream_context;
            if php_stream_xport_crypto_setup(
                stream,
                STREAM_CRYPTO_METHOD_SSLv23_CLIENT,
                ::core::ptr::null_mut::<php_stream>(),
            ) < 0 as ::core::ffi::c_int
                || php_stream_xport_crypto_enable(stream, 1 as ::core::ffi::c_int)
                    < 0 as ::core::ffi::c_int
            {
                php_stream_wrapper_log_error(
                    wrapper,
                    options,
                    b"Cannot connect to HTTPS server through proxy\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                stream = ::core::ptr::null_mut::<php_stream>();
            }
            if reset_ssl_peer_name {
                php_stream_context_unset_option(
                    old_context,
                    b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                    b"peer_name\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
    }
    php_stream_http_response_header_info_init(&raw mut header_info);
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        if php_zend_type_core::flags_any_set(options, STREAM_WILL_CAST) {
            chunk_size = _php_stream_set_option(
                stream,
                PHP_STREAM_OPTION_SET_CHUNK_SIZE,
                1 as ::core::ffi::c_int,
                NULL_1,
            ) as size_t;
        }
        eol_detect = ((*stream).flags
            & (PHP_STREAM_FLAG_DETECT_EOL | PHP_STREAM_FLAG_EOL_MAC) as uint32_t)
            as ::core::ffi::c_int;
        (*stream).flags &= !(PHP_STREAM_FLAG_DETECT_EOL | PHP_STREAM_FLAG_EOL_MAC) as uint32_t;
        php_stream_context_set(stream, context);
        if php_zend_type_core::ptr_is_present(context.is_null()) && php_zend_type_core::ptr_is_present((*context).notifier.is_null()) {
            php_stream_notification_notify(
                context,
                2 as ::core::ffi::c_int,
                PHP_STREAM_NOTIFY_SEVERITY_INFO,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                0 as ::core::ffi::c_int,
                0 as size_t,
                0 as size_t,
                NULL_1,
            );
        }
        if php_zend_type_core::value_is_nonzero(header_init) && php_zend_type_core::ptr_is_present(context.is_null()) && {
            tmpzval = php_stream_context_get_option(
                context,
                b"http\0" as *const u8 as *const ::core::ffi::c_char,
                b"max_redirects\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(tmpzval.is_null())
        } {
            redirect_max = zval_get_long(tmpzval) as ::core::ffi::c_int;
        }
        custom_request_method = 0 as ::core::ffi::c_int != 0;
        if php_zend_type_core::ptr_is_present(context.is_null()) && {
            tmpzval = php_stream_context_get_option(
                context,
                b"http\0" as *const u8 as *const ::core::ffi::c_char,
                b"method\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(tmpzval.is_null())
        } {
            if zval_get_type(tmpzval) as ::core::ffi::c_int == IS_STRING
                && (*(*tmpzval).value.str_0).len > 0 as size_t
            {
                if php_zend_type_core::value_is_zero(redirected)
                    || php_zend_type_core::value_is_nonzero(redirect_keep_method)
                    || zend_string_equals_cstr(
                        (*tmpzval).value.str_0,
                        b"GET\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as ::core::ffi::c_int
                        != 0
                    || zend_string_equals_cstr(
                        (*tmpzval).value.str_0,
                        b"HEAD\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as ::core::ffi::c_int
                        != 0
                {
                    custom_request_method = 1 as ::core::ffi::c_int != 0;
                    smart_str_append(&raw mut req_buf, (*tmpzval).value.str_0);
                    smart_str_appendc(&raw mut req_buf, ' ' as i32 as ::core::ffi::c_char);
                }
            }
        }
        if !custom_request_method {
            smart_str_appends(
                &raw mut req_buf,
                b"GET \0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if request_fulluri {
            smart_str_appends(&raw mut req_buf, path);
        } else {
            if php_zend_type_core::ptr_is_present((*resource).path.is_null()) && (*(*resource).path).len != 0 {
                smart_str_appends(
                    &raw mut req_buf,
                    &raw mut (*(*resource).path).val as *mut ::core::ffi::c_char,
                );
            } else {
                smart_str_appendc(&raw mut req_buf, '/' as i32 as ::core::ffi::c_char);
            }
            if php_zend_type_core::ptr_is_present((*resource).query.is_null()) {
                smart_str_appendc(&raw mut req_buf, '?' as i32 as ::core::ffi::c_char);
                smart_str_appends(
                    &raw mut req_buf,
                    &raw mut (*(*resource).query).val as *mut ::core::ffi::c_char,
                );
            }
        }
        if php_zend_type_core::ptr_is_present(context.is_null()) && {
            tmpzval = php_stream_context_get_option(
                context,
                b"http\0" as *const u8 as *const ::core::ffi::c_char,
                b"protocol_version\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(tmpzval.is_null())
        } {
            smart_str_appends(
                &raw mut req_buf,
                b" HTTP/\0" as *const u8 as *const ::core::ffi::c_char,
            );
            smart_str_append_printf(
                &raw mut req_buf,
                b"%.1F\0" as *const u8 as *const ::core::ffi::c_char,
                zval_get_double(tmpzval),
            );
            smart_str_appends(
                &raw mut req_buf,
                b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            smart_str_appends(
                &raw mut req_buf,
                b" HTTP/1.1\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if php_zend_type_core::ptr_is_present(context.is_null()) && {
            tmpzval = php_stream_context_get_option(
                context,
                b"http\0" as *const u8 as *const ::core::ffi::c_char,
                b"header\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(tmpzval.is_null())
        } {
            tmp = ::core::ptr::null_mut::<zend_string>();
            if zval_get_type(tmpzval) as ::core::ffi::c_int == IS_ARRAY {
                let mut tmpheader_0: *mut zval = ::core::ptr::null_mut::<zval>();
                let mut tmpstr: smart_str = smart_str {
                    s: ::core::ptr::null_mut::<zend_string>(),
                    a: 0,
                };
                let mut __ht_0: *const HashTable = (*tmpzval).value.arr;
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
                        tmpheader_0 = _z_0;
                        if zval_get_type(tmpheader_0) as ::core::ffi::c_int == IS_STRING {
                            smart_str_append(&raw mut tmpstr, (*tmpheader_0).value.str_0);
                            smart_str_appendl(
                                &raw mut tmpstr,
                                b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                                    .wrapping_sub(1 as size_t),
                            );
                        }
                    }
                    _z_0 = (_z_0 as *mut ::core::ffi::c_char).offset(_size_0 as isize) as *mut zval;
                    _count_0 = _count_0.wrapping_sub(1);
                }
                smart_str_0(&raw mut tmpstr);
                if php_zend_type_core::ptr_is_present(tmpstr.s.is_null()) {
                    tmp = php_trim(
                        tmpstr.s,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        0 as size_t,
                        3 as ::core::ffi::c_int,
                    );
                    smart_str_free(&raw mut tmpstr);
                }
            } else if zval_get_type(tmpzval) as ::core::ffi::c_int == IS_STRING
                && (*(*tmpzval).value.str_0).len != 0
            {
                tmp = php_trim(
                    (*tmpzval).value.str_0 as *mut zend_string,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    0 as size_t,
                    3 as ::core::ffi::c_int,
                );
            }
            if php_zend_type_core::ptr_is_present(tmp.is_null()) && php_zend_type_core::value_is_nonzero((*tmp).len) {
                let mut s_0: *mut ::core::ffi::c_char =
                    ::core::ptr::null_mut::<::core::ffi::c_char>();
                let mut t: *mut ::core::ffi::c_char =
                    ::core::ptr::null_mut::<::core::ffi::c_char>();
                user_headers =
                    _estrndup(&raw mut (*tmp).val as *mut ::core::ffi::c_char, (*tmp).len);
                if php_zend_type_core::flags_any_set(zval_gc_flags((*tmp).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                    tmp = zend_string_init(
                        &raw mut (*tmp).val as *mut ::core::ffi::c_char,
                        (*tmp).len,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                } else if zend_gc_refcount(&raw mut (*tmp).gc) > 1 as uint32_t {
                    zend_gc_delref(&raw mut (*tmp).gc);
                    tmp = zend_string_init(
                        &raw mut (*tmp).val as *mut ::core::ffi::c_char,
                        (*tmp).len,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                }
                zend_str_tolower(&raw mut (*tmp).val as *mut ::core::ffi::c_char, (*tmp).len);
                t = &raw mut (*tmp).val as *mut ::core::ffi::c_char;
                if php_zend_type_core::value_is_zero(header_init) && php_zend_type_core::value_is_zero(redirect_keep_method) {
                    strip_header(
                        user_headers,
                        t,
                        b"content-length\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    strip_header(
                        user_headers,
                        t,
                        b"content-type\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                if php_zend_type_core::flags_any_set(flags, HTTP_WRAPPER_STRIP_AUTH) {
                    strip_header(
                        user_headers,
                        t,
                        b"authorization\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    strip_header(
                        user_headers,
                        t,
                        b"cookie\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    if php_zend_type_core::value_is_zero(use_proxy) {
                        strip_header(
                            user_headers,
                            t,
                            b"proxy-authorization\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                }
                if *user_headers as ::core::ffi::c_int == '\0' as i32 {
                    _efree(user_headers as *mut ::core::ffi::c_void);
                    user_headers = ::core::ptr::null_mut::<::core::ffi::c_char>();
                }
                if check_has_header(
                    t,
                    b"user-agent:\0" as *const u8 as *const ::core::ffi::c_char,
                ) {
                    have_header |= HTTP_HEADER_USER_AGENT;
                }
                if check_has_header(t, b"host:\0" as *const u8 as *const ::core::ffi::c_char) {
                    have_header |= HTTP_HEADER_HOST;
                }
                if check_has_header(t, b"from:\0" as *const u8 as *const ::core::ffi::c_char) {
                    have_header |= HTTP_HEADER_FROM;
                }
                if check_has_header(
                    t,
                    b"authorization:\0" as *const u8 as *const ::core::ffi::c_char,
                ) {
                    have_header |= HTTP_HEADER_AUTH;
                }
                if check_has_header(
                    t,
                    b"content-length:\0" as *const u8 as *const ::core::ffi::c_char,
                ) {
                    have_header |= HTTP_HEADER_CONTENT_LENGTH;
                }
                if check_has_header(
                    t,
                    b"content-type:\0" as *const u8 as *const ::core::ffi::c_char,
                ) {
                    have_header |= HTTP_HEADER_TYPE;
                }
                if check_has_header(
                    t,
                    b"connection:\0" as *const u8 as *const ::core::ffi::c_char,
                ) {
                    have_header |= HTTP_HEADER_CONNECTION;
                }
                if php_zend_type_core::value_is_nonzero(use_proxy)
                    && php_zend_type_core::value_is_nonzero(use_ssl)
                    && {
                        s_0 = strstr(
                            t,
                            b"proxy-authorization:\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        php_zend_type_core::ptr_is_present(s_0.is_null())
                    }
                    && (s_0 == t
                        || *s_0.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                            == '\n' as i32)
                {
                    let mut p: *mut ::core::ffi::c_char = s_0
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize as isize
                        )
                        .offset(-(1 as ::core::ffi::c_int as isize));
                    while s_0 > t
                        && (*s_0.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                            == ' ' as i32
                            || *s_0.offset(-(1 as ::core::ffi::c_int as isize))
                                as ::core::ffi::c_int
                                == '\t' as i32)
                    {
                        s_0 = s_0.offset(-1);
                    }
                    while php_zend_type_core::value_is_nonzero(*p as ::core::ffi::c_int)
                        && *p as ::core::ffi::c_int != '\r' as i32
                        && *p as ::core::ffi::c_int != '\n' as i32
                    {
                        p = p.offset(1);
                    }
                    while *p as ::core::ffi::c_int == '\r' as i32
                        || *p as ::core::ffi::c_int == '\n' as i32
                    {
                        p = p.offset(1);
                    }
                    if php_zend_type_core::value_is_zero(*p as ::core::ffi::c_int) {
                        if s_0 == t {
                            _efree(user_headers as *mut ::core::ffi::c_void);
                            user_headers = ::core::ptr::null_mut::<::core::ffi::c_char>();
                        } else {
                            while s_0 > t
                                && (*s_0.offset(-(1 as ::core::ffi::c_int as isize))
                                    as ::core::ffi::c_int
                                    == '\r' as i32
                                    || *s_0.offset(-(1 as ::core::ffi::c_int as isize))
                                        as ::core::ffi::c_int
                                        == '\n' as i32)
                            {
                                s_0 = s_0.offset(-1);
                            }
                            *user_headers
                                .offset(s_0.offset_from(t) as ::core::ffi::c_long as isize) =
                                0 as ::core::ffi::c_char;
                        }
                    } else {
                        memmove(
                            user_headers.offset(s_0.offset_from(t) as ::core::ffi::c_long as isize)
                                as *mut ::core::ffi::c_void,
                            user_headers.offset(p.offset_from(t) as ::core::ffi::c_long as isize)
                                as *const ::core::ffi::c_void,
                            strlen(p).wrapping_add(1 as size_t),
                        );
                    }
                }
            }
            if php_zend_type_core::ptr_is_present(tmp.is_null()) {
                zend_string_release_ex(tmp as *mut zend_string, 0 as ::core::ffi::c_int != 0);
            }
        }
        if php_zend_type_core::flags_are_clear(have_header, HTTP_HEADER_AUTH) && php_zend_type_core::ptr_is_present((*resource).user.is_null())
        {
            let mut scratch: smart_str = smart_str {
                s: ::core::ptr::null_mut::<zend_string>(),
                a: 0,
            };
            let mut decoded: *mut zend_string = php_stream_http_url_decode((*resource).user);
            smart_str_append(&raw mut scratch, decoded);
            zend_string_efree(decoded as *mut zend_string);
            smart_str_appendc(&raw mut scratch, ':' as i32 as ::core::ffi::c_char);
            if php_zend_type_core::ptr_is_present((*resource).password.is_null()) {
                decoded = php_stream_http_url_decode((*resource).password);
                smart_str_append(&raw mut scratch, decoded);
                zend_string_efree(decoded as *mut zend_string);
            }
            let mut scratch_str: *mut zend_string = smart_str_extract(&raw mut scratch);
            let mut stmp: *mut zend_string = php_base64_encode(
                &raw mut (*scratch_str).val as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_uchar,
                (*scratch_str).len,
            );
            smart_str_appends(
                &raw mut req_buf,
                b"Authorization: Basic \0" as *const u8 as *const ::core::ffi::c_char,
            );
            smart_str_append(&raw mut req_buf, stmp);
            smart_str_appends(
                &raw mut req_buf,
                b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(context.is_null()) && php_zend_type_core::ptr_is_present((*context).notifier.is_null()) {
                php_stream_notification_notify(
                    context,
                    3 as ::core::ffi::c_int,
                    PHP_STREAM_NOTIFY_SEVERITY_INFO,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    0 as ::core::ffi::c_int,
                    0 as size_t,
                    0 as size_t,
                    NULL_1,
                );
            }
            zend_string_efree(scratch_str as *mut zend_string);
            zend_string_free(stmp as *mut zend_string);
        }
        if php_zend_type_core::flags_are_clear(have_header, HTTP_HEADER_FROM) && php_zend_type_core::ptr_is_present(file_globals.from_address.is_null()) {
            smart_str_appends(
                &raw mut req_buf,
                b"From: \0" as *const u8 as *const ::core::ffi::c_char,
            );
            smart_str_appends(&raw mut req_buf, file_globals.from_address);
            smart_str_appends(
                &raw mut req_buf,
                b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if php_zend_type_core::flags_are_clear(have_header, HTTP_HEADER_HOST) {
            smart_str_appends(
                &raw mut req_buf,
                b"Host: \0" as *const u8 as *const ::core::ffi::c_char,
            );
            smart_str_appends(
                &raw mut req_buf,
                &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
            );
            if php_zend_type_core::value_is_nonzero(use_ssl)
                && (*resource).port != 443 as zend_long
                && php_zend_type_core::value_is_nonzero((*resource).port)
                || php_zend_type_core::value_is_zero(use_ssl)
                    && (*resource).port != 80 as zend_long
                    && php_zend_type_core::value_is_nonzero((*resource).port)
            {
                smart_str_appendc(&raw mut req_buf, ':' as i32 as ::core::ffi::c_char);
                smart_str_append_unsigned(&raw mut req_buf, (*resource).port as zend_ulong);
            }
            smart_str_appends(
                &raw mut req_buf,
                b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if php_zend_type_core::flags_are_clear(have_header, HTTP_HEADER_CONNECTION) {
            smart_str_appends(
                &raw mut req_buf,
                b"Connection: close\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if php_zend_type_core::ptr_is_present(context.is_null())
            && {
                ua_zval = php_stream_context_get_option(
                    context,
                    b"http\0" as *const u8 as *const ::core::ffi::c_char,
                    b"user_agent\0" as *const u8 as *const ::core::ffi::c_char,
                );
                php_zend_type_core::ptr_is_present(ua_zval.is_null())
            }
            && zval_get_type(ua_zval) as ::core::ffi::c_int == IS_STRING
        {
            ua_str = &raw mut (*(*ua_zval).value.str_0).val as *mut ::core::ffi::c_char;
        } else if php_zend_type_core::ptr_is_present(file_globals.user_agent.is_null()) {
            ua_str = file_globals.user_agent;
        }
        if php_zend_type_core::flags_are_clear(have_header, HTTP_HEADER_USER_AGENT) && php_zend_type_core::ptr_is_present(ua_str.is_null()) {
            let mut ua: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut ua_len: size_t = 0;
            ua_len = (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_add(strlen(ua_str) as usize) as size_t;
            if ua_len > ::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize {
                ua = (if 0 != 0 {
                    if ua_len.wrapping_add(1 as size_t) <= 8 as size_t {
                        _emalloc_8()
                    } else if ua_len.wrapping_add(1 as size_t) <= 16 as size_t {
                        _emalloc_16()
                    } else if ua_len.wrapping_add(1 as size_t) <= 24 as size_t {
                        _emalloc_24()
                    } else if ua_len.wrapping_add(1 as size_t) <= 32 as size_t {
                        _emalloc_32()
                    } else if ua_len.wrapping_add(1 as size_t) <= 40 as size_t {
                        _emalloc_40()
                    } else if ua_len.wrapping_add(1 as size_t) <= 48 as size_t {
                        _emalloc_48()
                    } else if ua_len.wrapping_add(1 as size_t) <= 56 as size_t {
                        _emalloc_56()
                    } else if ua_len.wrapping_add(1 as size_t) <= 64 as size_t {
                        _emalloc_64()
                    } else if ua_len.wrapping_add(1 as size_t) <= 80 as size_t {
                        _emalloc_80()
                    } else if ua_len.wrapping_add(1 as size_t) <= 96 as size_t {
                        _emalloc_96()
                    } else if ua_len.wrapping_add(1 as size_t) <= 112 as size_t {
                        _emalloc_112()
                    } else if ua_len.wrapping_add(1 as size_t) <= 128 as size_t {
                        _emalloc_128()
                    } else if ua_len.wrapping_add(1 as size_t) <= 160 as size_t {
                        _emalloc_160()
                    } else if ua_len.wrapping_add(1 as size_t) <= 192 as size_t {
                        _emalloc_192()
                    } else if ua_len.wrapping_add(1 as size_t) <= 224 as size_t {
                        _emalloc_224()
                    } else if ua_len.wrapping_add(1 as size_t) <= 256 as size_t {
                        _emalloc_256()
                    } else if ua_len.wrapping_add(1 as size_t) <= 320 as size_t {
                        _emalloc_320()
                    } else if ua_len.wrapping_add(1 as size_t) <= 384 as size_t {
                        _emalloc_384()
                    } else if ua_len.wrapping_add(1 as size_t) <= 448 as size_t {
                        _emalloc_448()
                    } else if ua_len.wrapping_add(1 as size_t) <= 512 as size_t {
                        _emalloc_512()
                    } else if ua_len.wrapping_add(1 as size_t) <= 640 as size_t {
                        _emalloc_640()
                    } else if ua_len.wrapping_add(1 as size_t) <= 768 as size_t {
                        _emalloc_768()
                    } else if ua_len.wrapping_add(1 as size_t) <= 896 as size_t {
                        _emalloc_896()
                    } else if ua_len.wrapping_add(1 as size_t) <= 1024 as size_t {
                        _emalloc_1024()
                    } else if ua_len.wrapping_add(1 as size_t) <= 1280 as size_t {
                        _emalloc_1280()
                    } else if ua_len.wrapping_add(1 as size_t) <= 1536 as size_t {
                        _emalloc_1536()
                    } else if ua_len.wrapping_add(1 as size_t) <= 1792 as size_t {
                        _emalloc_1792()
                    } else if ua_len.wrapping_add(1 as size_t) <= 2048 as size_t {
                        _emalloc_2048()
                    } else if ua_len.wrapping_add(1 as size_t) <= 2560 as size_t {
                        _emalloc_2560()
                    } else if ua_len.wrapping_add(1 as size_t) <= 3072 as size_t {
                        _emalloc_3072()
                    } else if ua_len.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                        _emalloc_large(ua_len.wrapping_add(1 as size_t))
                    } else {
                        _emalloc_huge(ua_len.wrapping_add(1 as size_t))
                    }
                } else {
                    _emalloc(ua_len.wrapping_add(1 as size_t))
                }) as *mut ::core::ffi::c_char;
                ua_len = ap_php_slprintf(ua, ua_len, _UA_HEADER.as_ptr(), ua_str) as size_t;
                if php_zend_type_core::value_is_positive(ua_len) {
                    *ua.offset(ua_len as isize) = 0 as ::core::ffi::c_char;
                    smart_str_appendl(&raw mut req_buf, ua, ua_len);
                } else {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Cannot construct User-agent header\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                _efree(ua as *mut ::core::ffi::c_void);
            }
        }
        if php_zend_type_core::ptr_is_present(user_headers.is_null()) {
            if (php_zend_type_core::value_is_nonzero(header_init) || php_zend_type_core::value_is_nonzero(redirect_keep_method))
                && php_zend_type_core::ptr_is_present(context.is_null())
                && php_zend_type_core::flags_are_clear(have_header, HTTP_HEADER_CONTENT_LENGTH)
                && {
                    tmpzval = php_stream_context_get_option(
                        context,
                        b"http\0" as *const u8 as *const ::core::ffi::c_char,
                        b"content\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    php_zend_type_core::ptr_is_present(tmpzval.is_null())
                }
                && zval_get_type(tmpzval) as ::core::ffi::c_int == IS_STRING
                && (*(*tmpzval).value.str_0).len > 0 as size_t
            {
                smart_str_appends(
                    &raw mut req_buf,
                    b"Content-Length: \0" as *const u8 as *const ::core::ffi::c_char,
                );
                smart_str_append_unsigned(
                    &raw mut req_buf,
                    (*(*tmpzval).value.str_0).len as zend_ulong,
                );
                smart_str_appends(
                    &raw mut req_buf,
                    b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                have_header |= HTTP_HEADER_CONTENT_LENGTH;
            }
            smart_str_appends(&raw mut req_buf, user_headers);
            smart_str_appends(
                &raw mut req_buf,
                b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            _efree(user_headers as *mut ::core::ffi::c_void);
        }
        if (php_zend_type_core::value_is_nonzero(header_init) || php_zend_type_core::value_is_nonzero(redirect_keep_method))
            && php_zend_type_core::ptr_is_present(context.is_null())
            && {
                tmpzval = php_stream_context_get_option(
                    context,
                    b"http\0" as *const u8 as *const ::core::ffi::c_char,
                    b"content\0" as *const u8 as *const ::core::ffi::c_char,
                );
                php_zend_type_core::ptr_is_present(tmpzval.is_null())
            }
            && zval_get_type(tmpzval) as ::core::ffi::c_int == IS_STRING
            && (*(*tmpzval).value.str_0).len > 0 as size_t
        {
            if php_zend_type_core::flags_are_clear(have_header, HTTP_HEADER_CONTENT_LENGTH) {
                smart_str_appends(
                    &raw mut req_buf,
                    b"Content-Length: \0" as *const u8 as *const ::core::ffi::c_char,
                );
                smart_str_append_unsigned(
                    &raw mut req_buf,
                    (*(*tmpzval).value.str_0).len as zend_ulong,
                );
                smart_str_appends(
                    &raw mut req_buf,
                    b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            if php_zend_type_core::flags_are_clear(have_header, HTTP_HEADER_TYPE) {
                smart_str_appends(
                    &raw mut req_buf,
                    b"Content-Type: application/x-www-form-urlencoded\r\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_NOTICE,
                    b"Content-type not specified assuming application/x-www-form-urlencoded\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            smart_str_appends(
                &raw mut req_buf,
                b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            smart_str_appendl(
                &raw mut req_buf,
                &raw mut (*(*tmpzval).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*tmpzval).value.str_0).len,
            );
        } else {
            smart_str_appends(
                &raw mut req_buf,
                b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        _php_stream_write(
            stream,
            &raw mut (*req_buf.s).val as *mut ::core::ffi::c_char,
            (*req_buf.s).len,
        );
        if zval_get_type(response_header) as ::core::ffi::c_int == IS_UNDEF {
            let mut __arr: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_0: *mut zval = response_header;
            (*__z_0).value.arr = __arr as *mut zend_array;
            (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
        }
        let mut tmp_line_len: size_t = 0;
        if !_php_stream_eof(stream)
            && !_php_stream_get_line(
                stream,
                &raw mut tmp_line as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 128]>() as size_t)
                    .wrapping_sub(1 as size_t),
                &raw mut tmp_line_len,
            )
            .is_null()
        {
            let mut http_response: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            if tmp_line_len > 9 as size_t {
                response_code = atoi(
                    (&raw mut tmp_line as *mut ::core::ffi::c_char)
                        .offset(9 as ::core::ffi::c_int as isize),
                );
            } else {
                response_code = 0 as ::core::ffi::c_int;
            }
            if php_zend_type_core::ptr_is_present(context.is_null()) && {
                tmpzval = php_stream_context_get_option(
                    context,
                    b"http\0" as *const u8 as *const ::core::ffi::c_char,
                    b"ignore_errors\0" as *const u8 as *const ::core::ffi::c_char,
                );
                php_zend_type_core::ptr_is_present(tmpzval.is_null())
            } {
                ignore_errors = zend_is_true(tmpzval);
            }
            if options & STREAM_ONLY_GET_HEADERS != 0 || php_zend_type_core::value_is_nonzero(ignore_errors as ::core::ffi::c_int) {
                reqok = 1 as ::core::ffi::c_int;
            }
            if response_code >= 100 as ::core::ffi::c_int
                && response_code < 200 as ::core::ffi::c_int
                && response_code != 101 as ::core::ffi::c_int
            {
                while !_php_stream_eof(stream)
                    && !_php_stream_get_line(
                        stream,
                        &raw mut tmp_line as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 128]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        &raw mut tmp_line_len,
                    )
                    .is_null()
                    && (tmp_line_len
                        < (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                            .wrapping_sub(1 as usize)
                        || strncasecmp(
                            &raw mut tmp_line as *mut ::core::ffi::c_char,
                            b"HTTP/1\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                                .wrapping_sub(1 as size_t),
                        ) != 0)
                {}
                if tmp_line_len > 9 as size_t {
                    response_code = atoi(
                        (&raw mut tmp_line as *mut ::core::ffi::c_char)
                            .offset(9 as ::core::ffi::c_int as isize),
                    );
                } else {
                    response_code = 0 as ::core::ffi::c_int;
                }
            }
            if response_code >= 200 as ::core::ffi::c_int
                && response_code < 400 as ::core::ffi::c_int
            {
                reqok = 1 as ::core::ffi::c_int;
            } else {
                match response_code {
                    403 => {
                        if php_zend_type_core::ptr_is_present(context.is_null()) && php_zend_type_core::ptr_is_present((*context).notifier.is_null()) {
                            php_stream_notification_notify(
                                context,
                                10 as ::core::ffi::c_int,
                                PHP_STREAM_NOTIFY_SEVERITY_ERR,
                                &raw mut tmp_line as *mut ::core::ffi::c_char,
                                response_code,
                                0 as size_t,
                                0 as size_t,
                                NULL_1,
                            );
                        }
                    }
                    _ => {
                        if php_zend_type_core::value_is_zero(tmp_line_len) {
                            tmp_line[0 as ::core::ffi::c_int as usize] =
                                '\0' as i32 as ::core::ffi::c_char;
                        }
                        if php_zend_type_core::ptr_is_present(context.is_null()) && php_zend_type_core::ptr_is_present((*context).notifier.is_null()) {
                            php_stream_notification_notify(
                                context,
                                9 as ::core::ffi::c_int,
                                PHP_STREAM_NOTIFY_SEVERITY_ERR,
                                &raw mut tmp_line as *mut ::core::ffi::c_char,
                                response_code,
                                0 as size_t,
                                0 as size_t,
                                NULL_1,
                            );
                        }
                    }
                }
            }
            if tmp_line_len >= 1 as size_t
                && tmp_line[tmp_line_len.wrapping_sub(1 as size_t) as usize] as ::core::ffi::c_int
                    == '\n' as i32
            {
                tmp_line_len = tmp_line_len.wrapping_sub(1);
                if tmp_line_len >= 1 as size_t
                    && tmp_line[tmp_line_len.wrapping_sub(1 as size_t) as usize]
                        as ::core::ffi::c_int
                        == '\r' as i32
                {
                    tmp_line_len = tmp_line_len.wrapping_sub(1);
                }
            } else {
                let mut line: *mut ::core::ffi::c_char = _php_stream_get_line(
                    stream,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    0 as size_t,
                    ::core::ptr::null_mut::<size_t>(),
                );
                _efree(line as *mut ::core::ffi::c_void);
            }
            let mut __z_1: *mut zval = &raw mut http_response;
            let mut __s_0: *mut zend_string = zend_string_init(
                &raw mut tmp_line as *mut ::core::ffi::c_char,
                tmp_line_len,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_1).value.str_0 = __s_0 as *mut zend_string;
            (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
            zend_hash_next_index_insert(
                (*response_header).value.arr as *mut HashTable,
                &raw mut http_response,
            );
            loop {
                if _php_stream_eof(stream) {
                    current_block = 7890209816834483299;
                    break;
                }
                let mut http_header_line_length: size_t = 0;
                if php_zend_type_core::ptr_is_present(http_header_line.is_null()) {
                    _efree(http_header_line as *mut ::core::ffi::c_void);
                }
                http_header_line = _php_stream_get_line(
                    stream,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    0 as size_t,
                    &raw mut http_header_line_length,
                );
                if php_zend_type_core::ptr_is_absent(http_header_line.is_null()) {
                    current_block = 7890209816834483299;
                    break;
                }
                let mut last_line: bool = false;
                if *http_header_line as ::core::ffi::c_int == '\r' as i32 {
                    if *http_header_line.offset(1 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int
                        != '\n' as i32
                    {
                        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                        stream = ::core::ptr::null_mut::<php_stream>();
                        php_stream_wrapper_log_error(
                            wrapper,
                            options,
                            b"HTTP invalid header name (cannot start with CR character)!\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        current_block = 3625391066968534952;
                        break;
                    } else {
                        last_line = php_zend_type_core::value_is_nonzero(true_0);
                    }
                } else if *http_header_line as ::core::ffi::c_int == '\n' as i32 {
                    last_line = php_zend_type_core::value_is_nonzero(true_0);
                } else {
                    last_line = php_zend_type_core::value_is_nonzero(false_0);
                }
                if php_zend_type_core::ptr_is_present(last_header.s.is_null()) {
                    let mut folded: bool = php_stream_http_response_headers_parse(
                        wrapper,
                        stream,
                        context,
                        options,
                        &raw mut last_header,
                        http_header_line,
                        &raw mut http_header_line_length,
                        response_code,
                        response_header,
                        &raw mut header_info,
                    );
                    if !(!folded as ::core::ffi::c_int as ::core::ffi::c_long != 0) {
                        continue;
                    }
                    if header_info.error as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                        stream = ::core::ptr::null_mut::<php_stream>();
                        current_block = 3625391066968534952;
                        break;
                    }
                } else if !last_line {
                    if *http_header_line as ::core::ffi::c_int == ' ' as i32
                        || *http_header_line as ::core::ffi::c_int == '\t' as i32
                    {
                        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                        stream = ::core::ptr::null_mut::<php_stream>();
                        php_stream_wrapper_log_error(
                            wrapper,
                            options,
                            b"HTTP invalid response format (folding header at the start)!\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        current_block = 3625391066968534952;
                        break;
                    } else {
                        php_stream_http_response_header_trim(
                            http_header_line,
                            &raw mut http_header_line_length,
                        );
                    }
                }
                if last_line {
                    current_block = 7890209816834483299;
                    break;
                }
                smart_str_appendl(
                    &raw mut last_header,
                    http_header_line,
                    http_header_line_length,
                );
            }
            match current_block {
                3625391066968534952 => {}
                _ => {
                    if php_zend_type_core::ptr_is_present(last_header.s.is_null()) {
                        php_stream_http_response_headers_parse(
                            wrapper,
                            stream,
                            context,
                            options,
                            &raw mut last_header,
                            ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            ::core::ptr::null_mut::<size_t>(),
                            response_code,
                            response_header,
                            &raw mut header_info,
                        );
                    }
                    if php_zend_type_core::value_is_zero(reqok)
                        || php_zend_type_core::ptr_is_present(header_info.location.is_null())
                            && php_zend_type_core::value_is_nonzero(header_info.follow_location as ::core::ffi::c_int)
                    {
                        if !(!header_info.follow_location
                            || (php_zend_type_core::flags_any_set(options, STREAM_ONLY_GET_HEADERS)
                                || php_zend_type_core::value_is_nonzero(ignore_errors as ::core::ffi::c_int))
                                && redirect_max <= 1 as ::core::ffi::c_int)
                        {
                            if php_zend_type_core::ptr_is_present(header_info.location.is_null()) {
                                if php_zend_type_core::ptr_is_present(context.is_null()) && php_zend_type_core::ptr_is_present((*context).notifier.is_null()) {
                                    php_stream_notification_notify(
                                        context,
                                        6 as ::core::ffi::c_int,
                                        PHP_STREAM_NOTIFY_SEVERITY_INFO,
                                        header_info.location,
                                        0 as ::core::ffi::c_int,
                                        0 as size_t,
                                        0 as size_t,
                                        NULL_1,
                                    );
                                }
                            }
                            _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                            stream = ::core::ptr::null_mut::<php_stream>();
                            if php_zend_type_core::ptr_is_present(header_info.transfer_encoding.is_null()) {
                                php_stream_filter_free(header_info.transfer_encoding);
                                header_info.transfer_encoding =
                                    ::core::ptr::null_mut::<php_stream_filter>();
                            }
                            if php_zend_type_core::ptr_is_present(header_info.location.is_null()) {
                                let mut new_path: *mut ::core::ffi::c_char =
                                    ::core::ptr::null_mut::<::core::ffi::c_char>();
                                if header_info.location_len < 8 as size_t
                                    || strncasecmp(
                                        header_info.location,
                                        b"http://\0" as *const u8 as *const ::core::ffi::c_char,
                                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>()
                                            as size_t)
                                            .wrapping_sub(1 as size_t),
                                    ) != 0
                                        && strncasecmp(
                                            header_info.location,
                                            b"https://\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            (::core::mem::size_of::<[::core::ffi::c_char; 9]>()
                                                as size_t)
                                                .wrapping_sub(1 as size_t),
                                        ) != 0
                                        && strncasecmp(
                                            header_info.location,
                                            b"ftp://\0" as *const u8 as *const ::core::ffi::c_char,
                                            (::core::mem::size_of::<[::core::ffi::c_char; 7]>()
                                                as size_t)
                                                .wrapping_sub(1 as size_t),
                                        ) != 0
                                        && strncasecmp(
                                            header_info.location,
                                            b"ftps://\0" as *const u8 as *const ::core::ffi::c_char,
                                            (::core::mem::size_of::<[::core::ffi::c_char; 8]>()
                                                as size_t)
                                                .wrapping_sub(1 as size_t),
                                        ) != 0
                                {
                                    let mut loc_path: *mut ::core::ffi::c_char =
                                        ::core::ptr::null_mut::<::core::ffi::c_char>();
                                    if *header_info.location as ::core::ffi::c_int != '/' as i32 {
                                        if header_info.location_len > 1 as size_t
                                            && php_zend_type_core::ptr_is_present((*resource).path.is_null())
                                        {
                                            let mut dir: *const ::core::ffi::c_char =
                                                &raw mut (*(*resource).path).val
                                                    as *mut ::core::ffi::c_char;
                                            let mut s_1: *const ::core::ffi::c_char =
                                                strrchr(dir, '/' as i32);
                                            if php_zend_type_core::ptr_is_absent(s_1.is_null()) || s_1 == dir {
                                                zend_spprintf(
                                                    &raw mut loc_path,
                                                    0 as size_t,
                                                    b"/%s\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    header_info.location,
                                                );
                                            } else {
                                                zend_spprintf(
                                                    &raw mut loc_path,
                                                    0 as size_t,
                                                    b"%.*s/%s\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    (s_1.offset_from(dir) as ::core::ffi::c_long
                                                        + 1 as ::core::ffi::c_long)
                                                        as ::core::ffi::c_int,
                                                    dir,
                                                    header_info.location,
                                                );
                                            }
                                        } else {
                                            zend_spprintf(
                                                &raw mut loc_path,
                                                0 as size_t,
                                                b"/%s\0" as *const u8 as *const ::core::ffi::c_char,
                                                header_info.location,
                                            );
                                        }
                                    } else {
                                        loc_path = header_info.location;
                                        header_info.location =
                                            ::core::ptr::null_mut::<::core::ffi::c_char>();
                                    }
                                    if php_zend_type_core::value_is_nonzero(use_ssl) && (*resource).port != 443 as zend_long
                                        || php_zend_type_core::value_is_zero(use_ssl) && (*resource).port != 80 as zend_long
                                    {
                                        zend_spprintf(
                                            &raw mut new_path,
                                            0 as size_t,
                                            b"%s://%s:%ld%s\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            &raw mut (*(*resource).scheme).val
                                                as *mut ::core::ffi::c_char,
                                            &raw mut (*(*resource).host).val
                                                as *mut ::core::ffi::c_char,
                                            (*resource).port,
                                            loc_path,
                                        );
                                    } else {
                                        zend_spprintf(
                                            &raw mut new_path,
                                            0 as size_t,
                                            b"%s://%s%s\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            &raw mut (*(*resource).scheme).val
                                                as *mut ::core::ffi::c_char,
                                            &raw mut (*(*resource).host).val
                                                as *mut ::core::ffi::c_char,
                                            loc_path,
                                        );
                                    }
                                    _efree(loc_path as *mut ::core::ffi::c_void);
                                } else {
                                    new_path = header_info.location;
                                    header_info.location =
                                        ::core::ptr::null_mut::<::core::ffi::c_char>();
                                }
                                let mut new_resource: *mut php_uri = php_uri_parse_to_struct(
                                    uri_parser,
                                    new_path,
                                    strlen(new_path),
                                    PHP_URI_COMPONENT_READ_MODE_RAW,
                                    php_zend_type_core::value_is_nonzero(true_0),
                                );
                                if php_zend_type_core::ptr_is_absent(new_resource.is_null()) {
                                    php_stream_wrapper_log_error(
                                        wrapper,
                                        options,
                                        b"Invalid redirect URL! %s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        new_path,
                                    );
                                    _efree(new_path as *mut ::core::ffi::c_void);
                                } else {
                                    let mut default_port: zend_long = (if php_zend_type_core::value_is_nonzero(use_ssl) {
                                        443 as ::core::ffi::c_int
                                    } else {
                                        80 as ::core::ffi::c_int
                                    })
                                        as zend_long;
                                    let mut same_origin: bool = php_zend_type_core::ptr_is_present((*resource).scheme.is_null())
                                        && php_zend_type_core::ptr_is_present((*new_resource).scheme.is_null())
                                        && ((*(*resource).scheme).len
                                            == (*(*new_resource).scheme).len
                                            && zend_binary_strcasecmp(
                                                &raw mut (*(*resource).scheme).val
                                                    as *mut ::core::ffi::c_char,
                                                (*(*resource).scheme).len,
                                                &raw mut (*(*new_resource).scheme).val
                                                    as *mut ::core::ffi::c_char,
                                                (*(*new_resource).scheme).len,
                                            ) == 0)
                                        && php_zend_type_core::ptr_is_present((*resource).host.is_null())
                                        && php_zend_type_core::ptr_is_present((*new_resource).host.is_null())
                                        && ((*(*resource).host).len == (*(*new_resource).host).len
                                            && zend_binary_strcasecmp(
                                                &raw mut (*(*resource).host).val
                                                    as *mut ::core::ffi::c_char,
                                                (*(*resource).host).len,
                                                &raw mut (*(*new_resource).host).val
                                                    as *mut ::core::ffi::c_char,
                                                (*(*new_resource).host).len,
                                            ) == 0)
                                        && (if php_zend_type_core::value_is_nonzero((*resource).port) {
                                            (*resource).port
                                        } else {
                                            default_port
                                        }) == (if php_zend_type_core::value_is_nonzero((*new_resource).port) {
                                            (*new_resource).port
                                        } else {
                                            default_port
                                        });
                                    php_uri_struct_free(resource);
                                    resource = new_resource;
                                    if strncasecmp(
                                        new_path,
                                        b"http://\0" as *const u8 as *const ::core::ffi::c_char,
                                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>()
                                            as size_t)
                                            .wrapping_sub(1 as size_t),
                                    ) != 0
                                        || strncasecmp(
                                            new_path,
                                            b"https://\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            (::core::mem::size_of::<[::core::ffi::c_char; 9]>()
                                                as size_t)
                                                .wrapping_sub(1 as size_t),
                                        ) != 0
                                    {
                                        if php_stream_http_url_component_has_cntrl((*resource).user)
                                            as ::core::ffi::c_int
                                            != 0
                                            || php_stream_http_url_component_has_cntrl(
                                                (*resource).password,
                                            )
                                                as ::core::ffi::c_int
                                                != 0
                                            || php_stream_http_url_component_has_cntrl(
                                                (*resource).path,
                                            )
                                                as ::core::ffi::c_int
                                                != 0
                                        {
                                            php_stream_wrapper_log_error(
                                                wrapper,
                                                options,
                                                b"Invalid redirect URL! %s\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                new_path,
                                            );
                                            _efree(new_path as *mut ::core::ffi::c_void);
                                            current_block = 3625391066968534952;
                                        } else {
                                            current_block = 11152592356296636942;
                                        }
                                    } else {
                                        current_block = 11152592356296636942;
                                    }
                                    match current_block {
                                        3625391066968534952 => {}
                                        _ => {
                                            let mut new_flags: ::core::ffi::c_int =
                                                HTTP_WRAPPER_REDIRECTED
                                                    | flags & HTTP_WRAPPER_STRIP_AUTH;
                                            if !same_origin {
                                                new_flags |= HTTP_WRAPPER_STRIP_AUTH;
                                            }
                                            if response_code == 307 as ::core::ffi::c_int
                                                || response_code == 308 as ::core::ffi::c_int
                                            {
                                                new_flags |= HTTP_WRAPPER_KEEP_METHOD;
                                            }
                                            redirect_max -= 1;
                                            stream = php_stream_url_wrap_http_ex(
                                                wrapper,
                                                new_path,
                                                mode,
                                                options,
                                                opened_path,
                                                context,
                                                redirect_max,
                                                new_flags,
                                                response_header,
                                            );
                                            _efree(new_path as *mut ::core::ffi::c_void);
                                        }
                                    }
                                }
                            } else {
                                php_stream_wrapper_log_error(
                                    wrapper,
                                    options,
                                    b"HTTP request failed! %s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut tmp_line as *mut ::core::ffi::c_char,
                                );
                            }
                        }
                    }
                }
            }
        } else {
            _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
            stream = ::core::ptr::null_mut::<php_stream>();
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"HTTP request failed!\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    smart_str_free(&raw mut req_buf);
    smart_str_free(&raw mut last_header);
    if php_zend_type_core::ptr_is_present(http_header_line.is_null()) {
        _efree(http_header_line as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(header_info.location.is_null()) {
        _efree(header_info.location as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(resource.is_null()) {
        php_uri_struct_free(resource);
    }
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        if php_zend_type_core::value_is_nonzero(header_init) {
            let mut _z1: *mut zval = &raw mut (*stream).wrapperdata;
            let mut _z2: *const zval = response_header;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
        }
        if php_zend_type_core::ptr_is_present(context.is_null()) && php_zend_type_core::ptr_is_present((*context).notifier.is_null()) {
            (*(*context).notifier).progress = 0 as size_t;
            (*(*context).notifier).progress_max = header_info.file_size;
            (*(*context).notifier).mask |= PHP_STREAM_NOTIFIER_PROGRESS;
            if php_zend_type_core::ptr_is_present(context.is_null()) && php_zend_type_core::ptr_is_present((*context).notifier.is_null()) {
                php_stream_notification_notify(
                    context,
                    PHP_STREAM_NOTIFY_PROGRESS,
                    PHP_STREAM_NOTIFY_SEVERITY_INFO,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    0 as ::core::ffi::c_int,
                    0 as size_t,
                    header_info.file_size,
                    NULL_1,
                );
            }
        }
        if php_zend_type_core::flags_any_set(options, STREAM_WILL_CAST) {
            _php_stream_set_option(
                stream,
                PHP_STREAM_OPTION_SET_CHUNK_SIZE,
                chunk_size as ::core::ffi::c_int,
                NULL_1,
            );
        }
        (*stream).flags |= eol_detect as uint32_t;
        (*stream).position = 0 as zend_off_t;
        strlcpy(
            &raw mut (*stream).mode as *mut ::core::ffi::c_char,
            mode,
            ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t,
        );
        if php_zend_type_core::ptr_is_present(header_info.transfer_encoding.is_null()) {
            _php_stream_filter_append(
                &raw mut (*stream).readfilters,
                header_info.transfer_encoding,
            );
        }
        if (*stream).writepos > (*stream).readpos {
            if php_zend_type_core::ptr_is_present(context.is_null())
                && php_zend_type_core::ptr_is_present((*context).notifier.is_null())
                && php_zend_type_core::flags_any_set((*(*context).notifier).mask, PHP_STREAM_NOTIFIER_PROGRESS)
            {
                (*(*context).notifier).progress = (*(*context).notifier)
                    .progress
                    .wrapping_add(((*stream).writepos - (*stream).readpos) as size_t);
                (*(*context).notifier).progress_max = (*(*context).notifier)
                    .progress_max
                    .wrapping_add(0 as size_t);
                if php_zend_type_core::ptr_is_present(context.is_null()) && php_zend_type_core::ptr_is_present((*context).notifier.is_null()) {
                    php_stream_notification_notify(
                        context,
                        PHP_STREAM_NOTIFY_PROGRESS,
                        PHP_STREAM_NOTIFY_SEVERITY_INFO,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        0 as ::core::ffi::c_int,
                        (*(*context).notifier).progress,
                        (*(*context).notifier).progress_max,
                        NULL_1,
                    );
                }
            }
        }
    } else if php_zend_type_core::ptr_is_present(header_info.transfer_encoding.is_null()) {
        php_stream_filter_free(header_info.transfer_encoding);
    }
    return stream;
}
pub const _UA_HEADER: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"User-Agent: %s\r\n\0")
};
#[no_mangle]
pub unsafe extern "C" fn php_stream_url_wrap_http(
    mut wrapper: *mut php_stream_wrapper,
    mut path: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut opened_path: *mut *mut zend_string,
    mut context: *mut php_stream_context,
) -> *mut php_stream {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut headers: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    headers.u1.type_info = IS_UNDEF as uint32_t;
    stream = php_stream_url_wrap_http_ex(
        wrapper,
        path,
        mode,
        options,
        opened_path,
        context,
        PHP_URL_REDIRECT_MAX,
        HTTP_WRAPPER_HEADER_INIT,
        &raw mut headers,
    );
    zval_ptr_dtor(&raw mut basic_globals.last_http_headers);
    let mut _z1: *mut zval = &raw mut basic_globals.last_http_headers;
    let mut _z2: *const zval = &raw mut headers;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    if !(zval_get_type(&raw mut headers) as ::core::ffi::c_int == IS_UNDEF) {
        if FAILURE as ::core::ffi::c_int
            == zend_set_local_var_str(
                b"http_response_header\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                    .wrapping_sub(1 as size_t),
                &raw mut headers,
                0 as ::core::ffi::c_int != 0,
            ) as ::core::ffi::c_int
        {
            zval_ptr_dtor(&raw mut headers);
        }
    }
    return stream;
}
unsafe extern "C" fn php_stream_http_stream_stat(
    mut wrapper: *mut php_stream_wrapper,
    mut stream: *mut php_stream,
    mut ssb: *mut php_stream_statbuf,
) -> ::core::ffi::c_int {
    return -(1 as ::core::ffi::c_int);
}
static mut http_stream_wops: php_stream_wrapper_ops = unsafe {
    _php_stream_wrapper_ops {
        stream_opener: Some(
            php_stream_url_wrap_http
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut *mut zend_string,
                    *mut php_stream_context,
                ) -> *mut php_stream,
        ),
        stream_closer: None,
        stream_stat: Some(
            php_stream_http_stream_stat
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *mut php_stream,
                    *mut php_stream_statbuf,
                ) -> ::core::ffi::c_int,
        ),
        url_stat: None,
        dir_opener: None,
        label: b"http\0" as *const u8 as *const ::core::ffi::c_char,
        unlink: None,
        rename: None,
        stream_mkdir: None,
        stream_rmdir: None,
        stream_metadata: None,
    }
};
#[no_mangle]
pub static mut php_stream_http_wrapper: php_stream_wrapper = unsafe {
    _php_stream_wrapper {
        wops: &raw const http_stream_wops,
        abstract_0: NULL_1,
        is_url: 1 as ::core::ffi::c_int,
    }
};
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_1: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ULLONG_MAX: ::core::ffi::c_ulonglong = (__LONG_LONG_MAX__ as ::core::ffi::c_ulonglong)
    .wrapping_mul(2 as ::core::ffi::c_ulonglong)
    .wrapping_add(1 as ::core::ffi::c_ulonglong);
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __LONG_LONG_MAX__: ::core::ffi::c_longlong =
    9223372036854775807 as ::core::ffi::c_longlong;
