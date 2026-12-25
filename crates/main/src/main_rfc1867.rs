#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#![feature(extern_types, raw_ref_op)]
#[repr(C)]
pub struct _IO_wide_data { _private: [u8; 0] }
#[repr(C)]
pub struct _IO_codecvt { _private: [u8; 0] }
#[repr(C)]
pub struct _IO_marker { _private: [u8; 0] }
#[repr(C)]
pub struct _zend_unserialize_data { _private: [u8; 0] }
#[repr(C)]
pub struct _zend_serialize_data { _private: [u8; 0] }
#[repr(C)]
pub struct _zend_strtod_bigint { _private: [u8; 0] }
#[repr(C)]
pub struct _zend_encoding { _private: [u8; 0] }
#[repr(C)]
pub struct _zend_fiber { _private: [u8; 0] }
#[repr(C)]
pub struct _zend_fiber_context { _private: [u8; 0] }
extern "C" {
    fn strtoll(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_longlong;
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
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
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
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_ini_long(
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        orig: ::core::ffi::c_int,
    ) -> zend_long;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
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
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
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
    fn zend_llist_clean(l: *mut zend_llist);
    fn zend_llist_get_first_ex(
        l: *mut zend_llist,
        pos: *mut zend_llist_position,
    ) -> *mut ::core::ffi::c_void;
    fn zend_llist_get_next_ex(
        l: *mut zend_llist,
        pos: *mut zend_llist_position,
    ) -> *mut ::core::ffi::c_void;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn write(__fd: ::core::ffi::c_int, __buf: *const ::core::ffi::c_void, __n: size_t) -> ssize_t;
    fn unlink(__name: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    static mut zend_empty_string: *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_add(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_str_add_empty_element(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_str_tolower(str: *mut ::core::ffi::c_char, length: size_t);
    static mut executor_globals: zend_executor_globals;
    fn zend_multibyte_encoding_detector(
        string: *const ::core::ffi::c_uchar,
        length: size_t,
        list: *mut *const zend_encoding,
        list_size: size_t,
    ) -> *const zend_encoding;
    fn zend_multibyte_encoding_converter(
        to: *mut *mut ::core::ffi::c_uchar,
        to_length: *mut size_t,
        from: *const ::core::ffi::c_uchar,
        from_length: size_t,
        encoding_to: *const zend_encoding,
        encoding_from: *const zend_encoding,
    ) -> size_t;
    fn zend_multibyte_get_internal_encoding() -> *const zend_encoding;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    static mut core_globals: _php_core_globals;
    fn php_open_temporary_fd_ex(
        dir: *const ::core::ffi::c_char,
        pfx: *const ::core::ffi::c_char,
        opened_path_p: *mut *mut zend_string,
        flags: uint32_t,
    ) -> ::core::ffi::c_int;
    static mut sapi_module: sapi_module_struct;
    static mut sapi_globals: sapi_globals_struct;
    fn php_register_variable_safe(
        var: *const ::core::ffi::c_char,
        val: *const ::core::ffi::c_char,
        val_len: size_t,
        track_vars_array: *mut zval,
    );
    fn php_register_variable_ex(
        var: *const ::core::ffi::c_char,
        val: *mut zval,
        track_vars_array: *mut zval,
    );
    fn _smart_string_alloc_persistent(str: *mut smart_string, len: size_t);
    fn _smart_string_alloc(str: *mut smart_string, len: size_t);
    static mut zend_ce_request_parse_body_exception: *mut zend_class_entry;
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
pub type ssize_t = __ssize_t;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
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
pub type zend_encoding = _zend_encoding;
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
// Hand-written bitfield accessors (round 14, copied from
// main_streams.rs round 7): the c2rust-bitfields derive was
// dropped (the crate is not a dependency). Bit layout mirrors
// main/php_streams.h; the storage field holds the u16
// little-endian. Only is_persistent() is called from this TU
// (spl_filesystem_object_destroy_object), the rest are kept
// for fidelity with the main_streams copy.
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
pub struct sapi_header_struct {
    pub header: *mut ::core::ffi::c_char,
    pub header_len: size_t,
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
    pub post_handler:
        Option<unsafe extern "C" fn(*mut ::core::ffi::c_char, *mut ::core::ffi::c_void) -> ()>,
}
pub type sapi_post_entry = _sapi_post_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_module_struct {
    pub name: *mut ::core::ffi::c_char,
    pub pretty_name: *mut ::core::ffi::c_char,
    pub startup: Option<unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int>,
    pub shutdown: Option<unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int>,
    pub activate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub deactivate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub ub_write: Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t>,
    pub flush: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub get_stat: Option<unsafe extern "C" fn() -> *mut zend_stat_t>,
    pub getenv: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> *mut ::core::ffi::c_char,
    >,
    pub sapi_error:
        Option<unsafe extern "C" fn(::core::ffi::c_int, *const ::core::ffi::c_char, ...) -> ()>,
    pub header_handler: Option<
        unsafe extern "C" fn(
            *mut sapi_header_struct,
            sapi_header_op_enum,
            *mut sapi_headers_struct,
        ) -> ::core::ffi::c_int,
    >,
    pub send_headers: Option<unsafe extern "C" fn(*mut sapi_headers_struct) -> ::core::ffi::c_int>,
    pub send_header:
        Option<unsafe extern "C" fn(*mut sapi_header_struct, *mut ::core::ffi::c_void) -> ()>,
    pub read_post: Option<unsafe extern "C" fn(*mut ::core::ffi::c_char, size_t) -> size_t>,
    pub read_cookies: Option<unsafe extern "C" fn() -> *mut ::core::ffi::c_char>,
    pub register_server_variables: Option<unsafe extern "C" fn(*mut zval) -> ()>,
    pub log_message:
        Option<unsafe extern "C" fn(*const ::core::ffi::c_char, ::core::ffi::c_int) -> ()>,
    pub get_request_time: Option<unsafe extern "C" fn(*mut ::core::ffi::c_double) -> zend_result>,
    pub terminate_process: Option<unsafe extern "C" fn() -> ()>,
    pub php_ini_path_override: *mut ::core::ffi::c_char,
    pub default_post_reader: Option<unsafe extern "C" fn() -> ()>,
    pub treat_data:
        Option<unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_char, *mut zval) -> ()>,
    pub executable_location: *mut ::core::ffi::c_char,
    pub php_ini_ignore: ::core::ffi::c_int,
    pub php_ini_ignore_cwd: ::core::ffi::c_int,
    pub get_fd: Option<unsafe extern "C" fn(*mut ::core::ffi::c_int) -> ::core::ffi::c_int>,
    pub force_http_10: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub get_target_uid: Option<unsafe extern "C" fn(*mut uid_t) -> ::core::ffi::c_int>,
    pub get_target_gid: Option<unsafe extern "C" fn(*mut gid_t) -> ::core::ffi::c_int>,
    pub input_filter: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *const ::core::ffi::c_char,
            *mut *mut ::core::ffi::c_char,
            size_t,
            *mut size_t,
        ) -> ::core::ffi::c_uint,
    >,
    pub ini_defaults: Option<unsafe extern "C" fn(*mut HashTable) -> ()>,
    pub phpinfo_as_text: ::core::ffi::c_int,
    pub ini_entries: *const ::core::ffi::c_char,
    pub additional_functions: *const zend_function_entry,
    pub input_filter_init: Option<unsafe extern "C" fn() -> ::core::ffi::c_uint>,
    pub pre_request_init: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
}
pub type sapi_header_op_enum = ::core::ffi::c_uint;
pub const SAPI_HEADER_SET_STATUS: sapi_header_op_enum = 5;
pub const SAPI_HEADER_DELETE_ALL: sapi_header_op_enum = 4;
pub const SAPI_HEADER_DELETE_PREFIX: sapi_header_op_enum = 3;
pub const SAPI_HEADER_DELETE: sapi_header_op_enum = 2;
pub const SAPI_HEADER_ADD: sapi_header_op_enum = 1;
pub const SAPI_HEADER_REPLACE: sapi_header_op_enum = 0;
pub type sapi_module_struct = _sapi_module_struct;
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
pub type C2RustUnnamed_17 = ::core::ffi::c_uint;
pub const REQUEST_PARSE_BODY_OPTION_upload_max_filesize: C2RustUnnamed_17 = 4;
pub const REQUEST_PARSE_BODY_OPTION_post_max_size: C2RustUnnamed_17 = 3;
pub const REQUEST_PARSE_BODY_OPTION_max_multipart_body_parts: C2RustUnnamed_17 = 2;
pub const REQUEST_PARSE_BODY_OPTION_max_input_vars: C2RustUnnamed_17 = 1;
pub const REQUEST_PARSE_BODY_OPTION_max_file_uploads: C2RustUnnamed_17 = 0;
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
pub struct _multipart_event_start {
    pub content_length: size_t,
}
pub type multipart_event_start = _multipart_event_start;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _multipart_event_formdata {
    pub post_bytes_processed: size_t,
    pub name: *mut ::core::ffi::c_char,
    pub value: *mut *mut ::core::ffi::c_char,
    pub length: size_t,
    pub newlength: *mut size_t,
}
pub type multipart_event_formdata = _multipart_event_formdata;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _multipart_event_file_start {
    pub post_bytes_processed: size_t,
    pub name: *mut ::core::ffi::c_char,
    pub filename: *mut *mut ::core::ffi::c_char,
}
pub type multipart_event_file_start = _multipart_event_file_start;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _multipart_event_file_data {
    pub post_bytes_processed: size_t,
    pub offset: zend_off_t,
    pub data: *mut ::core::ffi::c_char,
    pub length: size_t,
    pub newlength: *mut size_t,
}
pub type multipart_event_file_data = _multipart_event_file_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _multipart_event_file_end {
    pub post_bytes_processed: size_t,
    pub temp_filename: *mut ::core::ffi::c_char,
    pub cancel_upload: ::core::ffi::c_int,
}
pub type multipart_event_file_end = _multipart_event_file_end;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _multipart_event_end {
    pub post_bytes_processed: size_t,
}
pub type multipart_event_end = _multipart_event_end;
pub type php_rfc1867_encoding_translation_t = Option<unsafe extern "C" fn() -> ::core::ffi::c_int>;
pub type php_rfc1867_get_detect_order_t =
    Option<unsafe extern "C" fn(*mut *mut *const zend_encoding, *mut size_t) -> ()>;
pub type php_rfc1867_set_input_encoding_t =
    Option<unsafe extern "C" fn(*const zend_encoding) -> ()>;
pub type php_rfc1867_getword_t = Option<
    unsafe extern "C" fn(
        *const zend_encoding,
        *mut *mut ::core::ffi::c_char,
        ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char,
>;
pub type php_rfc1867_getword_conf_t = Option<
    unsafe extern "C" fn(
        *const zend_encoding,
        *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char,
>;
pub type php_rfc1867_basename_t = Option<
    unsafe extern "C" fn(
        *const zend_encoding,
        *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct multipart_buffer {
    pub buffer: *mut ::core::ffi::c_char,
    pub buf_begin: *mut ::core::ffi::c_char,
    pub bufsize: ::core::ffi::c_int,
    pub bytes_in_buffer: ::core::ffi::c_int,
    pub boundary: *mut ::core::ffi::c_char,
    pub boundary_next: *mut ::core::ffi::c_char,
    pub boundary_next_len: ::core::ffi::c_int,
    pub input_encoding: *const zend_encoding,
    pub detect_order: *mut *const zend_encoding,
    pub detect_order_size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mime_header_entry {
    pub key: *mut ::core::ffi::c_char,
    pub value: *mut ::core::ffi::c_char,
}
pub const INT64_MAX: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
pub const ZEND_LONG_MAX: ::core::ffi::c_long = INT64_MAX;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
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
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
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
unsafe extern "C" fn zend_llist_get_first(mut l: *mut zend_llist) -> *mut ::core::ffi::c_void {
    return zend_llist_get_first_ex(l, ::core::ptr::null_mut::<zend_llist_position>());
}
#[inline(always)]
unsafe extern "C" fn zend_llist_get_next(mut l: *mut zend_llist) -> *mut ::core::ffi::c_void {
    return zend_llist_get_next_ex(l, ::core::ptr::null_mut::<zend_llist_position>());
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
unsafe extern "C" fn zend_hash_str_exists(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> bool {
    return !zend_hash_str_find(ht, str, len).is_null();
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
        return NULL_0;
    };
}
pub const TRACK_VARS_FILES: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const PHP_TMP_FILE_OPEN_BASEDIR_CHECK_ON_FALLBACK: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const PARSE_POST: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MULTIPART_EVENT_START: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MULTIPART_EVENT_FORMDATA: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const MULTIPART_EVENT_FILE_START: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const MULTIPART_EVENT_FILE_DATA: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const MULTIPART_EVENT_FILE_END: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const MULTIPART_EVENT_END: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const PHP_UPLOAD_ERROR_A: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_UPLOAD_ERROR_B: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_UPLOAD_ERROR_C: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const PHP_UPLOAD_ERROR_D: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const PHP_UPLOAD_ERROR_E: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const PHP_UPLOAD_ERROR_F: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const PHP_UPLOAD_ERROR_X: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
unsafe extern "C" fn dummy_encoding_translation() -> ::core::ffi::c_int {
    return 0 as ::core::ffi::c_int;
}
static mut php_rfc1867_encoding_translation: php_rfc1867_encoding_translation_t =
    unsafe { Some(dummy_encoding_translation as unsafe extern "C" fn() -> ::core::ffi::c_int) };
static mut php_rfc1867_get_detect_order: php_rfc1867_get_detect_order_t = None;
static mut php_rfc1867_set_input_encoding: php_rfc1867_set_input_encoding_t = None;
static mut php_rfc1867_getword: php_rfc1867_getword_t = unsafe {
    Some(
        php_ap_getword
            as unsafe extern "C" fn(
                *const zend_encoding,
                *mut *mut ::core::ffi::c_char,
                ::core::ffi::c_char,
            ) -> *mut ::core::ffi::c_char,
    )
};
static mut php_rfc1867_getword_conf: php_rfc1867_getword_conf_t = unsafe {
    Some(
        php_ap_getword_conf
            as unsafe extern "C" fn(
                *const zend_encoding,
                *mut ::core::ffi::c_char,
            ) -> *mut ::core::ffi::c_char,
    )
};
static mut php_rfc1867_basename: php_rfc1867_basename_t = None;
#[no_mangle]
pub static mut php_rfc1867_callback: Option<
    unsafe extern "C" fn(
        ::core::ffi::c_uint,
        *mut ::core::ffi::c_void,
        *mut *mut ::core::ffi::c_void,
    ) -> zend_result,
> = None;
pub const MAX_SIZE_OF_INDEX: usize = ::core::mem::size_of::<[::core::ffi::c_char; 12]>();
pub const MAX_SIZE_ANONNAME: ::core::ffi::c_int = 33 as ::core::ffi::c_int;
unsafe extern "C" fn normalize_protected_variable(mut varname: *mut ::core::ffi::c_char) {
    let mut s: *mut ::core::ffi::c_char = varname;
    let mut index: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut indexend: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    while *s as ::core::ffi::c_int == ' ' as i32 {
        s = s.offset(1);
    }
    if s != varname {
        memmove(
            varname as *mut ::core::ffi::c_void,
            s as *const ::core::ffi::c_void,
            strlen(s).wrapping_add(1 as size_t),
        );
    }
    p = varname;
    while php_zend_type_core::value_is_nonzero(*p as ::core::ffi::c_int) && *p as ::core::ffi::c_int != '[' as i32 {
        match *p as ::core::ffi::c_int {
            32 | 46 => {
                *p = '_' as i32 as ::core::ffi::c_char;
            }
            _ => {}
        }
        p = p.offset(1);
    }
    index = strchr(varname, '[' as i32);
    if php_zend_type_core::ptr_is_present(index.is_null()) {
        index = index.offset(1);
        s = index;
    } else {
        return;
    }
    while php_zend_type_core::ptr_is_present(index.is_null()) {
        while *index as ::core::ffi::c_int == ' ' as i32
            || *index as ::core::ffi::c_int == '\r' as i32
            || *index as ::core::ffi::c_int == '\n' as i32
            || *index as ::core::ffi::c_int == '\t' as i32
        {
            index = index.offset(1);
        }
        indexend = strchr(index, ']' as i32);
        indexend = if php_zend_type_core::ptr_is_present(indexend.is_null()) {
            indexend.offset(1 as ::core::ffi::c_int as isize)
        } else {
            index.offset(strlen(index) as isize)
        };
        if s != index {
            memmove(
                s as *mut ::core::ffi::c_void,
                index as *const ::core::ffi::c_void,
                strlen(index).wrapping_add(1 as size_t),
            );
            s = s.offset(indexend.offset_from(index) as ::core::ffi::c_long as isize);
        } else {
            s = indexend;
        }
        if *s as ::core::ffi::c_int == '[' as i32 {
            s = s.offset(1);
            index = s;
        } else {
            index = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    }
    *s = '\0' as i32 as ::core::ffi::c_char;
}
unsafe extern "C" fn add_protected_variable(mut varname: *mut ::core::ffi::c_char) -> bool {
    normalize_protected_variable(varname);
    zend_hash_str_add_empty_element(
        &raw mut core_globals.rfc1867_protected_variables,
        varname,
        strlen(varname),
    );
    return (executor_globals.delayed_oom.state as ::core::ffi::c_uint
        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long
        == 0;
}
unsafe extern "C" fn is_protected_variable(mut varname: *mut ::core::ffi::c_char) -> bool {
    normalize_protected_variable(varname);
    return zend_hash_str_exists(
        &raw mut core_globals.rfc1867_protected_variables,
        varname,
        strlen(varname),
    );
}
unsafe extern "C" fn safe_php_register_variable(
    mut var: *mut ::core::ffi::c_char,
    mut strval: *mut ::core::ffi::c_char,
    mut val_len: size_t,
    mut track_vars_array: *mut zval,
    mut override_protection: bool,
) -> bool {
    if override_protection as ::core::ffi::c_int != 0 || !is_protected_variable(var) {
        php_register_variable_safe(var, strval, val_len, track_vars_array);
    }
    return (executor_globals.delayed_oom.state as ::core::ffi::c_uint
        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long
        == 0;
}
unsafe extern "C" fn safe_php_register_variable_ex(
    mut var: *mut ::core::ffi::c_char,
    mut val: *mut zval,
    mut track_vars_array: *mut zval,
    mut override_protection: bool,
) -> bool {
    if override_protection as ::core::ffi::c_int != 0 || !is_protected_variable(var) {
        php_register_variable_ex(var, val, track_vars_array);
    }
    return (executor_globals.delayed_oom.state as ::core::ffi::c_uint
        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long
        == 0;
}
unsafe extern "C" fn register_http_post_files_variable(
    mut strvar: *mut ::core::ffi::c_char,
    mut val: *mut ::core::ffi::c_char,
    mut http_post_files: *mut zval,
    mut override_protection: bool,
) -> bool {
    return safe_php_register_variable(
        strvar,
        val,
        strlen(val),
        http_post_files,
        override_protection,
    );
}
unsafe extern "C" fn register_http_post_files_variable_ex(
    mut var: *mut ::core::ffi::c_char,
    mut val: *mut zval,
    mut http_post_files: *mut zval,
    mut override_protection: bool,
) -> bool {
    return safe_php_register_variable_ex(var, val, http_post_files, override_protection);
}
unsafe extern "C" fn free_filename(mut el: *mut zval) {
    let mut filename: *mut zend_string = (*el).value.str_0 as *mut zend_string;
    zend_string_release_ex(filename as *mut zend_string, 0 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn destroy_uploaded_files_hash() {
    let mut el: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut __ht: *const HashTable = sapi_globals.rfc1867_uploaded_files;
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
            el = _z;
            let mut filename: *mut zend_string = (*el).value.str_0 as *mut zend_string;
            unlink(&raw mut (*filename).val as *mut ::core::ffi::c_char);
        }
        _p = _p.offset(1);
    }
    zend_hash_destroy(sapi_globals.rfc1867_uploaded_files);
    if 0 != 0 {
        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
            _efree_8(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
            _efree_16(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
            _efree_24(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
            _efree_32(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
            _efree_40(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
            _efree_48(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
            _efree_56(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
            _efree_64(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
            _efree_80(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
            _efree_96(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
            _efree_112(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
            _efree_128(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
            _efree_160(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
            _efree_192(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
            _efree_224(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
            _efree_256(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
            _efree_320(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
            _efree_384(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
            _efree_448(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
            _efree_512(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
            _efree_640(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
            _efree_768(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
            _efree_896(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
            _efree_1024(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
            _efree_1280(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
            _efree_1536(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
            _efree_1792(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
            _efree_2048(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
            _efree_2560(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
            _efree_3072(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _efree_large(
                sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<HashTable>() as size_t,
            );
        } else {
            _efree_huge(
                sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<HashTable>() as size_t,
            );
        }
    } else {
        _efree(sapi_globals.rfc1867_uploaded_files as *mut ::core::ffi::c_void);
    }
    sapi_globals.rfc1867_uploaded_files = ::core::ptr::null_mut::<HashTable>();
}
pub const FILLUNIT: ::core::ffi::c_int = 1024 as ::core::ffi::c_int * 5 as ::core::ffi::c_int;
unsafe extern "C" fn fill_buffer(mut self_0: *mut multipart_buffer) -> ::core::ffi::c_int {
    let mut bytes_to_read: ::core::ffi::c_int = 0;
    let mut total_read: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut actual_read: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if (*self_0).bytes_in_buffer > 0 as ::core::ffi::c_int
        && (*self_0).buf_begin != (*self_0).buffer
    {
        memmove(
            (*self_0).buffer as *mut ::core::ffi::c_void,
            (*self_0).buf_begin as *const ::core::ffi::c_void,
            (*self_0).bytes_in_buffer as size_t,
        );
    }
    (*self_0).buf_begin = (*self_0).buffer;
    let mut post_max_size: zend_long = if sapi_globals.request_parse_body_context.options_cache
        [REQUEST_PARSE_BODY_OPTION_post_max_size as ::core::ffi::c_int as usize]
        .set as ::core::ffi::c_int
        != 0
    {
        sapi_globals.request_parse_body_context.options_cache
            [REQUEST_PARSE_BODY_OPTION_post_max_size as ::core::ffi::c_int as usize]
            .value
    } else {
        sapi_globals.post_max_size
    };
    if php_zend_type_core::value_is_positive(post_max_size) && sapi_globals.read_post_bytes > post_max_size {
        return 0 as ::core::ffi::c_int;
    }
    bytes_to_read = (*self_0).bufsize - (*self_0).bytes_in_buffer;
    while bytes_to_read > 0 as ::core::ffi::c_int {
        let mut buf: *mut ::core::ffi::c_char =
            (*self_0).buffer.offset((*self_0).bytes_in_buffer as isize);
        actual_read =
            sapi_module.read_post.expect("non-null function pointer")(buf, bytes_to_read as size_t)
                as ::core::ffi::c_int;
        if !(actual_read > 0 as ::core::ffi::c_int) {
            break;
        }
        (*self_0).bytes_in_buffer += actual_read;
        sapi_globals.read_post_bytes += actual_read as int64_t;
        total_read += actual_read;
        bytes_to_read -= actual_read;
    }
    return total_read;
}
unsafe extern "C" fn multipart_buffer_eof(mut self_0: *mut multipart_buffer) -> ::core::ffi::c_int {
    return ((*self_0).bytes_in_buffer == 0 as ::core::ffi::c_int
        && fill_buffer(self_0) < 1 as ::core::ffi::c_int) as ::core::ffi::c_int;
}
unsafe extern "C" fn multipart_buffer_new(
    mut boundary: *mut ::core::ffi::c_char,
    mut boundary_len: ::core::ffi::c_int,
) -> *mut multipart_buffer {
    let mut self_0: *mut multipart_buffer = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<multipart_buffer>() as size_t,
    ) as *mut multipart_buffer;
    let mut minsize: ::core::ffi::c_int = boundary_len + 6 as ::core::ffi::c_int;
    if minsize < FILLUNIT {
        minsize = FILLUNIT;
    }
    (*self_0).buffer = _ecalloc(1 as size_t, (minsize + 1 as ::core::ffi::c_int) as size_t)
        as *mut ::core::ffi::c_char;
    (*self_0).bufsize = minsize;
    zend_spprintf(
        &raw mut (*self_0).boundary,
        0 as size_t,
        b"--%s\0" as *const u8 as *const ::core::ffi::c_char,
        boundary,
    );
    (*self_0).boundary_next_len = zend_spprintf(
        &raw mut (*self_0).boundary_next,
        0 as size_t,
        b"\n--%s\0" as *const u8 as *const ::core::ffi::c_char,
        boundary,
    ) as ::core::ffi::c_int;
    (*self_0).buf_begin = (*self_0).buffer;
    (*self_0).bytes_in_buffer = 0 as ::core::ffi::c_int;
    if php_rfc1867_encoding_translation.expect("non-null function pointer")() != 0 {
        php_rfc1867_get_detect_order.expect("non-null function pointer")(
            &raw mut (*self_0).detect_order,
            &raw mut (*self_0).detect_order_size,
        );
    } else {
        (*self_0).detect_order = ::core::ptr::null_mut::<*const zend_encoding>();
        (*self_0).detect_order_size = 0 as size_t;
    }
    (*self_0).input_encoding = ::core::ptr::null::<zend_encoding>();
    return self_0;
}
unsafe extern "C" fn next_line(mut self_0: *mut multipart_buffer) -> *mut ::core::ffi::c_char {
    let mut line: *mut ::core::ffi::c_char = (*self_0).buf_begin;
    let mut ptr: *mut ::core::ffi::c_char = memchr(
        (*self_0).buf_begin as *const ::core::ffi::c_void,
        '\n' as i32,
        (*self_0).bytes_in_buffer as size_t,
    ) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(ptr.is_null()) {
        if php_zend_type_core::value_is_positive(ptr.offset_from(line) as ::core::ffi::c_long)
            && *ptr.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int == '\r' as i32
        {
            *ptr.offset(-(1 as ::core::ffi::c_int as isize)) = 0 as ::core::ffi::c_char;
        } else {
            *ptr = 0 as ::core::ffi::c_char;
        }
        (*self_0).buf_begin = ptr.offset(1 as ::core::ffi::c_int as isize);
        (*self_0).bytes_in_buffer = ((*self_0).bytes_in_buffer as ::core::ffi::c_long
            - (*self_0).buf_begin.offset_from(line) as ::core::ffi::c_long)
            as ::core::ffi::c_int;
    } else {
        if (*self_0).bytes_in_buffer < (*self_0).bufsize {
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        *line.offset((*self_0).bufsize as isize) = 0 as ::core::ffi::c_char;
        (*self_0).bytes_in_buffer = 0 as ::core::ffi::c_int;
    }
    return line;
}
unsafe extern "C" fn get_line(mut self_0: *mut multipart_buffer) -> *mut ::core::ffi::c_char {
    let mut ptr: *mut ::core::ffi::c_char = next_line(self_0);
    if php_zend_type_core::ptr_is_absent(ptr.is_null()) {
        fill_buffer(self_0);
        ptr = next_line(self_0);
    }
    return ptr;
}
unsafe extern "C" fn php_free_hdr_entry(mut h: *mut mime_header_entry) {
    if php_zend_type_core::ptr_is_present((*h).key.is_null()) {
        _efree((*h).key as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*h).value.is_null()) {
        _efree((*h).value as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn find_boundary(
    mut self_0: *mut multipart_buffer,
    mut boundary: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    loop {
        line = get_line(self_0);
        if php_zend_type_core::ptr_is_absent(line.is_null()) {
            break;
        }
        if strcmp(line, boundary) == 0 {
            return 1 as ::core::ffi::c_int;
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_mime_should_save_hdr(mut name: *const ::core::ffi::c_char) -> bool {
    return strcasecmp(
        name,
        b"Content-Disposition\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0
        || strcasecmp(
            name,
            b"Content-Type\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0;
}
unsafe extern "C" fn multipart_buffer_headers(
    mut self_0: *mut multipart_buffer,
    mut header: *mut zend_llist,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut entry: mime_header_entry = mime_header_entry {
        key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        value: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    let mut buf_value: smart_string = smart_string {
        c: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        len: 0,
        a: 0,
    };
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if find_boundary(self_0, (*self_0).boundary) == 0 {
        return 0 as ::core::ffi::c_int;
    }
    loop {
        line = get_line(self_0);
        if !(php_zend_type_core::ptr_is_present(line.is_null())
            && *line.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != '\0' as i32)
        {
            current_block = 4488286894823169796;
            break;
        }
        let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        if php_rfc1867_encoding_translation.expect("non-null function pointer")() != 0 {
            (*self_0).input_encoding = zend_multibyte_encoding_detector(
                line as *const ::core::ffi::c_uchar,
                strlen(line),
                (*self_0).detect_order,
                (*self_0).detect_order_size,
            );
        }
        if *(*__ctype_b_loc()).offset(*line.offset(0 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_uchar as ::core::ffi::c_int
            as isize) as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            == 0
        {
            value = strchr(line, ':' as i32);
        }
        if php_zend_type_core::ptr_is_present(value.is_null()) {
            if php_zend_type_core::ptr_is_present(buf_value.c.is_null()) && php_zend_type_core::ptr_is_present(key.is_null()) {
                smart_string_0(&raw mut buf_value);
                entry.key = key;
                entry.value = buf_value.c;
                zend_llist_add_element(header, &raw mut entry as *const ::core::ffi::c_void);
                buf_value.c = ::core::ptr::null_mut::<::core::ffi::c_char>();
                key = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            *value = '\0' as i32 as ::core::ffi::c_char;
            if !php_mime_should_save_hdr(line) || !php_mime_get_hdr_value(*header, line).is_null() {
                key = ::core::ptr::null_mut::<::core::ffi::c_char>();
            } else {
                key = _estrdup(line);
                loop {
                    value = value.offset(1);
                    if !(*(*__ctype_b_loc())
                        .offset(*value as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int
                        & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int
                        != 0)
                    {
                        break;
                    }
                }
                smart_string_appendl_ex(
                    &raw mut buf_value,
                    value,
                    strlen(value),
                    0 as ::core::ffi::c_int != 0,
                );
            }
        } else {
            if php_zend_type_core::ptr_is_absent(buf_value.c.is_null()) {
                continue;
            }
            smart_string_appendl_ex(
                &raw mut buf_value,
                line,
                strlen(line),
                0 as ::core::ffi::c_int != 0,
            );
        }
        if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            current_block = 8045175088174514976;
            break;
        }
    }
    match current_block {
        8045175088174514976 => {
            if php_zend_type_core::ptr_is_present(key.is_null()) {
                _efree(key as *mut ::core::ffi::c_void);
            }
            smart_string_free_ex(&raw mut buf_value, 0 as ::core::ffi::c_int != 0);
            return 0 as ::core::ffi::c_int;
        }
        _ => {
            if php_zend_type_core::ptr_is_present(buf_value.c.is_null()) && php_zend_type_core::ptr_is_present(key.is_null()) {
                smart_string_0(&raw mut buf_value);
                entry.key = key;
                entry.value = buf_value.c;
                zend_llist_add_element(header, &raw mut entry as *const ::core::ffi::c_void);
            }
            return 1 as ::core::ffi::c_int;
        }
    };
}
unsafe extern "C" fn php_mime_get_hdr_value(
    mut header: zend_llist,
    mut key: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut entry: *mut mime_header_entry = ::core::ptr::null_mut::<mime_header_entry>();
    if php_zend_type_core::ptr_is_absent(key.is_null()) {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    entry = zend_llist_get_first(&raw mut header) as *mut mime_header_entry;
    while php_zend_type_core::ptr_is_present(entry.is_null()) {
        if strcasecmp((*entry).key, key) == 0 {
            return (*entry).value;
        }
        entry = zend_llist_get_next(&raw mut header) as *mut mime_header_entry;
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn php_ap_getword(
    mut encoding: *const zend_encoding,
    mut line: *mut *mut ::core::ffi::c_char,
    mut stop: ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut pos: *mut ::core::ffi::c_char = *line;
    let mut quote: ::core::ffi::c_char = 0;
    let mut res: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    while php_zend_type_core::value_is_nonzero(*pos as ::core::ffi::c_int)
        && *pos as ::core::ffi::c_int != stop as ::core::ffi::c_int
    {
        quote = *pos;
        if quote as ::core::ffi::c_int == '"' as i32 || quote as ::core::ffi::c_int == '\'' as i32 {
            pos = pos.offset(1);
            while php_zend_type_core::value_is_nonzero(*pos as ::core::ffi::c_int)
                && *pos as ::core::ffi::c_int != quote as ::core::ffi::c_int
            {
                if *pos as ::core::ffi::c_int == '\\' as i32
                    && php_zend_type_core::value_is_nonzero(*pos.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                    && *pos.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == quote as ::core::ffi::c_int
                {
                    pos = pos.offset(2 as ::core::ffi::c_int as isize);
                } else {
                    pos = pos.offset(1);
                }
            }
            if *pos != 0 {
                pos = pos.offset(1);
            }
        } else {
            pos = pos.offset(1);
        }
    }
    if *pos as ::core::ffi::c_int == '\0' as i32 {
        res = _estrdup(*line);
        *line = (*line).offset(strlen(*line) as isize);
        return res;
    }
    res = _estrndup(
        *line,
        pos.offset_from(*line) as ::core::ffi::c_long as size_t,
    );
    while *pos as ::core::ffi::c_int == stop as ::core::ffi::c_int {
        pos = pos.offset(1);
    }
    *line = pos;
    return res;
}
unsafe extern "C" fn substring_conf(
    mut start: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut quote: ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut result: *mut ::core::ffi::c_char = (if 0 != 0 {
        if len.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if len.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if len.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if len.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if len.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if len.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if len.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if len.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if len.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if len.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if len.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if len.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if len.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if len.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if len.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if len.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if len.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if len.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if len.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if len.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if len.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if len.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if len.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if len.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if len.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if len.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if len.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if len.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if len.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if len.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if len.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(len.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(len.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(len.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    let mut resp: *mut ::core::ffi::c_char = result;
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < len && *start.offset(i as isize) as ::core::ffi::c_int != quote as ::core::ffi::c_int
    {
        if *start.offset(i as isize) as ::core::ffi::c_int == '\\' as i32
            && (*start.offset(i.wrapping_add(1 as size_t) as isize) as ::core::ffi::c_int
                == '\\' as i32
                || php_zend_type_core::value_is_nonzero(quote as ::core::ffi::c_int)
                    && *start.offset(i.wrapping_add(1 as size_t) as isize) as ::core::ffi::c_int
                        == quote as ::core::ffi::c_int)
        {
            i = i.wrapping_add(1);
            let fresh1 = resp;
            resp = resp.offset(1);
            *fresh1 = *start.offset(i as isize);
        } else {
            let fresh2 = resp;
            resp = resp.offset(1);
            *fresh2 = *start.offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
    *resp = '\0' as i32 as ::core::ffi::c_char;
    return result;
}
unsafe extern "C" fn php_ap_getword_conf(
    mut encoding: *const zend_encoding,
    mut str: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    while php_zend_type_core::value_is_nonzero(*str as ::core::ffi::c_int)
        && *(*__ctype_b_loc()).offset(*str as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
    {
        str = str.offset(1);
    }
    if *str == 0 {
        return _estrdup(b"\0" as *const u8 as *const ::core::ffi::c_char);
    }
    if *str as ::core::ffi::c_int == '"' as i32 || *str as ::core::ffi::c_int == '\'' as i32 {
        let mut quote: ::core::ffi::c_char = *str;
        str = str.offset(1);
        return substring_conf(str, strlen(str), quote);
    } else {
        let mut strend: *mut ::core::ffi::c_char = str;
        while php_zend_type_core::value_is_nonzero(*strend as ::core::ffi::c_int)
            && *(*__ctype_b_loc())
                .offset(*strend as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                == 0
        {
            strend = strend.offset(1);
        }
        return substring_conf(
            str,
            strend.offset_from(str) as ::core::ffi::c_long as size_t,
            0 as ::core::ffi::c_char,
        );
    };
}
unsafe extern "C" fn php_ap_basename(
    mut encoding: *const zend_encoding,
    mut path: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut s: *mut ::core::ffi::c_char = strrchr(path, '\\' as i32);
    let mut s2: *mut ::core::ffi::c_char = strrchr(path, '/' as i32);
    if php_zend_type_core::ptr_is_present(s.is_null()) && php_zend_type_core::ptr_is_present(s2.is_null()) {
        if s > s2 {
            s = s.offset(1);
        } else {
            s2 = s2.offset(1);
            s = s2;
        }
        return s;
    } else if php_zend_type_core::ptr_is_present(s.is_null()) {
        s = s.offset(1);
        return s;
    } else if php_zend_type_core::ptr_is_present(s2.is_null()) {
        s2 = s2.offset(1);
        return s2;
    }
    return path;
}
unsafe extern "C" fn php_ap_memstr(
    mut haystack: *mut ::core::ffi::c_char,
    mut haystacklen: ::core::ffi::c_int,
    mut needle: *mut ::core::ffi::c_char,
    mut needlen: ::core::ffi::c_int,
    mut partial: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_void {
    let mut len: ::core::ffi::c_int = haystacklen;
    let mut ptr: *mut ::core::ffi::c_char = haystack;
    loop {
        ptr = memchr(
            ptr as *const ::core::ffi::c_void,
            *needle.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
            len as size_t,
        ) as *mut ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(ptr.is_null()) {
            break;
        }
        len = (haystacklen as ::core::ffi::c_long
            - ptr.offset_from(haystack) as ::core::ffi::c_long) as ::core::ffi::c_int;
        if memcmp(
            needle as *const ::core::ffi::c_void,
            ptr as *const ::core::ffi::c_void,
            (if needlen < len { needlen } else { len }) as size_t,
        ) == 0 as ::core::ffi::c_int
            && (php_zend_type_core::value_is_nonzero(partial) || len >= needlen)
        {
            break;
        }
        ptr = ptr.offset(1);
        len -= 1;
    }
    return ptr as *mut ::core::ffi::c_void;
}
unsafe extern "C" fn multipart_buffer_read(
    mut self_0: *mut multipart_buffer,
    mut buf: *mut ::core::ffi::c_char,
    mut bytes: size_t,
    mut end: *mut ::core::ffi::c_int,
) -> size_t {
    let mut len: size_t = 0;
    let mut max: size_t = 0;
    let mut bound: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if bytes > (*self_0).bytes_in_buffer as size_t {
        fill_buffer(self_0);
    }
    bound = php_ap_memstr(
        (*self_0).buf_begin,
        (*self_0).bytes_in_buffer,
        (*self_0).boundary_next,
        (*self_0).boundary_next_len,
        1 as ::core::ffi::c_int,
    ) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(bound.is_null()) {
        max = bound.offset_from((*self_0).buf_begin) as ::core::ffi::c_long as size_t;
        if php_zend_type_core::ptr_is_present(end.is_null())
            && !php_ap_memstr(
                (*self_0).buf_begin,
                (*self_0).bytes_in_buffer,
                (*self_0).boundary_next,
                (*self_0).boundary_next_len,
                0 as ::core::ffi::c_int,
            )
            .is_null()
        {
            *end = 1 as ::core::ffi::c_int;
        }
    } else {
        max = (*self_0).bytes_in_buffer as size_t;
    }
    len = if max < bytes.wrapping_sub(1 as size_t) {
        max
    } else {
        bytes.wrapping_sub(1 as size_t)
    };
    if php_zend_type_core::value_is_positive(len) {
        memcpy(
            buf as *mut ::core::ffi::c_void,
            (*self_0).buf_begin as *const ::core::ffi::c_void,
            len,
        );
        *buf.offset(len as isize) = 0 as ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_present(bound.is_null())
            && php_zend_type_core::value_is_positive(len)
            && *buf.offset(len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                == '\r' as i32
        {
            len = len.wrapping_sub(1);
            *buf.offset(len as isize) = 0 as ::core::ffi::c_char;
        }
        (*self_0).bytes_in_buffer -= len as ::core::ffi::c_int;
        (*self_0).buf_begin = (*self_0).buf_begin.offset(len as isize);
    }
    return len;
}
unsafe extern "C" fn multipart_buffer_read_body(
    mut self_0: *mut multipart_buffer,
    mut len: *mut size_t,
) -> *mut ::core::ffi::c_char {
    let mut buf: [::core::ffi::c_char; 5120] = [0; 5120];
    let mut out: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut total_bytes: size_t = 0 as size_t;
    let mut read_bytes: size_t = 0 as size_t;
    loop {
        read_bytes = multipart_buffer_read(
            self_0,
            &raw mut buf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 5120]>() as size_t,
            ::core::ptr::null_mut::<::core::ffi::c_int>(),
        );
        if !(php_zend_type_core::value_is_nonzero(read_bytes)) {
            break;
        }
        let mut new_out: *mut ::core::ffi::c_char = (if 1 as ::core::ffi::c_int != 0 {
            _safe_ferealloc(
                out as *mut ::core::ffi::c_void,
                1 as size_t,
                total_bytes,
                read_bytes.wrapping_add(1 as size_t),
            )
        } else {
            _safe_erealloc(
                out as *mut ::core::ffi::c_void,
                1 as size_t,
                total_bytes,
                read_bytes.wrapping_add(1 as size_t),
            )
        }) as *mut ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(new_out.is_null()) {
            break;
        }
        out = new_out;
        memcpy(
            out.offset(total_bytes as isize) as *mut ::core::ffi::c_void,
            &raw mut buf as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            read_bytes,
        );
        total_bytes = total_bytes.wrapping_add(read_bytes);
    }
    if php_zend_type_core::ptr_is_present(out.is_null()) {
        *out.offset(total_bytes as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
    *len = total_bytes;
    return out;
}
#[no_mangle]
pub unsafe extern "C" fn rfc1867_post_handler(
    mut content_type_dup: *mut ::core::ffi::c_char,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut current_block: u64;
    let mut boundary: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut boundary_end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut start_arr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut array_index: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut lbuf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut abuf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut temp_filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut boundary_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut cancel_upload: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut is_arr_upload: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut array_len: size_t = 0 as size_t;
    let mut total_bytes: int64_t = 0 as int64_t;
    let mut max_file_size: int64_t = 0 as int64_t;
    let mut skip_upload: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut anonymous_index: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut mbuff: *mut multipart_buffer = ::core::ptr::null_mut::<multipart_buffer>();
    let mut array_ptr: *mut zval = arg as *mut zval;
    let mut throw_exceptions: bool = sapi_globals.request_parse_body_context.throw_exceptions;
    let mut fd: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut header: zend_llist = _zend_llist {
        head: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
        tail: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
        count: 0,
        size: 0,
        dtor: None,
        persistent: 0,
        traverse_ptr: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
    };
    let mut event_extra_data: *mut ::core::ffi::c_void = NULL_1;
    let mut llen: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut upload_cnt: zend_long = if sapi_globals.request_parse_body_context.options_cache
        [REQUEST_PARSE_BODY_OPTION_max_file_uploads as ::core::ffi::c_int as usize]
        .set as ::core::ffi::c_int
        != 0
    {
        sapi_globals.request_parse_body_context.options_cache
            [REQUEST_PARSE_BODY_OPTION_max_file_uploads as ::core::ffi::c_int as usize]
            .value
    } else {
        zend_ini_long(
            b"max_file_uploads\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"max_file_uploads\0" as *const u8 as *const ::core::ffi::c_char),
            0 as ::core::ffi::c_int,
        )
    };
    let mut body_parts_cnt: zend_long = if sapi_globals.request_parse_body_context.options_cache
        [REQUEST_PARSE_BODY_OPTION_max_multipart_body_parts as ::core::ffi::c_int as usize]
        .set as ::core::ffi::c_int
        != 0
    {
        sapi_globals.request_parse_body_context.options_cache
            [REQUEST_PARSE_BODY_OPTION_max_multipart_body_parts as ::core::ffi::c_int as usize]
            .value
    } else {
        zend_ini_long(
            b"max_multipart_body_parts\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"max_multipart_body_parts\0" as *const u8 as *const ::core::ffi::c_char),
            0 as ::core::ffi::c_int,
        )
    };
    let mut post_max_size: zend_long = if sapi_globals.request_parse_body_context.options_cache
        [REQUEST_PARSE_BODY_OPTION_post_max_size as ::core::ffi::c_int as usize]
        .set as ::core::ffi::c_int
        != 0
    {
        sapi_globals.request_parse_body_context.options_cache
            [REQUEST_PARSE_BODY_OPTION_post_max_size as ::core::ffi::c_int as usize]
            .value
    } else {
        sapi_globals.post_max_size
    };
    let mut max_input_vars: zend_long = if sapi_globals.request_parse_body_context.options_cache
        [REQUEST_PARSE_BODY_OPTION_max_input_vars as ::core::ffi::c_int as usize]
        .set as ::core::ffi::c_int
        != 0
    {
        sapi_globals.request_parse_body_context.options_cache
            [REQUEST_PARSE_BODY_OPTION_max_input_vars as ::core::ffi::c_int as usize]
            .value
    } else {
        core_globals.max_input_vars
    };
    let mut upload_max_filesize: zend_long = if sapi_globals
        .request_parse_body_context
        .options_cache[REQUEST_PARSE_BODY_OPTION_upload_max_filesize as ::core::ffi::c_int as usize]
        .set as ::core::ffi::c_int
        != 0
    {
        sapi_globals.request_parse_body_context.options_cache
            [REQUEST_PARSE_BODY_OPTION_upload_max_filesize as ::core::ffi::c_int as usize]
            .value
    } else {
        core_globals.upload_max_filesize
    };
    let mut internal_encoding: *const zend_encoding = zend_multibyte_get_internal_encoding();
    let mut getword: php_rfc1867_getword_t = None;
    let mut getword_conf: php_rfc1867_getword_conf_t = None;
    let mut _basename: php_rfc1867_basename_t = None;
    let mut count: zend_long = 0 as zend_long;
    if php_rfc1867_encoding_translation.expect("non-null function pointer")() != 0
        && php_zend_type_core::ptr_is_present(internal_encoding.is_null())
    {
        getword = php_rfc1867_getword;
        getword_conf = php_rfc1867_getword_conf;
        _basename = php_rfc1867_basename;
    } else {
        getword = Some(
            php_ap_getword
                as unsafe extern "C" fn(
                    *const zend_encoding,
                    *mut *mut ::core::ffi::c_char,
                    ::core::ffi::c_char,
                ) -> *mut ::core::ffi::c_char,
        ) as php_rfc1867_getword_t;
        getword_conf = Some(
            php_ap_getword_conf
                as unsafe extern "C" fn(
                    *const zend_encoding,
                    *mut ::core::ffi::c_char,
                ) -> *mut ::core::ffi::c_char,
        ) as php_rfc1867_getword_conf_t;
        _basename = Some(
            php_ap_basename
                as unsafe extern "C" fn(
                    *const zend_encoding,
                    *mut ::core::ffi::c_char,
                ) -> *mut ::core::ffi::c_char,
        ) as php_rfc1867_basename_t;
    }
    if php_zend_type_core::value_is_positive(post_max_size) && sapi_globals.request_info.content_length > post_max_size {
        if throw_exceptions {
            zend_throw_exception_ex(
                zend_ce_request_parse_body_exception,
                0 as zend_long,
                b"POST Content-Length of %ld bytes exceeds the limit of %ld bytes\0" as *const u8
                    as *const ::core::ffi::c_char,
                sapi_globals.request_info.content_length,
                post_max_size,
            );
        } else {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"POST Content-Length of %ld bytes exceeds the limit of %ld bytes\0" as *const u8
                    as *const ::core::ffi::c_char,
                sapi_globals.request_info.content_length,
                post_max_size,
            );
        }
        return;
    }
    if php_zend_type_core::value_is_negative(body_parts_cnt) {
        body_parts_cnt = max_input_vars + upload_cnt;
    }
    let mut body_parts_limit: ::core::ffi::c_int = body_parts_cnt as ::core::ffi::c_int;
    boundary = strstr(
        content_type_dup,
        b"boundary\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent(boundary.is_null()) {
        let mut content_type_len: ::core::ffi::c_int =
            strlen(content_type_dup) as ::core::ffi::c_int;
        let mut content_type_lcase: *mut ::core::ffi::c_char =
            _estrndup(content_type_dup, content_type_len as size_t);
        zend_str_tolower(content_type_lcase, content_type_len as size_t);
        boundary = strstr(
            content_type_lcase,
            b"boundary\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(boundary.is_null()) {
            boundary = content_type_dup
                .offset(boundary.offset_from(content_type_lcase) as ::core::ffi::c_long as isize);
        }
        _efree(content_type_lcase as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_absent(boundary.is_null()) || {
        boundary = strchr(boundary, '=' as i32);
        php_zend_type_core::ptr_is_absent(boundary.is_null())
    } {
        if throw_exceptions {
            zend_throw_exception_ex(
                zend_ce_request_parse_body_exception,
                0 as zend_long,
                b"Missing boundary in multipart/form-data POST data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Missing boundary in multipart/form-data POST data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return;
    }
    boundary = boundary.offset(1);
    boundary_len = strlen(boundary) as ::core::ffi::c_int;
    if *boundary.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '"' as i32 {
        boundary = boundary.offset(1);
        boundary_end = strchr(boundary, '"' as i32);
        if php_zend_type_core::ptr_is_absent(boundary_end.is_null()) {
            if throw_exceptions {
                zend_throw_exception_ex(
                    zend_ce_request_parse_body_exception,
                    0 as zend_long,
                    b"Invalid boundary in multipart/form-data POST data\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            } else {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Invalid boundary in multipart/form-data POST data\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            return;
        }
    } else {
        boundary_end = strpbrk(boundary, b",;\0" as *const u8 as *const ::core::ffi::c_char);
    }
    if php_zend_type_core::ptr_is_present(boundary_end.is_null()) {
        *boundary_end.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
        boundary_len =
            boundary_end.offset_from(boundary) as ::core::ffi::c_long as ::core::ffi::c_int;
    }
    if boundary_len as size_t
        > (FILLUNIT as size_t).wrapping_sub(strlen(
            b"\r\n--\0" as *const u8 as *const ::core::ffi::c_char,
        ))
    {
        sapi_module.sapi_error.expect("non-null function pointer")(
            E_WARNING,
            b"Boundary too large in multipart/form-data POST data\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    mbuff = multipart_buffer_new(boundary, boundary_len);
    _zend_hash_init(
        &raw mut core_globals.rfc1867_protected_variables,
        8 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    if php_zend_type_core::ptr_is_absent(sapi_globals.rfc1867_uploaded_files.is_null()) {
        sapi_globals.rfc1867_uploaded_files = (if 0 != 0 {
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
            sapi_globals.rfc1867_uploaded_files,
            8 as uint32_t,
            Some(free_filename as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
    }
    if zval_get_type(
        (&raw mut core_globals.http_globals as *mut zval).offset(5 as ::core::ffi::c_int as isize)
            as *mut zval,
    ) as ::core::ffi::c_int
        != IS_ARRAY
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
        let mut __z: *mut zval = (&raw mut core_globals.http_globals as *mut zval)
            .offset(5 as ::core::ffi::c_int as isize) as *mut zval;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    }
    zend_llist_init(
        &raw mut header,
        ::core::mem::size_of::<mime_header_entry>() as size_t,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut mime_header_entry) -> ()>,
            llist_dtor_func_t,
        >(Some(
            php_free_hdr_entry as unsafe extern "C" fn(*mut mime_header_entry) -> (),
        )),
        0 as ::core::ffi::c_uchar,
    );
    if php_rfc1867_callback.is_some() {
        let mut event_start: multipart_event_start = _multipart_event_start { content_length: 0 };
        event_start.content_length = sapi_globals.request_info.content_length as size_t;
        if php_rfc1867_callback.expect("non-null function pointer")(
            MULTIPART_EVENT_START as ::core::ffi::c_uint,
            &raw mut event_start as *mut ::core::ffi::c_void,
            &raw mut event_extra_data,
        ) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            current_block = 3918111823007403713;
        } else if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            current_block = 3918111823007403713;
        } else {
            current_block = 5854763015135596753;
        }
    } else {
        current_block = 5854763015135596753;
    }
    loop {
        match current_block {
            3918111823007403713 => {
                if php_zend_type_core::value_is_positive(post_max_size) && sapi_globals.read_post_bytes > post_max_size {
                    sapi_module.sapi_error.expect("non-null function pointer")(
                        E_WARNING,
                        b"Actual POST length does not match Content-Length, and exceeds %ld bytes\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        post_max_size,
                    );
                }
                break;
            }
            _ => {
                if !(multipart_buffer_eof(mbuff) == 0) {
                    current_block = 3918111823007403713;
                    continue;
                }
                let mut buff: [::core::ffi::c_char; 5120] = [0; 5120];
                let mut cd: *mut ::core::ffi::c_char =
                    ::core::ptr::null_mut::<::core::ffi::c_char>();
                let mut param: *mut ::core::ffi::c_char =
                    ::core::ptr::null_mut::<::core::ffi::c_char>();
                let mut filename: *mut ::core::ffi::c_char =
                    ::core::ptr::null_mut::<::core::ffi::c_char>();
                let mut tmp: *mut ::core::ffi::c_char =
                    ::core::ptr::null_mut::<::core::ffi::c_char>();
                let mut blen: size_t = 0 as size_t;
                let mut wlen: size_t = 0 as size_t;
                let mut offset: zend_off_t = 0;
                zend_llist_clean(&raw mut header);
                if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                    != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    current_block = 3918111823007403713;
                    continue;
                }
                if multipart_buffer_headers(mbuff, &raw mut header) == 0 {
                    current_block = 3918111823007403713;
                    continue;
                }
                cd = php_mime_get_hdr_value(
                    header,
                    b"Content-Disposition\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                );
                if php_zend_type_core::ptr_is_absent(cd.is_null()) {
                    current_block = 5854763015135596753;
                    continue;
                }
                let mut pair: *mut ::core::ffi::c_char =
                    ::core::ptr::null_mut::<::core::ffi::c_char>();
                let mut end: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                body_parts_cnt -= 1;
                if php_zend_type_core::value_is_negative(body_parts_cnt) {
                    if throw_exceptions {
                        zend_throw_exception_ex(
                            zend_ce_request_parse_body_exception,
                            0 as zend_long,
                            b"Multipart body parts limit exceeded %d. To increase the limit change max_multipart_body_parts in php.ini.\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            body_parts_limit,
                        );
                    } else {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Multipart body parts limit exceeded %d. To increase the limit change max_multipart_body_parts in php.ini.\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            body_parts_limit,
                        );
                    }
                    current_block = 3918111823007403713;
                } else {
                    while *(*__ctype_b_loc())
                        .offset(*cd as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int
                        & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int
                        != 0
                    {
                        cd = cd.offset(1);
                    }
                    while php_zend_type_core::value_is_nonzero(*cd as ::core::ffi::c_int) && {
                        pair = getword.expect("non-null function pointer")(
                            (*mbuff).input_encoding,
                            &raw mut cd,
                            ';' as i32 as ::core::ffi::c_char,
                        );
                        php_zend_type_core::ptr_is_present(pair.is_null())
                    } {
                        let mut key: *mut ::core::ffi::c_char =
                            ::core::ptr::null_mut::<::core::ffi::c_char>();
                        let mut word: *mut ::core::ffi::c_char = pair;
                        if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            _efree(word as *mut ::core::ffi::c_void);
                            break;
                        } else {
                            while *(*__ctype_b_loc())
                                .offset(*cd as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int
                                & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                                    as ::core::ffi::c_int
                                != 0
                            {
                                cd = cd.offset(1);
                            }
                            if !strchr(pair, '=' as i32).is_null() {
                                key = getword.expect("non-null function pointer")(
                                    (*mbuff).input_encoding,
                                    &raw mut pair,
                                    '=' as i32 as ::core::ffi::c_char,
                                );
                                if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                                    != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint)
                                    as ::core::ffi::c_int
                                    as ::core::ffi::c_long
                                    != 0
                                {
                                    _efree(word as *mut ::core::ffi::c_void);
                                    _efree(key as *mut ::core::ffi::c_void);
                                    break;
                                } else {
                                    if strcasecmp(
                                        key,
                                        b"name\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) == 0
                                    {
                                        if php_zend_type_core::ptr_is_present(param.is_null()) {
                                            _efree(param as *mut ::core::ffi::c_void);
                                        }
                                        param = getword_conf.expect("non-null function pointer")(
                                            (*mbuff).input_encoding,
                                            pair,
                                        );
                                        if php_zend_type_core::ptr_is_present((*mbuff).input_encoding.is_null())
                                            && php_zend_type_core::ptr_is_present(internal_encoding.is_null())
                                        {
                                            let mut new_param: *mut ::core::ffi::c_uchar =
                                                ::core::ptr::null_mut::<::core::ffi::c_uchar>();
                                            let mut new_param_len: size_t = 0;
                                            if -(1 as ::core::ffi::c_int) as size_t
                                                != zend_multibyte_encoding_converter(
                                                    &raw mut new_param,
                                                    &raw mut new_param_len,
                                                    param as *mut ::core::ffi::c_uchar,
                                                    strlen(param),
                                                    internal_encoding,
                                                    (*mbuff).input_encoding,
                                                )
                                            {
                                                _efree(param as *mut ::core::ffi::c_void);
                                                param = new_param as *mut ::core::ffi::c_char;
                                            }
                                        }
                                    } else if strcasecmp(
                                        key,
                                        b"filename\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) == 0
                                    {
                                        if php_zend_type_core::ptr_is_present(filename.is_null()) {
                                            _efree(filename as *mut ::core::ffi::c_void);
                                        }
                                        filename = getword_conf.expect("non-null function pointer")(
                                            (*mbuff).input_encoding,
                                            pair,
                                        );
                                        if php_zend_type_core::ptr_is_present((*mbuff).input_encoding.is_null())
                                            && php_zend_type_core::ptr_is_present(internal_encoding.is_null())
                                        {
                                            let mut new_filename: *mut ::core::ffi::c_uchar =
                                                ::core::ptr::null_mut::<::core::ffi::c_uchar>();
                                            let mut new_filename_len: size_t = 0;
                                            if -(1 as ::core::ffi::c_int) as size_t
                                                != zend_multibyte_encoding_converter(
                                                    &raw mut new_filename,
                                                    &raw mut new_filename_len,
                                                    filename as *mut ::core::ffi::c_uchar,
                                                    strlen(filename),
                                                    internal_encoding,
                                                    (*mbuff).input_encoding,
                                                )
                                            {
                                                _efree(filename as *mut ::core::ffi::c_void);
                                                filename = new_filename as *mut ::core::ffi::c_char;
                                            }
                                        }
                                    }
                                    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                                        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                                            as ::core::ffi::c_uint)
                                        as ::core::ffi::c_int
                                        as ::core::ffi::c_long
                                        != 0
                                    {
                                        _efree(word as *mut ::core::ffi::c_void);
                                        _efree(key as *mut ::core::ffi::c_void);
                                        break;
                                    }
                                }
                            }
                            if php_zend_type_core::ptr_is_present(key.is_null()) {
                                _efree(key as *mut ::core::ffi::c_void);
                            }
                            _efree(word as *mut ::core::ffi::c_void);
                        }
                    }
                    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        if php_zend_type_core::ptr_is_present(filename.is_null()) {
                            _efree(filename as *mut ::core::ffi::c_void);
                        }
                        if php_zend_type_core::ptr_is_present(param.is_null()) {
                            _efree(param as *mut ::core::ffi::c_void);
                        }
                        current_block = 3918111823007403713;
                    } else if php_zend_type_core::ptr_is_absent(filename.is_null()) && php_zend_type_core::ptr_is_present(param.is_null()) {
                        let mut value_len: size_t = 0;
                        let mut value: *mut ::core::ffi::c_char =
                            multipart_buffer_read_body(mbuff, &raw mut value_len);
                        let mut new_val_len: size_t = 0;
                        if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            if php_zend_type_core::ptr_is_present(value.is_null()) {
                                _efree(value as *mut ::core::ffi::c_void);
                            }
                            _efree(param as *mut ::core::ffi::c_void);
                            current_block = 3918111823007403713;
                        } else {
                            if php_zend_type_core::ptr_is_absent(value.is_null()) {
                                value = _estrdup(b"\0" as *const u8 as *const ::core::ffi::c_char);
                                value_len = 0 as size_t;
                            }
                            if php_zend_type_core::ptr_is_present((*mbuff).input_encoding.is_null()) && php_zend_type_core::ptr_is_present(internal_encoding.is_null()) {
                                let mut new_value: *mut ::core::ffi::c_uchar =
                                    ::core::ptr::null_mut::<::core::ffi::c_uchar>();
                                let mut new_value_len: size_t = 0;
                                if -(1 as ::core::ffi::c_int) as size_t
                                    != zend_multibyte_encoding_converter(
                                        &raw mut new_value,
                                        &raw mut new_value_len,
                                        value as *mut ::core::ffi::c_uchar,
                                        value_len,
                                        internal_encoding,
                                        (*mbuff).input_encoding,
                                    )
                                {
                                    _efree(value as *mut ::core::ffi::c_void);
                                    value = new_value as *mut ::core::ffi::c_char;
                                    value_len = new_value_len;
                                }
                            }
                            count += 1;
                            if count <= max_input_vars
                                && sapi_module.input_filter.expect("non-null function pointer")(
                                    PARSE_POST,
                                    param,
                                    &raw mut value,
                                    value_len,
                                    &raw mut new_val_len,
                                ) != 0
                            {
                                if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                                    != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint)
                                    as ::core::ffi::c_int
                                    as ::core::ffi::c_long
                                    != 0
                                {
                                    _efree(param as *mut ::core::ffi::c_void);
                                    _efree(value as *mut ::core::ffi::c_void);
                                    current_block = 3918111823007403713;
                                    continue;
                                } else {
                                    if php_rfc1867_callback.is_some() {
                                        let mut event_formdata: multipart_event_formdata =
                                            _multipart_event_formdata {
                                                post_bytes_processed: 0,
                                                name: ::core::ptr::null_mut::<::core::ffi::c_char>(
                                                ),
                                                value: ::core::ptr::null_mut::<
                                                    *mut ::core::ffi::c_char,
                                                >(
                                                ),
                                                length: 0,
                                                newlength: ::core::ptr::null_mut::<size_t>(),
                                            };
                                        let mut newlength: size_t = new_val_len;
                                        event_formdata.post_bytes_processed =
                                            sapi_globals.read_post_bytes as size_t;
                                        event_formdata.name = param;
                                        event_formdata.value = &raw mut value;
                                        event_formdata.length = new_val_len;
                                        event_formdata.newlength = &raw mut newlength;
                                        if php_rfc1867_callback.expect("non-null function pointer")(
                                            MULTIPART_EVENT_FORMDATA as ::core::ffi::c_uint,
                                            &raw mut event_formdata as *mut ::core::ffi::c_void,
                                            &raw mut event_extra_data,
                                        )
                                            as ::core::ffi::c_int
                                            == FAILURE as ::core::ffi::c_int
                                        {
                                            _efree(param as *mut ::core::ffi::c_void);
                                            _efree(value as *mut ::core::ffi::c_void);
                                            current_block = 5854763015135596753;
                                            continue;
                                        } else if (executor_globals.delayed_oom.state
                                            as ::core::ffi::c_uint
                                            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                                                as ::core::ffi::c_uint)
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _efree(param as *mut ::core::ffi::c_void);
                                            _efree(value as *mut ::core::ffi::c_void);
                                            current_block = 3918111823007403713;
                                            continue;
                                        } else {
                                            new_val_len = newlength;
                                        }
                                    }
                                    if !safe_php_register_variable(
                                        param,
                                        value,
                                        new_val_len,
                                        array_ptr,
                                        0 as ::core::ffi::c_int != 0,
                                    ) {
                                        _efree(param as *mut ::core::ffi::c_void);
                                        _efree(value as *mut ::core::ffi::c_void);
                                        current_block = 3918111823007403713;
                                        continue;
                                    }
                                }
                            } else {
                                if count == max_input_vars + 1 as zend_long {
                                    if throw_exceptions {
                                        zend_throw_exception_ex(
                                            zend_ce_request_parse_body_exception,
                                            0 as zend_long,
                                            b"Input variables exceeded %ld. To increase the limit change max_input_vars in php.ini.\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            max_input_vars,
                                        );
                                    } else {
                                        php_error_docref(
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                            E_WARNING,
                                            b"Input variables exceeded %ld. To increase the limit change max_input_vars in php.ini.\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            max_input_vars,
                                        );
                                    }
                                }
                                if php_rfc1867_callback.is_some() {
                                    let mut event_formdata_0: multipart_event_formdata =
                                        _multipart_event_formdata {
                                            post_bytes_processed: 0,
                                            name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                            value: ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(
                                            ),
                                            length: 0,
                                            newlength: ::core::ptr::null_mut::<size_t>(),
                                        };
                                    event_formdata_0.post_bytes_processed =
                                        sapi_globals.read_post_bytes as size_t;
                                    event_formdata_0.name = param;
                                    event_formdata_0.value = &raw mut value;
                                    event_formdata_0.length = value_len;
                                    event_formdata_0.newlength = ::core::ptr::null_mut::<size_t>();
                                    php_rfc1867_callback.expect("non-null function pointer")(
                                        MULTIPART_EVENT_FORMDATA as ::core::ffi::c_uint,
                                        &raw mut event_formdata_0 as *mut ::core::ffi::c_void,
                                        &raw mut event_extra_data,
                                    );
                                    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                                        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                                            as ::core::ffi::c_uint)
                                        as ::core::ffi::c_int
                                        as ::core::ffi::c_long
                                        != 0
                                    {
                                        _efree(param as *mut ::core::ffi::c_void);
                                        _efree(value as *mut ::core::ffi::c_void);
                                        current_block = 3918111823007403713;
                                        continue;
                                    }
                                }
                            }
                            if strcasecmp(
                                param,
                                b"MAX_FILE_SIZE\0" as *const u8 as *const ::core::ffi::c_char,
                            ) == 0
                            {
                                max_file_size = strtoll(
                                    value,
                                    ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                                    10 as ::core::ffi::c_int,
                                ) as int64_t;
                            }
                            _efree(param as *mut ::core::ffi::c_void);
                            _efree(value as *mut ::core::ffi::c_void);
                            current_block = 5854763015135596753;
                        }
                    } else {
                        if !core_globals.file_uploads {
                            skip_upload = 1 as ::core::ffi::c_int;
                        } else if php_zend_type_core::value_is_nonpositive(upload_cnt) {
                            skip_upload = 1 as ::core::ffi::c_int;
                            if php_zend_type_core::value_is_zero(upload_cnt) {
                                upload_cnt -= 1;
                                if throw_exceptions {
                                    zend_throw_exception_ex(
                                        zend_ce_request_parse_body_exception,
                                        0 as zend_long,
                                        b"Maximum number of allowable file uploads has been exceeded\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                } else {
                                    php_error_docref(
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                        E_WARNING,
                                        b"Maximum number of allowable file uploads has been exceeded\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            }
                        }
                        if php_zend_type_core::ptr_is_absent(param.is_null()) && php_zend_type_core::ptr_is_absent(filename.is_null()) {
                            if throw_exceptions {
                                zend_throw_exception_ex(
                                    zend_ce_request_parse_body_exception,
                                    0 as zend_long,
                                    b"File Upload Mime headers garbled\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                            } else {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"File Upload Mime headers garbled\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                            }
                            current_block = 3918111823007403713;
                        } else {
                            if php_zend_type_core::ptr_is_absent(param.is_null()) {
                                param = (if 0 != 0 {
                                    if 33 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
                                        _emalloc_8()
                                    } else if 33 as ::core::ffi::c_int <= 16 as ::core::ffi::c_int {
                                        _emalloc_16()
                                    } else if 33 as ::core::ffi::c_int <= 24 as ::core::ffi::c_int {
                                        _emalloc_24()
                                    } else if 33 as ::core::ffi::c_int <= 32 as ::core::ffi::c_int {
                                        _emalloc_32()
                                    } else if 33 as ::core::ffi::c_int <= 40 as ::core::ffi::c_int {
                                        _emalloc_40()
                                    } else if 33 as ::core::ffi::c_int <= 48 as ::core::ffi::c_int {
                                        _emalloc_48()
                                    } else if 33 as ::core::ffi::c_int <= 56 as ::core::ffi::c_int {
                                        _emalloc_56()
                                    } else if 33 as ::core::ffi::c_int <= 64 as ::core::ffi::c_int {
                                        _emalloc_64()
                                    } else if 33 as ::core::ffi::c_int <= 80 as ::core::ffi::c_int {
                                        _emalloc_80()
                                    } else if 33 as ::core::ffi::c_int <= 96 as ::core::ffi::c_int {
                                        _emalloc_96()
                                    } else if 33 as ::core::ffi::c_int <= 112 as ::core::ffi::c_int
                                    {
                                        _emalloc_112()
                                    } else if 33 as ::core::ffi::c_int <= 128 as ::core::ffi::c_int
                                    {
                                        _emalloc_128()
                                    } else if 33 as ::core::ffi::c_int <= 160 as ::core::ffi::c_int
                                    {
                                        _emalloc_160()
                                    } else if 33 as ::core::ffi::c_int <= 192 as ::core::ffi::c_int
                                    {
                                        _emalloc_192()
                                    } else if 33 as ::core::ffi::c_int <= 224 as ::core::ffi::c_int
                                    {
                                        _emalloc_224()
                                    } else if 33 as ::core::ffi::c_int <= 256 as ::core::ffi::c_int
                                    {
                                        _emalloc_256()
                                    } else if 33 as ::core::ffi::c_int <= 320 as ::core::ffi::c_int
                                    {
                                        _emalloc_320()
                                    } else if 33 as ::core::ffi::c_int <= 384 as ::core::ffi::c_int
                                    {
                                        _emalloc_384()
                                    } else if 33 as ::core::ffi::c_int <= 448 as ::core::ffi::c_int
                                    {
                                        _emalloc_448()
                                    } else if 33 as ::core::ffi::c_int <= 512 as ::core::ffi::c_int
                                    {
                                        _emalloc_512()
                                    } else if 33 as ::core::ffi::c_int <= 640 as ::core::ffi::c_int
                                    {
                                        _emalloc_640()
                                    } else if 33 as ::core::ffi::c_int <= 768 as ::core::ffi::c_int
                                    {
                                        _emalloc_768()
                                    } else if 33 as ::core::ffi::c_int <= 896 as ::core::ffi::c_int
                                    {
                                        _emalloc_896()
                                    } else if 33 as ::core::ffi::c_int <= 1024 as ::core::ffi::c_int
                                    {
                                        _emalloc_1024()
                                    } else if 33 as ::core::ffi::c_int <= 1280 as ::core::ffi::c_int
                                    {
                                        _emalloc_1280()
                                    } else if 33 as ::core::ffi::c_int <= 1536 as ::core::ffi::c_int
                                    {
                                        _emalloc_1536()
                                    } else if 33 as ::core::ffi::c_int <= 1792 as ::core::ffi::c_int
                                    {
                                        _emalloc_1792()
                                    } else if 33 as ::core::ffi::c_int <= 2048 as ::core::ffi::c_int
                                    {
                                        _emalloc_2048()
                                    } else if 33 as ::core::ffi::c_int <= 2560 as ::core::ffi::c_int
                                    {
                                        _emalloc_2560()
                                    } else if 33 as ::core::ffi::c_int <= 3072 as ::core::ffi::c_int
                                    {
                                        _emalloc_3072()
                                    } else if 33 as size_t <= ZEND_MM_MAX_LARGE_SIZE {
                                        _emalloc_large(33 as size_t)
                                    } else {
                                        _emalloc_huge(33 as size_t)
                                    }
                                } else {
                                    _emalloc(33 as size_t)
                                })
                                    as *mut ::core::ffi::c_char;
                                let fresh0 = anonymous_index;
                                anonymous_index = anonymous_index + 1;
                                ap_php_snprintf(
                                    param,
                                    MAX_SIZE_ANONNAME as size_t,
                                    b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                                    fresh0,
                                );
                            }
                            if php_zend_type_core::value_is_zero(skip_upload) {
                                let mut c: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
                                tmp = param;
                                while *tmp != 0 {
                                    if *tmp as ::core::ffi::c_int == '[' as i32 {
                                        c += 1;
                                    } else if *tmp as ::core::ffi::c_int == ']' as i32 {
                                        c -= 1;
                                        if *tmp.offset(1 as ::core::ffi::c_int as isize)
                                            as ::core::ffi::c_int
                                            != 0
                                            && *tmp.offset(1 as ::core::ffi::c_int as isize)
                                                as ::core::ffi::c_int
                                                != '[' as i32
                                        {
                                            skip_upload = 1 as ::core::ffi::c_int;
                                            break;
                                        }
                                    }
                                    if c < 0 as ::core::ffi::c_long {
                                        skip_upload = 1 as ::core::ffi::c_int;
                                        break;
                                    } else {
                                        tmp = tmp.offset(1);
                                    }
                                }
                                if c != 0 as ::core::ffi::c_long {
                                    skip_upload = 1 as ::core::ffi::c_int;
                                }
                            }
                            cancel_upload = 0 as ::core::ffi::c_int;
                            total_bytes = cancel_upload as int64_t;
                            temp_filename = ::core::ptr::null_mut::<zend_string>();
                            fd = -(1 as ::core::ffi::c_int);
                            if php_zend_type_core::value_is_zero(skip_upload) && php_rfc1867_callback.is_some() {
                                let mut event_file_start: multipart_event_file_start =
                                    _multipart_event_file_start {
                                        post_bytes_processed: 0,
                                        name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                        filename: ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(
                                        ),
                                    };
                                event_file_start.post_bytes_processed =
                                    sapi_globals.read_post_bytes as size_t;
                                event_file_start.name = param;
                                event_file_start.filename = &raw mut filename;
                                if php_rfc1867_callback.expect("non-null function pointer")(
                                    MULTIPART_EVENT_FILE_START as ::core::ffi::c_uint,
                                    &raw mut event_file_start as *mut ::core::ffi::c_void,
                                    &raw mut event_extra_data,
                                ) as ::core::ffi::c_int
                                    == FAILURE as ::core::ffi::c_int
                                {
                                    temp_filename = ::core::ptr::null_mut::<zend_string>();
                                    _efree(param as *mut ::core::ffi::c_void);
                                    _efree(filename as *mut ::core::ffi::c_void);
                                    current_block = 5854763015135596753;
                                    continue;
                                } else if (executor_globals.delayed_oom.state
                                    as ::core::ffi::c_uint
                                    != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint)
                                    as ::core::ffi::c_int
                                    as ::core::ffi::c_long
                                    != 0
                                {
                                    _efree(param as *mut ::core::ffi::c_void);
                                    _efree(filename as *mut ::core::ffi::c_void);
                                    current_block = 3918111823007403713;
                                    continue;
                                }
                            }
                            if php_zend_type_core::value_is_nonzero(skip_upload) {
                                _efree(param as *mut ::core::ffi::c_void);
                                _efree(filename as *mut ::core::ffi::c_void);
                                current_block = 5854763015135596753;
                            } else {
                                if *filename.offset(0 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_int
                                    == '\0' as i32
                                {
                                    cancel_upload = PHP_UPLOAD_ERROR_D;
                                }
                                offset = 0 as zend_off_t;
                                end = 0 as ::core::ffi::c_int;
                                if php_zend_type_core::value_is_zero(cancel_upload) {
                                    blen = multipart_buffer_read(
                                        mbuff,
                                        &raw mut buff as *mut ::core::ffi::c_char,
                                        ::core::mem::size_of::<[::core::ffi::c_char; 5120]>()
                                            as size_t,
                                        &raw mut end,
                                    );
                                    fd = php_open_temporary_fd_ex(
                                        core_globals.upload_tmp_dir,
                                        b"php\0" as *const u8 as *const ::core::ffi::c_char,
                                        &raw mut temp_filename,
                                        PHP_TMP_FILE_OPEN_BASEDIR_CHECK_ON_FALLBACK as uint32_t,
                                    );
                                    upload_cnt -= 1;
                                    if fd == -(1 as ::core::ffi::c_int) {
                                        if throw_exceptions {
                                            zend_throw_exception_ex(
                                                zend_ce_request_parse_body_exception,
                                                0 as zend_long,
                                                b"File upload error - unable to create a temporary file\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                        } else {
                                            php_error_docref(
                                                ::core::ptr::null::<::core::ffi::c_char>(),
                                                E_WARNING,
                                                b"File upload error - unable to create a temporary file\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                        }
                                        cancel_upload = PHP_UPLOAD_ERROR_E;
                                    }
                                }
                                while php_zend_type_core::value_is_zero(cancel_upload) && php_zend_type_core::value_is_positive(blen) {
                                    if php_rfc1867_callback.is_some() {
                                        let mut event_file_data: multipart_event_file_data =
                                            _multipart_event_file_data {
                                                post_bytes_processed: 0,
                                                offset: 0,
                                                data: ::core::ptr::null_mut::<::core::ffi::c_char>(
                                                ),
                                                length: 0,
                                                newlength: ::core::ptr::null_mut::<size_t>(),
                                            };
                                        event_file_data.post_bytes_processed =
                                            sapi_globals.read_post_bytes as size_t;
                                        event_file_data.offset = offset;
                                        event_file_data.data =
                                            &raw mut buff as *mut ::core::ffi::c_char;
                                        event_file_data.length = blen;
                                        event_file_data.newlength = &raw mut blen;
                                        if php_rfc1867_callback.expect("non-null function pointer")(
                                            MULTIPART_EVENT_FILE_DATA as ::core::ffi::c_uint,
                                            &raw mut event_file_data as *mut ::core::ffi::c_void,
                                            &raw mut event_extra_data,
                                        )
                                            as ::core::ffi::c_int
                                            == FAILURE as ::core::ffi::c_int
                                        {
                                            cancel_upload = PHP_UPLOAD_ERROR_X;
                                            continue;
                                        } else if (executor_globals.delayed_oom.state
                                            as ::core::ffi::c_uint
                                            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                                                as ::core::ffi::c_uint)
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            cancel_upload = PHP_UPLOAD_ERROR_X;
                                            continue;
                                        }
                                    }
                                    if php_zend_type_core::value_is_positive(upload_max_filesize)
                                        && (total_bytes as size_t).wrapping_add(blen) as zend_long
                                            > upload_max_filesize
                                    {
                                        cancel_upload = PHP_UPLOAD_ERROR_A;
                                    } else if php_zend_type_core::value_is_nonzero(max_file_size)
                                        && (total_bytes as size_t).wrapping_add(blen) as zend_long
                                            > max_file_size
                                    {
                                        cancel_upload = PHP_UPLOAD_ERROR_B;
                                    } else if php_zend_type_core::value_is_positive(blen) {
                                        wlen = write(
                                            fd,
                                            &raw mut buff as *mut ::core::ffi::c_char
                                                as *const ::core::ffi::c_void,
                                            blen,
                                        ) as size_t;
                                        if wlen == -(1 as ::core::ffi::c_int) as size_t {
                                            cancel_upload = PHP_UPLOAD_ERROR_F;
                                        } else if wlen < blen {
                                            cancel_upload = PHP_UPLOAD_ERROR_F;
                                        } else {
                                            total_bytes = (total_bytes as size_t).wrapping_add(wlen)
                                                as int64_t
                                                as int64_t;
                                        }
                                        offset = (offset as size_t).wrapping_add(wlen) as zend_off_t
                                            as zend_off_t;
                                    }
                                    blen = multipart_buffer_read(
                                        mbuff,
                                        &raw mut buff as *mut ::core::ffi::c_char,
                                        ::core::mem::size_of::<[::core::ffi::c_char; 5120]>()
                                            as size_t,
                                        &raw mut end,
                                    );
                                }
                                if fd != -(1 as ::core::ffi::c_int) {
                                    close(fd);
                                }
                                if php_zend_type_core::value_is_zero(cancel_upload) && php_zend_type_core::value_is_zero(end) {
                                    cancel_upload = PHP_UPLOAD_ERROR_C;
                                }
                                if php_rfc1867_callback.is_some() {
                                    let mut event_file_end: multipart_event_file_end =
                                        _multipart_event_file_end {
                                            post_bytes_processed: 0,
                                            temp_filename: ::core::ptr::null_mut::<
                                                ::core::ffi::c_char,
                                            >(
                                            ),
                                            cancel_upload: 0,
                                        };
                                    event_file_end.post_bytes_processed =
                                        sapi_globals.read_post_bytes as size_t;
                                    event_file_end.temp_filename = if php_zend_type_core::ptr_is_present(temp_filename.is_null()) {
                                        &raw mut (*temp_filename).val as *mut ::core::ffi::c_char
                                    } else {
                                        ::core::ptr::null_mut::<::core::ffi::c_char>()
                                    };
                                    event_file_end.cancel_upload = cancel_upload;
                                    if php_rfc1867_callback.expect("non-null function pointer")(
                                        MULTIPART_EVENT_FILE_END as ::core::ffi::c_uint,
                                        &raw mut event_file_end as *mut ::core::ffi::c_void,
                                        &raw mut event_extra_data,
                                    ) as ::core::ffi::c_int
                                        == FAILURE as ::core::ffi::c_int
                                    {
                                        cancel_upload = PHP_UPLOAD_ERROR_X;
                                    }
                                    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                                        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                                            as ::core::ffi::c_uint)
                                        as ::core::ffi::c_int
                                        as ::core::ffi::c_long
                                        != 0
                                    {
                                        cancel_upload = PHP_UPLOAD_ERROR_X;
                                    }
                                }
                                if php_zend_type_core::value_is_nonzero(cancel_upload) {
                                    if php_zend_type_core::ptr_is_present(temp_filename.is_null()) {
                                        if cancel_upload != PHP_UPLOAD_ERROR_E {
                                            unlink(
                                                &raw mut (*temp_filename).val
                                                    as *mut ::core::ffi::c_char,
                                            );
                                        }
                                        zend_string_release_ex(
                                            temp_filename as *mut zend_string,
                                            0 as ::core::ffi::c_int != 0,
                                        );
                                    }
                                    temp_filename = ::core::ptr::null_mut::<zend_string>();
                                } else {
                                    zend_hash_add_ptr(
                                        sapi_globals.rfc1867_uploaded_files,
                                        temp_filename as *mut zend_string,
                                        temp_filename as *mut ::core::ffi::c_void,
                                    );
                                }
                                if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                                    != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint)
                                    as ::core::ffi::c_int
                                    as ::core::ffi::c_long
                                    != 0
                                {
                                    _efree(filename as *mut ::core::ffi::c_void);
                                    _efree(param as *mut ::core::ffi::c_void);
                                    current_block = 3918111823007403713;
                                } else {
                                    start_arr = strchr(param, '[' as i32);
                                    is_arr_upload =
                                        (php_zend_type_core::ptr_is_present(start_arr.is_null())
                                            && *param
                                                .offset(strlen(param).wrapping_sub(1 as size_t)
                                                    as isize)
                                                as ::core::ffi::c_int
                                                == ']' as i32)
                                            as ::core::ffi::c_int;
                                    if php_zend_type_core::value_is_nonzero(is_arr_upload) {
                                        array_len = strlen(start_arr);
                                        if php_zend_type_core::ptr_is_present(array_index.is_null()) {
                                            _efree(array_index as *mut ::core::ffi::c_void);
                                        }
                                        array_index = _estrndup(
                                            start_arr.offset(1 as ::core::ffi::c_int as isize),
                                            array_len.wrapping_sub(2 as size_t),
                                        );
                                        if (executor_globals.delayed_oom.state
                                            as ::core::ffi::c_uint
                                            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                                                as ::core::ffi::c_uint)
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _efree(filename as *mut ::core::ffi::c_void);
                                            _efree(param as *mut ::core::ffi::c_void);
                                            current_block = 3918111823007403713;
                                            continue;
                                        }
                                    }
                                    if (llen as size_t)
                                        < strlen(param)
                                            .wrapping_add(MAX_SIZE_OF_INDEX)
                                            .wrapping_add(1 as size_t)
                                    {
                                        let mut new_llen: ::core::ffi::c_uint = strlen(param)
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_uint;
                                        let mut new_lbuf: *mut ::core::ffi::c_char =
                                            (if 1 as ::core::ffi::c_int != 0 {
                                                _safe_ferealloc(
                                                lbuf as *mut ::core::ffi::c_void,
                                                new_llen as size_t,
                                                1 as size_t,
                                                (::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                                    as size_t)
                                                    .wrapping_add(1 as size_t),
                                            )
                                            } else {
                                                _safe_erealloc(
                                                lbuf as *mut ::core::ffi::c_void,
                                                new_llen as size_t,
                                                1 as size_t,
                                                (::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                                    as size_t)
                                                    .wrapping_add(1 as size_t),
                                            )
                                            })
                                                as *mut ::core::ffi::c_char;
                                        if php_zend_type_core::ptr_is_absent(new_lbuf.is_null()) {
                                            _efree(filename as *mut ::core::ffi::c_void);
                                            _efree(param as *mut ::core::ffi::c_void);
                                            current_block = 3918111823007403713;
                                            continue;
                                        } else {
                                            llen = new_llen;
                                            lbuf = new_lbuf;
                                            llen = (llen as ::core::ffi::c_ulong).wrapping_add(
                                                MAX_SIZE_OF_INDEX.wrapping_add(1 as usize)
                                                    as ::core::ffi::c_ulong,
                                            )
                                                as ::core::ffi::c_uint
                                                as ::core::ffi::c_uint;
                                        }
                                    }
                                    if php_zend_type_core::value_is_nonzero(is_arr_upload) {
                                        if php_zend_type_core::ptr_is_present(abuf.is_null()) {
                                            _efree(abuf as *mut ::core::ffi::c_void);
                                        }
                                        abuf =
                                            _estrndup(param, strlen(param).wrapping_sub(array_len));
                                        if (executor_globals.delayed_oom.state
                                            as ::core::ffi::c_uint
                                            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                                                as ::core::ffi::c_uint)
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _efree(filename as *mut ::core::ffi::c_void);
                                            _efree(param as *mut ::core::ffi::c_void);
                                            current_block = 3918111823007403713;
                                            continue;
                                        } else {
                                            ap_php_snprintf(
                                                lbuf,
                                                llen as size_t,
                                                b"%s_name[%s]\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                abuf,
                                                array_index,
                                            );
                                        }
                                    } else {
                                        ap_php_snprintf(
                                            lbuf,
                                            llen as size_t,
                                            b"%s_name\0" as *const u8 as *const ::core::ffi::c_char,
                                            param,
                                        );
                                    }
                                    s = _basename.expect("non-null function pointer")(
                                        internal_encoding,
                                        filename,
                                    );
                                    if php_zend_type_core::ptr_is_absent(s.is_null()) {
                                        s = filename;
                                    }
                                    if php_zend_type_core::value_is_nonzero(is_arr_upload) {
                                        ap_php_snprintf(
                                            lbuf,
                                            llen as size_t,
                                            b"%s[name][%s]\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            abuf,
                                            array_index,
                                        );
                                    } else {
                                        ap_php_snprintf(
                                            lbuf,
                                            llen as size_t,
                                            b"%s[name]\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            param,
                                        );
                                    }
                                    if !register_http_post_files_variable(
                                        lbuf,
                                        s,
                                        (&raw mut core_globals.http_globals as *mut zval)
                                            .offset(TRACK_VARS_FILES as isize)
                                            as *mut zval,
                                        0 as ::core::ffi::c_int != 0,
                                    ) {
                                        current_block = 14903338694991711737;
                                    } else {
                                        s = ::core::ptr::null_mut::<::core::ffi::c_char>();
                                        if php_zend_type_core::value_is_nonzero(is_arr_upload) {
                                            ap_php_snprintf(
                                                lbuf,
                                                llen as size_t,
                                                b"%s[full_path][%s]\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                abuf,
                                                array_index,
                                            );
                                        } else {
                                            ap_php_snprintf(
                                                lbuf,
                                                llen as size_t,
                                                b"%s[full_path]\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                param,
                                            );
                                        }
                                        if !register_http_post_files_variable(
                                            lbuf,
                                            filename,
                                            (&raw mut core_globals.http_globals as *mut zval)
                                                .offset(TRACK_VARS_FILES as isize)
                                                as *mut zval,
                                            0 as ::core::ffi::c_int != 0,
                                        ) {
                                            current_block = 14903338694991711737;
                                        } else {
                                            _efree(filename as *mut ::core::ffi::c_void);
                                            if php_zend_type_core::value_is_nonzero(cancel_upload) || {
                                                cd = php_mime_get_hdr_value(
                                                    header,
                                                    b"Content-Type\0" as *const u8
                                                        as *const ::core::ffi::c_char
                                                        as *mut ::core::ffi::c_char,
                                                );
                                                php_zend_type_core::ptr_is_absent(cd.is_null())
                                            } {
                                                cd = b"\0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            } else {
                                                s = strchr(cd, ';' as i32);
                                                if php_zend_type_core::ptr_is_present(s.is_null()) {
                                                    *s = '\0' as i32 as ::core::ffi::c_char;
                                                }
                                            }
                                            if php_zend_type_core::value_is_nonzero(is_arr_upload) {
                                                ap_php_snprintf(
                                                    lbuf,
                                                    llen as size_t,
                                                    b"%s[type][%s]\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    abuf,
                                                    array_index,
                                                );
                                            } else {
                                                ap_php_snprintf(
                                                    lbuf,
                                                    llen as size_t,
                                                    b"%s[type]\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    param,
                                                );
                                            }
                                            if !register_http_post_files_variable(
                                                lbuf,
                                                cd,
                                                (&raw mut core_globals.http_globals as *mut zval)
                                                    .offset(TRACK_VARS_FILES as isize)
                                                    as *mut zval,
                                                0 as ::core::ffi::c_int != 0,
                                            ) {
                                                current_block = 16865856787015282923;
                                            } else {
                                                if php_zend_type_core::ptr_is_present(s.is_null()) {
                                                    *s = ';' as i32 as ::core::ffi::c_char;
                                                }
                                                s = b"\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                                let mut zfilename: zval = _zval_struct {
                                                    value: _zend_value { lval: 0 },
                                                    u1: C2RustUnnamed_0 { type_info: 0 },
                                                    u2: C2RustUnnamed { next: 0 },
                                                };
                                                if !add_protected_variable(param) {
                                                    current_block = 16865856787015282923;
                                                } else {
                                                    if php_zend_type_core::value_is_nonzero(is_arr_upload) {
                                                        ap_php_snprintf(
                                                            lbuf,
                                                            llen as size_t,
                                                            b"%s[tmp_name][%s]\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            abuf,
                                                            array_index,
                                                        );
                                                    } else {
                                                        ap_php_snprintf(
                                                            lbuf,
                                                            llen as size_t,
                                                            b"%s[tmp_name]\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            param,
                                                        );
                                                    }
                                                    if !add_protected_variable(lbuf) {
                                                        current_block = 16865856787015282923;
                                                    } else {
                                                        if php_zend_type_core::ptr_is_present(temp_filename.is_null()) {
                                                            let mut __z_0: *mut zval =
                                                                &raw mut zfilename;
                                                            let mut __s: *mut zend_string =
                                                                temp_filename;
                                                            (*__z_0).value.str_0 =
                                                                __s as *mut zend_string;
                                                            if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                                                            {
                                                                (*__z_0).u1.type_info =
                                                                    IS_INTERNED_STRING_EX
                                                                        as uint32_t;
                                                            } else {
                                                                zend_gc_addref(&raw mut (*__s).gc);
                                                                (*__z_0).u1.type_info =
                                                                    IS_STRING_EX as uint32_t;
                                                            }
                                                        } else {
                                                            let mut __z_1: *mut zval =
                                                                &raw mut zfilename;
                                                            let mut __s_0: *mut zend_string =
                                                                zend_empty_string
                                                                    as *mut zend_string;
                                                            (*__z_1).value.str_0 =
                                                                __s_0 as *mut zend_string;
                                                            (*__z_1).u1.type_info =
                                                                IS_INTERNED_STRING_EX as uint32_t;
                                                        }
                                                        if !register_http_post_files_variable_ex(
                                                            lbuf,
                                                            &raw mut zfilename,
                                                            (&raw mut core_globals.http_globals
                                                                as *mut zval)
                                                                .offset(TRACK_VARS_FILES as isize)
                                                                as *mut zval,
                                                            1 as ::core::ffi::c_int != 0,
                                                        ) {
                                                            current_block = 16865856787015282923;
                                                        } else {
                                                            let mut file_size: zval =
                                                                _zval_struct {
                                                                    value: _zend_value { lval: 0 },
                                                                    u1: C2RustUnnamed_0 {
                                                                        type_info: 0,
                                                                    },
                                                                    u2: C2RustUnnamed { next: 0 },
                                                                };
                                                            let mut error_type: zval =
                                                                _zval_struct {
                                                                    value: _zend_value { lval: 0 },
                                                                    u1: C2RustUnnamed_0 {
                                                                        type_info: 0,
                                                                    },
                                                                    u2: C2RustUnnamed { next: 0 },
                                                                };
                                                            let mut size_overflow: ::core::ffi::c_int = 0
                                                                as ::core::ffi::c_int;
                                                            let mut file_size_buf: [::core::ffi::c_char; 65] = [0; 65];
                                                            let mut __z_2: *mut zval =
                                                                &raw mut error_type;
                                                            (*__z_2).value.lval =
                                                                cancel_upload as zend_long;
                                                            (*__z_2).u1.type_info =
                                                                IS_LONG as uint32_t;
                                                            if php_zend_type_core::value_is_nonzero(cancel_upload) {
                                                                let mut __z_3: *mut zval =
                                                                    &raw mut file_size;
                                                                (*__z_3).value.lval =
                                                                    0 as zend_long;
                                                                (*__z_3).u1.type_info =
                                                                    IS_LONG as uint32_t;
                                                            } else if total_bytes
                                                                > ZEND_LONG_MAX as int64_t
                                                            {
                                                                let mut __len: ::core::ffi::c_int = ap_php_snprintf(
                                                                    &raw mut file_size_buf as *mut ::core::ffi::c_char,
                                                                    65 as size_t,
                                                                    b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    total_bytes,
                                                                );
                                                                file_size_buf[__len as usize] = '\0'
                                                                    as i32
                                                                    as ::core::ffi::c_char;
                                                                size_overflow =
                                                                    1 as ::core::ffi::c_int;
                                                            } else {
                                                                let mut __z_4: *mut zval =
                                                                    &raw mut file_size;
                                                                (*__z_4).value.lval =
                                                                    total_bytes as zend_long;
                                                                (*__z_4).u1.type_info =
                                                                    IS_LONG as uint32_t;
                                                            }
                                                            if php_zend_type_core::value_is_nonzero(is_arr_upload) {
                                                                ap_php_snprintf(
                                                                    lbuf,
                                                                    llen as size_t,
                                                                    b"%s[error][%s]\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    abuf,
                                                                    array_index,
                                                                );
                                                            } else {
                                                                ap_php_snprintf(
                                                                    lbuf,
                                                                    llen as size_t,
                                                                    b"%s[error]\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    param,
                                                                );
                                                            }
                                                            if !register_http_post_files_variable_ex(
                                                                lbuf,
                                                                &raw mut error_type,
                                                                (&raw mut core_globals.http_globals
                                                                    as *mut zval)
                                                                    .offset(
                                                                        TRACK_VARS_FILES as isize,
                                                                    )
                                                                    as *mut zval,
                                                                0 as ::core::ffi::c_int != 0,
                                                            ) {
                                                                current_block =
                                                                    16865856787015282923;
                                                            } else {
                                                                if php_zend_type_core::value_is_nonzero(is_arr_upload) {
                                                                    ap_php_snprintf(
                                                                        lbuf,
                                                                        llen as size_t,
                                                                        b"%s[size][%s]\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        abuf,
                                                                        array_index,
                                                                    );
                                                                } else {
                                                                    ap_php_snprintf(
                                                                        lbuf,
                                                                        llen as size_t,
                                                                        b"%s[size]\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        param,
                                                                    );
                                                                }
                                                                if php_zend_type_core::value_is_nonzero(size_overflow) {
                                                                    let mut _s: *const ::core::ffi::c_char = &raw mut file_size_buf
                                                                        as *mut ::core::ffi::c_char;
                                                                    let mut __z_5: *mut zval =
                                                                        &raw mut file_size;
                                                                    let mut __s_1: *mut zend_string = zend_string_init(
                                                                        _s,
                                                                        strlen(_s),
                                                                        0 as ::core::ffi::c_int != 0,
                                                                    ) as *mut zend_string;
                                                                    (*__z_5).value.str_0 =
                                                                        __s_1 as *mut zend_string;
                                                                    (*__z_5).u1.type_info =
                                                                        IS_STRING_EX as uint32_t;
                                                                }
                                                                if !register_http_post_files_variable_ex(
                                                                    lbuf,
                                                                    &raw mut file_size,
                                                                    (&raw mut core_globals.http_globals as *mut zval)
                                                                        .offset(TRACK_VARS_FILES as isize) as *mut zval,
                                                                    php_zend_type_core::value_is_nonzero(size_overflow),
                                                                ) {
                                                                    current_block = 16865856787015282923;
                                                                } else {
                                                                    _efree(param as *mut ::core::ffi::c_void);
                                                                    current_block = 5854763015135596753;
                                                                    continue;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    match current_block {
                                        14903338694991711737 => {
                                            _efree(filename as *mut ::core::ffi::c_void);
                                        }
                                        _ => {}
                                    }
                                    _efree(param as *mut ::core::ffi::c_void);
                                    current_block = 3918111823007403713;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if php_rfc1867_callback.is_some() {
        let mut event_end: multipart_event_end = _multipart_event_end {
            post_bytes_processed: 0,
        };
        event_end.post_bytes_processed = sapi_globals.read_post_bytes as size_t;
        php_rfc1867_callback.expect("non-null function pointer")(
            MULTIPART_EVENT_END as ::core::ffi::c_uint,
            &raw mut event_end as *mut ::core::ffi::c_void,
            &raw mut event_extra_data,
        );
    }
    if php_zend_type_core::ptr_is_present(lbuf.is_null()) {
        _efree(lbuf as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(abuf.is_null()) {
        _efree(abuf as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(array_index.is_null()) {
        _efree(array_index as *mut ::core::ffi::c_void);
    }
    zend_hash_destroy(&raw mut core_globals.rfc1867_protected_variables);
    zend_llist_destroy(&raw mut header);
    if php_zend_type_core::ptr_is_present((*mbuff).boundary_next.is_null()) {
        _efree((*mbuff).boundary_next as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*mbuff).boundary.is_null()) {
        _efree((*mbuff).boundary as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*mbuff).buffer.is_null()) {
        _efree((*mbuff).buffer as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(mbuff.is_null()) {
        _efree(mbuff as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_rfc1867_set_multibyte_callbacks(
    mut encoding_translation: php_rfc1867_encoding_translation_t,
    mut get_detect_order: php_rfc1867_get_detect_order_t,
    mut set_input_encoding: php_rfc1867_set_input_encoding_t,
    mut getword: php_rfc1867_getword_t,
    mut getword_conf: php_rfc1867_getword_conf_t,
    mut basename: php_rfc1867_basename_t,
) {
    php_rfc1867_encoding_translation = encoding_translation;
    php_rfc1867_get_detect_order = get_detect_order;
    php_rfc1867_set_input_encoding = set_input_encoding;
    php_rfc1867_getword = getword;
    php_rfc1867_getword_conf = getword_conf;
    php_rfc1867_basename = basename;
}
#[inline(always)]
unsafe extern "C" fn smart_string_alloc(
    mut str: *mut smart_string,
    mut len: size_t,
    mut persistent: bool,
) -> size_t {
    if php_zend_type_core::ptr_is_absent((*str).c.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (len >= (*str).a.wrapping_sub((*str).len)) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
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
unsafe extern "C" fn smart_string_free_ex(mut str: *mut smart_string, mut persistent: bool) {
    if php_zend_type_core::ptr_is_present((*str).c.is_null()) {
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
    if php_zend_type_core::ptr_is_present((*str).c.is_null()) {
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_1: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
