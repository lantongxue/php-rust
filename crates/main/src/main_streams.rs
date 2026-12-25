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

// Reuse round 4's hand-written SysV VaListImpl (zend_API.rs)
// instead of a 7th local copy; stable Rust has no VaListImpl.
use crate::zend_API::VaListImpl;

extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn qsort(
        __base: *mut ::core::ffi::c_void,
        __nmemb: size_t,
        __size: size_t,
        __compar: __compar_fn_t,
    );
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
    fn strcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcoll(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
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
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn zend_vspprintf(
        pbuf: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ap: ::core::ffi::VaList,
    ) -> size_t;
    static mut zend_resolve_path:
        Option<unsafe extern "C" fn(*mut zend_string) -> *mut zend_string>;
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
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
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_realloc(p: *mut ::core::ffi::c_void, len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_strdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _ferealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_llist_init(
        l: *mut zend_llist,
        size: size_t,
        dtor: llist_dtor_func_t,
        persistent: ::core::ffi::c_uchar,
    );
    fn zend_llist_add_element(l: *mut zend_llist, element: *const ::core::ffi::c_void);
    fn zend_llist_destroy(l: *mut zend_llist);
    fn zend_llist_count(l: *mut zend_llist) -> size_t;
    fn zend_llist_get_first_ex(
        l: *mut zend_llist,
        pos: *mut zend_llist_position,
    ) -> *mut ::core::ffi::c_void;
    fn zend_llist_get_next_ex(
        l: *mut zend_llist,
        pos: *mut zend_llist_position,
    ) -> *mut ::core::ffi::c_void;
    fn copy_file_range(
        __infd: ::core::ffi::c_int,
        __pinoff: *mut __off64_t,
        __outfd: ::core::ffi::c_int,
        __poutoff: *mut __off64_t,
        __length: size_t,
        __flags: ::core::ffi::c_uint,
    ) -> ssize_t;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_add(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_apply_with_argument(
        ht: *mut HashTable,
        apply_func: apply_func_arg_t,
        _: *mut ::core::ffi::c_void,
    );
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_str_del(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_find_known_hash(ht: *const HashTable, key: *const zend_string) -> *mut zval;
    fn zend_hash_copy(
        target: *mut HashTable,
        source: *const HashTable,
        pCopyConstructor: copy_ctor_func_t,
    );
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn zend_memnstr_ex(
        haystack: *const ::core::ffi::c_char,
        needle: *const ::core::ffi::c_char,
        needle_len: size_t,
        end: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn zend_str_tolower(str: *mut ::core::ffi::c_char, length: size_t);
    static mut executor_globals: zend_executor_globals;
    fn zend_register_list_destructors_ex(
        ld: rsrc_dtor_func_t,
        pld: rsrc_dtor_func_t,
        type_name: *const ::core::ffi::c_char,
        module_number: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_list_delete(res: *mut zend_resource) -> zend_result;
    fn zend_list_close(res: *mut zend_resource);
    fn zend_register_resource(
        rsrc_pointer: *mut ::core::ffi::c_void,
        rsrc_type: ::core::ffi::c_int,
    ) -> *mut zend_resource;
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
    fn php_error_docref1(
        docref: *const ::core::ffi::c_char,
        param1: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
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
    fn php_stream_filter_remove(
        filter: *mut php_stream_filter,
        call_dtor: bool,
    ) -> *mut php_stream_filter;
    fn php_le_stream_context() -> ::core::ffi::c_int;
    fn php_output_write(str: *const ::core::ffi::c_char, len: size_t) -> size_t;
    fn _php_stream_cast(
        stream: *mut php_stream,
        castas: ::core::ffi::c_int,
        ret: *mut *mut ::core::ffi::c_void,
        show_err: ::core::ffi::c_int,
    ) -> zend_result;
    fn _php_stream_make_seekable(
        origstream: *mut php_stream,
        newstream: *mut *mut php_stream,
        flags: ::core::ffi::c_int,
    ) -> php_stream_make_seekable_status;
    fn php_get_stream_filters_hash_global() -> *mut HashTable;
    fn php_stream_xport_register(
        protocol: *const ::core::ffi::c_char,
        factory: php_stream_transport_factory,
    ) -> ::core::ffi::c_int;
    fn php_stream_xport_get_hash() -> *mut HashTable;
    fn php_stream_generic_socket_factory(
        _: *const ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
        _: *mut timeval,
        _: *mut php_stream_context,
    ) -> *mut php_stream;
    static mut php_stream_stdio_ops: php_stream_ops;
    static mut php_plain_files_wrapper: php_stream_wrapper;
    fn php_stream_parse_fopen_modes(
        mode: *const ::core::ffi::c_char,
        open_flags: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static php_stream_userspace_ops: php_stream_ops;
    static mut core_globals: _php_core_globals;
    static php_stream_memory_ops: php_stream_ops;
    static php_stream_temp_ops: php_stream_ops;
    static mut file_globals: php_file_globals;
    fn php_socket_strerror(
        err: ::core::ffi::c_long,
        buf: *mut ::core::ffi::c_char,
        bufsize: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn php_uri_get_parser(uri_parser_name: *mut zend_string) -> *const php_uri_parser;
    fn php_resolve_path(
        filename: *const ::core::ffi::c_char,
        filename_len: size_t,
        path: *const ::core::ffi::c_char,
    ) -> *mut zend_string;
    fn php_strip_url_passwd(path: *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _php_stream_mmap_range(
        stream: *mut php_stream,
        offset: size_t,
        length: size_t,
        mode: php_stream_mmap_access_t,
        mapped_len: *mut size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _php_stream_mmap_unmap(stream: *mut php_stream) -> ::core::ffi::c_int;
    fn _php_stream_mmap_unmap_ex(
        stream: *mut php_stream,
        readden: zend_off_t,
    ) -> ::core::ffi::c_int;
}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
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
pub type __compar_fn_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type __gnuc_va_list = __builtin_va_list;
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
pub type va_list = __gnuc_va_list;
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
pub type copy_ctor_func_t = Option<unsafe extern "C" fn(*mut zval) -> ()>;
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
pub type zend_llist_position = *mut zend_llist_element;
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
pub type apply_func_arg_t =
    Option<unsafe extern "C" fn(*mut zval, *mut ::core::ffi::c_void) -> ::core::ffi::c_int>;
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
pub type rsrc_dtor_func_t = Option<unsafe extern "C" fn(*mut zend_resource) -> ()>;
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

// Hand-written bitfield accessors (round 7): the c2rust-bitfields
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_dirent {
    pub d_name: [::core::ffi::c_char; 4096],
    pub d_type: ::core::ffi::c_uchar,
}
pub type php_stream_dirent = _php_stream_dirent;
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
pub struct hostent {
    pub h_name: *mut ::core::ffi::c_char,
    pub h_aliases: *mut *mut ::core::ffi::c_char,
    pub h_addrtype: ::core::ffi::c_int,
    pub h_length: ::core::ffi::c_int,
    pub h_addr_list: *mut *mut ::core::ffi::c_char,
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
pub type php_stream_mmap_access_t = ::core::ffi::c_uint;
pub const PHP_STREAM_MAP_MODE_SHARED_READWRITE: php_stream_mmap_access_t = 3;
pub const PHP_STREAM_MAP_MODE_SHARED_READONLY: php_stream_mmap_access_t = 2;
pub const PHP_STREAM_MAP_MODE_READWRITE: php_stream_mmap_access_t = 1;
pub const PHP_STREAM_MAP_MODE_READONLY: php_stream_mmap_access_t = 0;
pub const PHP_STREAM_MMAP_SUPPORTED: C2RustUnnamed_17 = 0;
pub type php_stream_transport_factory_func = unsafe extern "C" fn(
    *const ::core::ffi::c_char,
    size_t,
    *const ::core::ffi::c_char,
    size_t,
    *const ::core::ffi::c_char,
    ::core::ffi::c_int,
    ::core::ffi::c_int,
    *mut timeval,
    *mut php_stream_context,
) -> *mut php_stream;
pub type php_stream_transport_factory = Option<php_stream_transport_factory_func>;
pub type C2RustUnnamed_17 = ::core::ffi::c_uint;
pub const PHP_STREAM_MMAP_UNMAP: C2RustUnnamed_17 = 2;
pub const PHP_STREAM_MMAP_MAP_RANGE: C2RustUnnamed_17 = 1;
pub const PHP_STREAM_RELEASED: php_stream_make_seekable_status = 1;
pub const PHP_STREAM_UNCHANGED: php_stream_make_seekable_status = 0;
pub type php_stream_make_seekable_status = ::core::ffi::c_uint;
pub const PHP_STREAM_CRITICAL: php_stream_make_seekable_status = 3;
pub const PHP_STREAM_FAILED: php_stream_make_seekable_status = 2;
pub const INT64_MAX: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const ZEND_LONG_MAX: ::core::ffi::c_long = INT64_MAX;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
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
pub const EG_FLAGS_IN_RESOURCE_SHUTDOWN: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_string_fextend(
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
        (*s).len.wrapping_add(1 as size_t),
    );
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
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
unsafe extern "C" fn zend_hash_find_ex(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
    mut known_hash: bool,
) -> *mut zval {
    if known_hash {
        return zend_hash_find_known_hash(ht, key);
    } else {
        return zend_hash_find(ht, key);
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_add_ptr(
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
    zv = zend_hash_add(ht, key, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_update_ptr(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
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
    zv = zend_hash_str_update(ht, str, len, &raw mut tmp);
    return (*zv).value.ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_update_mem(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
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
    return zend_hash_str_update_ptr(ht, str, len, p);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ex_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
    mut known_hash: bool,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find_ex(ht, key, known_hash);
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
unsafe extern "C" fn zend_memnstr(
    mut haystack: *const ::core::ffi::c_char,
    mut needle: *const ::core::ffi::c_char,
    mut needle_len: size_t,
    mut end: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut p: *const ::core::ffi::c_char = haystack;
    let mut off_s: size_t = 0;
    if php_zend_type_core::value_is_one(needle_len) {
        return memchr(
            p as *const ::core::ffi::c_void,
            *needle as ::core::ffi::c_int,
            end.offset_from(p) as ::core::ffi::c_long as size_t,
        ) as *const ::core::ffi::c_char;
    } else if (php_zend_type_core::value_is_zero(needle_len)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return p;
    }
    off_s = end.offset_from(p) as ::core::ffi::c_long as size_t;
    if needle_len > off_s {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if (off_s < 1024 as size_t || needle_len < 9 as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let ne: ::core::ffi::c_char = *needle.offset(needle_len.wrapping_sub(1 as size_t) as isize);
        end = end.offset(-(needle_len as isize));
        while p <= end {
            p = memchr(
                p as *const ::core::ffi::c_void,
                *needle as ::core::ffi::c_int,
                (end.offset_from(p) as ::core::ffi::c_long + 1 as ::core::ffi::c_long) as size_t,
            ) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_present(p.is_null()) {
                if ne as ::core::ffi::c_int
                    == *p.offset(needle_len.wrapping_sub(1 as size_t) as isize)
                        as ::core::ffi::c_int
                    && memcmp(
                        needle.offset(1 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void,
                        p.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
                        needle_len.wrapping_sub(2 as size_t),
                    ) == 0
                {
                    return p;
                }
            } else {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            p = p.offset(1);
        }
        return ::core::ptr::null::<::core::ffi::c_char>();
    } else {
        return zend_memnstr_ex(haystack, needle, needle_len, end);
    };
}
pub const PSFS_FLAG_NORMAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PSFS_FLAG_FLUSH_INC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PSFS_FLAG_FLUSH_CLOSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_NOTIFY_COMPLETED: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const PHP_STREAM_NOTIFY_SEVERITY_INFO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut url_stream_wrappers_hash: HashTable = _zend_array {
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
};
static mut le_stream: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
static mut le_pstream: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
static mut le_stream_filter: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
#[no_mangle]
pub unsafe extern "C" fn php_file_le_stream() -> ::core::ffi::c_int {
    return le_stream;
}
#[no_mangle]
pub unsafe extern "C" fn php_file_le_pstream() -> ::core::ffi::c_int {
    return le_pstream;
}
#[no_mangle]
pub unsafe extern "C" fn php_file_le_stream_filter() -> ::core::ffi::c_int {
    return le_stream_filter;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_get_url_stream_wrappers_hash() -> *mut HashTable {
    return if php_zend_type_core::ptr_is_present(file_globals.stream_wrappers.is_null()) {
        file_globals.stream_wrappers
    } else {
        &raw mut url_stream_wrappers_hash
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_get_url_stream_wrappers_hash_global() -> *mut HashTable {
    return &raw mut url_stream_wrappers_hash;
}
unsafe extern "C" fn forget_persistent_resource_id_numbers(
    mut el: *mut zval,
) -> ::core::ffi::c_int {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut rsrc: *mut zend_resource = (*el).value.res;
    if (*rsrc).type_0 != le_pstream {
        return 0 as ::core::ffi::c_int;
    }
    stream = (*rsrc).ptr as *mut php_stream;
    (*stream).res = ::core::ptr::null_mut::<zend_resource>();
    (*stream).ctx = ::core::ptr::null_mut::<zend_resource>();
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zm_post_zend_deactivate_streams() -> zend_result {
    let mut el: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut __ht: *const HashTable = &raw mut executor_globals.persistent_list;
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
            el = _z;
            forget_persistent_resource_id_numbers(el);
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_encloses(
    mut enclosing: *mut php_stream,
    mut enclosed: *mut php_stream,
) -> *mut php_stream {
    let mut orig: *mut php_stream = (*enclosed).enclosing_stream as *mut php_stream;
    (*enclosed).set___exposed(1 as uint16_t as uint16_t);
    (*enclosed).enclosing_stream = enclosing as *mut _php_stream;
    return orig;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_from_persistent_id(
    mut persistent_id: *const ::core::ffi::c_char,
    mut stream: *mut *mut php_stream,
) -> ::core::ffi::c_int {
    let mut le: *mut zend_resource = ::core::ptr::null_mut::<zend_resource>();
    le = zend_hash_str_find_ptr(
        &raw mut executor_globals.persistent_list,
        persistent_id,
        strlen(persistent_id),
    ) as *mut zend_resource;
    if php_zend_type_core::ptr_is_present(le.is_null()) {
        if (*le).type_0 == le_pstream {
            if php_zend_type_core::ptr_is_present(stream.is_null()) {
                let mut regentry: *mut zend_resource = ::core::ptr::null_mut::<zend_resource>();
                *stream = (*le).ptr as *mut php_stream;
                let mut __ht: *const HashTable = &raw mut executor_globals.regular_list;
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
                        regentry = (*_z).value.ptr as *mut zend_resource;
                        if (*regentry).ptr == (*le).ptr {
                            zend_gc_addref(&raw mut (*regentry).gc);
                            (**stream).res = regentry;
                            return PHP_STREAM_PERSISTENT_SUCCESS;
                        }
                    }
                    _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
                    _count = _count.wrapping_sub(1);
                }
                zend_gc_addref(&raw mut (*le).gc);
                (**stream).res =
                    zend_register_resource(*stream as *mut ::core::ffi::c_void, le_pstream);
            }
            return PHP_STREAM_PERSISTENT_SUCCESS;
        }
        return PHP_STREAM_PERSISTENT_FAILURE;
    }
    return PHP_STREAM_PERSISTENT_NOT_EXIST;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_escape_persistent_key(
    mut host: *const ::core::ffi::c_char,
    mut hostlen: size_t,
) -> *mut zend_string {
    let mut escaped: *mut zend_string = zend_string_safe_alloc(
        hostlen,
        2 as size_t,
        0 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut ptr: *mut ::core::ffi::c_char = &raw mut (*escaped).val as *mut ::core::ffi::c_char;
    let mut i: size_t = 0 as size_t;
    while i < hostlen {
        if *host.offset(i as isize) as ::core::ffi::c_int == '\0' as i32 {
            let fresh1 = ptr;
            ptr = ptr.offset(1);
            *fresh1 = '\\' as i32 as ::core::ffi::c_char;
            let fresh2 = ptr;
            ptr = ptr.offset(1);
            *fresh2 = '0' as i32 as ::core::ffi::c_char;
        } else if *host.offset(i as isize) as ::core::ffi::c_int == '\\' as i32 {
            let fresh3 = ptr;
            ptr = ptr.offset(1);
            *fresh3 = '\\' as i32 as ::core::ffi::c_char;
            let fresh4 = ptr;
            ptr = ptr.offset(1);
            *fresh4 = '\\' as i32 as ::core::ffi::c_char;
        } else {
            let fresh5 = ptr;
            ptr = ptr.offset(1);
            *fresh5 = *host.offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
    *ptr = '\0' as i32 as ::core::ffi::c_char;
    (*escaped).len = ptr.offset_from(&raw mut (*escaped).val as *mut ::core::ffi::c_char)
        as ::core::ffi::c_long as size_t;
    return escaped;
}
unsafe extern "C" fn php_get_wrapper_errors_list(
    mut wrapper: *mut php_stream_wrapper,
) -> *mut zend_llist {
    if php_zend_type_core::ptr_is_absent(file_globals.wrapper_errors.is_null()) {
        return ::core::ptr::null_mut::<zend_llist>();
    } else {
        return zend_hash_str_find_ptr(
            file_globals.wrapper_errors,
            &raw mut wrapper as *const ::core::ffi::c_char,
            ::core::mem::size_of::<*mut php_stream_wrapper>() as size_t,
        ) as *mut zend_llist;
    };
}
unsafe extern "C" fn php_stream_display_wrapper_errors(
    mut wrapper: *mut php_stream_wrapper,
    mut path: *const ::core::ffi::c_char,
    mut caption: *const ::core::ffi::c_char,
) {
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut errstr: [::core::ffi::c_char; 256] = [0; 256];
    let mut free_msg: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return;
    }
    tmp = _estrdup(path);
    if php_zend_type_core::ptr_is_present(wrapper.is_null()) {
        let mut err_list: *mut zend_llist = php_get_wrapper_errors_list(wrapper);
        if php_zend_type_core::ptr_is_present(err_list.is_null()) {
            let mut l: size_t = 0 as size_t;
            let mut brlen: ::core::ffi::c_int = 0;
            let mut i: ::core::ffi::c_int = 0;
            let mut count: ::core::ffi::c_int = zend_llist_count(err_list) as ::core::ffi::c_int;
            let mut br: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
            let mut err_buf_p: *mut *const ::core::ffi::c_char =
                ::core::ptr::null_mut::<*const ::core::ffi::c_char>();
            let mut pos: zend_llist_position = ::core::ptr::null_mut::<zend_llist_element>();
            if core_globals.html_errors {
                brlen = 7 as ::core::ffi::c_int;
                br = b"<br />\n\0" as *const u8 as *const ::core::ffi::c_char;
            } else {
                brlen = 1 as ::core::ffi::c_int;
                br = b"\n\0" as *const u8 as *const ::core::ffi::c_char;
            }
            err_buf_p =
                zend_llist_get_first_ex(err_list, &raw mut pos) as *mut *const ::core::ffi::c_char;
            i = 0 as ::core::ffi::c_int;
            while php_zend_type_core::ptr_is_present(err_buf_p.is_null()) {
                l = l.wrapping_add(strlen(*err_buf_p));
                if i < count - 1 as ::core::ffi::c_int {
                    l = l.wrapping_add(brlen as size_t);
                }
                err_buf_p = zend_llist_get_next_ex(err_list, &raw mut pos)
                    as *mut *const ::core::ffi::c_char;
                i += 1;
            }
            msg = (if 0 != 0 {
                if l.wrapping_add(1 as size_t) <= 8 as size_t {
                    _emalloc_8()
                } else if l.wrapping_add(1 as size_t) <= 16 as size_t {
                    _emalloc_16()
                } else if l.wrapping_add(1 as size_t) <= 24 as size_t {
                    _emalloc_24()
                } else if l.wrapping_add(1 as size_t) <= 32 as size_t {
                    _emalloc_32()
                } else if l.wrapping_add(1 as size_t) <= 40 as size_t {
                    _emalloc_40()
                } else if l.wrapping_add(1 as size_t) <= 48 as size_t {
                    _emalloc_48()
                } else if l.wrapping_add(1 as size_t) <= 56 as size_t {
                    _emalloc_56()
                } else if l.wrapping_add(1 as size_t) <= 64 as size_t {
                    _emalloc_64()
                } else if l.wrapping_add(1 as size_t) <= 80 as size_t {
                    _emalloc_80()
                } else if l.wrapping_add(1 as size_t) <= 96 as size_t {
                    _emalloc_96()
                } else if l.wrapping_add(1 as size_t) <= 112 as size_t {
                    _emalloc_112()
                } else if l.wrapping_add(1 as size_t) <= 128 as size_t {
                    _emalloc_128()
                } else if l.wrapping_add(1 as size_t) <= 160 as size_t {
                    _emalloc_160()
                } else if l.wrapping_add(1 as size_t) <= 192 as size_t {
                    _emalloc_192()
                } else if l.wrapping_add(1 as size_t) <= 224 as size_t {
                    _emalloc_224()
                } else if l.wrapping_add(1 as size_t) <= 256 as size_t {
                    _emalloc_256()
                } else if l.wrapping_add(1 as size_t) <= 320 as size_t {
                    _emalloc_320()
                } else if l.wrapping_add(1 as size_t) <= 384 as size_t {
                    _emalloc_384()
                } else if l.wrapping_add(1 as size_t) <= 448 as size_t {
                    _emalloc_448()
                } else if l.wrapping_add(1 as size_t) <= 512 as size_t {
                    _emalloc_512()
                } else if l.wrapping_add(1 as size_t) <= 640 as size_t {
                    _emalloc_640()
                } else if l.wrapping_add(1 as size_t) <= 768 as size_t {
                    _emalloc_768()
                } else if l.wrapping_add(1 as size_t) <= 896 as size_t {
                    _emalloc_896()
                } else if l.wrapping_add(1 as size_t) <= 1024 as size_t {
                    _emalloc_1024()
                } else if l.wrapping_add(1 as size_t) <= 1280 as size_t {
                    _emalloc_1280()
                } else if l.wrapping_add(1 as size_t) <= 1536 as size_t {
                    _emalloc_1536()
                } else if l.wrapping_add(1 as size_t) <= 1792 as size_t {
                    _emalloc_1792()
                } else if l.wrapping_add(1 as size_t) <= 2048 as size_t {
                    _emalloc_2048()
                } else if l.wrapping_add(1 as size_t) <= 2560 as size_t {
                    _emalloc_2560()
                } else if l.wrapping_add(1 as size_t) <= 3072 as size_t {
                    _emalloc_3072()
                } else if l.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                    _emalloc_large(l.wrapping_add(1 as size_t))
                } else {
                    _emalloc_huge(l.wrapping_add(1 as size_t))
                }
            } else {
                _emalloc(l.wrapping_add(1 as size_t))
            }) as *mut ::core::ffi::c_char;
            *msg.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
            err_buf_p =
                zend_llist_get_first_ex(err_list, &raw mut pos) as *mut *const ::core::ffi::c_char;
            i = 0 as ::core::ffi::c_int;
            while php_zend_type_core::ptr_is_present(err_buf_p.is_null()) {
                strcat(msg, *err_buf_p);
                if i < count - 1 as ::core::ffi::c_int {
                    strcat(msg, br);
                }
                err_buf_p = zend_llist_get_next_ex(err_list, &raw mut pos)
                    as *mut *const ::core::ffi::c_char;
                i += 1;
            }
            free_msg = 1 as ::core::ffi::c_int;
        } else if wrapper == &raw mut php_plain_files_wrapper {
            msg = php_socket_strerror(
                *__errno_location() as ::core::ffi::c_long,
                &raw mut errstr as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
            );
        } else {
            msg = b"operation failed\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
    } else {
        msg = b"no suitable wrapper could be found\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    }
    php_strip_url_passwd(tmp);
    php_error_docref1(
        ::core::ptr::null::<::core::ffi::c_char>(),
        tmp,
        E_WARNING,
        b"%s: %s\0" as *const u8 as *const ::core::ffi::c_char,
        caption,
        msg,
    );
    _efree(tmp as *mut ::core::ffi::c_void);
    if php_zend_type_core::value_is_nonzero(free_msg) {
        _efree(msg as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn php_stream_tidy_wrapper_error_log(mut wrapper: *mut php_stream_wrapper) {
    if php_zend_type_core::ptr_is_present(wrapper.is_null()) && php_zend_type_core::ptr_is_present(file_globals.wrapper_errors.is_null()) {
        zend_hash_str_del(
            file_globals.wrapper_errors,
            &raw mut wrapper as *const ::core::ffi::c_char,
            ::core::mem::size_of::<*mut php_stream_wrapper>() as size_t,
        );
    }
}
unsafe extern "C" fn wrapper_error_dtor(mut error: *mut ::core::ffi::c_void) {
    _efree(*(error as *mut *mut ::core::ffi::c_char) as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn wrapper_list_dtor(mut item: *mut zval) {
    let mut list: *mut zend_llist = (*item).value.ptr as *mut zend_llist;
    zend_llist_destroy(list);
    _efree(list as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_wrapper_log_error(
    mut wrapper: *const php_stream_wrapper,
    mut options: ::core::ffi::c_int,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut args_0: VaListImpl;
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    args_0 = VaListImpl::from_va_list(args.clone());
    zend_vspprintf(&raw mut buffer, 0 as size_t, fmt, args_0.as_va_list());
    if options & REPORT_ERRORS != 0 || php_zend_type_core::ptr_is_absent(wrapper.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            buffer,
        );
        _efree(buffer as *mut ::core::ffi::c_void);
    } else {
        let mut list: *mut zend_llist = ::core::ptr::null_mut::<zend_llist>();
        if php_zend_type_core::ptr_is_absent(file_globals.wrapper_errors.is_null()) {
            file_globals.wrapper_errors = (if 0 != 0 {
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
                file_globals.wrapper_errors,
                8 as uint32_t,
                Some(wrapper_list_dtor as unsafe extern "C" fn(*mut zval) -> ()),
                0 as ::core::ffi::c_int != 0,
            );
        } else {
            list = zend_hash_str_find_ptr(
                file_globals.wrapper_errors,
                &raw mut wrapper as *const ::core::ffi::c_char,
                ::core::mem::size_of::<*const php_stream_wrapper>() as size_t,
            ) as *mut zend_llist;
        }
        if php_zend_type_core::ptr_is_absent(list.is_null()) {
            let mut new_list: zend_llist = _zend_llist {
                head: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
                tail: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
                count: 0,
                size: 0,
                dtor: None,
                persistent: 0,
                traverse_ptr: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
            };
            zend_llist_init(
                &raw mut new_list,
                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
                Some(wrapper_error_dtor as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()),
                0 as ::core::ffi::c_uchar,
            );
            list = zend_hash_str_update_mem(
                file_globals.wrapper_errors,
                &raw mut wrapper as *const ::core::ffi::c_char,
                ::core::mem::size_of::<*const php_stream_wrapper>() as size_t,
                &raw mut new_list as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<zend_llist>() as size_t,
            ) as *mut zend_llist;
        }
        zend_llist_add_element(list, &raw mut buffer as *const ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_alloc(
    mut ops: *const php_stream_ops,
    mut abstract_0: *mut ::core::ffi::c_void,
    mut persistent_id: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
) -> *mut php_stream {
    let mut ret: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    ret = (if if php_zend_type_core::ptr_is_present(persistent_id.is_null()) {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        __zend_malloc(::core::mem::size_of::<php_stream>() as size_t)
    } else if 0 != 0 {
        if ::core::mem::size_of::<php_stream>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_stream>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_stream>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<php_stream>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<php_stream>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<php_stream>() as size_t)
    }) as *mut php_stream;
    memset(
        ret as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stream>() as size_t,
    );
    (*ret).readfilters.stream = ret;
    (*ret).writefilters.stream = ret;
    (*ret).ops = ops;
    (*ret).abstract_0 = abstract_0;
    (*ret).set_is_persistent(
        (if php_zend_type_core::ptr_is_present(persistent_id.is_null()) {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) as uint16_t as uint16_t,
    );
    (*ret).chunk_size = file_globals.def_chunk_size;
    if file_globals.auto_detect_line_endings {
        (*ret).flags |= PHP_STREAM_FLAG_DETECT_EOL as uint32_t;
    }
    if php_zend_type_core::ptr_is_present(persistent_id.is_null()) {
        if zend_register_persistent_resource(
            persistent_id,
            strlen(persistent_id),
            ret as *mut ::core::ffi::c_void,
            le_pstream,
        )
        .is_null()
        {
            if 1 as ::core::ffi::c_int != 0 {
                free(ret as *mut ::core::ffi::c_void);
            } else {
                _efree(ret as *mut ::core::ffi::c_void);
            };
            return ::core::ptr::null_mut::<php_stream>();
        }
    }
    (*ret).res = zend_register_resource(
        ret as *mut ::core::ffi::c_void,
        if php_zend_type_core::ptr_is_present(persistent_id.is_null()) {
            le_pstream
        } else {
            le_stream
        },
    );
    strlcpy(
        &raw mut (*ret).mode as *mut ::core::ffi::c_char,
        mode,
        ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t,
    );
    (*ret).wrapper = ::core::ptr::null_mut::<php_stream_wrapper>();
    (*ret).wrapperthis = NULL_0;
    (*ret).wrapperdata.u1.type_info = IS_UNDEF as uint32_t;
    (*ret).stdiocast = ::core::ptr::null_mut::<FILE>();
    (*ret).orig_path = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*ret).ctx = ::core::ptr::null_mut::<zend_resource>();
    (*ret).readbuf = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    (*ret).enclosing_stream = ::core::ptr::null_mut::<_php_stream>();
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_free_enclosed(
    mut stream_enclosed: *mut php_stream,
    mut close_options: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return _php_stream_free(stream_enclosed, close_options | 32 as ::core::ffi::c_int);
}
unsafe extern "C" fn _php_stream_free_persistent(
    mut zv: *mut zval,
    mut pStream: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut le: *mut zend_resource = (*zv).value.res;
    return ((*le).ptr == pStream) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_free(
    mut stream: *mut php_stream,
    mut close_options: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut preserve_handle: ::core::ffi::c_int =
        if php_zend_type_core::flags_any_set(close_options, PHP_STREAM_FREE_PRESERVE_HANDLE) {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        };
    let mut release_cast: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut context: *mut php_stream_context = ::core::ptr::null_mut::<php_stream_context>();
    if php_zend_type_core::flags_any_set(executor_globals.flags as ::core::ffi::c_int, EG_FLAGS_IN_RESOURCE_SHUTDOWN)
        && close_options & (PHP_STREAM_FREE_RSRC_DTOR | PHP_STREAM_FREE_IGNORE_ENCLOSING) == 0
    {
        return 1 as ::core::ffi::c_int;
    }
    context = (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
        (*(*stream).ctx).ptr
    } else {
        NULL_0
    }) as *mut php_stream_context;
    if php_zend_type_core::flags_any_set((*stream).flags, PHP_STREAM_FLAG_NO_CLOSE as uint32_t)
        || php_zend_type_core::flags_any_set((*stream).flags, PHP_STREAM_FLAG_NO_RSCR_DTOR_CLOSE as uint32_t)
            && php_zend_type_core::flags_any_set(close_options, PHP_STREAM_FREE_RSRC_DTOR)
    {
        preserve_handle = 1 as ::core::ffi::c_int;
    }
    if (*stream).in_free() != 0 {
        if php_zend_type_core::value_is_one((*stream).in_free() as ::core::ffi::c_int)
            && php_zend_type_core::flags_any_set(close_options, PHP_STREAM_FREE_IGNORE_ENCLOSING)
            && php_zend_type_core::ptr_is_absent((*stream).enclosing_stream.is_null())
        {
            close_options |= PHP_STREAM_FREE_RSRC_DTOR;
        } else {
            return 1 as ::core::ffi::c_int;
        }
    }
    (*stream).set_in_free((*stream).in_free() + 1 as uint16_t);
    if php_zend_type_core::flags_any_set(close_options, PHP_STREAM_FREE_RSRC_DTOR)
        && php_zend_type_core::flags_are_clear(close_options, PHP_STREAM_FREE_IGNORE_ENCLOSING)
        && close_options & (PHP_STREAM_FREE_CALL_DTOR | PHP_STREAM_FREE_RELEASE_STREAM) != 0
        && php_zend_type_core::ptr_is_present((*stream).enclosing_stream.is_null())
    {
        let mut enclosing_stream: *mut php_stream = (*stream).enclosing_stream as *mut php_stream;
        (*stream).enclosing_stream = ::core::ptr::null_mut::<_php_stream>();
        return _php_stream_free(
            enclosing_stream,
            (close_options | 1 as ::core::ffi::c_int | 64 as ::core::ffi::c_int)
                & !(8 as ::core::ffi::c_int),
        );
    }
    if php_zend_type_core::value_is_nonzero(preserve_handle) {
        if (*stream).fclose_stdiocast() as ::core::ffi::c_int == PHP_STREAM_FCLOSE_FOPENCOOKIE {
            (*stream).set___exposed(1 as uint16_t as uint16_t);
            (*stream).set_in_free((*stream).in_free() - 1 as uint16_t);
            return 0 as ::core::ffi::c_int;
        }
        release_cast = 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::flags_any_set((*stream).flags, PHP_STREAM_FLAG_WAS_WRITTEN as uint32_t)
        || php_zend_type_core::ptr_is_present((*stream).writefilters.head.is_null())
    {
        _php_stream_flush(stream, 1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::flags_are_clear(close_options, PHP_STREAM_FREE_RSRC_DTOR)
        && php_zend_type_core::ptr_is_present((*stream).res.is_null())
    {
        zend_list_close((*stream).res);
        if php_zend_type_core::flags_are_clear(close_options, PHP_STREAM_FREE_KEEP_RSRC) {
            zend_list_delete((*stream).res);
            (*stream).res = ::core::ptr::null_mut::<zend_resource>();
        }
    }
    if php_zend_type_core::flags_any_set(close_options, PHP_STREAM_FREE_CALL_DTOR) {
        if php_zend_type_core::value_is_nonzero(release_cast)
            && (*stream).fclose_stdiocast() as ::core::ffi::c_int == PHP_STREAM_FCLOSE_FOPENCOOKIE
        {
            (*stream).set_in_free(0 as uint16_t as uint16_t);
            return fclose((*stream).stdiocast);
        }
        ret = (*(*stream).ops).close.expect("non-null function pointer")(
            stream,
            if php_zend_type_core::value_is_nonzero(preserve_handle) {
                0 as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            },
        );
        (*stream).abstract_0 = NULL_0;
        if php_zend_type_core::value_is_nonzero(release_cast)
            && (*stream).fclose_stdiocast() as ::core::ffi::c_int == PHP_STREAM_FCLOSE_FDOPEN
            && php_zend_type_core::ptr_is_present((*stream).stdiocast.is_null())
        {
            fclose((*stream).stdiocast);
            (*stream).stdiocast = ::core::ptr::null_mut::<FILE>();
            (*stream).set_fclose_stdiocast(PHP_STREAM_FCLOSE_NONE as uint16_t as uint16_t);
        }
    }
    if php_zend_type_core::flags_any_set(close_options, PHP_STREAM_FREE_RELEASE_STREAM) {
        while php_zend_type_core::ptr_is_present((*stream).readfilters.head.is_null()) {
            if !(*(*stream).readfilters.head).res.is_null() {
                zend_list_close((*(*stream).readfilters.head).res);
            }
            php_stream_filter_remove((*stream).readfilters.head, 1 as ::core::ffi::c_int != 0);
        }
        while php_zend_type_core::ptr_is_present((*stream).writefilters.head.is_null()) {
            if !(*(*stream).writefilters.head).res.is_null() {
                zend_list_close((*(*stream).writefilters.head).res);
            }
            php_stream_filter_remove((*stream).writefilters.head, 1 as ::core::ffi::c_int != 0);
        }
        if php_zend_type_core::ptr_is_present((*stream).wrapper.is_null())
            && !(*(*stream).wrapper).wops.is_null()
            && (*(*(*stream).wrapper).wops).stream_closer.is_some()
        {
            (*(*(*stream).wrapper).wops)
                .stream_closer
                .expect("non-null function pointer")((*stream).wrapper, stream);
            (*stream).wrapper = ::core::ptr::null_mut::<php_stream_wrapper>();
        }
        if zval_get_type(&raw mut (*stream).wrapperdata) as ::core::ffi::c_int != IS_UNDEF {
            zval_ptr_dtor(&raw mut (*stream).wrapperdata);
            (*stream).wrapperdata.u1.type_info = IS_UNDEF as uint32_t;
        }
        if php_zend_type_core::ptr_is_present((*stream).readbuf.is_null()) {
            if php_zend_type_core::value_is_nonzero((*stream).is_persistent() as ::core::ffi::c_int) {
                free((*stream).readbuf as *mut ::core::ffi::c_void);
            } else {
                _efree((*stream).readbuf as *mut ::core::ffi::c_void);
            };
            (*stream).readbuf = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
        }
        if php_zend_type_core::value_is_nonzero((*stream).is_persistent() as ::core::ffi::c_int)
            && php_zend_type_core::flags_any_set(close_options, PHP_STREAM_FREE_PERSISTENT)
        {
            zend_hash_apply_with_argument(
                &raw mut executor_globals.persistent_list,
                Some(
                    _php_stream_free_persistent
                        as unsafe extern "C" fn(
                            *mut zval,
                            *mut ::core::ffi::c_void,
                        ) -> ::core::ffi::c_int,
                ),
                stream as *mut ::core::ffi::c_void,
            );
        }
        if php_zend_type_core::ptr_is_present((*stream).orig_path.is_null()) {
            if php_zend_type_core::value_is_nonzero((*stream).is_persistent() as ::core::ffi::c_int) {
                free((*stream).orig_path as *mut ::core::ffi::c_void);
            } else {
                _efree((*stream).orig_path as *mut ::core::ffi::c_void);
            };
            (*stream).orig_path = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        if php_zend_type_core::value_is_nonzero((*stream).is_persistent() as ::core::ffi::c_int) {
            free(stream as *mut ::core::ffi::c_void);
        } else {
            _efree(stream as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::ptr_is_present(context.is_null()) {
        zend_list_delete((*context).res);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_fill_read_buffer(
    mut stream: *mut php_stream,
    mut size: size_t,
) -> zend_result {
    let mut current_block: u64;
    let mut retval: zend_result = SUCCESS;
    let mut old_eof: bool = (*stream).eof() != 0;
    if php_zend_type_core::ptr_is_present((*stream).readfilters.head.is_null()) {
        let mut chunk_size: size_t = (*stream).chunk_size;
        let mut to_read_now: size_t = if size < chunk_size { size } else { chunk_size };
        let mut chunk_buf: *mut ::core::ffi::c_char =
            ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut brig_in: php_stream_bucket_brigade = _php_stream_bucket_brigade {
            head: ::core::ptr::null_mut::<php_stream_bucket>(),
            tail: ::core::ptr::null_mut::<php_stream_bucket>(),
        };
        let mut brig_out: php_stream_bucket_brigade = _php_stream_bucket_brigade {
            head: ::core::ptr::null_mut::<php_stream_bucket>(),
            tail: ::core::ptr::null_mut::<php_stream_bucket>(),
        };
        let mut brig_inp: *mut php_stream_bucket_brigade = &raw mut brig_in;
        let mut brig_outp: *mut php_stream_bucket_brigade = &raw mut brig_out;
        let mut brig_swap: *mut php_stream_bucket_brigade =
            ::core::ptr::null_mut::<php_stream_bucket_brigade>();
        chunk_buf = (if 1 as ::core::ffi::c_int != 0 {
            _femalloc(chunk_size)
        } else if 0 != 0 {
            if chunk_size <= 8 as size_t {
                _emalloc_8()
            } else if chunk_size <= 16 as size_t {
                _emalloc_16()
            } else if chunk_size <= 24 as size_t {
                _emalloc_24()
            } else if chunk_size <= 32 as size_t {
                _emalloc_32()
            } else if chunk_size <= 40 as size_t {
                _emalloc_40()
            } else if chunk_size <= 48 as size_t {
                _emalloc_48()
            } else if chunk_size <= 56 as size_t {
                _emalloc_56()
            } else if chunk_size <= 64 as size_t {
                _emalloc_64()
            } else if chunk_size <= 80 as size_t {
                _emalloc_80()
            } else if chunk_size <= 96 as size_t {
                _emalloc_96()
            } else if chunk_size <= 112 as size_t {
                _emalloc_112()
            } else if chunk_size <= 128 as size_t {
                _emalloc_128()
            } else if chunk_size <= 160 as size_t {
                _emalloc_160()
            } else if chunk_size <= 192 as size_t {
                _emalloc_192()
            } else if chunk_size <= 224 as size_t {
                _emalloc_224()
            } else if chunk_size <= 256 as size_t {
                _emalloc_256()
            } else if chunk_size <= 320 as size_t {
                _emalloc_320()
            } else if chunk_size <= 384 as size_t {
                _emalloc_384()
            } else if chunk_size <= 448 as size_t {
                _emalloc_448()
            } else if chunk_size <= 512 as size_t {
                _emalloc_512()
            } else if chunk_size <= 640 as size_t {
                _emalloc_640()
            } else if chunk_size <= 768 as size_t {
                _emalloc_768()
            } else if chunk_size <= 896 as size_t {
                _emalloc_896()
            } else if chunk_size <= 1024 as size_t {
                _emalloc_1024()
            } else if chunk_size <= 1280 as size_t {
                _emalloc_1280()
            } else if chunk_size <= 1536 as size_t {
                _emalloc_1536()
            } else if chunk_size <= 1792 as size_t {
                _emalloc_1792()
            } else if chunk_size <= 2048 as size_t {
                _emalloc_2048()
            } else if chunk_size <= 2560 as size_t {
                _emalloc_2560()
            } else if chunk_size <= 3072 as size_t {
                _emalloc_3072()
            } else if chunk_size <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(chunk_size)
            } else {
                _emalloc_huge(chunk_size)
            }
        } else {
            _emalloc(chunk_size)
        }) as *mut ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(chunk_buf.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return FAILURE;
        }
        loop {
            if !((*stream).eof() == 0
                && (*stream).writepos - (*stream).readpos < to_read_now as zend_off_t)
            {
                current_block = 13707613154239713890;
                break;
            }
            let mut justread: ssize_t = 0 as ssize_t;
            let mut flags: ::core::ffi::c_int = 0;
            let mut bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<php_stream_bucket>();
            let mut status: php_stream_filter_status_t = PSFS_ERR_FATAL;
            let mut filter: *mut php_stream_filter = ::core::ptr::null_mut::<php_stream_filter>();
            justread = (*(*stream).ops).read.expect("non-null function pointer")(
                stream, chunk_buf, chunk_size,
            );
            if php_zend_type_core::value_is_negative(justread) && (*stream).writepos == (*stream).readpos {
                _efree(chunk_buf as *mut ::core::ffi::c_void);
                retval = FAILURE;
                current_block = 9976617178358388994;
                break;
            } else {
                if php_zend_type_core::value_is_positive(justread) {
                    bucket = php_stream_bucket_new(
                        stream,
                        chunk_buf,
                        justread as size_t,
                        0 as uint8_t,
                        0 as uint8_t,
                    );
                    php_stream_bucket_append(brig_inp, bucket);
                    flags = if php_zend_type_core::value_is_nonzero((*stream).eof() as ::core::ffi::c_int) {
                        PSFS_FLAG_FLUSH_CLOSE
                    } else {
                        PSFS_FLAG_NORMAL
                    };
                } else {
                    flags = if php_zend_type_core::value_is_nonzero((*stream).eof() as ::core::ffi::c_int) {
                        PSFS_FLAG_FLUSH_CLOSE
                    } else {
                        PSFS_FLAG_FLUSH_INC
                    };
                }
                let mut orig_no_remove: uint32_t =
                    (*stream).flags & PHP_STREAM_FLAG_NO_READ_FILTER_REMOVE as uint32_t;
                (*stream).flags |= PHP_STREAM_FLAG_NO_READ_FILTER_REMOVE as uint32_t;
                filter = (*stream).readfilters.head;
                while php_zend_type_core::ptr_is_present(filter.is_null()) {
                    status = (*(*filter).fops).filter.expect("non-null function pointer")(
                        stream,
                        filter,
                        brig_inp,
                        brig_outp,
                        ::core::ptr::null_mut::<size_t>(),
                        flags,
                    );
                    if status as ::core::ffi::c_uint
                        != PSFS_PASS_ON as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        break;
                    }
                    brig_swap = brig_inp;
                    brig_inp = brig_outp;
                    brig_outp = brig_swap;
                    memset(
                        brig_outp as *mut ::core::ffi::c_void,
                        0 as ::core::ffi::c_int,
                        ::core::mem::size_of::<php_stream_bucket_brigade>() as size_t,
                    );
                    filter = (*filter).next;
                }
                (*stream).flags &= !PHP_STREAM_FLAG_NO_READ_FILTER_REMOVE as uint32_t;
                (*stream).flags |= orig_no_remove;
                match status as ::core::ffi::c_uint {
                    2 => {
                        while php_zend_type_core::ptr_is_present((*brig_inp).head.is_null()) {
                            bucket = (*brig_inp).head;
                            if php_zend_type_core::ptr_is_present((*stream).readbuf.is_null())
                                && (*stream)
                                    .readbuflen
                                    .wrapping_sub((*stream).writepos as size_t)
                                    < (*bucket).buflen
                            {
                                if (*stream).writepos > (*stream).readpos {
                                    memmove(
                                        (*stream).readbuf as *mut ::core::ffi::c_void,
                                        (*stream).readbuf.offset((*stream).readpos as isize)
                                            as *const ::core::ffi::c_void,
                                        ((*stream).writepos - (*stream).readpos) as size_t,
                                    );
                                }
                                (*stream).writepos -= (*stream).readpos;
                                (*stream).readpos = 0 as zend_off_t;
                            }
                            if (*stream)
                                .readbuflen
                                .wrapping_sub((*stream).writepos as size_t)
                                < (*bucket).buflen
                            {
                                let mut newlen: size_t =
                                    (*stream).readbuflen.wrapping_add((*bucket).buflen);
                                let mut newbuf: *mut ::core::ffi::c_uchar = (if (*stream)
                                    .is_persistent()
                                    as ::core::ffi::c_int
                                    != 0
                                {
                                    __zend_realloc(
                                        (*stream).readbuf as *mut ::core::ffi::c_void,
                                        newlen,
                                    )
                                } else if 1 as ::core::ffi::c_int != 0 {
                                    _ferealloc(
                                        (*stream).readbuf as *mut ::core::ffi::c_void,
                                        newlen,
                                    )
                                } else {
                                    _erealloc((*stream).readbuf as *mut ::core::ffi::c_void, newlen)
                                })
                                    as *mut ::core::ffi::c_uchar;
                                if php_zend_type_core::ptr_is_absent(newbuf.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
                                    != 0
                                {
                                    while php_zend_type_core::ptr_is_present((*brig_inp).head.is_null()) {
                                        bucket = (*brig_inp).head;
                                        php_stream_bucket_unlink(bucket);
                                        php_stream_bucket_delref(bucket);
                                    }
                                    break;
                                } else {
                                    (*stream).readbuf = newbuf;
                                    (*stream).readbuflen = newlen;
                                }
                            }
                            if php_zend_type_core::value_is_nonzero((*bucket).buflen) {
                                memcpy(
                                    (*stream).readbuf.offset((*stream).writepos as isize)
                                        as *mut ::core::ffi::c_void,
                                    (*bucket).buf as *const ::core::ffi::c_void,
                                    (*bucket).buflen,
                                );
                            }
                            (*stream).writepos =
                                ((*stream).writepos as size_t).wrapping_add((*bucket).buflen)
                                    as zend_off_t as zend_off_t;
                            php_stream_bucket_unlink(bucket);
                            php_stream_bucket_delref(bucket);
                        }
                    }
                    1 => loop {
                        bucket = (*brig_outp).head;
                        if php_zend_type_core::ptr_is_absent(bucket.is_null()) {
                            break;
                        }
                        php_stream_bucket_unlink(bucket);
                        php_stream_bucket_delref(bucket);
                    },
                    0 => {
                        (*stream).set_eof(1 as uint16_t as uint16_t);
                        (*stream).set_fatal_error(1 as uint16_t as uint16_t);
                        loop {
                            bucket = (*brig_inp).head;
                            if php_zend_type_core::ptr_is_absent(bucket.is_null()) {
                                break;
                            }
                            php_stream_bucket_unlink(bucket);
                            php_stream_bucket_delref(bucket);
                        }
                        loop {
                            bucket = (*brig_outp).head;
                            if php_zend_type_core::ptr_is_absent(bucket.is_null()) {
                                break;
                            }
                            php_stream_bucket_unlink(bucket);
                            php_stream_bucket_delref(bucket);
                        }
                        _efree(chunk_buf as *mut ::core::ffi::c_void);
                        retval = FAILURE;
                        current_block = 13488639503865335711;
                        break;
                    }
                    _ => {}
                }
                if php_zend_type_core::value_is_nonpositive(justread) {
                    current_block = 13707613154239713890;
                    break;
                }
            }
        }
        match current_block {
            9976617178358388994 => {}
            13488639503865335711 => {}
            _ => {
                _efree(chunk_buf as *mut ::core::ffi::c_void);
                return SUCCESS;
            }
        }
    } else {
        if (*stream).writepos - (*stream).readpos < size as zend_off_t {
            let mut justread_0: ssize_t = 0 as ssize_t;
            if php_zend_type_core::ptr_is_present((*stream).readbuf.is_null())
                && (*stream)
                    .readbuflen
                    .wrapping_sub((*stream).writepos as size_t)
                    < (*stream).chunk_size
            {
                if (*stream).writepos > (*stream).readpos {
                    memmove(
                        (*stream).readbuf as *mut ::core::ffi::c_void,
                        (*stream).readbuf.offset((*stream).readpos as isize)
                            as *const ::core::ffi::c_void,
                        ((*stream).writepos - (*stream).readpos) as size_t,
                    );
                }
                (*stream).writepos -= (*stream).readpos;
                (*stream).readpos = 0 as zend_off_t;
            }
            if (*stream)
                .readbuflen
                .wrapping_sub((*stream).writepos as size_t)
                < (*stream).chunk_size
            {
                let mut newlen_0: size_t = (*stream).readbuflen.wrapping_add((*stream).chunk_size);
                let mut newbuf_0: *mut ::core::ffi::c_uchar =
                    (if php_zend_type_core::value_is_nonzero((*stream).is_persistent() as ::core::ffi::c_int) {
                        __zend_realloc((*stream).readbuf as *mut ::core::ffi::c_void, newlen_0)
                    } else if 1 as ::core::ffi::c_int != 0 {
                        _ferealloc((*stream).readbuf as *mut ::core::ffi::c_void, newlen_0)
                    } else {
                        _erealloc((*stream).readbuf as *mut ::core::ffi::c_void, newlen_0)
                    }) as *mut ::core::ffi::c_uchar;
                if php_zend_type_core::ptr_is_absent(newbuf_0.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    return FAILURE;
                }
                (*stream).readbuf = newbuf_0;
                (*stream).readbuflen = newlen_0;
            }
            justread_0 = (*(*stream).ops).read.expect("non-null function pointer")(
                stream,
                ((*stream).readbuf as *mut ::core::ffi::c_char).offset((*stream).writepos as isize),
                (*stream)
                    .readbuflen
                    .wrapping_sub((*stream).writepos as size_t),
            );
            if php_zend_type_core::value_is_negative(justread_0) {
                retval = FAILURE;
            } else {
                (*stream).writepos = ((*stream).writepos as ::core::ffi::c_long
                    + justread_0 as ::core::ffi::c_long)
                    as zend_off_t;
                retval = SUCCESS;
            }
        } else {
            return SUCCESS;
        }
        current_block = 9976617178358388994;
    }
    match current_block {
        9976617178358388994 => {
            if old_eof as ::core::ffi::c_int != (*stream).eof() as ::core::ffi::c_int {
                current_block = 13488639503865335711;
            } else {
                current_block = 496303045384785551;
            }
        }
        _ => {}
    }
    match current_block {
        13488639503865335711 => {
            if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                (*(*stream).ctx).ptr
            } else {
                ::core::ptr::null_mut::<::core::ffi::c_void>()
            }) as *mut php_stream_context)
                .is_null()
                && !(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                    (*(*stream).ctx).ptr
                } else {
                    ::core::ptr::null_mut::<::core::ffi::c_void>()
                }) as *mut php_stream_context))
                    .notifier
                    .is_null()
            {
                php_stream_notification_notify(
                    (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                        (*(*stream).ctx).ptr
                    } else {
                        ::core::ptr::null_mut::<::core::ffi::c_void>()
                    }) as *mut php_stream_context,
                    PHP_STREAM_NOTIFY_COMPLETED,
                    PHP_STREAM_NOTIFY_SEVERITY_INFO,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    0 as ::core::ffi::c_int,
                    (*(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                        (*(*stream).ctx).ptr
                    } else {
                        ::core::ptr::null_mut::<::core::ffi::c_void>()
                    }) as *mut php_stream_context))
                        .notifier)
                        .progress,
                    (*(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                        (*(*stream).ctx).ptr
                    } else {
                        ::core::ptr::null_mut::<::core::ffi::c_void>()
                    }) as *mut php_stream_context))
                        .notifier)
                        .progress_max,
                    NULL_0,
                );
            }
        }
        _ => {}
    }
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_read(
    mut stream: *mut php_stream,
    mut buf: *mut ::core::ffi::c_char,
    mut size: size_t,
) -> ssize_t {
    let mut toread: ssize_t = 0 as ssize_t;
    let mut didread: ssize_t = 0 as ssize_t;
    while php_zend_type_core::value_is_positive(size) {
        if (*stream).writepos > (*stream).readpos {
            toread = ((*stream).writepos - (*stream).readpos) as ssize_t;
            if toread as size_t > size {
                toread = size as ssize_t;
            }
            memcpy(
                buf as *mut ::core::ffi::c_void,
                (*stream).readbuf.offset((*stream).readpos as isize) as *const ::core::ffi::c_void,
                toread as size_t,
            );
            (*stream).readpos = ((*stream).readpos as ::core::ffi::c_long
                + toread as ::core::ffi::c_long) as zend_off_t;
            size = size.wrapping_sub(toread as size_t);
            buf = buf.offset(toread as isize);
            didread += toread;
            (*stream).set_has_buffered_data(1 as uint16_t as uint16_t);
        }
        if php_zend_type_core::value_is_zero(size) {
            break;
        }
        if php_zend_type_core::ptr_is_absent((*stream).readfilters.head.is_null())
            && (php_zend_type_core::flags_any_set((*stream).flags, PHP_STREAM_FLAG_NO_BUFFER as uint32_t)
                || php_zend_type_core::value_is_one((*stream).chunk_size))
        {
            toread = (*(*stream).ops).read.expect("non-null function pointer")(stream, buf, size);
            if php_zend_type_core::value_is_negative(toread) {
                if php_zend_type_core::value_is_zero(didread) {
                    return toread;
                }
                break;
            }
        } else if _php_stream_fill_read_buffer(stream, size) as ::core::ffi::c_int
            != SUCCESS as ::core::ffi::c_int
        {
            if php_zend_type_core::value_is_zero(didread) {
                return -(1 as ::core::ffi::c_int) as ssize_t;
            }
            break;
        } else {
            toread = ((*stream).writepos - (*stream).readpos) as ssize_t;
            if toread as size_t > size {
                toread = size as ssize_t;
            }
            if php_zend_type_core::value_is_positive(toread) {
                memcpy(
                    buf as *mut ::core::ffi::c_void,
                    (*stream).readbuf.offset((*stream).readpos as isize)
                        as *const ::core::ffi::c_void,
                    toread as size_t,
                );
                (*stream).readpos = ((*stream).readpos as ::core::ffi::c_long
                    + toread as ::core::ffi::c_long)
                    as zend_off_t;
            }
        }
        if !(php_zend_type_core::value_is_positive(toread)) {
            break;
        }
        didread += toread;
        buf = buf.offset(toread as isize);
        size = size.wrapping_sub(toread as size_t);
        (*stream).set_has_buffered_data(1 as uint16_t as uint16_t);
        if (*stream).wrapper != &raw mut php_plain_files_wrapper
            && (*stream).ops != &raw const php_stream_memory_ops
            && (*stream).ops != &raw const php_stream_temp_ops
        {
            break;
        }
    }
    if php_zend_type_core::value_is_positive(didread) {
        (*stream).position = ((*stream).position as ::core::ffi::c_long
            + didread as ::core::ffi::c_long) as zend_off_t;
        (*stream).set_has_buffered_data(0 as uint16_t as uint16_t);
    }
    return didread;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_read_to_str(
    mut stream: *mut php_stream,
    mut len: size_t,
) -> *mut zend_string {
    let mut str: *mut zend_string =
        zend_string_falloc(len, 0 as ::core::ffi::c_int != 0, true_0 != 0) as *mut zend_string;
    if php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return ::core::ptr::null_mut::<zend_string>();
    }
    let mut read: ssize_t =
        _php_stream_read(stream, &raw mut (*str).val as *mut ::core::ffi::c_char, len);
    if php_zend_type_core::value_is_negative(read) {
        zend_string_efree(str as *mut zend_string);
        return ::core::ptr::null_mut::<zend_string>();
    }
    (*str).len = read as size_t;
    *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(read as isize) =
        0 as ::core::ffi::c_char;
    if (read as size_t) < len.wrapping_div(2 as size_t) {
        return zend_string_truncate(
            str as *mut zend_string,
            read as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    }
    return str;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_eof(mut stream: *mut php_stream) -> bool {
    if (*stream).writepos - (*stream).readpos > 0 as zend_off_t {
        return 0 as ::core::ffi::c_int != 0;
    }
    if (*stream).eof() == 0
        && PHP_STREAM_OPTION_RETURN_ERR
            == _php_stream_set_option(
                stream,
                12 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
            )
    {
        (*stream).set_eof(1 as uint16_t as uint16_t);
    }
    return (*stream).eof() != 0;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_putc(
    mut stream: *mut php_stream,
    mut c: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut buf: ::core::ffi::c_uchar = c as ::core::ffi::c_uchar;
    if _php_stream_write(
        stream,
        &raw mut buf as *mut ::core::ffi::c_char,
        1 as size_t,
    ) > 0 as ssize_t
    {
        return 1 as ::core::ffi::c_int;
    }
    return EOF;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_getc(mut stream: *mut php_stream) -> ::core::ffi::c_int {
    let mut buf: ::core::ffi::c_char = 0;
    if _php_stream_read(stream, &raw mut buf, 1 as size_t) > 0 as ssize_t {
        return buf as ::core::ffi::c_int & 0xff as ::core::ffi::c_int;
    }
    return EOF;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_puts(
    mut stream: *mut php_stream,
    mut buf: *const ::core::ffi::c_char,
) -> bool {
    let mut len: size_t = 0;
    let mut newline: [::core::ffi::c_char; 2] =
        ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"\n\0");
    len = strlen(buf);
    if php_zend_type_core::value_is_positive(len)
        && _php_stream_write(stream, buf, len) > 0 as ssize_t
        && _php_stream_write(
            stream,
            &raw mut newline as *mut ::core::ffi::c_char,
            1 as size_t,
        ) > 0 as ssize_t
    {
        return 1 as ::core::ffi::c_int != 0;
    }
    return 0 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_stat(
    mut stream: *mut php_stream,
    mut ssb: *mut php_stream_statbuf,
) -> ::core::ffi::c_int {
    memset(
        ssb as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stream_statbuf>() as size_t,
    );
    if php_zend_type_core::ptr_is_present((*stream).wrapper.is_null()) && (*(*(*stream).wrapper).wops).stream_stat.is_some() {
        return (*(*(*stream).wrapper).wops)
            .stream_stat
            .expect("non-null function pointer")((*stream).wrapper, stream, ssb);
    }
    if (*(*stream).ops).stat.is_none() {
        return -(1 as ::core::ffi::c_int);
    }
    return (*(*stream).ops).stat.expect("non-null function pointer")(stream, ssb);
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_locate_eol(
    mut stream: *mut php_stream,
    mut buf: *mut zend_string,
) -> *const ::core::ffi::c_char {
    let mut avail: size_t = 0;
    let mut eol: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut readptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if php_zend_type_core::ptr_is_absent(buf.is_null()) {
        readptr =
            ((*stream).readbuf as *mut ::core::ffi::c_char).offset((*stream).readpos as isize);
        avail = ((*stream).writepos - (*stream).readpos) as size_t;
    } else {
        readptr = &raw mut (*buf).val as *mut ::core::ffi::c_char;
        avail = (*buf).len;
    }
    if php_zend_type_core::flags_any_set((*stream).flags, PHP_STREAM_FLAG_DETECT_EOL as uint32_t) {
        let mut cr: *const ::core::ffi::c_char =
            memchr(readptr as *const ::core::ffi::c_void, '\r' as i32, avail)
                as *const ::core::ffi::c_char;
        let mut lf: *const ::core::ffi::c_char =
            memchr(readptr as *const ::core::ffi::c_void, '\n' as i32, avail)
                as *const ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_present(cr.is_null())
            && lf != cr.offset(1 as ::core::ffi::c_int as isize)
            && !(php_zend_type_core::ptr_is_present(lf.is_null()) && lf < cr)
        {
            (*stream).flags ^= PHP_STREAM_FLAG_DETECT_EOL as uint32_t;
            (*stream).flags |= PHP_STREAM_FLAG_EOL_MAC as uint32_t;
            eol = cr;
        } else if php_zend_type_core::ptr_is_present(cr.is_null())
            && php_zend_type_core::ptr_is_present(lf.is_null())
            && cr == lf.offset(-(1 as ::core::ffi::c_int as isize))
            || php_zend_type_core::ptr_is_present(lf.is_null())
        {
            (*stream).flags ^= PHP_STREAM_FLAG_DETECT_EOL as uint32_t;
            eol = lf;
        }
    } else if php_zend_type_core::flags_any_set((*stream).flags, PHP_STREAM_FLAG_EOL_MAC as uint32_t) {
        eol = memchr(readptr as *const ::core::ffi::c_void, '\r' as i32, avail)
            as *const ::core::ffi::c_char;
    } else {
        eol = memchr(readptr as *const ::core::ffi::c_void, '\n' as i32, avail)
            as *const ::core::ffi::c_char;
    }
    return eol;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_get_line(
    mut stream: *mut php_stream,
    mut buf: *mut ::core::ffi::c_char,
    mut maxlen: size_t,
    mut returned_len: *mut size_t,
) -> *mut ::core::ffi::c_char {
    let mut avail: size_t = 0 as size_t;
    let mut current_buf_size: size_t = 0 as size_t;
    let mut total_copied: size_t = 0 as size_t;
    let mut grow_mode: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut bufstart: *mut ::core::ffi::c_char = buf;
    if php_zend_type_core::ptr_is_absent(buf.is_null()) {
        grow_mode = 1 as ::core::ffi::c_int;
    } else if php_zend_type_core::value_is_zero(maxlen) {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    loop {
        avail = ((*stream).writepos - (*stream).readpos) as size_t;
        if php_zend_type_core::value_is_positive(avail) {
            let mut cpysz: size_t = 0 as size_t;
            let mut readptr: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut eol: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
            let mut done: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            readptr =
                ((*stream).readbuf as *mut ::core::ffi::c_char).offset((*stream).readpos as isize);
            eol = php_stream_locate_eol(stream, ::core::ptr::null_mut::<zend_string>());
            if php_zend_type_core::ptr_is_present(eol.is_null()) {
                cpysz = (eol.offset_from(readptr) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
                    as size_t;
                done = 1 as ::core::ffi::c_int;
            } else {
                cpysz = avail;
            }
            if php_zend_type_core::value_is_nonzero(grow_mode) {
                if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                    != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    break;
                }
                bufstart = _erealloc(
                    bufstart as *mut ::core::ffi::c_void,
                    current_buf_size
                        .wrapping_add(cpysz)
                        .wrapping_add(1 as size_t),
                ) as *mut ::core::ffi::c_char;
                current_buf_size = current_buf_size.wrapping_add(cpysz.wrapping_add(1 as size_t));
                buf = bufstart.offset(total_copied as isize);
            } else if cpysz >= maxlen.wrapping_sub(1 as size_t) {
                cpysz = maxlen.wrapping_sub(1 as size_t);
                done = 1 as ::core::ffi::c_int;
            }
            memcpy(
                buf as *mut ::core::ffi::c_void,
                readptr as *const ::core::ffi::c_void,
                cpysz,
            );
            (*stream).position =
                ((*stream).position as size_t).wrapping_add(cpysz) as zend_off_t as zend_off_t;
            (*stream).readpos =
                ((*stream).readpos as size_t).wrapping_add(cpysz) as zend_off_t as zend_off_t;
            buf = buf.offset(cpysz as isize);
            maxlen = maxlen.wrapping_sub(cpysz);
            total_copied = total_copied.wrapping_add(cpysz);
            if php_zend_type_core::value_is_nonzero(done) {
                break;
            }
        } else {
            if (*stream).eof() != 0 {
                break;
            }
            let mut toread: size_t = 0;
            if php_zend_type_core::value_is_nonzero(grow_mode) {
                toread = (*stream).chunk_size;
            } else {
                toread = maxlen.wrapping_sub(1 as size_t);
                if toread > (*stream).chunk_size {
                    toread = (*stream).chunk_size;
                }
            }
            if _php_stream_fill_read_buffer(stream, toread) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
                && php_zend_type_core::value_is_nonzero((*stream).fatal_error() as ::core::ffi::c_int)
            {
                if php_zend_type_core::value_is_nonzero(grow_mode) {
                    _efree(bufstart as *mut ::core::ffi::c_void);
                }
                return ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            if (*stream).writepos - (*stream).readpos == 0 as zend_off_t {
                break;
            }
        }
    }
    if php_zend_type_core::value_is_zero(total_copied) {
        php_zend_type_core::value_is_nonzero(grow_mode);
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    *buf.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(returned_len.is_null()) {
        *returned_len = total_copied;
    }
    return bufstart;
}
unsafe extern "C" fn _php_stream_search_delim(
    mut stream: *const php_stream,
    mut maxlen: size_t,
    mut skiplen: size_t,
    mut delim: *const ::core::ffi::c_char,
    mut delim_len: size_t,
) -> *const ::core::ffi::c_char {
    let mut seek_len: size_t = 0;
    seek_len = if (((*stream).writepos - (*stream).readpos) as size_t) < maxlen {
        ((*stream).writepos - (*stream).readpos) as size_t
    } else {
        maxlen
    };
    if seek_len <= skiplen {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if php_zend_type_core::value_is_one(delim_len) {
        return memchr(
            (*stream)
                .readbuf
                .offset(((*stream).readpos as size_t).wrapping_add(skiplen) as isize)
                as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
            *delim.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
            seek_len.wrapping_sub(skiplen),
        ) as *const ::core::ffi::c_char;
    } else {
        return zend_memnstr(
            (*stream)
                .readbuf
                .offset(((*stream).readpos as size_t).wrapping_add(skiplen) as isize)
                as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
            delim,
            delim_len,
            (*stream)
                .readbuf
                .offset(((*stream).readpos as size_t).wrapping_add(seek_len) as isize)
                as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_get_record(
    mut stream: *mut php_stream,
    mut maxlen: size_t,
    mut delim: *const ::core::ffi::c_char,
    mut delim_len: size_t,
) -> *mut zend_string {
    let mut ret_buf: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut found_delim: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut buffered_len: size_t = 0;
    let mut tent_ret_len: size_t = 0;
    let mut has_delim: bool = php_zend_type_core::value_is_positive(delim_len);
    if php_zend_type_core::value_is_zero(maxlen) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    if has_delim {
        found_delim = _php_stream_search_delim(stream, maxlen, 0 as size_t, delim, delim_len);
    }
    buffered_len = ((*stream).writepos - (*stream).readpos) as size_t;
    while php_zend_type_core::ptr_is_absent(found_delim.is_null()) && buffered_len < maxlen {
        let mut just_read: size_t = 0;
        let mut to_read_now: size_t = 0;
        to_read_now = if maxlen.wrapping_sub(buffered_len) < (*stream).chunk_size {
            maxlen.wrapping_sub(buffered_len)
        } else {
            (*stream).chunk_size
        };
        if _php_stream_fill_read_buffer(stream, buffered_len.wrapping_add(to_read_now))
            as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
            && php_zend_type_core::value_is_nonzero((*stream).fatal_error() as ::core::ffi::c_int)
        {
            return ::core::ptr::null_mut::<zend_string>();
        }
        just_read = (((*stream).writepos - (*stream).readpos) as size_t).wrapping_sub(buffered_len);
        if php_zend_type_core::value_is_zero(just_read) {
            break;
        }
        if has_delim {
            found_delim = _php_stream_search_delim(
                stream,
                maxlen,
                if buffered_len >= delim_len.wrapping_sub(1 as size_t) {
                    buffered_len.wrapping_sub(delim_len.wrapping_sub(1 as size_t))
                } else {
                    0 as size_t
                },
                delim,
                delim_len,
            );
            if php_zend_type_core::ptr_is_present(found_delim.is_null()) {
                break;
            }
        }
        buffered_len = buffered_len.wrapping_add(just_read);
    }
    if php_zend_type_core::value_is_nonzero(has_delim as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(found_delim.is_null()) {
        tent_ret_len = found_delim
            .offset_from((*stream).readbuf.offset((*stream).readpos as isize)
                as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as size_t;
    } else if !has_delim && ((*stream).writepos - (*stream).readpos) as size_t >= maxlen {
        tent_ret_len = maxlen;
    } else if (((*stream).writepos - (*stream).readpos) as size_t) < maxlen && (*stream).eof() == 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    } else if ((*stream).writepos - (*stream).readpos) as size_t == 0 as size_t
        && php_zend_type_core::value_is_nonzero((*stream).eof() as ::core::ffi::c_int)
    {
        return ::core::ptr::null_mut::<zend_string>();
    } else {
        tent_ret_len = if (((*stream).writepos - (*stream).readpos) as size_t) < maxlen {
            ((*stream).writepos - (*stream).readpos) as size_t
        } else {
            maxlen
        };
    }
    ret_buf = zend_string_falloc(tent_ret_len, 0 as ::core::ffi::c_int != 0, true_0 != 0)
        as *mut zend_string;
    if php_zend_type_core::ptr_is_absent(ret_buf.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return ::core::ptr::null_mut::<zend_string>();
    }
    (*ret_buf).len = _php_stream_read(
        stream,
        &raw mut (*ret_buf).val as *mut ::core::ffi::c_char,
        tent_ret_len,
    ) as size_t;
    if php_zend_type_core::ptr_is_present(found_delim.is_null()) {
        (*stream).readpos =
            ((*stream).readpos as size_t).wrapping_add(delim_len) as zend_off_t as zend_off_t;
        (*stream).position =
            ((*stream).position as size_t).wrapping_add(delim_len) as zend_off_t as zend_off_t;
    }
    *(&raw mut (*ret_buf).val as *mut ::core::ffi::c_char).offset((*ret_buf).len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return ret_buf;
}
unsafe extern "C" fn _php_stream_write_buffer(
    mut stream: *mut php_stream,
    mut buf: *const ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut current_block: u64;
    let mut didwrite: ssize_t = 0 as ssize_t;
    let mut retval: ssize_t = 0;
    if (*(*stream).ops).seek.is_some()
        && php_zend_type_core::flags_are_clear((*stream).flags, PHP_STREAM_FLAG_NO_SEEK as uint32_t)
        && (*stream).readpos != (*stream).writepos
    {
        (*stream).writepos = 0 as zend_off_t;
        (*stream).readpos = (*stream).writepos;
        (*(*stream).ops).seek.expect("non-null function pointer")(
            stream,
            (*stream).position,
            SEEK_SET,
            &raw mut (*stream).position,
        );
    }
    let mut old_eof: bool = (*stream).eof() != 0;
    let mut chunk_size: size_t = count;
    if (*stream).ops == &raw const php_stream_userspace_ops {
        chunk_size = (*stream).chunk_size;
    }
    loop {
        if !(php_zend_type_core::value_is_positive(count)) {
            current_block = 7976072742316086414;
            break;
        }
        let mut justwrote: ssize_t = (*(*stream).ops).write.expect("non-null function pointer")(
            stream,
            buf,
            if chunk_size < count {
                chunk_size
            } else {
                count
            },
        );
        if php_zend_type_core::value_is_nonpositive(justwrote) {
            if php_zend_type_core::value_is_zero(didwrite) {
                retval = justwrote;
                current_block = 15151856323490057526;
                break;
            } else {
                retval = didwrite;
                current_block = 15151856323490057526;
                break;
            }
        } else {
            buf = buf.offset(justwrote as isize);
            count = count.wrapping_sub(justwrote as size_t);
            didwrite += justwrote;
            (*stream).position = ((*stream).position as ::core::ffi::c_long
                + justwrote as ::core::ffi::c_long) as zend_off_t;
        }
    }
    match current_block {
        7976072742316086414 => {
            retval = didwrite;
        }
        _ => {}
    }
    if old_eof as ::core::ffi::c_int != (*stream).eof() as ::core::ffi::c_int {
        if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
            (*(*stream).ctx).ptr
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_void>()
        }) as *mut php_stream_context)
            .is_null()
            && !(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                (*(*stream).ctx).ptr
            } else {
                ::core::ptr::null_mut::<::core::ffi::c_void>()
            }) as *mut php_stream_context))
                .notifier
                .is_null()
        {
            php_stream_notification_notify(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                    (*(*stream).ctx).ptr
                } else {
                    ::core::ptr::null_mut::<::core::ffi::c_void>()
                }) as *mut php_stream_context,
                PHP_STREAM_NOTIFY_COMPLETED,
                PHP_STREAM_NOTIFY_SEVERITY_INFO,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                0 as ::core::ffi::c_int,
                (*(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                    (*(*stream).ctx).ptr
                } else {
                    ::core::ptr::null_mut::<::core::ffi::c_void>()
                }) as *mut php_stream_context))
                    .notifier)
                    .progress,
                (*(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                    (*(*stream).ctx).ptr
                } else {
                    ::core::ptr::null_mut::<::core::ffi::c_void>()
                }) as *mut php_stream_context))
                    .notifier)
                    .progress_max,
                NULL_0,
            );
        }
    }
    return retval;
}
unsafe extern "C" fn _php_stream_write_filtered(
    mut stream: *mut php_stream,
    mut buf: *const ::core::ffi::c_char,
    mut count: size_t,
    mut flags: ::core::ffi::c_int,
) -> ssize_t {
    let mut consumed: size_t = 0 as size_t;
    let mut bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<php_stream_bucket>();
    let mut brig_in: php_stream_bucket_brigade = _php_stream_bucket_brigade {
        head: ::core::ptr::null_mut::<php_stream_bucket>(),
        tail: ::core::ptr::null_mut::<php_stream_bucket>(),
    };
    let mut brig_out: php_stream_bucket_brigade = _php_stream_bucket_brigade {
        head: ::core::ptr::null_mut::<php_stream_bucket>(),
        tail: ::core::ptr::null_mut::<php_stream_bucket>(),
    };
    let mut brig_inp: *mut php_stream_bucket_brigade = &raw mut brig_in;
    let mut brig_outp: *mut php_stream_bucket_brigade = &raw mut brig_out;
    let mut status: php_stream_filter_status_t = PSFS_ERR_FATAL;
    if php_zend_type_core::ptr_is_present(buf.is_null()) {
        bucket = php_stream_bucket_new(
            stream,
            buf as *mut ::core::ffi::c_char,
            count,
            0 as uint8_t,
            0 as uint8_t,
        );
        php_stream_bucket_append(&raw mut brig_in, bucket);
    }
    let mut orig_no_remove: uint32_t =
        (*stream).flags & PHP_STREAM_FLAG_NO_WRITE_FILTER_REMOVE as uint32_t;
    (*stream).flags |= PHP_STREAM_FLAG_NO_WRITE_FILTER_REMOVE as uint32_t;
    let mut filter: *mut php_stream_filter = (*stream).writefilters.head;
    while php_zend_type_core::ptr_is_present(filter.is_null()) {
        status = (*(*filter).fops).filter.expect("non-null function pointer")(
            stream,
            filter,
            brig_inp,
            brig_outp,
            if filter == (*stream).writefilters.head {
                &raw mut consumed
            } else {
                ::core::ptr::null_mut::<size_t>()
            },
            flags,
        );
        if status as ::core::ffi::c_uint
            != PSFS_PASS_ON as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            break;
        }
        let mut brig_swap: *mut php_stream_bucket_brigade = brig_inp;
        brig_inp = brig_outp;
        brig_outp = brig_swap;
        memset(
            brig_outp as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<php_stream_bucket_brigade>() as size_t,
        );
        filter = (*filter).next;
    }
    (*stream).flags &= !PHP_STREAM_FLAG_NO_WRITE_FILTER_REMOVE as uint32_t;
    (*stream).flags |= orig_no_remove;
    let mut current_block_26: u64;
    match status as ::core::ffi::c_uint {
        2 => {
            while php_zend_type_core::ptr_is_present((*brig_inp).head.is_null()) {
                bucket = (*brig_inp).head;
                if _php_stream_write_buffer(stream, (*bucket).buf, (*bucket).buflen) < 0 as ssize_t
                {
                    consumed = -(1 as ::core::ffi::c_int) as ssize_t as size_t;
                }
                php_stream_bucket_unlink(bucket);
                php_stream_bucket_delref(bucket);
            }
            current_block_26 = 13550086250199790493;
        }
        0 => {
            consumed = -(1 as ::core::ffi::c_int) as ssize_t as size_t;
            current_block_26 = 3822567899772951404;
        }
        1 => {
            current_block_26 = 3822567899772951404;
        }
        _ => {
            current_block_26 = 13550086250199790493;
        }
    }
    match current_block_26 {
        3822567899772951404 => {
            while php_zend_type_core::ptr_is_present((*brig_inp).head.is_null()) {
                bucket = (*brig_inp).head;
                php_stream_bucket_unlink(bucket);
                php_stream_bucket_delref(bucket);
            }
        }
        _ => {}
    }
    return consumed as ssize_t;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_flush(
    mut stream: *mut php_stream,
    mut closing: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_present((*stream).writefilters.head.is_null()) && (*(*stream).ops).write.is_some() {
        _php_stream_write_filtered(
            stream,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            if php_zend_type_core::value_is_nonzero(closing) {
                PSFS_FLAG_FLUSH_CLOSE
            } else {
                PSFS_FLAG_FLUSH_INC
            },
        );
    }
    (*stream).flags =
        ((*stream).flags as ::core::ffi::c_uint & !PHP_STREAM_FLAG_WAS_WRITTEN) as uint32_t;
    if (*(*stream).ops).flush.is_some() {
        ret = (*(*stream).ops).flush.expect("non-null function pointer")(stream);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_write(
    mut stream: *mut php_stream,
    mut buf: *const ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut bytes: ssize_t = 0;
    if php_zend_type_core::value_is_zero(count) {
        return 0 as ssize_t;
    }
    if (*(*stream).ops).write.is_none() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_NOTICE,
            b"Stream is not writable\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    if php_zend_type_core::ptr_is_present((*stream).writefilters.head.is_null()) {
        bytes = _php_stream_write_filtered(stream, buf, count, PSFS_FLAG_NORMAL);
    } else {
        bytes = _php_stream_write_buffer(stream, buf, count);
    }
    if php_zend_type_core::value_is_nonzero(bytes) {
        (*stream).flags =
            ((*stream).flags as ::core::ffi::c_uint | PHP_STREAM_FLAG_WAS_WRITTEN) as uint32_t;
    }
    return bytes;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_printf(
    mut stream: *mut php_stream,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) -> ssize_t {
    let mut count: ssize_t = 0;
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ap: VaListImpl;
    ap = VaListImpl::from_va_list(args.clone());
    count = zend_vspprintf(&raw mut buf, 0 as size_t, fmt, ap.as_va_list()) as ssize_t;
    if php_zend_type_core::ptr_is_absent(buf.is_null()) {
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    count = _php_stream_write(stream, buf, count as size_t);
    _efree(buf as *mut ::core::ffi::c_void);
    return count;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_tell(mut stream: *const php_stream) -> zend_off_t {
    return (*stream).position;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_seek(
    mut stream: *mut php_stream,
    mut offset: zend_off_t,
    mut whence: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if (*stream).fclose_stdiocast() as ::core::ffi::c_int == PHP_STREAM_FCLOSE_FOPENCOOKIE {
        if (*stream).fclose_stdiocast_flush_in_progress() == 0 {
            (*stream).set_fclose_stdiocast_flush_in_progress(1 as uint16_t as uint16_t);
            fflush((*stream).stdiocast);
            (*stream).set_fclose_stdiocast_flush_in_progress(0 as uint16_t as uint16_t);
        }
    }
    if php_zend_type_core::flags_are_clear((*stream).flags, PHP_STREAM_FLAG_NO_BUFFER as uint32_t) {
        match whence {
            SEEK_CUR => {
                if php_zend_type_core::value_is_positive(offset) && offset <= (*stream).writepos - (*stream).readpos {
                    (*stream).readpos += offset;
                    (*stream).position += offset;
                    (*stream).set_eof(0 as uint16_t as uint16_t);
                    (*stream).set_fatal_error(0 as uint16_t as uint16_t);
                    return 0 as ::core::ffi::c_int;
                }
            }
            SEEK_SET => {
                if offset > (*stream).position
                    && offset <= (*stream).position + (*stream).writepos - (*stream).readpos
                {
                    (*stream).readpos += offset - (*stream).position;
                    (*stream).position = offset;
                    (*stream).set_eof(0 as uint16_t as uint16_t);
                    (*stream).set_fatal_error(0 as uint16_t as uint16_t);
                    return 0 as ::core::ffi::c_int;
                }
            }
            _ => {}
        }
    }
    if (*(*stream).ops).seek.is_some()
        && php_zend_type_core::flags_are_clear((*stream).flags, PHP_STREAM_FLAG_NO_SEEK as uint32_t)
    {
        let mut ret: ::core::ffi::c_int = 0;
        if php_zend_type_core::ptr_is_present((*stream).writefilters.head.is_null()) {
            _php_stream_flush(stream, 0 as ::core::ffi::c_int);
        }
        match whence {
            SEEK_CUR => {
                if (offset > 9223372036854775807 as zend_off_t - (*stream).position)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    offset = ZEND_LONG_MAX as zend_off_t;
                } else {
                    offset = (*stream).position + offset;
                }
                /* C falls through from SEEK_CUR into the SEEK_SET case
                 * (ZEND_FALLTHROUGH), which rejects a resolved negative
                 * offset. Rust `match` does not fall through, so the
                 * check is repeated here (GH-21700, R214). */
                if php_zend_type_core::value_is_negative(offset) {
                    return -(1 as ::core::ffi::c_int);
                }
                whence = SEEK_SET;
            }
            SEEK_SET => {
                if php_zend_type_core::value_is_negative(offset) {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            _ => {}
        }
        ret = (*(*stream).ops).seek.expect("non-null function pointer")(
            stream,
            offset,
            whence,
            &raw mut (*stream).position,
        );
        if php_zend_type_core::flags_are_clear((*stream).flags, PHP_STREAM_FLAG_NO_SEEK as uint32_t)
            || ret == 0 as ::core::ffi::c_int
        {
            if ret == 0 as ::core::ffi::c_int {
                (*stream).set_eof(0 as uint16_t as uint16_t);
                (*stream).set_fatal_error(0 as uint16_t as uint16_t);
            }
            (*stream).writepos = 0 as zend_off_t;
            (*stream).readpos = (*stream).writepos;
            return ret;
        }
    }
    if whence == SEEK_CUR && php_zend_type_core::value_is_nonnegative(offset) {
        let mut tmp: [::core::ffi::c_char; 1024] = [0; 1024];
        let mut didread: ssize_t = 0;
        while php_zend_type_core::value_is_positive(offset) {
            didread = _php_stream_read(
                stream,
                &raw mut tmp as *mut ::core::ffi::c_char,
                (if (offset as usize)
                    < ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as usize
                {
                    offset as size_t
                } else {
                    ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t
                }),
            );
            if php_zend_type_core::value_is_nonpositive(didread) {
                return -(1 as ::core::ffi::c_int);
            }
            offset = (offset as ::core::ffi::c_long - didread as ::core::ffi::c_long) as zend_off_t;
        }
        (*stream).set_eof(0 as uint16_t as uint16_t);
        (*stream).set_fatal_error(0 as uint16_t as uint16_t);
        return 0 as ::core::ffi::c_int;
    }
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"Stream does not support seeking\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_set_option(
    mut stream: *mut php_stream,
    mut option: ::core::ffi::c_int,
    mut value: ::core::ffi::c_int,
    mut ptrparam: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = PHP_STREAM_OPTION_RETURN_NOTIMPL;
    if (*(*stream).ops).set_option.is_some() {
        ret = (*(*stream).ops)
            .set_option
            .expect("non-null function pointer")(stream, option, value, ptrparam);
    }
    if ret == PHP_STREAM_OPTION_RETURN_NOTIMPL {
        match option {
            PHP_STREAM_OPTION_SET_CHUNK_SIZE => {
                ret = if (*stream).chunk_size > INT_MAX as size_t {
                    INT_MAX
                } else {
                    (*stream).chunk_size as ::core::ffi::c_int
                };
                (*stream).chunk_size = value as size_t;
                return ret;
            }
            PHP_STREAM_OPTION_READ_BUFFER => {
                if value == PHP_STREAM_BUFFER_NONE {
                    (*stream).flags |= PHP_STREAM_FLAG_NO_BUFFER as uint32_t;
                } else if php_zend_type_core::flags_any_set((*stream).flags, PHP_STREAM_FLAG_NO_BUFFER as uint32_t) {
                    (*stream).flags ^= PHP_STREAM_FLAG_NO_BUFFER as uint32_t;
                }
                ret = PHP_STREAM_OPTION_RETURN_OK;
            }
            _ => {}
        }
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_sync(
    mut stream: *mut php_stream,
    mut data_only: bool,
) -> ::core::ffi::c_int {
    let mut op: ::core::ffi::c_int = PHP_STREAM_SYNC_FSYNC;
    if data_only {
        op = PHP_STREAM_SYNC_FDSYNC;
    }
    return _php_stream_set_option(
        stream,
        14 as ::core::ffi::c_int,
        op,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_truncate_set_size(
    mut stream: *mut php_stream,
    mut newsize: size_t,
) -> ::core::ffi::c_int {
    return _php_stream_set_option(
        stream,
        10 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        &raw mut newsize as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_passthru(mut stream: *mut php_stream) -> ssize_t {
    let mut bcount: size_t = 0 as size_t;
    let mut buf: [::core::ffi::c_char; 8192] = [0; 8192];
    let mut b: ssize_t = 0;
    if !(php_zend_type_core::ptr_is_present((*stream).readfilters.head.is_null()) || php_zend_type_core::ptr_is_present((*stream).writefilters.head.is_null()))
        && (if _php_stream_set_option(
            stream,
            PHP_STREAM_OPTION_MMAP_API,
            PHP_STREAM_MMAP_SUPPORTED as ::core::ffi::c_int,
            NULL_0,
        ) == 0 as ::core::ffi::c_int
        {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) != 0
    {
        let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut mapped: size_t = 0;
        p = _php_stream_mmap_range(
            stream,
            _php_stream_tell(stream) as size_t,
            0 as size_t,
            PHP_STREAM_MAP_MODE_SHARED_READONLY,
            &raw mut mapped,
        );
        if php_zend_type_core::ptr_is_present(p.is_null()) {
            while !((executor_globals.delayed_oom.state as ::core::ffi::c_uint
                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                b = php_output_write(
                    p.offset(bcount as isize),
                    (if mapped.wrapping_sub(bcount) < 2147483647 as ::core::ffi::c_int as size_t {
                        mapped.wrapping_sub(bcount)
                    } else {
                        2147483647 as ::core::ffi::c_int as size_t
                    }),
                ) as ssize_t;
                if (0 as ssize_t) < b {
                    bcount = bcount.wrapping_add(b as size_t);
                }
                if !(php_zend_type_core::value_is_positive(b) && mapped > bcount) {
                    break;
                }
            }
            _php_stream_mmap_unmap_ex(stream, mapped as zend_off_t);
            return bcount as ssize_t;
        }
    }
    loop {
        b = _php_stream_read(
            stream,
            &raw mut buf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 8192]>() as size_t,
        );
        if !(php_zend_type_core::value_is_positive(b)) {
            break;
        }
        if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            break;
        }
        php_output_write(&raw mut buf as *mut ::core::ffi::c_char, b as size_t);
        bcount = bcount.wrapping_add(b as size_t);
    }
    if php_zend_type_core::value_is_negative(b) && php_zend_type_core::value_is_zero(bcount) {
        return b;
    }
    return bcount as ssize_t;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_copy_to_mem(
    mut src: *mut php_stream,
    mut maxlen: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    let mut ret: ssize_t = 0 as ssize_t;
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut len: size_t = 0 as size_t;
    let mut buflen: size_t = 0;
    let mut ssbuf: php_stream_statbuf = _php_stream_statbuf {
        sb: stat {
            st_dev: 0,
            st_ino: 0,
            st_nlink: 0,
            st_mode: 0,
            st_uid: 0,
            st_gid: 0,
            __pad0: 0,
            st_rdev: 0,
            st_size: 0,
            st_blksize: 0,
            st_blocks: 0,
            st_atim: timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
            st_mtim: timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
            st_ctim: timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
            __glibc_reserved: [0; 3],
        },
    };
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::value_is_zero(maxlen) {
        return zend_empty_string as *mut zend_string;
    }
    if maxlen == PHP_STREAM_COPY_ALL {
        maxlen = 0 as size_t;
    }
    if php_zend_type_core::value_is_positive(maxlen) && maxlen < (4 as ::core::ffi::c_int * CHUNK_SIZE) as size_t {
        result = zend_string_falloc(maxlen, persistent, true_0 != 0) as *mut zend_string;
        if php_zend_type_core::ptr_is_absent(result.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return ::core::ptr::null_mut::<zend_string>();
        }
        ptr = &raw mut (*result).val as *mut ::core::ffi::c_char;
        while len < maxlen && !_php_stream_eof(src) {
            ret = _php_stream_read(src, ptr, maxlen.wrapping_sub(len));
            if php_zend_type_core::value_is_nonpositive(ret) {
                break;
            }
            len = len.wrapping_add(ret as size_t);
            ptr = ptr.offset(ret as isize);
        }
        if php_zend_type_core::value_is_nonzero(len) {
            (*result).len = len;
            *(&raw mut (*result).val as *mut ::core::ffi::c_char).offset(len as isize) =
                '\0' as i32 as ::core::ffi::c_char;
            if len < maxlen.wrapping_div(2 as size_t) {
                result = zend_string_truncate(result as *mut zend_string, len, persistent)
                    as *mut zend_string;
            }
        } else {
            zend_string_free(result as *mut zend_string);
            result = ::core::ptr::null_mut::<zend_string>();
        }
        return result;
    }
    if _php_stream_stat(src, &raw mut ssbuf) == 0 as ::core::ffi::c_int
        && php_zend_type_core::value_is_positive(ssbuf.sb.st_size)
    {
        buflen = ((if ssbuf.sb.st_size as zend_off_t - (*src).position > 0 as zend_off_t {
            ssbuf.sb.st_size as zend_off_t - (*src).position
        } else {
            0 as zend_off_t
        }) + CHUNK_SIZE as zend_off_t) as size_t;
        if php_zend_type_core::value_is_positive(maxlen) && buflen > maxlen {
            buflen = maxlen;
        }
    } else {
        buflen = CHUNK_SIZE as size_t;
    }
    result = zend_string_falloc(buflen, persistent, true_0 != 0) as *mut zend_string;
    if php_zend_type_core::ptr_is_absent(result.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return ::core::ptr::null_mut::<zend_string>();
    }
    ptr = &raw mut (*result).val as *mut ::core::ffi::c_char;
    let min_room: ::core::ffi::c_int = CHUNK_SIZE / 4 as ::core::ffi::c_int;
    loop {
        ret = _php_stream_read(src, ptr, buflen.wrapping_sub(len));
        if !(php_zend_type_core::value_is_positive(ret)) {
            break;
        }
        len = len.wrapping_add(ret as size_t);
        if len.wrapping_add(min_room as size_t) >= buflen {
            if maxlen == len {
                break;
            }
            if php_zend_type_core::value_is_positive(maxlen) && buflen.wrapping_add(CHUNK_SIZE as size_t) > maxlen {
                buflen = maxlen;
            } else {
                buflen = buflen.wrapping_add(CHUNK_SIZE as size_t);
            }
            let mut grown: *mut zend_string =
                zend_string_fextend(result as *mut zend_string, buflen, persistent, true_0 != 0)
                    as *mut zend_string;
            if php_zend_type_core::ptr_is_absent(grown.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                zend_string_free(result as *mut zend_string);
                return ::core::ptr::null_mut::<zend_string>();
            }
            result = grown;
            ptr = (&raw mut (*result).val as *mut ::core::ffi::c_char).offset(len as isize);
        } else {
            ptr = ptr.offset(ret as isize);
        }
    }
    if php_zend_type_core::value_is_nonzero(len) {
        result =
            zend_string_truncate(result as *mut zend_string, len, persistent) as *mut zend_string;
        *(&raw mut (*result).val as *mut ::core::ffi::c_char).offset(len as isize) =
            '\0' as i32 as ::core::ffi::c_char;
    } else {
        zend_string_free(result as *mut zend_string);
        result = ::core::ptr::null_mut::<zend_string>();
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_copy_to_stream_ex(
    mut src: *mut php_stream,
    mut dest: *mut php_stream,
    mut maxlen: size_t,
    mut len: *mut size_t,
) -> zend_result {
    let mut buf: [::core::ffi::c_char; 8192] = [0; 8192];
    let mut haveread: size_t = 0 as size_t;
    let mut towrite: size_t = 0;
    let mut dummy: size_t = 0;
    if php_zend_type_core::ptr_is_absent(len.is_null()) {
        len = &raw mut dummy;
    }
    if php_zend_type_core::value_is_zero(maxlen) {
        *len = 0 as size_t;
        return SUCCESS;
    }
    if (*src).ops == &raw mut php_stream_stdio_ops as *const php_stream_ops
        && (*dest).ops == &raw mut php_stream_stdio_ops as *const php_stream_ops
        && (*src).writepos == (*src).readpos
    {
        let mut src_fd: ::core::ffi::c_int = 0;
        let mut dest_fd: ::core::ffi::c_int = 0;
        let mut dest_open_flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if _php_stream_cast(
            src,
            1 as ::core::ffi::c_int,
            &raw mut src_fd as *mut ::core::ffi::c_void as *mut *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int
            == SUCCESS as ::core::ffi::c_int
            && _php_stream_cast(
                dest,
                1 as ::core::ffi::c_int,
                &raw mut dest_fd as *mut ::core::ffi::c_void as *mut *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
            && php_stream_parse_fopen_modes(
                &raw mut (*dest).mode as *mut ::core::ffi::c_char,
                &raw mut dest_open_flags,
            ) == SUCCESS as ::core::ffi::c_int
            && php_zend_type_core::flags_are_clear(dest_open_flags, O_APPEND)
        {
            let cfr_max: size_t = if maxlen < 9223372036854775807 as ::core::ffi::c_long as size_t {
                maxlen
            } else {
                9223372036854775807 as ::core::ffi::c_long as size_t
            };
            let mut result: ssize_t = copy_file_range(
                src_fd,
                ::core::ptr::null_mut::<__off64_t>(),
                dest_fd,
                ::core::ptr::null_mut::<__off64_t>(),
                cfr_max,
                0 as ::core::ffi::c_uint,
            );
            if php_zend_type_core::value_is_positive(result) {
                let mut nbytes: size_t = result as size_t;
                haveread = haveread.wrapping_add(nbytes);
                (*src).position =
                    ((*src).position as size_t).wrapping_add(nbytes) as zend_off_t as zend_off_t;
                (*dest).position =
                    ((*dest).position as size_t).wrapping_add(nbytes) as zend_off_t as zend_off_t;
                if maxlen != PHP_STREAM_COPY_ALL && nbytes == maxlen
                    || php_zend_type_core::value_is_nonzero(_php_stream_eof(src) as ::core::ffi::c_int)
                {
                    *len = haveread;
                    return SUCCESS;
                }
            } else if php_zend_type_core::value_is_zero(result) {
                *len = haveread;
                return SUCCESS;
            } else if php_zend_type_core::value_is_negative(result) {
                match *__errno_location() {
                    EINVAL | EXDEV | ENOSYS | EIO => {}
                    _ => {
                        *len = haveread;
                        return FAILURE;
                    }
                }
            }
        }
    }
    if maxlen == PHP_STREAM_COPY_ALL {
        maxlen = 0 as size_t;
    }
    if !(php_zend_type_core::ptr_is_present((*src).readfilters.head.is_null()) || php_zend_type_core::ptr_is_present((*src).writefilters.head.is_null()))
        && (if _php_stream_set_option(
            src,
            PHP_STREAM_OPTION_MMAP_API,
            PHP_STREAM_MMAP_SUPPORTED as ::core::ffi::c_int,
            NULL_0,
        ) == 0 as ::core::ffi::c_int
        {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) != 0
    {
        let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        loop {
            let mut chunk_size: size_t = 0;
            let mut must_read: size_t = 0;
            let mut mapped: size_t = 0;
            if php_zend_type_core::value_is_zero(maxlen) {
                chunk_size = PHP_STREAM_MMAP_MAX as size_t;
                must_read = chunk_size;
            } else {
                must_read = maxlen.wrapping_sub(haveread);
                if must_read >= PHP_STREAM_MMAP_MAX as size_t {
                    chunk_size = PHP_STREAM_MMAP_MAX as size_t;
                } else {
                    chunk_size = must_read;
                }
            }
            p = _php_stream_mmap_range(
                src,
                _php_stream_tell(src) as size_t,
                chunk_size,
                PHP_STREAM_MAP_MODE_SHARED_READONLY,
                &raw mut mapped,
            );
            if php_zend_type_core::ptr_is_present(p.is_null()) {
                let mut didwrite: ssize_t = 0;
                if _php_stream_seek(src, mapped as zend_off_t, 1 as ::core::ffi::c_int)
                    != 0 as ::core::ffi::c_int
                {
                    _php_stream_mmap_unmap(src);
                    break;
                } else {
                    didwrite = _php_stream_write(dest, p, mapped);
                    if php_zend_type_core::value_is_negative(didwrite) {
                        *len = haveread;
                        _php_stream_mmap_unmap(src);
                        return FAILURE;
                    }
                    _php_stream_mmap_unmap(src);
                    haveread = haveread.wrapping_add(didwrite as size_t);
                    *len = haveread;
                    if php_zend_type_core::value_is_zero(mapped) || mapped != didwrite as size_t {
                        return FAILURE;
                    }
                    if mapped < chunk_size {
                        return SUCCESS;
                    }
                    if php_zend_type_core::value_is_nonzero(maxlen) {
                        must_read = must_read.wrapping_sub(mapped);
                        if php_zend_type_core::value_is_zero(must_read) {
                            return SUCCESS;
                        }
                    }
                }
            }
            if php_zend_type_core::ptr_is_absent(p.is_null()) {
                break;
            }
        }
    }
    loop {
        let mut readchunk: size_t = ::core::mem::size_of::<[::core::ffi::c_char; 8192]>() as size_t;
        let mut didread: ssize_t = 0;
        let mut writeptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        if php_zend_type_core::value_is_nonzero(maxlen) && maxlen.wrapping_sub(haveread) < readchunk {
            readchunk = maxlen.wrapping_sub(haveread);
        }
        didread = _php_stream_read(src, &raw mut buf as *mut ::core::ffi::c_char, readchunk);
        if php_zend_type_core::value_is_nonpositive(didread) {
            *len = haveread;
            return (if php_zend_type_core::value_is_negative(didread) {
                FAILURE as ::core::ffi::c_int
            } else {
                SUCCESS as ::core::ffi::c_int
            }) as zend_result;
        }
        towrite = didread as size_t;
        writeptr = &raw mut buf as *mut ::core::ffi::c_char;
        haveread = haveread.wrapping_add(didread as size_t);
        while php_zend_type_core::value_is_nonzero(towrite) {
            let mut didwrite_0: ssize_t = _php_stream_write(dest, writeptr, towrite);
            if php_zend_type_core::value_is_nonpositive(didwrite_0) {
                *len = haveread.wrapping_sub((didread as size_t).wrapping_sub(towrite));
                return FAILURE;
            }
            towrite = towrite.wrapping_sub(didwrite_0 as size_t);
            writeptr = writeptr.offset(didwrite_0 as isize);
        }
        if php_zend_type_core::value_is_nonzero(maxlen) && maxlen == haveread {
            break;
        }
    }
    *len = haveread;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_copy_to_stream(
    mut src: *mut php_stream,
    mut dest: *mut php_stream,
    mut maxlen: size_t,
) -> size_t {
    let mut len: size_t = 0;
    let mut ret: zend_result = _php_stream_copy_to_stream_ex(src, dest, maxlen, &raw mut len);
    if ret as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
        && php_zend_type_core::value_is_zero(len)
        && php_zend_type_core::value_is_nonzero(maxlen)
    {
        return 1 as size_t;
    }
    return len;
}
unsafe extern "C" fn stream_resource_regular_dtor(mut rsrc: *mut zend_resource) {
    let mut stream: *mut php_stream = (*rsrc).ptr as *mut php_stream;
    file_globals.pclose_ret = _php_stream_free(
        stream,
        1 as ::core::ffi::c_int | 2 as ::core::ffi::c_int | 8 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn stream_resource_persistent_dtor(mut rsrc: *mut zend_resource) {
    let mut stream: *mut php_stream = (*rsrc).ptr as *mut php_stream;
    file_globals.pclose_ret = _php_stream_free(
        stream,
        1 as ::core::ffi::c_int | 2 as ::core::ffi::c_int | 8 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_shutdown_stream_hashes() {
    file_globals.user_stream_current_filename = ::core::ptr::null::<::core::ffi::c_char>();
    if php_zend_type_core::ptr_is_present(file_globals.stream_wrappers.is_null()) {
        zend_hash_destroy(file_globals.stream_wrappers);
        _efree(file_globals.stream_wrappers as *mut ::core::ffi::c_void);
        file_globals.stream_wrappers = ::core::ptr::null_mut::<HashTable>();
    }
    if php_zend_type_core::ptr_is_present(file_globals.stream_filters.is_null()) {
        zend_hash_destroy(file_globals.stream_filters);
        _efree(file_globals.stream_filters as *mut ::core::ffi::c_void);
        file_globals.stream_filters = ::core::ptr::null_mut::<HashTable>();
    }
    if php_zend_type_core::ptr_is_present(file_globals.wrapper_errors.is_null()) {
        zend_hash_destroy(file_globals.wrapper_errors);
        _efree(file_globals.wrapper_errors as *mut ::core::ffi::c_void);
        file_globals.wrapper_errors = ::core::ptr::null_mut::<HashTable>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_init_stream_wrappers(
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    le_stream = zend_register_list_destructors_ex(
        Some(stream_resource_regular_dtor as unsafe extern "C" fn(*mut zend_resource) -> ()),
        None,
        b"stream\0" as *const u8 as *const ::core::ffi::c_char,
        module_number,
    );
    le_pstream = zend_register_list_destructors_ex(
        None,
        Some(stream_resource_persistent_dtor as unsafe extern "C" fn(*mut zend_resource) -> ()),
        b"persistent stream\0" as *const u8 as *const ::core::ffi::c_char,
        module_number,
    );
    le_stream_filter = zend_register_list_destructors_ex(
        None,
        None,
        b"stream filter\0" as *const u8 as *const ::core::ffi::c_char,
        module_number,
    );
    _zend_hash_init(
        &raw mut url_stream_wrappers_hash,
        8 as uint32_t,
        None,
        1 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        php_get_stream_filters_hash_global(),
        8 as uint32_t,
        None,
        1 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        php_stream_xport_get_hash(),
        8 as uint32_t,
        None,
        1 as ::core::ffi::c_int != 0,
    );
    return (if php_stream_xport_register(
        b"tcp\0" as *const u8 as *const ::core::ffi::c_char,
        Some(
            php_stream_generic_socket_factory
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    size_t,
                    *const ::core::ffi::c_char,
                    size_t,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    *mut timeval,
                    *mut php_stream_context,
                ) -> *mut php_stream,
        ),
    ) == SUCCESS as ::core::ffi::c_int
        && php_stream_xport_register(
            b"udp\0" as *const u8 as *const ::core::ffi::c_char,
            Some(
                php_stream_generic_socket_factory
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        size_t,
                        *const ::core::ffi::c_char,
                        size_t,
                        *const ::core::ffi::c_char,
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                        *mut timeval,
                        *mut php_stream_context,
                    ) -> *mut php_stream,
            ),
        ) == SUCCESS as ::core::ffi::c_int
        && php_stream_xport_register(
            b"unix\0" as *const u8 as *const ::core::ffi::c_char,
            Some(
                php_stream_generic_socket_factory
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        size_t,
                        *const ::core::ffi::c_char,
                        size_t,
                        *const ::core::ffi::c_char,
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                        *mut timeval,
                        *mut php_stream_context,
                    ) -> *mut php_stream,
            ),
        ) == SUCCESS as ::core::ffi::c_int
        && php_stream_xport_register(
            b"udg\0" as *const u8 as *const ::core::ffi::c_char,
            Some(
                php_stream_generic_socket_factory
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        size_t,
                        *const ::core::ffi::c_char,
                        size_t,
                        *const ::core::ffi::c_char,
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                        *mut timeval,
                        *mut php_stream_context,
                    ) -> *mut php_stream,
            ),
        ) == SUCCESS as ::core::ffi::c_int
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn php_shutdown_stream_wrappers(mut module_number: ::core::ffi::c_int) {
    zend_hash_destroy(&raw mut url_stream_wrappers_hash);
    zend_hash_destroy(php_get_stream_filters_hash_global());
    zend_hash_destroy(php_stream_xport_get_hash());
}
#[inline]
unsafe extern "C" fn php_stream_wrapper_scheme_validate(
    mut protocol: *const ::core::ffi::c_char,
    mut protocol_len: size_t,
) -> zend_result {
    let mut i: size_t = 0 as size_t;
    while i < protocol_len {
        if *(*__ctype_b_loc()).offset(
            *protocol.offset(i as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int as isize
        ) as ::core::ffi::c_int
            & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            == 0
            && *protocol.offset(i as isize) as ::core::ffi::c_int != '+' as i32
            && *protocol.offset(i as isize) as ::core::ffi::c_int != '-' as i32
            && *protocol.offset(i as isize) as ::core::ffi::c_int != '.' as i32
        {
            return FAILURE;
        }
        i = i.wrapping_add(1);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_register_url_stream_wrapper(
    mut protocol: *const ::core::ffi::c_char,
    mut wrapper: *const php_stream_wrapper,
) -> zend_result {
    let mut protocol_len: size_t = strlen(protocol);
    let mut ret: zend_result = SUCCESS;
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_stream_wrapper_scheme_validate(protocol, protocol_len) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return FAILURE;
    }
    str = zend_string_init_interned.expect("non-null function pointer")(
        protocol,
        protocol_len,
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ret = (if !zend_hash_add_ptr(
        &raw mut url_stream_wrappers_hash,
        str as *mut zend_string,
        wrapper as *mut ::core::ffi::c_void,
    )
    .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
    zend_string_release_ex(str as *mut zend_string, 1 as ::core::ffi::c_int != 0);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn php_unregister_url_stream_wrapper(
    mut protocol: *const ::core::ffi::c_char,
) -> zend_result {
    return zend_hash_str_del(
        &raw mut url_stream_wrappers_hash,
        protocol,
        strlen(protocol),
    );
}
unsafe extern "C" fn clone_wrapper_hash() {
    file_globals.stream_wrappers = (if 0 != 0 {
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
        file_globals.stream_wrappers,
        zend_hash_num_elements(&raw mut url_stream_wrappers_hash),
        None,
        0 as ::core::ffi::c_int != 0,
    );
    zend_hash_copy(
        file_globals.stream_wrappers,
        &raw mut url_stream_wrappers_hash,
        None,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_register_url_stream_wrapper_volatile(
    mut protocol: *mut zend_string,
    mut wrapper: *mut php_stream_wrapper,
) -> zend_result {
    if php_stream_wrapper_scheme_validate(
        &raw mut (*protocol).val as *mut ::core::ffi::c_char,
        (*protocol).len,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return FAILURE;
    }
    if php_zend_type_core::ptr_is_absent(file_globals.stream_wrappers.is_null()) {
        clone_wrapper_hash();
    }
    return (if !zend_hash_add_ptr(
        file_globals.stream_wrappers,
        protocol as *mut zend_string,
        wrapper as *mut ::core::ffi::c_void,
    )
    .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn php_unregister_url_stream_wrapper_volatile(
    mut protocol: *mut zend_string,
) -> zend_result {
    if php_zend_type_core::ptr_is_absent(file_globals.stream_wrappers.is_null()) {
        clone_wrapper_hash();
    }
    return zend_hash_del(file_globals.stream_wrappers, protocol as *mut zend_string);
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_locate_url_wrapper(
    mut path: *const ::core::ffi::c_char,
    mut path_for_open: *mut *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
) -> *mut php_stream_wrapper {
    let mut wrapper_hash: *const HashTable = if php_zend_type_core::ptr_is_present(file_globals.stream_wrappers.is_null()) {
        file_globals.stream_wrappers
    } else {
        &raw mut url_stream_wrappers_hash
    };
    let mut wrapper: *mut php_stream_wrapper = ::core::ptr::null_mut::<php_stream_wrapper>();
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut protocol: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut n: size_t = 0 as size_t;
    if php_zend_type_core::ptr_is_present(path_for_open.is_null()) {
        *path_for_open = path as *mut ::core::ffi::c_char;
    }
    if php_zend_type_core::flags_any_set(options, IGNORE_URL) {
        return if php_zend_type_core::flags_any_set(options, STREAM_LOCATE_WRAPPERS_ONLY) {
            ::core::ptr::null_mut::<php_stream_wrapper>()
        } else {
            &raw mut php_plain_files_wrapper
        };
    }
    p = path;
    while *(*__ctype_b_loc()).offset(*p as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
        || *p as ::core::ffi::c_int == '+' as i32
        || *p as ::core::ffi::c_int == '-' as i32
        || *p as ::core::ffi::c_int == '.' as i32
    {
        n = n.wrapping_add(1);
        p = p.offset(1);
    }
    if *p as ::core::ffi::c_int == ':' as i32
        && n > 1 as size_t
        && (strncmp(
            b"//\0" as *const u8 as *const ::core::ffi::c_char,
            p.offset(1 as ::core::ffi::c_int as isize),
            2 as size_t,
        ) == 0
            || n == 4 as size_t
                && memcmp(
                    b"data:\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    path as *const ::core::ffi::c_void,
                    5 as size_t,
                ) == 0)
    {
        protocol = path;
    }
    if php_zend_type_core::ptr_is_present(protocol.is_null()) {
        wrapper = zend_hash_str_find_ptr(wrapper_hash, protocol, n) as *mut php_stream_wrapper;
        if php_zend_type_core::ptr_is_absent(wrapper.is_null()) {
            let mut tmp: *mut ::core::ffi::c_char = _estrndup(protocol, n);
            zend_str_tolower(tmp, n);
            wrapper = zend_hash_str_find_ptr(wrapper_hash, tmp, n) as *mut php_stream_wrapper;
            if php_zend_type_core::ptr_is_absent(wrapper.is_null()) {
                let mut wrapper_name: [::core::ffi::c_char; 32] = [0; 32];
                if n >= ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize {
                    n = (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize)
                        .wrapping_sub(1 as usize) as size_t;
                }
                let mut php_str_len: size_t = 0;
                if n >= ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize {
                    php_str_len = (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize)
                        .wrapping_sub(1 as usize) as size_t;
                } else {
                    php_str_len = n;
                }
                memcpy(
                    &raw mut wrapper_name as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                    protocol as *const ::core::ffi::c_void,
                    php_str_len,
                );
                wrapper_name[php_str_len as usize] = '\0' as i32 as ::core::ffi::c_char;
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Unable to find the wrapper \"%s\" - did you forget to enable it when you configured PHP?\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut wrapper_name as *mut ::core::ffi::c_char,
                );
                wrapper = ::core::ptr::null_mut::<php_stream_wrapper>();
                protocol = ::core::ptr::null::<::core::ffi::c_char>();
            }
            _efree(tmp as *mut ::core::ffi::c_void);
        }
    }
    if php_zend_type_core::ptr_is_absent(protocol.is_null())
        || strncasecmp(
            protocol,
            b"file\0" as *const u8 as *const ::core::ffi::c_char,
            n,
        ) == 0
    {
        let mut plain_files_wrapper: *mut php_stream_wrapper = &raw mut php_plain_files_wrapper;
        if php_zend_type_core::ptr_is_present(protocol.is_null()) {
            let mut localhost: bool = false_0 != 0;
            if strncasecmp(
                path,
                b"file://localhost/\0" as *const u8 as *const ::core::ffi::c_char,
                17 as size_t,
            ) == 0
            {
                localhost = true_0 != 0;
            }
            if !localhost
                && *path.offset(n.wrapping_add(3 as size_t) as isize) as ::core::ffi::c_int
                    != '\0' as i32
                && *path.offset(n.wrapping_add(3 as size_t) as isize) as ::core::ffi::c_int
                    != '/' as i32
            {
                if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Remote host file access not supported, %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        path,
                    );
                }
                return ::core::ptr::null_mut::<php_stream_wrapper>();
            }
            if php_zend_type_core::ptr_is_present(path_for_open.is_null()) {
                *path_for_open = (path as *mut ::core::ffi::c_char)
                    .offset(n as isize)
                    .offset(1 as ::core::ffi::c_int as isize);
                if localhost {
                    *path_for_open = (*path_for_open).offset(11 as ::core::ffi::c_int as isize);
                }
                loop {
                    *path_for_open = (*path_for_open).offset(1);
                    if !(**path_for_open as ::core::ffi::c_int == '/' as i32) {
                        break;
                    }
                }
                *path_for_open = (*path_for_open).offset(-1);
            }
        }
        if php_zend_type_core::flags_any_set(options, STREAM_LOCATE_WRAPPERS_ONLY) {
            return ::core::ptr::null_mut::<php_stream_wrapper>();
        }
        if php_zend_type_core::ptr_is_present(file_globals.stream_wrappers.is_null()) {
            if php_zend_type_core::ptr_is_present(wrapper.is_null()) {
                return wrapper;
            }
            wrapper = zend_hash_find_ex_ptr(
                wrapper_hash,
                *zend_known_strings.offset(ZEND_STR_FILE as ::core::ffi::c_int as isize),
                1 as ::core::ffi::c_int != 0,
            ) as *mut php_stream_wrapper;
            if php_zend_type_core::ptr_is_present(wrapper.is_null()) {
                return wrapper;
            }
            if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"file:// wrapper is disabled in the server configuration\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            return ::core::ptr::null_mut::<php_stream_wrapper>();
        }
        return plain_files_wrapper;
    }
    if php_zend_type_core::ptr_is_present(wrapper.is_null())
        && php_zend_type_core::value_is_nonzero((*wrapper).is_url)
        && php_zend_type_core::flags_are_clear(options, STREAM_DISABLE_URL_PROTECTION)
        && (!core_globals.allow_url_fopen
            || (php_zend_type_core::flags_any_set(options, STREAM_OPEN_FOR_INCLUDE)
                || php_zend_type_core::value_is_nonzero(core_globals.in_user_include as ::core::ffi::c_int))
                && !core_globals.allow_url_include)
    {
        if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
            if !core_globals.allow_url_fopen {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"%.*s:// wrapper is disabled in the server configuration by allow_url_fopen=0\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    n as ::core::ffi::c_int,
                    protocol,
                );
            } else {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"%.*s:// wrapper is disabled in the server configuration by allow_url_include=0\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    n as ::core::ffi::c_int,
                    protocol,
                );
            }
        }
        return ::core::ptr::null_mut::<php_stream_wrapper>();
    }
    return wrapper;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_mkdir(
    mut path: *const ::core::ffi::c_char,
    mut mode: ::core::ffi::c_int,
    mut options: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut wrapper: *mut php_stream_wrapper = ::core::ptr::null_mut::<php_stream_wrapper>();
    wrapper = php_stream_locate_url_wrapper(
        path,
        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(wrapper.is_null()) || php_zend_type_core::ptr_is_absent((*wrapper).wops.is_null()) || (*(*wrapper).wops).stream_mkdir.is_none() {
        return 0 as ::core::ffi::c_int;
    }
    return (*(*wrapper).wops)
        .stream_mkdir
        .expect("non-null function pointer")(wrapper, path, mode, options, context);
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_rmdir(
    mut path: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut wrapper: *mut php_stream_wrapper = ::core::ptr::null_mut::<php_stream_wrapper>();
    wrapper = php_stream_locate_url_wrapper(
        path,
        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(wrapper.is_null()) || php_zend_type_core::ptr_is_absent((*wrapper).wops.is_null()) || (*(*wrapper).wops).stream_rmdir.is_none() {
        return 0 as ::core::ffi::c_int;
    }
    return (*(*wrapper).wops)
        .stream_rmdir
        .expect("non-null function pointer")(wrapper, path, options, context);
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_stat_path(
    mut path: *const ::core::ffi::c_char,
    mut flags: ::core::ffi::c_int,
    mut ssb: *mut php_stream_statbuf,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut wrapper: *mut php_stream_wrapper = ::core::ptr::null_mut::<php_stream_wrapper>();
    let mut path_to_open: *const ::core::ffi::c_char = path;
    memset(
        ssb as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stream_statbuf>() as size_t,
    );
    wrapper = php_stream_locate_url_wrapper(path, &raw mut path_to_open, 0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_present(wrapper.is_null()) && (*(*wrapper).wops).url_stat.is_some() {
        return (*(*wrapper).wops)
            .url_stat
            .expect("non-null function pointer")(
            wrapper, path_to_open, flags, ssb, context
        );
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_opendir(
    mut path: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
) -> *mut php_stream {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut wrapper: *mut php_stream_wrapper = ::core::ptr::null_mut::<php_stream_wrapper>();
    let mut path_to_open: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if php_zend_type_core::ptr_is_absent(path.is_null()) || *path == 0 {
        return ::core::ptr::null_mut::<php_stream>();
    }
    path_to_open = path;
    wrapper = php_stream_locate_url_wrapper(path, &raw mut path_to_open, options);
    if php_zend_type_core::ptr_is_present(wrapper.is_null()) && (*(*wrapper).wops).dir_opener.is_some() {
        stream = (*(*wrapper).wops)
            .dir_opener
            .expect("non-null function pointer")(
            wrapper,
            path_to_open,
            b"r\0" as *const u8 as *const ::core::ffi::c_char,
            options & !REPORT_ERRORS,
            ::core::ptr::null_mut::<*mut zend_string>(),
            context,
        );
        if php_zend_type_core::ptr_is_present(stream.is_null()) {
            (*stream).wrapper = wrapper;
            (*stream).flags |= (PHP_STREAM_FLAG_NO_BUFFER | PHP_STREAM_FLAG_IS_DIR) as uint32_t;
        }
    } else if php_zend_type_core::ptr_is_present(wrapper.is_null()) {
        php_stream_wrapper_log_error(
            wrapper,
            options & !REPORT_ERRORS,
            b"not implemented\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_absent(stream.is_null()) && php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
        php_stream_display_wrapper_errors(
            wrapper,
            path,
            b"Failed to open directory\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    php_stream_tidy_wrapper_error_log(wrapper);
    return stream;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_readdir(
    mut dirstream: *mut php_stream,
    mut ent: *mut php_stream_dirent,
) -> *mut php_stream_dirent {
    if ::core::mem::size_of::<php_stream_dirent>() as usize
        == _php_stream_read(
            dirstream,
            ent as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<php_stream_dirent>() as size_t,
        ) as usize
    {
        return ent;
    }
    return ::core::ptr::null_mut::<php_stream_dirent>();
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_open_wrapper_ex(
    mut path: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut opened_path: *mut *mut zend_string,
    mut context: *mut php_stream_context,
) -> *mut php_stream {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut wrapper: *mut php_stream_wrapper = ::core::ptr::null_mut::<php_stream_wrapper>();
    let mut path_to_open: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut persistent: ::core::ffi::c_int = options & STREAM_OPEN_PERSISTENT;
    let mut path_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut resolved_path: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_present(opened_path.is_null()) {
        if php_zend_type_core::flags_any_set(options, STREAM_OPEN_FOR_ZEND_STREAM) {
            path_str = *opened_path;
        }
        *opened_path = ::core::ptr::null_mut::<zend_string>();
    }
    if php_zend_type_core::ptr_is_absent(path.is_null()) || *path == 0 {
        zend_value_error(b"Path must not be empty\0" as *const u8 as *const ::core::ffi::c_char);
        return ::core::ptr::null_mut::<php_stream>();
    }
    if php_zend_type_core::flags_any_set(options, USE_PATH) {
        if php_zend_type_core::ptr_is_present(path_str.is_null()) {
            resolved_path = zend_resolve_path.expect("non-null function pointer")(path_str);
        } else {
            resolved_path = php_resolve_path(path, strlen(path), core_globals.include_path);
        }
        if php_zend_type_core::ptr_is_present(resolved_path.is_null()) {
            path = &raw mut (*resolved_path).val as *mut ::core::ffi::c_char;
            options |= STREAM_ASSUME_REALPATH;
            options &= !USE_PATH;
        }
        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
            if php_zend_type_core::ptr_is_present(resolved_path.is_null()) {
                zend_string_release_ex(resolved_path as *mut zend_string, false_0 != 0);
            }
            return ::core::ptr::null_mut::<php_stream>();
        }
    }
    path_to_open = path;
    wrapper = php_stream_locate_url_wrapper(path, &raw mut path_to_open, options);
    if php_zend_type_core::flags_any_set(options, STREAM_USE_URL) && (php_zend_type_core::ptr_is_absent(wrapper.is_null()) || php_zend_type_core::value_is_zero((*wrapper).is_url)) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"This function may only be used against URLs\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(resolved_path.is_null()) {
            zend_string_release_ex(
                resolved_path as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
        return ::core::ptr::null_mut::<php_stream>();
    }
    if php_zend_type_core::ptr_is_present(wrapper.is_null()) {
        if (*(*wrapper).wops).stream_opener.is_none() {
            php_stream_wrapper_log_error(
                wrapper,
                options & !REPORT_ERRORS,
                b"wrapper does not support stream open\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            stream = (*(*wrapper).wops)
                .stream_opener
                .expect("non-null function pointer")(
                wrapper,
                path_to_open,
                mode,
                options & !REPORT_ERRORS,
                opened_path,
                context,
            );
        }
        if php_zend_type_core::ptr_is_present(stream.is_null()) && php_zend_type_core::value_is_nonzero(persistent) && (*stream).is_persistent() == 0 {
            php_stream_wrapper_log_error(
                wrapper,
                options & !REPORT_ERRORS,
                b"wrapper does not support persistent streams\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
            stream = ::core::ptr::null_mut::<php_stream>();
        }
        if php_zend_type_core::ptr_is_present(stream.is_null()) {
            (*stream).wrapper = wrapper;
        }
    }
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        if php_zend_type_core::ptr_is_present(opened_path.is_null()) && php_zend_type_core::ptr_is_absent((*opened_path).is_null()) && php_zend_type_core::ptr_is_present(resolved_path.is_null()) {
            *opened_path = resolved_path;
            resolved_path = ::core::ptr::null_mut::<zend_string>();
        }
        if php_zend_type_core::ptr_is_present((*stream).orig_path.is_null()) {
            if php_zend_type_core::value_is_nonzero(persistent) {
                free((*stream).orig_path as *mut ::core::ffi::c_void);
            } else {
                _efree((*stream).orig_path as *mut ::core::ffi::c_void);
            };
        }
        (*stream).orig_path = if php_zend_type_core::value_is_nonzero(persistent) {
            __zend_strdup(path)
        } else {
            _estrdup(path)
        };
    }
    if php_zend_type_core::ptr_is_present(stream.is_null()) && php_zend_type_core::flags_any_set(options, STREAM_MUST_SEEK) {
        let mut newstream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
        match _php_stream_make_seekable(
            stream,
            &raw mut newstream,
            if options & 0x20 as ::core::ffi::c_int != 0 {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            },
        ) as ::core::ffi::c_uint
        {
            0 => {
                if php_zend_type_core::ptr_is_present(resolved_path.is_null()) {
                    zend_string_release_ex(
                        resolved_path as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
                return stream;
            }
            1 => {
                if php_zend_type_core::ptr_is_present((*newstream).orig_path.is_null()) {
                    if php_zend_type_core::value_is_nonzero(persistent) {
                        free((*newstream).orig_path as *mut ::core::ffi::c_void);
                    } else {
                        _efree((*newstream).orig_path as *mut ::core::ffi::c_void);
                    };
                }
                (*newstream).orig_path = if php_zend_type_core::value_is_nonzero(persistent) {
                    __zend_strdup(path)
                } else {
                    _estrdup(path)
                };
                if php_zend_type_core::ptr_is_present(resolved_path.is_null()) {
                    zend_string_release_ex(
                        resolved_path as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
                return newstream;
            }
            _ => {
                _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                stream = ::core::ptr::null_mut::<php_stream>();
                if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
                    let mut tmp: *mut ::core::ffi::c_char = _estrdup(path);
                    php_strip_url_passwd(tmp);
                    php_error_docref1(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        tmp,
                        E_WARNING,
                        b"could not make seekable - %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        tmp,
                    );
                    _efree(tmp as *mut ::core::ffi::c_void);
                    options &= !REPORT_ERRORS;
                }
            }
        }
    }
    if php_zend_type_core::ptr_is_present(stream.is_null())
        && (*(*stream).ops).seek.is_some()
        && php_zend_type_core::flags_are_clear((*stream).flags, PHP_STREAM_FLAG_NO_SEEK as uint32_t)
        && !strchr(mode, 'a' as i32).is_null()
        && php_zend_type_core::value_is_zero((*stream).position)
    {
        let mut newpos: zend_off_t = 0 as zend_off_t;
        if 0 as ::core::ffi::c_int
            == (*(*stream).ops).seek.expect("non-null function pointer")(
                stream,
                0 as zend_off_t,
                SEEK_CUR,
                &raw mut newpos,
            )
        {
            (*stream).position = newpos;
        }
    }
    if php_zend_type_core::ptr_is_absent(stream.is_null()) && php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
        php_stream_display_wrapper_errors(
            wrapper,
            path,
            b"Failed to open stream\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(opened_path.is_null()) && php_zend_type_core::ptr_is_present((*opened_path).is_null()) {
            zend_string_release_ex(*opened_path, 0 as ::core::ffi::c_int != 0);
            *opened_path = ::core::ptr::null_mut::<zend_string>();
        }
    }
    php_stream_tidy_wrapper_error_log(wrapper);
    if php_zend_type_core::ptr_is_present(resolved_path.is_null()) {
        zend_string_release_ex(
            resolved_path as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
    return stream;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_context_set(
    mut stream: *mut php_stream,
    mut context: *mut php_stream_context,
) -> *mut php_stream_context {
    let mut oldcontext: *mut php_stream_context = (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
        (*(*stream).ctx).ptr
    } else {
        NULL_0
    }) as *mut php_stream_context;
    if php_zend_type_core::ptr_is_present(context.is_null()) {
        (*stream).ctx = (*context).res;
        zend_gc_addref(&raw mut (*(*context).res).gc);
    } else {
        (*stream).ctx = ::core::ptr::null_mut::<zend_resource>();
    }
    if php_zend_type_core::ptr_is_present(oldcontext.is_null()) {
        zend_list_delete((*oldcontext).res);
    }
    return oldcontext;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_notification_notify(
    mut context: *mut php_stream_context,
    mut notifycode: ::core::ffi::c_int,
    mut severity: ::core::ffi::c_int,
    mut xmsg: *mut ::core::ffi::c_char,
    mut xcode: ::core::ffi::c_int,
    mut bytes_sofar: size_t,
    mut bytes_max: size_t,
    mut ptr: *mut ::core::ffi::c_void,
) {
    if php_zend_type_core::ptr_is_present(context.is_null()) && php_zend_type_core::ptr_is_present((*context).notifier.is_null()) {
        (*(*context).notifier)
            .func
            .expect("non-null function pointer")(
            context,
            notifycode,
            severity,
            xmsg,
            xcode,
            bytes_sofar,
            bytes_max,
            ptr,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_context_free(mut context: *mut php_stream_context) {
    if zval_get_type(&raw mut (*context).options) as ::core::ffi::c_int != IS_UNDEF {
        zval_ptr_dtor(&raw mut (*context).options);
        (*context).options.u1.type_info = IS_UNDEF as uint32_t;
    }
    if php_zend_type_core::ptr_is_present((*context).notifier.is_null()) {
        php_stream_notification_free((*context).notifier);
        (*context).notifier = ::core::ptr::null_mut::<php_stream_notifier>();
    }
    _efree(context as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_context_alloc() -> *mut php_stream_context {
    let mut context: *mut php_stream_context = ::core::ptr::null_mut::<php_stream_context>();
    context = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<php_stream_context>() as size_t,
    ) as *mut php_stream_context;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = &raw mut (*context).options;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    (*context).res =
        zend_register_resource(context as *mut ::core::ffi::c_void, php_le_stream_context());
    return context;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_notification_alloc() -> *mut php_stream_notifier {
    return _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<php_stream_notifier>() as size_t,
    ) as *mut php_stream_notifier;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_notification_free(mut notifier: *mut php_stream_notifier) {
    if (*notifier).dtor.is_some() {
        (*notifier).dtor.expect("non-null function pointer")(notifier);
    }
    _efree(notifier as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_context_get_option(
    mut context: *const php_stream_context,
    mut wrappername: *const ::core::ffi::c_char,
    mut optionname: *const ::core::ffi::c_char,
) -> *mut zval {
    let mut wrapperhash: *mut zval = ::core::ptr::null_mut::<zval>();
    wrapperhash = zend_hash_str_find(
        (*context).options.value.arr,
        wrappername,
        strlen(wrappername),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_absent(wrapperhash.is_null()) {
        return ::core::ptr::null_mut::<zval>();
    }
    return zend_hash_str_find((*wrapperhash).value.arr, optionname, strlen(optionname))
        as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_context_set_option(
    mut context: *mut php_stream_context,
    mut wrappername: *const ::core::ffi::c_char,
    mut optionname: *const ::core::ffi::c_char,
    mut optionvalue: *mut zval,
) {
    let mut wrapperhash: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut category: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __zv: *mut zval = &raw mut (*context).options;
    let mut _arr: *mut zend_array = (*__zv).value.arr as *mut zend_array;
    if (zend_gc_refcount(&raw mut (*_arr).gc) > 1 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut __arr: *mut zend_array = zend_array_dup(_arr) as *mut zend_array;
        let mut __z: *mut zval = __zv;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        zend_gc_try_delref(&raw mut (*_arr).gc);
    }
    wrapperhash = zend_hash_str_find(
        (*context).options.value.arr,
        wrappername,
        strlen(wrappername),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_absent(wrapperhash.is_null()) {
        let mut __arr_0: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_0: *mut zval = &raw mut category;
        (*__z_0).value.arr = __arr_0 as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
        wrapperhash = zend_hash_str_update(
            (*context).options.value.arr as *mut HashTable,
            wrappername as *mut ::core::ffi::c_char,
            strlen(wrappername),
            &raw mut category,
        ) as *mut zval;
    }
    if (zval_get_type(optionvalue) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        optionvalue = &raw mut (*(*optionvalue).value.ref_0).val as *mut zval;
    }
    let mut _pz: *mut zval = optionvalue;
    if php_zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
        zval_addref_p(_pz as *mut zval);
    }
    let mut __zv_0: *mut zval = wrapperhash;
    let mut _arr_0: *mut zend_array = (*__zv_0).value.arr as *mut zend_array;
    if (zend_gc_refcount(&raw mut (*_arr_0).gc) > 1 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut __arr_1: *mut zend_array = zend_array_dup(_arr_0) as *mut zend_array;
        let mut __z_1: *mut zval = __zv_0;
        (*__z_1).value.arr = __arr_1 as *mut zend_array;
        (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
        zend_gc_try_delref(&raw mut (*_arr_0).gc);
    }
    zend_hash_str_update(
        (*wrapperhash).value.arr as *mut HashTable,
        optionname,
        strlen(optionname),
        optionvalue as *mut zval,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_context_unset_option(
    mut context: *mut php_stream_context,
    mut wrappername: *const ::core::ffi::c_char,
    mut optionname: *const ::core::ffi::c_char,
) {
    let mut wrapperhash: *mut zval = ::core::ptr::null_mut::<zval>();
    wrapperhash = zend_hash_str_find(
        (*context).options.value.arr,
        wrappername,
        strlen(wrappername),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_absent(wrapperhash.is_null()) {
        return;
    }
    let mut __zv: *mut zval = &raw mut (*context).options;
    let mut _arr: *mut zend_array = (*__zv).value.arr as *mut zend_array;
    if (zend_gc_refcount(&raw mut (*_arr).gc) > 1 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut __arr: *mut zend_array = zend_array_dup(_arr) as *mut zend_array;
        let mut __z: *mut zval = __zv;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        zend_gc_try_delref(&raw mut (*_arr).gc);
    }
    let mut __zv_0: *mut zval = wrapperhash;
    let mut _arr_0: *mut zend_array = (*__zv_0).value.arr as *mut zend_array;
    if (zend_gc_refcount(&raw mut (*_arr_0).gc) > 1 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut __arr_0: *mut zend_array = zend_array_dup(_arr_0) as *mut zend_array;
        let mut __z_0: *mut zval = __zv_0;
        (*__z_0).value.arr = __arr_0 as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
        zend_gc_try_delref(&raw mut (*_arr_0).gc);
    }
    zend_hash_str_del(
        (*wrapperhash).value.arr as *mut HashTable,
        optionname,
        strlen(optionname),
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_context_get_uri_parser(
    mut wrappername: *const ::core::ffi::c_char,
    mut context: *mut php_stream_context,
) -> *const php_uri_parser {
    if php_zend_type_core::ptr_is_absent(context.is_null()) {
        return php_uri_get_parser(::core::ptr::null_mut::<zend_string>()) as *const php_uri_parser;
    }
    let mut uri_parser_name: *mut zval = php_stream_context_get_option(
        context,
        wrappername,
        b"uri_parser_class\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent(uri_parser_name.is_null()) || zval_get_type(uri_parser_name) as ::core::ffi::c_int == IS_NULL
    {
        return php_uri_get_parser(::core::ptr::null_mut::<zend_string>()) as *const php_uri_parser;
    }
    if zval_get_type(uri_parser_name) as ::core::ffi::c_int != IS_STRING {
        return ::core::ptr::null::<php_uri_parser>();
    }
    return php_uri_get_parser((*uri_parser_name).value.str_0 as *mut zend_string)
        as *const php_uri_parser;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_dirent_alphasort(
    mut a: *mut *const zend_string,
    mut b: *mut *const zend_string,
) -> ::core::ffi::c_int {
    return strcoll(
        &raw const (**a).val as *const ::core::ffi::c_char,
        &raw const (**b).val as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_dirent_alphasortr(
    mut a: *mut *const zend_string,
    mut b: *mut *const zend_string,
) -> ::core::ffi::c_int {
    return strcoll(
        &raw const (**b).val as *const ::core::ffi::c_char,
        &raw const (**a).val as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_scandir(
    mut dirname: *const ::core::ffi::c_char,
    mut namelist: *mut *mut *mut zend_string,
    mut flags: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
    mut compare: Option<
        unsafe extern "C" fn(
            *mut *const zend_string,
            *mut *const zend_string,
        ) -> ::core::ffi::c_int,
    >,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut sdp: php_stream_dirent = _php_stream_dirent {
        d_name: [0; 4096],
        d_type: 0,
    };
    let mut vector: *mut *mut zend_string = ::core::ptr::null_mut::<*mut zend_string>();
    let mut vector_size: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut nfiles: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    if php_zend_type_core::ptr_is_absent(namelist.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    stream = _php_stream_opendir(dirname, 0x8 as ::core::ffi::c_int, context);
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    loop {
        if _php_stream_readdir(stream, &raw mut sdp).is_null() {
            current_block = 17833034027772472439;
            break;
        }
        if nfiles == vector_size {
            if vector_size == 0 as ::core::ffi::c_uint {
                vector_size = 10 as ::core::ffi::c_uint;
            } else {
                if vector_size.wrapping_mul(2 as ::core::ffi::c_uint) < vector_size {
                    current_block = 6594026837792458623;
                    break;
                }
                vector_size = vector_size.wrapping_mul(2 as ::core::ffi::c_uint);
            }
            vector = _safe_erealloc(
                vector as *mut ::core::ffi::c_void,
                vector_size as size_t,
                ::core::mem::size_of::<*mut zend_string>() as size_t,
                0 as size_t,
            ) as *mut *mut zend_string;
        }
        let ref mut fresh0 = *vector.offset(nfiles as isize);
        *fresh0 = zend_string_init(
            &raw mut sdp.d_name as *mut ::core::ffi::c_char,
            strlen(&raw mut sdp.d_name as *mut ::core::ffi::c_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        if vector_size < 10 as ::core::ffi::c_uint
            || nfiles.wrapping_add(1 as ::core::ffi::c_uint) == 0 as ::core::ffi::c_uint
        {
            current_block = 6594026837792458623;
            break;
        }
        nfiles = nfiles.wrapping_add(1);
    }
    match current_block {
        6594026837792458623 => {
            _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
            let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
            while i < nfiles {
                zend_string_efree(*vector.offset(i as isize) as *mut zend_string);
                i = i.wrapping_add(1);
            }
            _efree(vector as *mut ::core::ffi::c_void);
            return -(1 as ::core::ffi::c_int);
        }
        _ => {
            _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
            *namelist = vector;
            if nfiles > 0 as ::core::ffi::c_uint && compare.is_some() {
                qsort(
                    *namelist as *mut ::core::ffi::c_void,
                    nfiles as size_t,
                    ::core::mem::size_of::<*mut zend_string>() as size_t,
                    ::core::mem::transmute::<
                        Option<
                            unsafe extern "C" fn(
                                *mut *const zend_string,
                                *mut *const zend_string,
                            ) -> ::core::ffi::c_int,
                        >,
                        __compar_fn_t,
                    >(compare),
                );
            }
            return nfiles as ::core::ffi::c_int;
        }
    };
}
pub const PHP_STREAM_FLAG_NO_SEEK: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_NO_BUFFER: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_DETECT_EOL: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_EOL_MAC: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_NO_CLOSE: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_IS_DIR: ::core::ffi::c_int = 0x40 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_NO_RSCR_DTOR_CLOSE: ::core::ffi::c_int = 0x200 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_NO_READ_FILTER_REMOVE: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_NO_WRITE_FILTER_REMOVE: ::core::ffi::c_int = 0x1000 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_WAS_WRITTEN: ::core::ffi::c_uint = 0x80000000 as ::core::ffi::c_uint;
pub const PHP_STREAM_FCLOSE_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_FCLOSE_FDOPEN: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FCLOSE_FOPENCOOKIE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_PERSISTENT_SUCCESS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_PERSISTENT_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_PERSISTENT_NOT_EXIST: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_PRESERVE_HANDLE: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RSRC_DTOR: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_PERSISTENT: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_IGNORE_ENCLOSING: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_KEEP_RSRC: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int =
    PHP_STREAM_FREE_CALL_DTOR | PHP_STREAM_FREE_RELEASE_STREAM;
pub const PHP_STREAM_OPTION_READ_BUFFER: ::core::ffi::c_int = 2;
pub const PHP_STREAM_BUFFER_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_SET_CHUNK_SIZE: ::core::ffi::c_int = 5;
pub const PHP_STREAM_OPTION_MMAP_API: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const PHP_STREAM_SYNC_FSYNC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_SYNC_FDSYNC: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_RETURN_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_RETURN_ERR: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const PHP_STREAM_OPTION_RETURN_NOTIMPL: ::core::ffi::c_int = -(2 as ::core::ffi::c_int);
pub const PHP_STREAM_COPY_ALL: size_t = -(1 as ::core::ffi::c_int) as size_t;
pub const USE_PATH: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const IGNORE_URL: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const REPORT_ERRORS: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const STREAM_MUST_SEEK: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const STREAM_LOCATE_WRAPPERS_ONLY: ::core::ffi::c_int = 0x40 as ::core::ffi::c_int;
pub const STREAM_OPEN_FOR_INCLUDE: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const STREAM_USE_URL: ::core::ffi::c_int = 0x100 as ::core::ffi::c_int;
pub const STREAM_OPEN_PERSISTENT: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
pub const STREAM_DISABLE_URL_PROTECTION: ::core::ffi::c_int = 0x2000 as ::core::ffi::c_int;
pub const STREAM_ASSUME_REALPATH: ::core::ffi::c_int = 0x4000 as ::core::ffi::c_int;
pub const STREAM_OPEN_FOR_ZEND_STREAM: ::core::ffi::c_int = 0x10000 as ::core::ffi::c_int;
pub const O_APPEND: ::core::ffi::c_int = 0o2000 as ::core::ffi::c_int;
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SEEK_CUR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const CHUNK_SIZE: ::core::ffi::c_int = 8192 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const ENOSYS: ::core::ffi::c_int = 38;
pub const EIO: ::core::ffi::c_int = 5;
pub const EXDEV: ::core::ffi::c_int = 18;
pub const EINVAL: ::core::ffi::c_int = 22;
pub const PHP_STREAM_MMAP_MAX: ::core::ffi::c_int =
    512 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
