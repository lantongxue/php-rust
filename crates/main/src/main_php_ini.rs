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

extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn realloc(__ptr: *mut ::core::ffi::c_void, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> size_t;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn free_estring(str_p: *mut *mut ::core::ffi::c_char);
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_alter_ini_entry_ex(
        name: *mut zend_string,
        new_value: *mut zend_string,
        modify_type: ::core::ffi::c_int,
        stage: ::core::ffi::c_int,
        force_change: bool,
    ) -> zend_result;
    fn zend_ini_string_ex(
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        orig: ::core::ffi::c_int,
        exists: *mut bool,
    ) -> *mut ::core::ffi::c_char;
    fn zend_parse_ini_file(
        fh: *mut zend_file_handle,
        unbuffered_errors: bool,
        scanner_mode: ::core::ffi::c_int,
        ini_parser_cb: zend_ini_parser_cb_t,
        arg: *mut ::core::ffi::c_void,
    ) -> zend_result;
    fn zend_parse_ini_string(
        str: *const ::core::ffi::c_char,
        unbuffered_errors: bool,
        scanner_mode: ::core::ffi::c_int,
        ini_parser_cb: zend_ini_parser_cb_t,
        arg: *mut ::core::ffi::c_void,
    ) -> zend_result;
    fn zend_strndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_llist_init(
        l: *mut zend_llist,
        size: size_t,
        dtor: llist_dtor_func_t,
        persistent: ::core::ffi::c_uchar,
    );
    fn zend_llist_add_element(l: *mut zend_llist, element: *const ::core::ffi::c_void);
    fn zend_llist_destroy(l: *mut zend_llist);
    fn zend_llist_apply(l: *mut zend_llist, func: llist_apply_func_t);
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_update(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_update(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn stat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn zend_stream_init_fp(
        handle: *mut zend_file_handle,
        fp: *mut FILE,
        filename: *const ::core::ffi::c_char,
    );
    fn zend_destroy_file_handle(file_handle: *mut zend_file_handle);
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_get_double_func(op: *const zval) -> ::core::ffi::c_double;
    fn zend_str_tolower(str: *mut ::core::ffi::c_char, length: size_t);
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn php_output_write(str: *const ::core::ffi::c_char, len: size_t) -> size_t;
    static mut core_globals: _php_core_globals;
    fn expand_filepath(
        filepath: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn php_fopen_with_path(
        filename: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        path: *const ::core::ffi::c_char,
        opened_path: *mut *mut zend_string,
    ) -> *mut FILE;
    fn scandir(
        __dir: *const ::core::ffi::c_char,
        __namelist: *mut *mut *mut dirent,
        __selector: Option<unsafe extern "C" fn(*const dirent) -> ::core::ffi::c_int>,
        __cmp: Option<
            unsafe extern "C" fn(*mut *const dirent, *mut *const dirent) -> ::core::ffi::c_int,
        >,
    ) -> ::core::ffi::c_int;
    fn alphasort(__e1: *mut *const dirent, __e2: *mut *const dirent) -> ::core::ffi::c_int;
    fn php_info_print_table_header(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    fn php_load_extension(
        filename: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        start_now: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn php_load_shlib(
        path: *const ::core::ffi::c_char,
        errp: *mut *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn zend_load_extension(path: *const ::core::ffi::c_char) -> zend_result;
    fn zend_load_extension_handle(
        handle: *mut ::core::ffi::c_void,
        path: *const ::core::ffi::c_char,
    ) -> zend_result;
    static mut sapi_module: sapi_module_struct;
    fn php_html_puts(str: *const ::core::ffi::c_char, siz: size_t);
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
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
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
pub type llist_apply_func_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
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
pub type zend_stream_fsizer_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> size_t>;
pub type zend_stream_reader_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_char, size_t) -> ssize_t,
>;
pub type zend_stream_closer_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stream {
    pub handle: *mut ::core::ffi::c_void,
    pub isatty: ::core::ffi::c_int,
    pub reader: zend_stream_reader_t,
    pub fsizer: zend_stream_fsizer_t,
    pub closer: zend_stream_closer_t,
}
pub type zend_stream = _zend_stream;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_file_handle {
    pub handle: C2RustUnnamed_15,
    pub filename: *mut zend_string,
    pub opened_path: *mut zend_string,
    pub type_0: uint8_t,
    pub primary_script: bool,
    pub in_list: bool,
    pub buf: *mut ::core::ffi::c_char,
    pub len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub fp: *mut FILE,
    pub stream: zend_stream,
}
pub type zend_file_handle = _zend_file_handle;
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
pub type zend_ini_parser_cb_t = Option<
    unsafe extern "C" fn(
        *mut zval,
        *mut zval,
        *mut zval,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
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
pub type sapi_module_struct = _sapi_module_struct;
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
pub type sapi_header_op_enum = ::core::ffi::c_uint;
pub const SAPI_HEADER_SET_STATUS: sapi_header_op_enum = 5;
pub const SAPI_HEADER_DELETE_ALL: sapi_header_op_enum = 4;
pub const SAPI_HEADER_DELETE_PREFIX: sapi_header_op_enum = 3;
pub const SAPI_HEADER_DELETE: sapi_header_op_enum = 2;
pub const SAPI_HEADER_ADD: sapi_header_op_enum = 1;
pub const SAPI_HEADER_REPLACE: sapi_header_op_enum = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_extension_lists {
    pub engine: zend_llist,
    pub functions: zend_llist,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dirent {
    pub d_ino: __ino_t,
    pub d_off: __off_t,
    pub d_reclen: ::core::ffi::c_ushort,
    pub d_type: ::core::ffi::c_uchar,
    pub d_name: [::core::ffi::c_char; 256],
}
pub const ZEND_PATHS_SEPARATOR: ::core::ffi::c_int = ':' as i32;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const MODULE_PERSISTENT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_INI_SYSTEM: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_INI_DISPLAY_ORIG: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_INI_DISPLAY_ACTIVE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_ACTIVATE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_INI_PARSER_ENTRY: ::core::ffi::c_int = 1;
pub const ZEND_INI_PARSER_SECTION: ::core::ffi::c_int = 2;
pub const ZEND_INI_PARSER_POP_ENTRY: ::core::ffi::c_int = 3;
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
unsafe extern "C" fn zend_string_dup(
    mut s: *mut zend_string,
    mut persistent: bool,
) -> *mut zend_string {
    if php_zend_type_core::flags_any_set(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return s;
    } else {
        return zend_string_init(
            &raw mut (*s).val as *mut ::core::ffi::c_char,
            (*s).len,
            persistent,
        );
    };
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
unsafe extern "C" fn zend_string_starts_with_cstr_ci(
    mut str: *const zend_string,
    mut prefix: *const ::core::ffi::c_char,
    mut prefix_length: size_t,
) -> bool {
    return (*str).len >= prefix_length
        && strncasecmp(
            &raw const (*str).val as *const ::core::ffi::c_char,
            prefix,
            prefix_length,
        ) == 0;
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
pub const S_IFMT: ::core::ffi::c_int = __S_IFMT;
pub const S_IFDIR: ::core::ffi::c_int = __S_IFDIR;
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
pub const PHP_INI_SYSTEM: ::core::ffi::c_int = ZEND_INI_SYSTEM;
pub const PHP_INI_STAGE_ACTIVATE: ::core::ffi::c_int = ZEND_INI_STAGE_ACTIVATE;
pub const DEFAULT_SLASH: ::core::ffi::c_int = '/' as i32;
pub const DEFAULT_DIR_SEPARATOR: ::core::ffi::c_int = ':' as i32;
pub const ZEND_INI_SCANNER_NORMAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut is_special_section: bool = false_0 != 0;
static mut active_ini_hash: *mut HashTable = ::core::ptr::null::<HashTable>() as *mut HashTable;
pub static mut configuration_hash: HashTable = _zend_array {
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
static mut has_per_dir_config: bool = false_0 != 0;
static mut has_per_host_config: bool = false_0 != 0;
#[no_mangle]
pub static mut php_ini_opened_path: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
static mut extension_lists: php_extension_lists = php_extension_lists {
    engine: _zend_llist {
        head: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
        tail: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
        count: 0,
        size: 0,
        dtor: None,
        persistent: 0,
        traverse_ptr: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
    },
    functions: _zend_llist {
        head: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
        tail: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
        count: 0,
        size: 0,
        dtor: None,
        persistent: 0,
        traverse_ptr: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
    },
};
#[no_mangle]
pub static mut php_ini_scanned_path: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
#[no_mangle]
pub static mut php_ini_scanned_files: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
unsafe extern "C" fn php_ini_displayer_cb(
    mut ini_entry: *mut zend_ini_entry,
    mut type_0: ::core::ffi::c_int,
) {
    if (*ini_entry).displayer.is_some() {
        (*ini_entry).displayer.expect("non-null function pointer")(ini_entry, type_0);
    } else {
        let mut display_string: *mut ::core::ffi::c_char =
            ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut display_string_length: size_t = 0;
        let mut esc_html: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if type_0 == ZEND_INI_DISPLAY_ORIG && php_zend_type_core::value_is_nonzero((*ini_entry).modified as ::core::ffi::c_int) {
            if php_zend_type_core::ptr_is_present((*ini_entry).orig_value.is_null())
                && *(&raw mut (*(*ini_entry).orig_value).val as *mut ::core::ffi::c_char)
                    .offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    != 0
            {
                display_string =
                    &raw mut (*(*ini_entry).orig_value).val as *mut ::core::ffi::c_char;
                display_string_length = (*(*ini_entry).orig_value).len;
                esc_html = (php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text)) as ::core::ffi::c_int;
            } else if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
                display_string = b"<i>no value</i>\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                display_string_length = (::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                    as usize)
                    .wrapping_sub(1 as usize) as size_t;
            } else {
                display_string = b"no value\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                display_string_length = (::core::mem::size_of::<[::core::ffi::c_char; 9]>()
                    as usize)
                    .wrapping_sub(1 as usize) as size_t;
            }
        } else if php_zend_type_core::ptr_is_present((*ini_entry).value.is_null())
            && *(&raw mut (*(*ini_entry).value).val as *mut ::core::ffi::c_char)
                .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != 0
        {
            display_string = &raw mut (*(*ini_entry).value).val as *mut ::core::ffi::c_char;
            display_string_length = (*(*ini_entry).value).len;
            esc_html = (php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text)) as ::core::ffi::c_int;
        } else if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
            display_string = b"<i>no value</i>\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            display_string_length = (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as size_t;
        } else {
            display_string = b"no value\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            display_string_length = (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as size_t;
        }
        if php_zend_type_core::value_is_nonzero(esc_html) {
            php_html_puts(display_string, display_string_length);
        } else {
            php_output_write(display_string, display_string_length);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn display_ini_entries(mut module: *mut zend_module_entry) {
    let mut module_number: ::core::ffi::c_int = 0;
    let mut ini_entry: *mut zend_ini_entry = ::core::ptr::null_mut::<zend_ini_entry>();
    let mut first: bool = 1 as ::core::ffi::c_int != 0;
    if php_zend_type_core::ptr_is_present(module.is_null()) {
        module_number = (*module).module_number;
    } else {
        module_number = 0 as ::core::ffi::c_int;
    }
    let mut __ht: *const HashTable = executor_globals.ini_directives;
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
            ini_entry = (*_z).value.ptr as *mut zend_ini_entry;
            if !((*ini_entry).module_number != module_number) {
                if first {
                    php_info_print_table_start();
                    php_info_print_table_header(
                        3 as ::core::ffi::c_int,
                        b"Directive\0" as *const u8 as *const ::core::ffi::c_char,
                        b"Local Value\0" as *const u8 as *const ::core::ffi::c_char,
                        b"Master Value\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    first = 0 as ::core::ffi::c_int != 0;
                }
                if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
                    let mut __str: *const ::core::ffi::c_char =
                        b"<tr>\0" as *const u8 as *const ::core::ffi::c_char;
                    php_output_write(__str, strlen(__str));
                    let mut __str_0: *const ::core::ffi::c_char =
                        b"<td class=\"e\">\0" as *const u8 as *const ::core::ffi::c_char;
                    php_output_write(__str_0, strlen(__str_0));
                    php_output_write(
                        &raw mut (*(*ini_entry).name).val as *mut ::core::ffi::c_char,
                        (*(*ini_entry).name).len,
                    );
                    let mut __str_1: *const ::core::ffi::c_char =
                        b"</td><td class=\"v\">\0" as *const u8 as *const ::core::ffi::c_char;
                    php_output_write(__str_1, strlen(__str_1));
                    php_ini_displayer_cb(ini_entry, ZEND_INI_DISPLAY_ACTIVE);
                    let mut __str_2: *const ::core::ffi::c_char =
                        b"</td><td class=\"v\">\0" as *const u8 as *const ::core::ffi::c_char;
                    php_output_write(__str_2, strlen(__str_2));
                    php_ini_displayer_cb(ini_entry, ZEND_INI_DISPLAY_ORIG);
                    let mut __str_3: *const ::core::ffi::c_char =
                        b"</td></tr>\n\0" as *const u8 as *const ::core::ffi::c_char;
                    php_output_write(__str_3, strlen(__str_3));
                } else {
                    php_output_write(
                        &raw mut (*(*ini_entry).name).val as *mut ::core::ffi::c_char,
                        (*(*ini_entry).name).len,
                    );
                    let mut __str_4: *const ::core::ffi::c_char =
                        b" => \0" as *const u8 as *const ::core::ffi::c_char;
                    php_output_write(__str_4, strlen(__str_4));
                    php_ini_displayer_cb(ini_entry, ZEND_INI_DISPLAY_ACTIVE);
                    let mut __str_5: *const ::core::ffi::c_char =
                        b" => \0" as *const u8 as *const ::core::ffi::c_char;
                    php_output_write(__str_5, strlen(__str_5));
                    php_ini_displayer_cb(ini_entry, ZEND_INI_DISPLAY_ORIG);
                    let mut __str_6: *const ::core::ffi::c_char =
                        b"\n\0" as *const u8 as *const ::core::ffi::c_char;
                    php_output_write(__str_6, strlen(__str_6));
                }
            }
        }
        _p = _p.offset(1);
    }
    if !first {
        php_info_print_table_end();
    }
}
#[no_mangle]
pub unsafe extern "C" fn config_zval_dtor(mut zvalue: *mut zval) {
    if zval_get_type(zvalue) as ::core::ffi::c_int == IS_ARRAY {
        zend_hash_destroy((*zvalue).value.arr as *mut HashTable);
        free((*zvalue).value.arr as *mut ::core::ffi::c_void);
    } else if zval_get_type(zvalue) as ::core::ffi::c_int == IS_STRING {
        zend_string_release_ex(
            (*zvalue).value.str_0 as *mut zend_string,
            1 as ::core::ffi::c_int != 0,
        );
    }
}
unsafe extern "C" fn php_ini_parser_cb(
    mut arg1: *mut zval,
    mut arg2: *mut zval,
    mut arg3: *mut zval,
    mut callback_type: ::core::ffi::c_int,
    mut target_hash: *mut HashTable,
) {
    let mut entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut active_hash: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut extension_name: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    if php_zend_type_core::ptr_is_present(active_ini_hash.is_null()) {
        active_hash = active_ini_hash;
    } else {
        active_hash = target_hash;
    }
    match callback_type {
        ZEND_INI_PARSER_ENTRY => {
            if php_zend_type_core::ptr_is_present(arg2.is_null()) {
                if !is_special_section
                    && ((*(*arg1).value.str_0).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*(*arg1).value.str_0).val as *mut ::core::ffi::c_char,
                            (*(*arg1).value.str_0).len,
                            b"extension\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0)
                {
                    extension_name = _estrndup(
                        &raw mut (*(*arg2).value.str_0).val as *mut ::core::ffi::c_char,
                        (*(*arg2).value.str_0).len,
                    );
                    zend_llist_add_element(
                        &raw mut extension_lists.functions,
                        &raw mut extension_name as *const ::core::ffi::c_void,
                    );
                } else if !is_special_section
                    && ((*(*arg1).value.str_0).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*(*arg1).value.str_0).val as *mut ::core::ffi::c_char,
                            (*(*arg1).value.str_0).len,
                            b"zend_extension\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0)
                {
                    extension_name = _estrndup(
                        &raw mut (*(*arg2).value.str_0).val as *mut ::core::ffi::c_char,
                        (*(*arg2).value.str_0).len,
                    );
                    zend_llist_add_element(
                        &raw mut extension_lists.engine,
                        &raw mut extension_name as *const ::core::ffi::c_void,
                    );
                } else {
                    entry = zend_hash_update(
                        active_hash,
                        (*arg1).value.str_0 as *mut zend_string,
                        arg2 as *mut zval,
                    ) as *mut zval;
                    (*entry).value.str_0 =
                        zend_string_dup((*entry).value.str_0 as *mut zend_string, true_0 != 0)
                            as *mut zend_string;
                }
            }
        }
        ZEND_INI_PARSER_POP_ENTRY => {
            let mut option_arr: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut find_arr: *mut zval = ::core::ptr::null_mut::<zval>();
            if php_zend_type_core::ptr_is_present(arg2.is_null()) {
                find_arr = zend_hash_find(active_hash, (*arg1).value.str_0 as *mut zend_string)
                    as *mut zval;
                if php_zend_type_core::ptr_is_absent(find_arr.is_null()) || zval_get_type(find_arr) as ::core::ffi::c_int != IS_ARRAY {
                    let mut __z: *mut zval = &raw mut option_arr;
                    let mut _arr: *mut zend_array =
                        malloc(::core::mem::size_of::<zend_array>() as size_t) as *mut zend_array;
                    (*__z).value.arr = _arr as *mut zend_array;
                    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                    _zend_hash_init(
                        option_arr.value.arr as *mut HashTable,
                        8 as uint32_t,
                        Some(config_zval_dtor as unsafe extern "C" fn(*mut zval) -> ()),
                        1 as ::core::ffi::c_int != 0,
                    );
                    find_arr = zend_hash_update(
                        active_hash,
                        (*arg1).value.str_0 as *mut zend_string,
                        &raw mut option_arr,
                    ) as *mut zval;
                }
                if php_zend_type_core::ptr_is_present(arg3.is_null()) && (*(*arg3).value.str_0).len > 0 as size_t {
                    entry = zend_symtable_update(
                        (*find_arr).value.arr as *mut HashTable,
                        (*arg3).value.str_0 as *mut zend_string,
                        arg2 as *mut zval,
                    ) as *mut zval;
                } else {
                    entry = zend_hash_next_index_insert(
                        (*find_arr).value.arr as *mut HashTable,
                        arg2 as *mut zval,
                    ) as *mut zval;
                }
                (*entry).value.str_0 =
                    zend_string_dup((*entry).value.str_0 as *mut zend_string, true_0 != 0)
                        as *mut zend_string;
            }
        }
        ZEND_INI_PARSER_SECTION => {
            let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut key_len: size_t = 0;
            if zend_string_starts_with_cstr_ci(
                (*arg1).value.str_0,
                b"PATH\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"PATH\0" as *const u8 as *const ::core::ffi::c_char),
            ) {
                key = &raw mut (*(*arg1).value.str_0).val as *mut ::core::ffi::c_char;
                key = key
                    .offset(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize as isize)
                    .offset(-(1 as ::core::ffi::c_int as isize));
                key_len = (*(*arg1).value.str_0)
                    .len
                    .wrapping_sub(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_add(1 as size_t);
                is_special_section = true_0 != 0;
                has_per_dir_config = true_0 != 0;
            } else if zend_string_starts_with_cstr_ci(
                (*arg1).value.str_0,
                b"HOST\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"HOST\0" as *const u8 as *const ::core::ffi::c_char),
            ) {
                key = &raw mut (*(*arg1).value.str_0).val as *mut ::core::ffi::c_char;
                key = key
                    .offset(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize as isize)
                    .offset(-(1 as ::core::ffi::c_int as isize));
                key_len = (*(*arg1).value.str_0)
                    .len
                    .wrapping_sub(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_add(1 as size_t);
                is_special_section = true_0 != 0;
                has_per_host_config = true_0 != 0;
                zend_str_tolower(key, key_len);
            } else {
                is_special_section = false_0 != 0;
            }
            if php_zend_type_core::ptr_is_present(key.is_null()) && php_zend_type_core::value_is_positive(key_len) {
                while php_zend_type_core::value_is_positive(key_len)
                    && (*key.offset(key_len.wrapping_sub(1 as size_t) as isize)
                        as ::core::ffi::c_int
                        == '/' as i32
                        || *key.offset(key_len.wrapping_sub(1 as size_t) as isize)
                            as ::core::ffi::c_int
                            == '\\' as i32)
                {
                    key_len = key_len.wrapping_sub(1);
                    *key.offset(key_len as isize) = 0 as ::core::ffi::c_char;
                }
                while php_zend_type_core::value_is_nonzero(*key as ::core::ffi::c_int)
                    && (*key as ::core::ffi::c_int == '=' as i32
                        || *key as ::core::ffi::c_int == ' ' as i32
                        || *key as ::core::ffi::c_int == '\t' as i32)
                {
                    key = key.offset(1);
                    key_len = key_len.wrapping_sub(1);
                }
                entry = zend_hash_str_find(target_hash, key, key_len) as *mut zval;
                if php_zend_type_core::ptr_is_absent(entry.is_null()) {
                    let mut section_arr: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut __z_0: *mut zval = &raw mut section_arr;
                    let mut _arr_0: *mut zend_array =
                        malloc(::core::mem::size_of::<zend_array>() as size_t) as *mut zend_array;
                    (*__z_0).value.arr = _arr_0 as *mut zend_array;
                    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                    _zend_hash_init(
                        section_arr.value.arr as *mut HashTable,
                        8 as uint32_t,
                        ::core::mem::transmute::<
                            Option<unsafe extern "C" fn(*mut zval) -> ()>,
                            dtor_func_t,
                        >(Some(
                            config_zval_dtor as unsafe extern "C" fn(*mut zval) -> (),
                        )),
                        1 as ::core::ffi::c_int != 0,
                    );
                    entry = zend_hash_str_update(target_hash, key, key_len, &raw mut section_arr)
                        as *mut zval;
                }
                if zval_get_type(entry) as ::core::ffi::c_int == IS_ARRAY {
                    active_ini_hash = (*entry).value.arr as *mut HashTable;
                }
            }
        }
        _ => {}
    };
}
unsafe extern "C" fn php_load_php_extension_cb(mut arg: *mut ::core::ffi::c_void) {
    // Round 519 (H6): start_now=1. Upstream passes 0 and runs the
    // DL module's MINIT/RINIT later via zend_startup_modules /
    // php_request_startup iterating module_registry; the harness
    // starts its builtin modules manually and never iterates the
    // registry, so a DL module's MINIT (class/constant
    // registration, e.g. PHPStan turbo's PHPStanTurbo\\Runtime)
    // never ran even though the module loaded and its function
    // table registered. Starting now runs MINIT+RINIT at load.
    // Round 550: under the real startup path (phpdbg) C's
    // order applies: php_ini_register_extensions only
    // registers the DL module, zend_startup_modules runs its
    // MINIT after the internal modules (starting now crashed
    // zend_test's MINIT on unregistered SPL interfaces).
    extern "C" {
        static PHP_C2RUST_REAL_STARTUP: bool;
    }
    php_load_extension(
        *(arg as *mut *mut ::core::ffi::c_char),
        MODULE_PERSISTENT,
        if PHP_C2RUST_REAL_STARTUP {
            0 as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        },
    );
}
unsafe extern "C" fn php_load_zend_extension_cb(mut arg: *mut ::core::ffi::c_void) {
    let mut filename: *mut ::core::ffi::c_char = *(arg as *mut *mut ::core::ffi::c_char);
    let length: size_t = strlen(filename) as size_t;
    if *filename.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32 {
        zend_load_extension(filename);
    } else {
        let mut handle: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
        let mut libpath: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut extension_dir: *mut ::core::ffi::c_char = zend_ini_string_ex(
            b"extension_dir\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"extension_dir\0" as *const u8 as *const ::core::ffi::c_char),
            0 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<bool>(),
        );
        let mut slash_suffix: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut err1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut err2: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        if php_zend_type_core::ptr_is_present(extension_dir.is_null())
            && php_zend_type_core::value_is_nonzero(*extension_dir.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        {
            slash_suffix = (*extension_dir
                .offset(strlen(extension_dir).wrapping_sub(1 as size_t) as isize)
                as ::core::ffi::c_int
                == '/' as i32) as ::core::ffi::c_int;
        }
        if php_zend_type_core::value_is_nonzero(slash_suffix) {
            zend_spprintf(
                &raw mut libpath,
                0 as size_t,
                b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                extension_dir,
                filename,
            );
        } else {
            zend_spprintf(
                &raw mut libpath,
                0 as size_t,
                b"%s%c%s\0" as *const u8 as *const ::core::ffi::c_char,
                extension_dir,
                DEFAULT_SLASH,
                filename,
            );
        }
        handle = php_load_shlib(libpath, &raw mut err1);
        if php_zend_type_core::ptr_is_absent(handle.is_null()) {
            let mut orig_libpath: *mut ::core::ffi::c_char = libpath;
            if php_zend_type_core::value_is_nonzero(slash_suffix) {
                zend_spprintf(
                    &raw mut libpath,
                    0 as size_t,
                    b"%s%s.so\0" as *const u8 as *const ::core::ffi::c_char,
                    extension_dir,
                    filename,
                );
            } else {
                zend_spprintf(
                    &raw mut libpath,
                    0 as size_t,
                    b"%s%c%s.so\0" as *const u8 as *const ::core::ffi::c_char,
                    extension_dir,
                    DEFAULT_SLASH,
                    filename,
                );
            }
            handle = php_load_shlib(libpath, &raw mut err2);
            if php_zend_type_core::ptr_is_absent(handle.is_null()) {
                zend_error(
                    E_CORE_WARNING,
                    b"Failed loading Zend extension '%s' (tried: %s (%s), %s (%s))\0" as *const u8
                        as *const ::core::ffi::c_char,
                    filename,
                    orig_libpath,
                    err1,
                    libpath,
                    err2,
                );
                _efree(orig_libpath as *mut ::core::ffi::c_void);
                _efree(err1 as *mut ::core::ffi::c_void);
                _efree(libpath as *mut ::core::ffi::c_void);
                _efree(err2 as *mut ::core::ffi::c_void);
                return;
            }
            _efree(orig_libpath as *mut ::core::ffi::c_void);
            _efree(err1 as *mut ::core::ffi::c_void);
        }
        zend_load_extension_handle(handle, libpath);
        _efree(libpath as *mut ::core::ffi::c_void);
    };
}
unsafe extern "C" fn append_ini_path(
    mut php_ini_search_path: *mut ::core::ffi::c_char,
    mut search_path_size: size_t,
    mut path: *const ::core::ffi::c_char,
) {
    static mut paths_separator: [::core::ffi::c_char; 2] = [
        ZEND_PATHS_SEPARATOR as ::core::ffi::c_char,
        0 as ::core::ffi::c_int as ::core::ffi::c_char,
    ];
    if *php_ini_search_path != 0 {
        strlcat(
            php_ini_search_path,
            &raw const paths_separator as *const ::core::ffi::c_char,
            search_path_size,
        );
    }
    strlcat(php_ini_search_path, path, search_path_size);
}
#[no_mangle]
pub unsafe extern "C" fn php_init_config() {
    let mut php_ini_file_name: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut php_ini_search_path: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut php_ini_scanned_path_len: size_t = 0;
    let mut open_basedir: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut free_ini_search_path: bool = false_0 != 0;
    let mut opened_path: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    _zend_hash_init(
        &raw mut configuration_hash,
        8 as uint32_t,
        Some(config_zval_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
    if sapi_module.ini_defaults.is_some() {
        sapi_module.ini_defaults.expect("non-null function pointer")(&raw mut configuration_hash);
    }
    zend_llist_init(
        &raw mut extension_lists.engine,
        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut *mut ::core::ffi::c_char) -> ()>,
            llist_dtor_func_t,
        >(Some(
            free_estring as unsafe extern "C" fn(*mut *mut ::core::ffi::c_char) -> (),
        )),
        true_0 as ::core::ffi::c_uchar,
    );
    zend_llist_init(
        &raw mut extension_lists.functions,
        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut *mut ::core::ffi::c_char) -> ()>,
            llist_dtor_func_t,
        >(Some(
            free_estring as unsafe extern "C" fn(*mut *mut ::core::ffi::c_char) -> (),
        )),
        true_0 as ::core::ffi::c_uchar,
    );
    open_basedir = core_globals.open_basedir;
    if php_zend_type_core::ptr_is_present(sapi_module.php_ini_path_override.is_null()) {
        php_ini_file_name = sapi_module.php_ini_path_override;
        php_ini_search_path = sapi_module.php_ini_path_override;
        free_ini_search_path = false_0 != 0;
    } else if php_zend_type_core::value_is_zero(sapi_module.php_ini_ignore) {
        let mut search_path_size: size_t = 0;
        let mut default_location: *mut ::core::ffi::c_char =
            ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut env_location: *mut ::core::ffi::c_char =
            ::core::ptr::null_mut::<::core::ffi::c_char>();
        env_location = getenv(b"PHPRC\0" as *const u8 as *const ::core::ffi::c_char);
        if php_zend_type_core::ptr_is_absent(env_location.is_null()) {
            env_location =
                b"\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        search_path_size = ((MAXPATHLEN * 4 as ::core::ffi::c_int) as size_t)
            .wrapping_add(strlen(env_location))
            .wrapping_add(3 as size_t)
            .wrapping_add(1 as size_t);
        php_ini_search_path = (if 0 != 0 {
            if search_path_size <= 8 as size_t {
                _emalloc_8()
            } else if search_path_size <= 16 as size_t {
                _emalloc_16()
            } else if search_path_size <= 24 as size_t {
                _emalloc_24()
            } else if search_path_size <= 32 as size_t {
                _emalloc_32()
            } else if search_path_size <= 40 as size_t {
                _emalloc_40()
            } else if search_path_size <= 48 as size_t {
                _emalloc_48()
            } else if search_path_size <= 56 as size_t {
                _emalloc_56()
            } else if search_path_size <= 64 as size_t {
                _emalloc_64()
            } else if search_path_size <= 80 as size_t {
                _emalloc_80()
            } else if search_path_size <= 96 as size_t {
                _emalloc_96()
            } else if search_path_size <= 112 as size_t {
                _emalloc_112()
            } else if search_path_size <= 128 as size_t {
                _emalloc_128()
            } else if search_path_size <= 160 as size_t {
                _emalloc_160()
            } else if search_path_size <= 192 as size_t {
                _emalloc_192()
            } else if search_path_size <= 224 as size_t {
                _emalloc_224()
            } else if search_path_size <= 256 as size_t {
                _emalloc_256()
            } else if search_path_size <= 320 as size_t {
                _emalloc_320()
            } else if search_path_size <= 384 as size_t {
                _emalloc_384()
            } else if search_path_size <= 448 as size_t {
                _emalloc_448()
            } else if search_path_size <= 512 as size_t {
                _emalloc_512()
            } else if search_path_size <= 640 as size_t {
                _emalloc_640()
            } else if search_path_size <= 768 as size_t {
                _emalloc_768()
            } else if search_path_size <= 896 as size_t {
                _emalloc_896()
            } else if search_path_size <= 1024 as size_t {
                _emalloc_1024()
            } else if search_path_size <= 1280 as size_t {
                _emalloc_1280()
            } else if search_path_size <= 1536 as size_t {
                _emalloc_1536()
            } else if search_path_size <= 1792 as size_t {
                _emalloc_1792()
            } else if search_path_size <= 2048 as size_t {
                _emalloc_2048()
            } else if search_path_size <= 2560 as size_t {
                _emalloc_2560()
            } else if search_path_size <= 3072 as size_t {
                _emalloc_3072()
            } else if search_path_size <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(search_path_size)
            } else {
                _emalloc_huge(search_path_size)
            }
        } else {
            _emalloc(search_path_size)
        }) as *mut ::core::ffi::c_char;
        free_ini_search_path = true_0 != 0;
        *php_ini_search_path.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_char;
        if *env_location.offset(0 as ::core::ffi::c_int as isize) != 0 {
            append_ini_path(php_ini_search_path, search_path_size, env_location);
            php_ini_file_name = env_location;
        }
        if php_zend_type_core::value_is_zero(sapi_module.php_ini_ignore_cwd) {
            append_ini_path(
                php_ini_search_path,
                search_path_size,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if php_zend_type_core::ptr_is_present(core_globals.php_binary.is_null()) {
            let mut separator_location: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut binary_location: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            binary_location = _estrdup(core_globals.php_binary);
            separator_location = strrchr(binary_location, DEFAULT_SLASH);
            if php_zend_type_core::ptr_is_present(separator_location.is_null()) && separator_location != binary_location {
                *separator_location = 0 as ::core::ffi::c_char;
            }
            append_ini_path(php_ini_search_path, search_path_size, binary_location);
            _efree(binary_location as *mut ::core::ffi::c_void);
        }
        default_location = PHP_CONFIG_FILE_PATH.as_ptr() as *mut ::core::ffi::c_char;
        append_ini_path(php_ini_search_path, search_path_size, default_location);
    }
    core_globals.open_basedir = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut free_filename: bool = false_0 != 0;
    if php_zend_type_core::value_is_zero(sapi_module.php_ini_ignore) || php_zend_type_core::ptr_is_present(sapi_module.php_ini_path_override.is_null()) {
        if php_zend_type_core::ptr_is_present(php_ini_file_name.is_null())
            && *php_ini_file_name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != 0
        {
            let mut statbuf: zend_stat_t = stat {
                st_dev: 0 as __dev_t,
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
            };
            if stat(php_ini_file_name, &raw mut statbuf) == 0 {
                if !(statbuf.st_mode & S_IFMT as __mode_t == S_IFDIR as __mode_t) {
                    fp = fopen(
                        php_ini_file_name,
                        b"r\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    if php_zend_type_core::ptr_is_present(fp.is_null()) {
                        filename = expand_filepath(
                            php_ini_file_name,
                            ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        );
                        if php_zend_type_core::ptr_is_present(filename.is_null()) {
                            free_filename = true_0 != 0;
                        } else {
                            fclose(fp);
                            fp = ::core::ptr::null_mut::<FILE>();
                        }
                    }
                }
            }
        }
        if php_zend_type_core::ptr_is_absent(fp.is_null()) {
            let mut fmt: *const ::core::ffi::c_char =
                b"php-%s.ini\0" as *const u8 as *const ::core::ffi::c_char;
            let mut ini_fname: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            zend_spprintf(&raw mut ini_fname, 0 as size_t, fmt, sapi_module.name);
            fp = php_fopen_with_path(
                ini_fname,
                b"r\0" as *const u8 as *const ::core::ffi::c_char,
                php_ini_search_path,
                &raw mut opened_path,
            );
            _efree(ini_fname as *mut ::core::ffi::c_void);
            if php_zend_type_core::ptr_is_present(fp.is_null()) {
                filename = &raw mut (*opened_path).val as *mut ::core::ffi::c_char;
            }
        }
        if php_zend_type_core::ptr_is_absent(fp.is_null()) {
            fp = php_fopen_with_path(
                b"php.ini\0" as *const u8 as *const ::core::ffi::c_char,
                b"r\0" as *const u8 as *const ::core::ffi::c_char,
                php_ini_search_path,
                &raw mut opened_path,
            );
            if php_zend_type_core::ptr_is_present(fp.is_null()) {
                filename = &raw mut (*opened_path).val as *mut ::core::ffi::c_char;
            }
        }
    }
    if free_ini_search_path {
        _efree(php_ini_search_path as *mut ::core::ffi::c_void);
    }
    core_globals.open_basedir = open_basedir;
    if php_zend_type_core::ptr_is_present(fp.is_null()) {
        let mut fh: zend_file_handle = _zend_file_handle {
            handle: C2RustUnnamed_15 {
                fp: ::core::ptr::null_mut::<FILE>(),
            },
            filename: ::core::ptr::null_mut::<zend_string>(),
            opened_path: ::core::ptr::null_mut::<zend_string>(),
            type_0: 0,
            primary_script: false,
            in_list: false,
            buf: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            len: 0,
        };
        zend_stream_init_fp(&raw mut fh, fp, filename);
        active_ini_hash = ::core::ptr::null_mut::<HashTable>();
        is_special_section = false_0 != 0;
        zend_parse_ini_file(
            &raw mut fh,
            true_0 != 0,
            ZEND_INI_SCANNER_NORMAL,
            ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut zval,
                        *mut zval,
                        *mut zval,
                        ::core::ffi::c_int,
                        *mut HashTable,
                    ) -> (),
                >,
                zend_ini_parser_cb_t,
            >(Some(
                php_ini_parser_cb
                    as unsafe extern "C" fn(
                        *mut zval,
                        *mut zval,
                        *mut zval,
                        ::core::ffi::c_int,
                        *mut HashTable,
                    ) -> (),
            )),
            &raw mut configuration_hash as *mut ::core::ffi::c_void,
        );
        let mut tmp: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __z: *mut zval = &raw mut tmp;
        let mut __s: *mut zend_string =
            zend_string_init(filename, strlen(filename), 1 as ::core::ffi::c_int != 0)
                as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        zend_hash_str_update(
            &raw mut configuration_hash,
            b"cfg_file_path\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                .wrapping_sub(1 as size_t),
            &raw mut tmp,
        );
        if php_zend_type_core::ptr_is_present(opened_path.is_null()) {
            zend_string_release_ex(opened_path as *mut zend_string, false_0 != 0);
        }
        php_ini_opened_path = zend_strndup(
            &raw mut (*tmp.value.str_0).val as *mut ::core::ffi::c_char,
            (*tmp.value.str_0).len,
        );
        zend_destroy_file_handle(&raw mut fh);
        if free_filename {
            _efree(filename as *mut ::core::ffi::c_void);
        }
    }
    php_ini_scanned_path = getenv(b"PHP_INI_SCAN_DIR\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(php_ini_scanned_path.is_null()) {
        php_ini_scanned_path = PHP_CONFIG_FILE_SCAN_DIR.as_ptr() as *mut ::core::ffi::c_char;
    }
    php_ini_scanned_path_len = strlen(php_ini_scanned_path);
    if php_zend_type_core::value_is_zero(sapi_module.php_ini_ignore) && php_zend_type_core::value_is_nonzero(php_ini_scanned_path_len) {
        let mut namelist: *mut *mut dirent = ::core::ptr::null_mut::<*mut dirent>();
        let mut sb: zend_stat_t = stat {
            st_dev: 0 as __dev_t,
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
        };
        let mut ini_file: [::core::ffi::c_char; 4096] = [0; 4096];
        let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut scanned_ini_list: zend_llist = _zend_llist {
            head: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
            tail: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
            count: 0,
            size: 0,
            dtor: None,
            persistent: 0,
            traverse_ptr: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
        };
        let mut total_l: size_t = 0 as size_t;
        let mut bufpath: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut debpath: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut endpath: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut lenpath: size_t = 0;
        zend_llist_init(
            &raw mut scanned_ini_list,
            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
            ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut *mut ::core::ffi::c_char) -> ()>,
                llist_dtor_func_t,
            >(Some(
                free_estring as unsafe extern "C" fn(*mut *mut ::core::ffi::c_char) -> (),
            )),
            true_0 as ::core::ffi::c_uchar,
        );
        bufpath = _estrdup(php_ini_scanned_path);
        debpath = bufpath;
        while php_zend_type_core::ptr_is_present(debpath.is_null()) {
            endpath = strchr(debpath, DEFAULT_DIR_SEPARATOR);
            if php_zend_type_core::ptr_is_present(endpath.is_null()) {
                let fresh0 = endpath;
                endpath = endpath.offset(1);
                *fresh0 = 0 as ::core::ffi::c_char;
            }
            if *debpath.offset(0 as ::core::ffi::c_int as isize) == 0 {
                debpath = PHP_CONFIG_FILE_SCAN_DIR.as_ptr() as *mut ::core::ffi::c_char;
            }
            lenpath = strlen(debpath);
            let mut ndir: ::core::ffi::c_int = 0;
            if php_zend_type_core::value_is_positive(lenpath) && {
                ndir = scandir(
                    debpath,
                    &raw mut namelist,
                    None,
                    Some(
                        alphasort
                            as unsafe extern "C" fn(
                                *mut *const dirent,
                                *mut *const dirent,
                            )
                                -> ::core::ffi::c_int,
                    ),
                );
                ndir > 0 as ::core::ffi::c_int
            } {
                let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                while i < ndir {
                    p = strrchr(
                        &raw mut (**namelist.offset(i as isize)).d_name as *mut ::core::ffi::c_char,
                        '.' as i32,
                    );
                    if php_zend_type_core::ptr_is_absent(p.is_null())
                        || php_zend_type_core::ptr_is_present(p.is_null())
                            && strcmp(p, b".ini\0" as *const u8 as *const ::core::ffi::c_char) != 0
                    {
                        free(*namelist.offset(i as isize) as *mut ::core::ffi::c_void);
                    } else {
                        active_ini_hash = ::core::ptr::null_mut::<HashTable>();
                        is_special_section = false_0 != 0;
                        if *debpath.offset(lenpath.wrapping_sub(1 as size_t) as isize)
                            as ::core::ffi::c_int
                            == '/' as i32
                        {
                            ap_php_snprintf(
                                &raw mut ini_file as *mut ::core::ffi::c_char,
                                MAXPATHLEN as size_t,
                                b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                                debpath,
                                &raw mut (**namelist.offset(i as isize)).d_name
                                    as *mut ::core::ffi::c_char,
                            );
                        } else {
                            ap_php_snprintf(
                                &raw mut ini_file as *mut ::core::ffi::c_char,
                                MAXPATHLEN as size_t,
                                b"%s%c%s\0" as *const u8 as *const ::core::ffi::c_char,
                                debpath,
                                DEFAULT_SLASH,
                                &raw mut (**namelist.offset(i as isize)).d_name
                                    as *mut ::core::ffi::c_char,
                            );
                        }
                        if stat(&raw mut ini_file as *mut ::core::ffi::c_char, &raw mut sb)
                            == 0 as ::core::ffi::c_int
                        {
                            if sb.st_mode & __S_IFMT as __mode_t == 0o100000 as __mode_t {
                                let mut fh_0: zend_file_handle = _zend_file_handle {
                                    handle: C2RustUnnamed_15 {
                                        fp: ::core::ptr::null_mut::<FILE>(),
                                    },
                                    filename: ::core::ptr::null_mut::<zend_string>(),
                                    opened_path: ::core::ptr::null_mut::<zend_string>(),
                                    type_0: 0,
                                    primary_script: false,
                                    in_list: false,
                                    buf: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                    len: 0,
                                };
                                let mut file: *mut FILE = fopen(
                                    &raw mut ini_file as *mut ::core::ffi::c_char,
                                    b"r\0" as *const u8 as *const ::core::ffi::c_char,
                                )
                                    as *mut FILE;
                                if php_zend_type_core::ptr_is_present(file.is_null()) {
                                    zend_stream_init_fp(
                                        &raw mut fh_0,
                                        file,
                                        &raw mut ini_file as *mut ::core::ffi::c_char,
                                    );
                                    if zend_parse_ini_file(
                                        &raw mut fh_0,
                                        true_0 != 0,
                                        ZEND_INI_SCANNER_NORMAL,
                                        ::core::mem::transmute::<
                                            Option<
                                                unsafe extern "C" fn(
                                                    *mut zval,
                                                    *mut zval,
                                                    *mut zval,
                                                    ::core::ffi::c_int,
                                                    *mut HashTable,
                                                )
                                                    -> (),
                                            >,
                                            zend_ini_parser_cb_t,
                                        >(Some(
                                            php_ini_parser_cb
                                                as unsafe extern "C" fn(
                                                    *mut zval,
                                                    *mut zval,
                                                    *mut zval,
                                                    ::core::ffi::c_int,
                                                    *mut HashTable,
                                                )
                                                    -> (),
                                        )),
                                        &raw mut configuration_hash as *mut ::core::ffi::c_void,
                                    ) as ::core::ffi::c_int
                                        == SUCCESS as ::core::ffi::c_int
                                    {
                                        let mut l: size_t =
                                            strlen(&raw mut ini_file as *mut ::core::ffi::c_char);
                                        total_l = total_l.wrapping_add(l.wrapping_add(2 as size_t));
                                        p = _estrndup(
                                            &raw mut ini_file as *mut ::core::ffi::c_char,
                                            l,
                                        );
                                        zend_llist_add_element(
                                            &raw mut scanned_ini_list,
                                            &raw mut p as *const ::core::ffi::c_void,
                                        );
                                    }
                                    zend_destroy_file_handle(&raw mut fh_0);
                                }
                            }
                        }
                        free(*namelist.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
                free(namelist as *mut ::core::ffi::c_void);
            }
            debpath = endpath;
        }
        _efree(bufpath as *mut ::core::ffi::c_void);
        if php_zend_type_core::value_is_nonzero(total_l) {
            let mut php_ini_scanned_files_len: size_t = if php_zend_type_core::ptr_is_present(php_ini_scanned_files.is_null()) {
                strlen(php_ini_scanned_files).wrapping_add(1 as size_t)
            } else {
                0 as size_t
            };
            php_ini_scanned_files = realloc(
                php_ini_scanned_files as *mut ::core::ffi::c_void,
                php_ini_scanned_files_len
                    .wrapping_add(total_l)
                    .wrapping_add(1 as size_t),
            ) as *mut ::core::ffi::c_char;
            if php_zend_type_core::value_is_zero(php_ini_scanned_files_len) {
                *php_ini_scanned_files = '\0' as i32 as ::core::ffi::c_char;
            }
            total_l = total_l.wrapping_add(php_ini_scanned_files_len);
            let mut element: *mut zend_llist_element = scanned_ini_list.head;
            while php_zend_type_core::ptr_is_present(element.is_null()) {
                if php_zend_type_core::value_is_nonzero(php_ini_scanned_files_len) {
                    strlcat(
                        php_ini_scanned_files,
                        b",\n\0" as *const u8 as *const ::core::ffi::c_char,
                        total_l,
                    );
                }
                strlcat(
                    php_ini_scanned_files,
                    *(&raw mut (*element).data as *mut ::core::ffi::c_char
                        as *mut *mut ::core::ffi::c_char),
                    total_l,
                );
                strlcat(
                    php_ini_scanned_files,
                    if php_zend_type_core::ptr_is_present((*element).next.is_null()) {
                        b",\n\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\n\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    total_l,
                );
                element = (*element).next as *mut zend_llist_element;
            }
        }
        zend_llist_destroy(&raw mut scanned_ini_list);
    } else {
        php_ini_scanned_path = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present(sapi_module.ini_entries.is_null()) {
        active_ini_hash = ::core::ptr::null_mut::<HashTable>();
        is_special_section = false_0 != 0;
        zend_parse_ini_string(
            sapi_module.ini_entries,
            true_0 != 0,
            ZEND_INI_SCANNER_NORMAL,
            ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut zval,
                        *mut zval,
                        *mut zval,
                        ::core::ffi::c_int,
                        *mut HashTable,
                    ) -> (),
                >,
                zend_ini_parser_cb_t,
            >(Some(
                php_ini_parser_cb
                    as unsafe extern "C" fn(
                        *mut zval,
                        *mut zval,
                        *mut zval,
                        ::core::ffi::c_int,
                        *mut HashTable,
                    ) -> (),
            )),
            &raw mut configuration_hash as *mut ::core::ffi::c_void,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_shutdown_config() {
    zend_hash_destroy(&raw mut configuration_hash);
    if php_zend_type_core::ptr_is_present(php_ini_opened_path.is_null()) {
        free(php_ini_opened_path as *mut ::core::ffi::c_void);
        php_ini_opened_path = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present(php_ini_scanned_files.is_null()) {
        free(php_ini_scanned_files as *mut ::core::ffi::c_void);
        php_ini_scanned_files = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_ini_register_extensions() {
    zend_llist_apply(
        &raw mut extension_lists.engine,
        Some(php_load_zend_extension_cb as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()),
    );
    zend_llist_apply(
        &raw mut extension_lists.functions,
        Some(php_load_php_extension_cb as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()),
    );
    zend_llist_destroy(&raw mut extension_lists.engine);
    zend_llist_destroy(&raw mut extension_lists.functions);
}
#[no_mangle]
pub unsafe extern "C" fn php_parse_user_ini_file(
    mut dirname: *const ::core::ffi::c_char,
    mut ini_filename: *const ::core::ffi::c_char,
    mut target_hash: *mut HashTable,
) -> zend_result {
    let mut sb: zend_stat_t = stat {
        st_dev: 0 as __dev_t,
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
    };
    let mut ini_file: [::core::ffi::c_char; 4096] = [0; 4096];
    ap_php_snprintf(
        &raw mut ini_file as *mut ::core::ffi::c_char,
        MAXPATHLEN as size_t,
        b"%s%c%s\0" as *const u8 as *const ::core::ffi::c_char,
        dirname,
        DEFAULT_SLASH,
        ini_filename,
    );
    if stat(&raw mut ini_file as *mut ::core::ffi::c_char, &raw mut sb) == 0 as ::core::ffi::c_int {
        if sb.st_mode & __S_IFMT as __mode_t == 0o100000 as __mode_t {
            let mut fh: zend_file_handle = _zend_file_handle {
                handle: C2RustUnnamed_15 {
                    fp: ::core::ptr::null_mut::<FILE>(),
                },
                filename: ::core::ptr::null_mut::<zend_string>(),
                opened_path: ::core::ptr::null_mut::<zend_string>(),
                type_0: 0,
                primary_script: false,
                in_list: false,
                buf: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                len: 0,
            };
            let mut ret: zend_result = FAILURE;
            zend_stream_init_fp(
                &raw mut fh,
                fopen(
                    &raw mut ini_file as *mut ::core::ffi::c_char,
                    b"r\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE,
                &raw mut ini_file as *mut ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(fh.handle.fp.is_null()) {
                active_ini_hash = ::core::ptr::null_mut::<HashTable>();
                is_special_section = false_0 != 0;
                ret = zend_parse_ini_file(
                    &raw mut fh,
                    true_0 != 0,
                    ZEND_INI_SCANNER_NORMAL,
                    ::core::mem::transmute::<
                        Option<
                            unsafe extern "C" fn(
                                *mut zval,
                                *mut zval,
                                *mut zval,
                                ::core::ffi::c_int,
                                *mut HashTable,
                            ) -> (),
                        >,
                        zend_ini_parser_cb_t,
                    >(Some(
                        php_ini_parser_cb
                            as unsafe extern "C" fn(
                                *mut zval,
                                *mut zval,
                                *mut zval,
                                ::core::ffi::c_int,
                                *mut HashTable,
                            ) -> (),
                    )),
                    target_hash as *mut ::core::ffi::c_void,
                );
                ret as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int;
            }
            zend_destroy_file_handle(&raw mut fh);
            return ret;
        }
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn php_ini_activate_config(
    mut source_hash: *const HashTable,
    mut modify_type: ::core::ffi::c_int,
    mut stage: ::core::ffi::c_int,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut __ht: *const HashTable = source_hash;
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
            str = (*_p).key as *mut zend_string;
            data = _z;
            let mut data_str: *mut zend_string =
                zend_string_dup((*data).value.str_0 as *mut zend_string, false_0 != 0)
                    as *mut zend_string;
            zend_alter_ini_entry_ex(str, data_str, modify_type, stage, false_0 != 0);
            zend_string_release(data_str as *mut zend_string);
        }
        _p = _p.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_ini_has_per_dir_config() -> bool {
    return has_per_dir_config;
}
#[no_mangle]
pub unsafe extern "C" fn php_ini_activate_per_dir_config(
    mut path: *mut ::core::ffi::c_char,
    mut path_len: size_t,
) {
    let mut tmp2: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if path_len > MAXPATHLEN as size_t {
        return;
    }
    if php_zend_type_core::value_is_nonzero(has_per_dir_config as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(path.is_null()) && php_zend_type_core::value_is_nonzero(path_len) {
        ptr = path.offset(1 as ::core::ffi::c_int as isize);
        loop {
            ptr = strchr(ptr, '/' as i32);
            if php_zend_type_core::ptr_is_absent(ptr.is_null()) {
                break;
            }
            *ptr = 0 as ::core::ffi::c_char;
            tmp2 = zend_hash_str_find(&raw mut configuration_hash, path, strlen(path)) as *mut zval;
            if php_zend_type_core::ptr_is_present(tmp2.is_null()) {
                php_ini_activate_config((*tmp2).value.arr, PHP_INI_SYSTEM, PHP_INI_STAGE_ACTIVATE);
            }
            *ptr = '/' as i32 as ::core::ffi::c_char;
            ptr = ptr.offset(1);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_ini_has_per_host_config() -> bool {
    return has_per_host_config;
}
#[no_mangle]
pub unsafe extern "C" fn php_ini_activate_per_host_config(
    mut host: *const ::core::ffi::c_char,
    mut host_len: size_t,
) {
    let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
    if php_zend_type_core::value_is_nonzero(has_per_host_config as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(host.is_null()) && php_zend_type_core::value_is_nonzero(host_len) {
        tmp = zend_hash_str_find(&raw mut configuration_hash, host, host_len) as *mut zval;
        if php_zend_type_core::ptr_is_present(tmp.is_null()) {
            php_ini_activate_config((*tmp).value.arr, PHP_INI_SYSTEM, PHP_INI_STAGE_ACTIVATE);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cfg_get_entry_ex(mut name: *mut zend_string) -> *mut zval {
    return zend_hash_find(&raw mut configuration_hash, name as *mut zend_string) as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn cfg_get_entry(
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
) -> *mut zval {
    return zend_hash_str_find(&raw mut configuration_hash, name, name_length) as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn cfg_get_long(
    mut varname: *const ::core::ffi::c_char,
    mut result: *mut zend_long,
) -> zend_result {
    let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp = zend_hash_str_find(&raw mut configuration_hash, varname, strlen(varname)) as *mut zval;
    if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
        *result = 0 as zend_long;
        return FAILURE;
    }
    *result = zval_get_long(tmp);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn cfg_get_double(
    mut varname: *const ::core::ffi::c_char,
    mut result: *mut ::core::ffi::c_double,
) -> zend_result {
    let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp = zend_hash_str_find(&raw mut configuration_hash, varname, strlen(varname)) as *mut zval;
    if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
        *result = 0 as ::core::ffi::c_int as ::core::ffi::c_double;
        return FAILURE;
    }
    *result = zval_get_double(tmp);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn cfg_get_string(
    mut varname: *const ::core::ffi::c_char,
    mut result: *mut *mut ::core::ffi::c_char,
) -> zend_result {
    let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp = zend_hash_str_find(&raw mut configuration_hash, varname, strlen(varname)) as *mut zval;
    if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
        *result = ::core::ptr::null_mut::<::core::ffi::c_char>();
        return FAILURE;
    }
    *result = &raw mut (*(*tmp).value.str_0).val as *mut ::core::ffi::c_char;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_ini_get_configuration_hash() -> *mut HashTable {
    return &raw mut configuration_hash;
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_CORE_WARNING: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_long;
pub const PATH_MAX: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
pub const __S_IFDIR: ::core::ffi::c_int = 0o40000 as ::core::ffi::c_int;
pub const PHP_CONFIG_FILE_PATH: [::core::ffi::c_char; 15] =
    unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"/usr/local/lib\0") };
pub const PHP_CONFIG_FILE_SCAN_DIR: [::core::ffi::c_char; 1] =
    unsafe { ::core::mem::transmute::<[u8; 1], [::core::ffi::c_char; 1]>(*b"\0") };
pub const MAXPATHLEN: ::core::ffi::c_int = PATH_MAX;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
