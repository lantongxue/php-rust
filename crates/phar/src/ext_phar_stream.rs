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
extern "C" {
    fn time(__timer: *mut time_t) -> time_t;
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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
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
    fn zend_strpprintf_unchecked(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_string_hash_func(str: *mut zend_string) -> zend_ulong;
    static mut zend_empty_string: *mut zend_string;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn _php_stream_alloc(
        ops: *const php_stream_ops,
        abstract_0: *mut ::core::ffi::c_void,
        persistent_id: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> *mut php_stream;
    fn _php_stream_seek(
        stream: *mut php_stream,
        offset: zend_off_t,
        whence: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_tell(stream: *const php_stream) -> zend_off_t;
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
    fn _php_stream_stat_path(
        path: *const ::core::ffi::c_char,
        flags: ::core::ffi::c_int,
        ssb: *mut php_stream_statbuf,
        context: *mut php_stream_context,
    ) -> ::core::ffi::c_int;
    fn php_stream_wrapper_log_error(
        wrapper: *const php_stream_wrapper,
        options: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_rehash(ht: *mut HashTable);
    static mut phar_globals: zend_phar_globals;
    fn phar_request_initialize();
    fn phar_postprocess_file(
        idata: *mut phar_entry_data,
        crc32: uint32_t,
        error: *mut *mut ::core::ffi::c_char,
        process_zip: ::core::ffi::c_int,
    ) -> zend_result;
    fn phar_open_from_filename(
        fname: *mut ::core::ffi::c_char,
        fname_len: size_t,
        alias: *mut ::core::ffi::c_char,
        alias_len: size_t,
        options: uint32_t,
        pphar: *mut *mut phar_archive_data,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn phar_open_or_create_filename(
        fname: *mut ::core::ffi::c_char,
        fname_len: size_t,
        alias: *mut ::core::ffi::c_char,
        alias_len: size_t,
        is_data: bool,
        options: uint32_t,
        pphar: *mut *mut phar_archive_data,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn phar_get_archive(
        archive: *mut *mut phar_archive_data,
        fname: *mut ::core::ffi::c_char,
        fname_len: size_t,
        alias: *mut ::core::ffi::c_char,
        alias_len: size_t,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn phar_mount_entry(
        phar: *mut phar_archive_data,
        filename: *mut ::core::ffi::c_char,
        filename_len: size_t,
        path: *mut ::core::ffi::c_char,
        path_len: size_t,
    ) -> zend_result;
    fn phar_metadata_tracker_free(val: *mut phar_metadata_tracker, persistent: bool);
    fn phar_copy_entry_fp(
        source: *mut phar_entry_info,
        dest: *mut phar_entry_info,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn phar_get_link_source(entry: *mut phar_entry_info) -> *mut phar_entry_info;
    fn phar_open_archive_fp(phar: *mut phar_archive_data) -> zend_result;
    fn phar_copy_on_write(pphar: *mut *mut phar_archive_data) -> zend_result;
    fn phar_entry_delref(idata: *mut phar_entry_data);
    fn phar_fp_addref(phar: *mut phar_archive_data, fp: *mut php_stream);
    fn phar_get_or_create_entry_data(
        fname: *mut ::core::ffi::c_char,
        fname_len: size_t,
        path: *mut ::core::ffi::c_char,
        path_len: size_t,
        mode: *const ::core::ffi::c_char,
        allow_dir: ::core::ffi::c_char,
        error: *mut *mut ::core::ffi::c_char,
        security: ::core::ffi::c_int,
    ) -> *mut phar_entry_data;
    fn phar_get_entry_data(
        ret: *mut *mut phar_entry_data,
        fname: *mut ::core::ffi::c_char,
        fname_len: size_t,
        path: *mut ::core::ffi::c_char,
        path_len: size_t,
        mode: *const ::core::ffi::c_char,
        allow_dir: ::core::ffi::c_char,
        error: *mut *mut ::core::ffi::c_char,
        security: ::core::ffi::c_int,
    ) -> zend_result;
    fn phar_flush(
        archive: *mut phar_archive_data,
        error: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn phar_split_fname(
        filename: *const ::core::ffi::c_char,
        filename_len: size_t,
        arch: *mut *mut ::core::ffi::c_char,
        arch_len: *mut size_t,
        entry: *mut *mut ::core::ffi::c_char,
        entry_len: *mut size_t,
        executable: ::core::ffi::c_int,
        for_create: ::core::ffi::c_int,
    ) -> zend_result;
    fn php_url_free(theurl: *mut php_url);
    fn phar_entry_remove(
        idata: *mut phar_entry_data,
        error: *mut *mut ::core::ffi::c_char,
    );
    fn phar_wrapper_mkdir(
        wrapper: *mut php_stream_wrapper,
        url_from: *const ::core::ffi::c_char,
        mode: ::core::ffi::c_int,
        options: ::core::ffi::c_int,
        context: *mut php_stream_context,
    ) -> ::core::ffi::c_int;
    fn phar_wrapper_rmdir(
        wrapper: *mut php_stream_wrapper,
        url: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        context: *mut php_stream_context,
    ) -> ::core::ffi::c_int;
    fn phar_wrapper_open_dir(
        wrapper: *mut php_stream_wrapper,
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
pub type time_t = __time_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
pub type ssize_t = isize;
pub type int64_t = __int64_t;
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
// Hand-written bitfield accessors (round 509): c2rust-bitfields derive dropped, layout mirrors C.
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
pub struct _phar_entry_fp {
    pub fp: *mut php_stream,
    pub ufp: *mut php_stream,
    pub manifest: *mut phar_entry_fp_info,
}
pub type phar_entry_fp_info = _phar_entry_fp_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_entry_fp_info {
    pub fp_type: phar_fp_type,
    pub offset: zend_long,
}
pub type phar_fp_type = ::core::ffi::c_uint;
pub const PHAR_TMP: phar_fp_type = 3;
pub const PHAR_MOD: phar_fp_type = 2;
pub const PHAR_UFP: phar_fp_type = 1;
pub const PHAR_FP: phar_fp_type = 0;
pub type phar_entry_fp = _phar_entry_fp;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_archive_data {
    pub fname: *mut ::core::ffi::c_char,
    pub fname_len: uint32_t,
    pub ext: *mut ::core::ffi::c_char,
    pub ext_len: uint32_t,
    pub alias: *mut ::core::ffi::c_char,
    pub alias_len: uint32_t,
    pub version: [::core::ffi::c_char; 12],
    pub halt_offset: size_t,
    pub manifest: HashTable,
    pub virtual_dirs: HashTable,
    pub mounted_dirs: HashTable,
    pub flags: uint32_t,
    pub min_timestamp: uint32_t,
    pub max_timestamp: uint32_t,
    pub fp: *mut php_stream,
    pub ufp: *mut php_stream,
    pub fp_refs: *mut HashTable,
    pub refcount: ::core::ffi::c_int,
    pub sig_flags: uint32_t,
    pub sig_len: uint32_t,
    pub signature: *mut ::core::ffi::c_char,
    pub metadata_tracker: phar_metadata_tracker,
    pub phar_pos: uint32_t,
    pub is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent: [u8; 2],
    pub c2rust_padding: [u8; 2],
}
// Hand-written bitfield accessors (round 509): c2rust-bitfields derive dropped, layout mirrors C.
impl _phar_archive_data {
    pub fn is_temporary_alias(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 0) & 1) as u32
    }
    pub fn set_is_temporary_alias(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_modified(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 1) & 1) as u32
    }
    pub fn set_is_modified(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 1)) | ((value & 1) << 1);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_writeable(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 2) & 1) as u32
    }
    pub fn set_is_writeable(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 2)) | ((value & 1) << 2);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_brandnew(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 3) & 1) as u32
    }
    pub fn set_is_brandnew(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn donotflush(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 4) & 1) as u32
    }
    pub fn set_donotflush(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_zip(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 5) & 1) as u32
    }
    pub fn set_is_zip(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 5)) | ((value & 1) << 5);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_tar(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 6) & 1) as u32
    }
    pub fn set_is_tar(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 6)) | ((value & 1) << 6);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_data(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 7) & 1) as u32
    }
    pub fn set_is_data(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_persistent(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 8) & 1) as u32
    }
    pub fn set_is_persistent(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
}
pub type phar_metadata_tracker = _phar_metadata_tracker;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_metadata_tracker {
    pub val: zval,
    pub str_0: *mut zend_string,
}
pub type phar_archive_data = _phar_archive_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_phar_globals {
    pub phar_persist_map: HashTable,
    pub phar_fname_map: HashTable,
    pub cached_fp: *mut phar_entry_fp,
    pub phar_alias_map: HashTable,
    pub phar_SERVER_mung_list: ::core::ffi::c_int,
    pub cache_list: *mut ::core::ffi::c_char,
    pub readonly: bool,
    pub manifest_cached: bool,
    pub persist: bool,
    pub has_zlib: bool,
    pub has_bz2: bool,
    pub readonly_orig: bool,
    pub require_hash_orig: bool,
    pub intercepted: bool,
    pub request_init: bool,
    pub require_hash: bool,
    pub request_done: bool,
    pub request_ends: bool,
    pub orig_fopen: zif_handler,
    pub orig_file_get_contents: zif_handler,
    pub orig_is_file: zif_handler,
    pub orig_is_link: zif_handler,
    pub orig_is_dir: zif_handler,
    pub orig_opendir: zif_handler,
    pub orig_file_exists: zif_handler,
    pub orig_fileperms: zif_handler,
    pub orig_fileinode: zif_handler,
    pub orig_filesize: zif_handler,
    pub orig_fileowner: zif_handler,
    pub orig_filegroup: zif_handler,
    pub orig_fileatime: zif_handler,
    pub orig_filemtime: zif_handler,
    pub orig_filectime: zif_handler,
    pub orig_filetype: zif_handler,
    pub orig_is_writable: zif_handler,
    pub orig_is_readable: zif_handler,
    pub orig_is_executable: zif_handler,
    pub orig_lstat: zif_handler,
    pub orig_readfile: zif_handler,
    pub orig_stat: zif_handler,
    pub cwd: *mut ::core::ffi::c_char,
    pub cwd_len: uint32_t,
    pub cwd_init: bool,
    pub openssl_privatekey: *mut zend_string,
    pub last_phar_name: *mut ::core::ffi::c_char,
    pub last_phar_name_len: uint32_t,
    pub last_alias: *mut ::core::ffi::c_char,
    pub last_alias_len: uint32_t,
    pub last_phar: *mut phar_archive_data,
    pub mime_types: HashTable,
}
pub type zend_phar_globals = _zend_phar_globals;
pub type phar_entry_info = _phar_entry_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_entry_info {
    pub uncompressed_filesize: uint32_t,
    pub timestamp: uint32_t,
    pub compressed_filesize: uint32_t,
    pub crc32: uint32_t,
    pub flags: uint32_t,
    pub old_flags: uint32_t,
    pub metadata_tracker: phar_metadata_tracker,
    pub filename: *mut zend_string,
    pub fp_type: phar_fp_type,
    pub offset_abs: zend_long,
    pub offset: zend_long,
    pub header_offset: zend_long,
    pub fp: *mut php_stream,
    pub cfp: *mut php_stream,
    pub fp_refcount: ::core::ffi::c_int,
    pub fileinfo_lock_count: ::core::ffi::c_uint,
    pub tmp: *mut ::core::ffi::c_char,
    pub phar: *mut phar_archive_data,
    pub link: *mut ::core::ffi::c_char,
    pub tar_type: ::core::ffi::c_char,
    pub manifest_pos: uint32_t,
    pub inode: ::core::ffi::c_ushort,
    pub is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent: [u8; 2],
    pub c2rust_padding: [u8; 4],
}
// Hand-written bitfield accessors (round 509): c2rust-bitfields derive dropped, layout mirrors C.
impl _phar_entry_info {
    pub fn is_crc_checked(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 0) & 1) as u32
    }
    pub fn set_is_crc_checked(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_modified(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 1) & 1) as u32
    }
    pub fn set_is_modified(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 1)) | ((value & 1) << 1);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_deleted(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 2) & 1) as u32
    }
    pub fn set_is_deleted(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 2)) | ((value & 1) << 2);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_dir(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 3) & 1) as u32
    }
    pub fn set_is_dir(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_mounted(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 4) & 1) as u32
    }
    pub fn set_is_mounted(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_temp_dir(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 5) & 1) as u32
    }
    pub fn set_is_temp_dir(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 5)) | ((value & 1) << 5);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_tar(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 6) & 1) as u32
    }
    pub fn set_is_tar(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 6)) | ((value & 1) << 6);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_zip(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 7) & 1) as u32
    }
    pub fn set_is_zip(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_persistent(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 8) & 1) as u32
    }
    pub fn set_is_persistent(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_entry_data {
    pub phar: *mut phar_archive_data,
    pub fp: *mut php_stream,
    pub position: zend_off_t,
    pub zero: zend_off_t,
    pub internal_file: *mut phar_entry_info,
}
pub type phar_entry_data = _phar_entry_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_url {
    pub scheme: *mut zend_string,
    pub user: *mut zend_string,
    pub pass: *mut zend_string,
    pub host: *mut zend_string,
    pub port: ::core::ffi::c_ushort,
    pub path: *mut zend_string,
    pub query: *mut zend_string,
    pub fragment: *mut zend_string,
}
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SEEK_SET: ::core::ffi::c_int = 0;
pub const SEEK_CUR: ::core::ffi::c_int = 1;
pub const SEEK_END: ::core::ffi::c_int = 2;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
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
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn zend_string_hash_val(mut s: *mut zend_string) -> zend_ulong {
    return if php_zend_type_core::value_is_nonzero((*s).h) { (*s).h } else { zend_string_hash_func(s) };
}
#[inline(always)]
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if persistent as ::core::ffi::c_int != 0 {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if fallible as ::core::ffi::c_int != 0 {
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
        | (if persistent as ::core::ffi::c_int != 0 {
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
        && zend_string_equal_val(s1, s2) as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return s1 == s2 || zend_string_equal_content(s1, s2) as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_string_starts_with_cstr(
    mut str: *const zend_string,
    mut prefix: *const ::core::ffi::c_char,
    mut prefix_length: size_t,
) -> bool {
    return (*str).len >= prefix_length
        && memcmp(
            &raw const (*str).val as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            prefix as *const ::core::ffi::c_void,
            prefix_length,
        ) == 0;
}
pub const PHP_STREAM_URL_STAT_QUIET: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const REPORT_ERRORS: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const STREAM_OPEN_FOR_INCLUDE: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const HASH_FLAG_UNINITIALIZED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_str_exists(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> bool {
    return !zend_hash_str_find(ht, str, len).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_ind(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zval {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    return if php_zend_type_core::ptr_is_present(zv.is_null()) && zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
        if zval_get_type((*zv).value.zv) as ::core::ffi::c_int != IS_UNDEF {
            (*zv).value.zv
        } else {
            ::core::ptr::null_mut::<zval>()
        }
    } else {
        zv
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
        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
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
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
pub const S_IFDIR: ::core::ffi::c_int = __S_IFDIR;
pub const S_IFREG: ::core::ffi::c_int = __S_IFREG;
pub const PHAR_ENT_COMPRESSION_MASK: ::core::ffi::c_int = 0xf000 as ::core::ffi::c_int;
pub const PHAR_ENT_PERM_MASK: ::core::ffi::c_int = 0x1ff as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn phar_get_pharfp(
    mut phar: *const phar_archive_data,
) -> *mut php_stream {
    if (*phar).is_persistent() == 0 {
        return (*phar).fp;
    }
    return (*phar_globals.cached_fp.offset((*phar).phar_pos as isize)).fp;
}
static mut phar_ops: php_stream_ops = unsafe {
    _php_stream_ops {
        write: Some(
            phar_stream_write
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        read: Some(
            phar_stream_read
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        close: Some(
            phar_stream_close
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        flush: Some(
            phar_stream_flush
                as unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int,
        ),
        label: b"phar stream\0" as *const u8 as *const ::core::ffi::c_char,
        seek: Some(
            phar_stream_seek
                as unsafe extern "C" fn(
                    *mut php_stream,
                    zend_off_t,
                    ::core::ffi::c_int,
                    *mut zend_off_t,
                ) -> ::core::ffi::c_int,
        ),
        cast: None,
        stat: Some(
            phar_stream_stat
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_statbuf,
                ) -> ::core::ffi::c_int,
        ),
        set_option: None,
    }
};
static mut phar_stream_wops: php_stream_wrapper_ops = unsafe {
    _php_stream_wrapper_ops {
        stream_opener: Some(
            phar_wrapper_open_url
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
        stream_stat: None,
        url_stat: Some(
            phar_wrapper_stat
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut php_stream_statbuf,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
        dir_opener: Some(
            phar_wrapper_open_dir
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut *mut zend_string,
                    *mut php_stream_context,
                ) -> *mut php_stream,
        ),
        label: b"phar\0" as *const u8 as *const ::core::ffi::c_char,
        unlink: Some(
            phar_wrapper_unlink
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
        rename: Some(
            phar_wrapper_rename
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
        stream_mkdir: Some(
            phar_wrapper_mkdir
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
        stream_rmdir: Some(
            phar_wrapper_rmdir
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
        stream_metadata: None,
    }
};
#[no_mangle]
pub static mut php_stream_phar_wrapper: php_stream_wrapper = unsafe {
    _php_stream_wrapper {
        wops: &raw const phar_stream_wops,
        abstract_0: NULL_0,
        is_url: 0 as ::core::ffi::c_int,
    }
};
#[no_mangle]
pub unsafe extern "C" fn phar_parse_url(
    mut wrapper: *mut php_stream_wrapper,
    mut filename: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
) -> *mut php_url {
    let mut resource: *mut php_url = ::core::ptr::null_mut::<php_url>();
    let mut arch: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut entry: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut arch_len: size_t = 0;
    let mut entry_len: size_t = 0;
    if strncasecmp(
        filename,
        b"phar://\0" as *const u8 as *const ::core::ffi::c_char,
        7 as size_t,
    ) != 0
    {
        return ::core::ptr::null_mut::<php_url>();
    }
    if *mode.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == 'a' as i32
    {
        if php_zend_type_core::flags_are_clear(options, PHP_STREAM_URL_STAT_QUIET) {
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"phar error: open mode append not supported\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return ::core::ptr::null_mut::<php_url>();
    }
    if phar_split_fname(
        filename,
        strlen(filename),
        &raw mut arch,
        &raw mut arch_len,
        &raw mut entry,
        &raw mut entry_len,
        2 as ::core::ffi::c_int,
        (if *mode.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 'w' as i32
        {
            2 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }),
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        if php_zend_type_core::flags_are_clear(options, PHP_STREAM_URL_STAT_QUIET) {
            if php_zend_type_core::ptr_is_present(arch.is_null()) && php_zend_type_core::ptr_is_absent(entry.is_null()) {
                php_stream_wrapper_log_error(
                    wrapper,
                    options,
                    b"phar error: no directory in \"%s\", must have at least phar://%s/ for root directory (always use full path to a new phar)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    filename,
                    arch,
                );
                arch = ::core::ptr::null_mut::<::core::ffi::c_char>();
            } else {
                php_stream_wrapper_log_error(
                    wrapper,
                    options,
                    b"phar error: invalid url or non-existent phar \"%s\"\0" as *const u8
                        as *const ::core::ffi::c_char,
                    filename,
                );
            }
        }
        return ::core::ptr::null_mut::<php_url>();
    }
    resource = _ecalloc(1 as size_t, ::core::mem::size_of::<php_url>() as size_t)
        as *mut php_url;
    (*resource).scheme = zend_string_init(
        b"phar\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"phar\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*resource).host = zend_string_init(arch, arch_len, 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
    _efree(arch as *mut ::core::ffi::c_void);
    (*resource).path = zend_string_init(entry, entry_len, 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
    _efree(entry as *mut ::core::ffi::c_void);
    if *mode.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == 'w' as i32
        || *mode.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 'r' as i32
            && *mode.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '+' as i32
    {
        let mut pphar: *mut phar_archive_data = ::core::ptr::null_mut::<
            phar_archive_data,
        >();
        let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<
            phar_archive_data,
        >();
        if phar_globals.request_init as ::core::ffi::c_int != 0
            && php_zend_type_core::flags_are_clear(phar_globals.phar_fname_map.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t)
            && {
                pphar = zend_hash_find_ptr(
                    &raw mut phar_globals.phar_fname_map,
                    (*resource).host as *mut zend_string,
                ) as *mut phar_archive_data;
                php_zend_type_core::ptr_is_absent(pphar.is_null())
            }
        {
            pphar = ::core::ptr::null_mut::<phar_archive_data>();
        }
        if phar_globals.readonly as ::core::ffi::c_int != 0
            && (php_zend_type_core::ptr_is_absent(pphar.is_null()) || (*pphar).is_data() == 0)
        {
            if php_zend_type_core::flags_are_clear(options, PHP_STREAM_URL_STAT_QUIET) {
                php_stream_wrapper_log_error(
                    wrapper,
                    options,
                    b"phar error: write operations disabled by the php.ini setting phar.readonly\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            php_url_free(resource);
            return ::core::ptr::null_mut::<php_url>();
        }
        if phar_open_or_create_filename(
            &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
            (*(*resource).host).len,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            0 as size_t,
            0 as ::core::ffi::c_int != 0,
            options as uint32_t,
            &raw mut phar,
            &raw mut error,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                if php_zend_type_core::flags_are_clear(options, PHP_STREAM_URL_STAT_QUIET) {
                    php_stream_wrapper_log_error(
                        wrapper,
                        options,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        error,
                    );
                }
                _efree(error as *mut ::core::ffi::c_void);
            }
            php_url_free(resource);
            return ::core::ptr::null_mut::<php_url>();
        }
        if (*phar).is_persistent() as ::core::ffi::c_int != 0
            && FAILURE as ::core::ffi::c_int
                == phar_copy_on_write(&raw mut phar) as ::core::ffi::c_int
        {
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    &raw mut error,
                    0 as size_t,
                    b"Cannot open cached phar '%s' as writeable, copy on write failed\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
                );
                if php_zend_type_core::flags_are_clear(options, PHP_STREAM_URL_STAT_QUIET) {
                    php_stream_wrapper_log_error(
                        wrapper,
                        options,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        error,
                    );
                }
                _efree(error as *mut ::core::ffi::c_void);
            }
            php_url_free(resource);
            return ::core::ptr::null_mut::<php_url>();
        }
    } else if phar_open_from_filename(
        &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
        (*(*resource).host).len,
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        0 as size_t,
        options as uint32_t,
        ::core::ptr::null_mut::<*mut phar_archive_data>(),
        &raw mut error,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            if php_zend_type_core::flags_are_clear(options, PHP_STREAM_URL_STAT_QUIET) {
                php_stream_wrapper_log_error(
                    wrapper,
                    options,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    error,
                );
            }
            _efree(error as *mut ::core::ffi::c_void);
        }
        php_url_free(resource);
        return ::core::ptr::null_mut::<php_url>();
    }
    return resource;
}
unsafe extern "C" fn phar_wrapper_open_url(
    mut wrapper: *mut php_stream_wrapper,
    mut path: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut opened_path: *mut *mut zend_string,
    mut context: *mut php_stream_context,
) -> *mut php_stream {
    let mut current_block: u64;
    let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    let mut idata: *mut phar_entry_data = ::core::ptr::null_mut::<phar_entry_data>();
    let mut internal_file: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pharcontext: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut resource: *mut php_url = ::core::ptr::null_mut::<php_url>();
    let mut fpf: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut pzoption: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut metadata: *mut zval = ::core::ptr::null_mut::<zval>();
    resource = phar_parse_url(wrapper, path, mode, options);
    if php_zend_type_core::ptr_is_absent(resource.is_null()) {
        return ::core::ptr::null_mut::<php_stream>();
    }
    if php_zend_type_core::ptr_is_absent((*resource).scheme.is_null()) || php_zend_type_core::ptr_is_absent((*resource).host.is_null())
        || php_zend_type_core::ptr_is_absent((*resource).path.is_null())
    {
        php_url_free(resource);
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"phar error: invalid url \"%s\"\0" as *const u8
                as *const ::core::ffi::c_char,
            path,
        );
        return ::core::ptr::null_mut::<php_stream>();
    }
    if !((*(*resource).scheme).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*(*resource).scheme).val as *mut ::core::ffi::c_char,
            (*(*resource).scheme).len,
            b"phar\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0)
    {
        php_url_free(resource);
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"phar error: not a phar stream url \"%s\"\0" as *const u8
                as *const ::core::ffi::c_char,
            path,
        );
        return ::core::ptr::null_mut::<php_stream>();
    }
    phar_request_initialize();
    internal_file = _estrndup(
        (&raw mut (*(*resource).path).val as *mut ::core::ffi::c_char)
            .offset(1 as ::core::ffi::c_int as isize),
        (*(*resource).path).len.wrapping_sub(1 as size_t),
    );
    if *mode.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == 'w' as i32
        || *mode.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 'r' as i32
            && *mode.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '+' as i32
    {
        idata = phar_get_or_create_entry_data(
            &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
            (*(*resource).host).len,
            internal_file,
            strlen(internal_file),
            mode,
            0 as ::core::ffi::c_char,
            &raw mut error,
            1 as ::core::ffi::c_int,
        );
        if php_zend_type_core::ptr_is_absent(idata.is_null()) {
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                php_stream_wrapper_log_error(
                    wrapper,
                    options,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    error,
                );
                _efree(error as *mut ::core::ffi::c_void);
            } else {
                php_stream_wrapper_log_error(
                    wrapper,
                    options,
                    b"phar error: file \"%s\" could not be created in phar \"%s\"\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    internal_file,
                    &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
                );
            }
            _efree(internal_file as *mut ::core::ffi::c_void);
            php_url_free(resource);
            return ::core::ptr::null_mut::<php_stream>();
        }
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            _efree(error as *mut ::core::ffi::c_void);
        }
        fpf = _php_stream_alloc(
            &raw const phar_ops,
            idata as *mut ::core::ffi::c_void,
            ::core::ptr::null::<::core::ffi::c_char>(),
            mode,
        );
        php_url_free(resource);
        _efree(internal_file as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(context.is_null())
            && zval_get_type(&raw mut (*context).options) as ::core::ffi::c_int
                != IS_UNDEF
            && {
                pzoption = zend_hash_str_find_ind(
                    (if zval_get_type(&raw mut (*context).options) as ::core::ffi::c_int
                        == IS_ARRAY
                    {
                        (*context).options.value.arr as *mut _zend_array
                    } else {
                        (if zval_get_type(&raw mut (*context).options)
                            as ::core::ffi::c_int == IS_OBJECT
                        {
                            (*(*(*context).options.value.obj).handlers)
                                .get_properties
                                .expect(
                                    "non-null function pointer",
                                )((*context).options.value.obj as *mut zend_object)
                                as *mut _zend_array
                        } else {
                            ::core::ptr::null_mut::<_zend_array>()
                        })
                    }),
                    b"phar\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as *mut zval;
                php_zend_type_core::ptr_is_present(pzoption.is_null())
            }
        {
            pharcontext = (if zval_get_type(pzoption) as ::core::ffi::c_int == IS_ARRAY {
                (*pzoption).value.arr as *mut _zend_array
            } else if zval_get_type(pzoption) as ::core::ffi::c_int == IS_OBJECT {
                (*(*(*pzoption).value.obj).handlers)
                    .get_properties
                    .expect(
                        "non-null function pointer",
                    )((*pzoption).value.obj as *mut zend_object) as *mut _zend_array
            } else {
                ::core::ptr::null_mut::<_zend_array>()
            }) as *mut HashTable;
            if (*(*idata).internal_file).uncompressed_filesize == 0 as uint32_t
                && (*(*idata).internal_file).compressed_filesize == 0 as uint32_t
                && {
                    pzoption = zend_hash_str_find_ind(
                        pharcontext,
                        b"compress\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    php_zend_type_core::ptr_is_present(pzoption.is_null())
                } && zval_get_type(pzoption) as ::core::ffi::c_int == IS_LONG
                && (*pzoption).value.lval & !PHAR_ENT_COMPRESSION_MASK as zend_long
                    == 0 as zend_long
            {
                (*(*idata).internal_file).flags
                    &= !PHAR_ENT_COMPRESSION_MASK as uint32_t;
                (*(*idata).internal_file).flags = ((*(*idata).internal_file).flags
                    as zend_long | (*pzoption).value.lval) as uint32_t;
            }
            pzoption = zend_hash_str_find_ind(
                pharcontext,
                b"metadata\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            if php_zend_type_core::ptr_is_present(pzoption.is_null()) {
                phar_metadata_tracker_free(
                    &raw mut (*(*idata).internal_file).metadata_tracker,
                    (*(*idata).internal_file).is_persistent() != 0,
                );
                metadata = pzoption;
                let mut _z3: *mut zval = metadata;
                if php_zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
                    if ((*_z3).u1.type_info & 0xff as uint32_t == 10 as uint32_t)
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        _z3 = &raw mut (*(*_z3).value.ref_0).val as *mut zval;
                        if php_zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t)
                        {
                            zval_addref_p(_z3 as *mut zval);
                        }
                    } else {
                        zval_addref_p(_z3 as *mut zval);
                    }
                }
                let mut _z1: *mut zval = &raw mut (*(*idata).internal_file)
                    .metadata_tracker
                    .val;
                let mut _z2: *const zval = _z3;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                (*(*idata).phar).set_is_modified(1 as uint32_t as uint32_t);
            }
        }
        if php_zend_type_core::ptr_is_present(opened_path.is_null()) {
            *opened_path = zend_strpprintf_unchecked(
                MAXPATHLEN as size_t,
                b"phar://%s/%S\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*idata).phar).fname,
                (*(*idata).internal_file).filename,
            );
        }
        return fpf;
    } else {
        if *internal_file == 0 && php_zend_type_core::flags_any_set(options, STREAM_OPEN_FOR_INCLUDE) {
            if FAILURE as ::core::ffi::c_int
                == phar_get_archive(
                    &raw mut phar,
                    &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
                    (*(*resource).host).len,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    0 as size_t,
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                ) as ::core::ffi::c_int
            {
                php_stream_wrapper_log_error(
                    wrapper,
                    options,
                    b"file %s is not a valid phar archive\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
                );
                _efree(internal_file as *mut ::core::ffi::c_void);
                php_url_free(resource);
                return ::core::ptr::null_mut::<php_stream>();
            }
            if (*phar).is_tar() as ::core::ffi::c_int != 0
                || (*phar).is_zip() as ::core::ffi::c_int != 0
            {
                if FAILURE as ::core::ffi::c_int
                    == phar_get_entry_data(
                        &raw mut idata,
                        &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
                        (*(*resource).host).len,
                        b".phar/stub.php\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        b"r\0" as *const u8 as *const ::core::ffi::c_char,
                        0 as ::core::ffi::c_char,
                        &raw mut error,
                        0 as ::core::ffi::c_int,
                    ) as ::core::ffi::c_int || php_zend_type_core::ptr_is_absent(idata.is_null())
                {
                    current_block = 16419861357486249423;
                } else {
                    _efree(internal_file as *mut ::core::ffi::c_void);
                    if php_zend_type_core::ptr_is_present(opened_path.is_null()) {
                        *opened_path = zend_strpprintf(
                            MAXPATHLEN as size_t,
                            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                            (*phar).fname,
                        );
                    }
                    php_url_free(resource);
                    current_block = 13701363580996591051;
                }
            } else {
                let mut stream: *mut php_stream = phar_get_pharfp(phar);
                if php_zend_type_core::ptr_is_absent(stream.is_null()) {
                    if (FAILURE as ::core::ffi::c_int
                        == phar_open_archive_fp(phar) as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        php_stream_wrapper_log_error(
                            wrapper,
                            options,
                            b"phar error: could not reopen phar \"%s\"\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
                        );
                        _efree(internal_file as *mut ::core::ffi::c_void);
                        php_url_free(resource);
                        return ::core::ptr::null_mut::<php_stream>();
                    }
                    stream = phar_get_pharfp(phar);
                }
                let mut entry: *mut phar_entry_info = ::core::ptr::null_mut::<
                    phar_entry_info,
                >();
                entry = _ecalloc(
                    1 as size_t,
                    ::core::mem::size_of::<phar_entry_info>() as size_t,
                ) as *mut phar_entry_info;
                (*entry).set_is_temp_dir(1 as uint32_t as uint32_t);
                (*entry).filename = zend_empty_string as *mut zend_string;
                (*entry).phar = phar;
                (*entry).offset_abs = 0 as zend_long;
                (*entry).offset = (*entry).offset_abs;
                (*entry).uncompressed_filesize = (*phar).halt_offset as uint32_t;
                (*entry).compressed_filesize = (*entry).uncompressed_filesize;
                (*entry).set_is_crc_checked(1 as uint32_t as uint32_t);
                idata = _ecalloc(
                    1 as size_t,
                    ::core::mem::size_of::<phar_entry_data>() as size_t,
                ) as *mut phar_entry_data;
                (*idata).fp = stream;
                (*idata).phar = phar;
                (*idata).internal_file = entry;
                if (*phar).is_persistent() == 0 {
                    (*(*entry).phar).refcount += 1;
                    phar_fp_addref(phar, stream);
                }
                (*entry).fp_refcount += 1;
                php_url_free(resource);
                if php_zend_type_core::ptr_is_present(opened_path.is_null()) {
                    *opened_path = zend_strpprintf(
                        MAXPATHLEN as size_t,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        (*phar).fname,
                    );
                }
                _efree(internal_file as *mut ::core::ffi::c_void);
                current_block = 13701363580996591051;
            }
        } else if FAILURE as ::core::ffi::c_int
            == phar_get_entry_data(
                &raw mut idata,
                &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
                (*(*resource).host).len,
                internal_file,
                strlen(internal_file),
                b"r\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_char,
                &raw mut error,
                0 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int || php_zend_type_core::ptr_is_absent(idata.is_null())
        {
            current_block = 16419861357486249423;
        } else {
            php_url_free(resource);
            if (*(*idata).internal_file).is_crc_checked() == 0
                && phar_postprocess_file(
                    idata,
                    (*(*idata).internal_file).crc32,
                    &raw mut error,
                    2 as ::core::ffi::c_int,
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
            {
                php_stream_wrapper_log_error(
                    wrapper,
                    options,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    error,
                );
                _efree(error as *mut ::core::ffi::c_void);
                phar_entry_delref(idata);
                _efree(internal_file as *mut ::core::ffi::c_void);
                return ::core::ptr::null_mut::<php_stream>();
            }
            if !phar_globals.cwd_init && php_zend_type_core::flags_any_set(options, STREAM_OPEN_FOR_INCLUDE) {
                let mut entry_0: *mut ::core::ffi::c_char = &raw mut (*(*(*idata)
                    .internal_file)
                    .filename)
                    .val as *mut ::core::ffi::c_char;
                let mut cwd: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                phar_globals.cwd_init = 1 as ::core::ffi::c_int != 0;
                if ((*(*idata).phar).is_tar() as ::core::ffi::c_int != 0
                    || (*(*idata).phar).is_zip() as ::core::ffi::c_int != 0)
                    && zend_string_equals_cstr(
                        (*(*idata).internal_file).filename,
                        b".phar/stub.php\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as ::core::ffi::c_int != 0
                {
                    phar_globals.cwd_init = 0 as ::core::ffi::c_int != 0;
                } else {
                    cwd = strrchr(entry_0, '/' as i32);
                    if php_zend_type_core::ptr_is_present(cwd.is_null()) {
                        phar_globals.cwd_len = cwd.offset_from(entry_0)
                            as ::core::ffi::c_long as uint32_t;
                        phar_globals.cwd = _estrndup(
                            entry_0,
                            phar_globals.cwd_len as size_t,
                        );
                    } else {
                        phar_globals.cwd_len = 0 as uint32_t;
                        phar_globals.cwd = ::core::ptr::null_mut::<
                            ::core::ffi::c_char,
                        >();
                    }
                }
            }
            if php_zend_type_core::ptr_is_present(opened_path.is_null()) {
                *opened_path = zend_strpprintf_unchecked(
                    MAXPATHLEN as size_t,
                    b"phar://%s/%S\0" as *const u8 as *const ::core::ffi::c_char,
                    (*(*idata).phar).fname,
                    (*(*idata).internal_file).filename,
                );
            }
            _efree(internal_file as *mut ::core::ffi::c_void);
            current_block = 13701363580996591051;
        }
        match current_block {
            13701363580996591051 => {
                fpf = _php_stream_alloc(
                    &raw const phar_ops,
                    idata as *mut ::core::ffi::c_void,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    mode,
                );
                return fpf;
            }
            _ => {
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    php_stream_wrapper_log_error(
                        wrapper,
                        options,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        error,
                    );
                    _efree(error as *mut ::core::ffi::c_void);
                } else {
                    php_stream_wrapper_log_error(
                        wrapper,
                        options,
                        b"phar error: \"%s\" is not a file in phar \"%s\"\0" as *const u8
                            as *const ::core::ffi::c_char,
                        internal_file,
                        &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
                    );
                }
                _efree(internal_file as *mut ::core::ffi::c_void);
                php_url_free(resource);
                return ::core::ptr::null_mut::<php_stream>();
            }
        }
    };
}
unsafe extern "C" fn phar_stream_close(
    mut stream: *mut php_stream,
    mut close_handle: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = phar_stream_flush(stream);
    phar_entry_delref((*stream).abstract_0 as *mut phar_entry_data);
    return ret;
}
unsafe extern "C" fn phar_stream_read(
    mut stream: *mut php_stream,
    mut buf: *mut ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut data: *mut phar_entry_data = (*stream).abstract_0 as *mut phar_entry_data;
    let mut got: ssize_t = 0;
    let mut entry: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    if !(*(*data).internal_file).link.is_null() {
        entry = phar_get_link_source((*data).internal_file);
    } else {
        entry = (*data).internal_file;
    }
    if (*entry).is_deleted() != 0 {
        (*stream).set_eof(1 as uint16_t as uint16_t);
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    _php_stream_seek(
        (*data).fp,
        (*data).position + (*data).zero,
        0 as ::core::ffi::c_int,
    );
    got = _php_stream_read(
        (*data).fp,
        buf,
        if count
            < ((*entry).uncompressed_filesize as zend_off_t - (*data).position) as size_t
        {
            count
        } else {
            ((*entry).uncompressed_filesize as zend_off_t - (*data).position) as size_t
        },
    );
    (*data).position = _php_stream_tell((*data).fp) - (*data).zero;
    (*stream)
        .set_eof(
            ((*data).position == (*entry).uncompressed_filesize as zend_off_t)
                as ::core::ffi::c_int as uint16_t as uint16_t,
        );
    return got;
}
unsafe extern "C" fn phar_stream_seek(
    mut stream: *mut php_stream,
    mut offset: zend_off_t,
    mut whence: ::core::ffi::c_int,
    mut newoffset: *mut zend_off_t,
) -> ::core::ffi::c_int {
    let mut data: *mut phar_entry_data = (*stream).abstract_0 as *mut phar_entry_data;
    let mut entry: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    let mut res: ::core::ffi::c_int = 0;
    let mut temp: zend_ulong = 0;
    if !(*(*data).internal_file).link.is_null() {
        entry = phar_get_link_source((*data).internal_file);
    } else {
        entry = (*data).internal_file;
    }
    match whence {
        SEEK_END => {
            temp = ((*data).zero as zend_ulong)
                .wrapping_add((*entry).uncompressed_filesize as zend_ulong)
                .wrapping_add(offset as zend_ulong);
        }
        SEEK_CUR => {
            temp = ((*data).zero as zend_ulong)
                .wrapping_add((*data).position as zend_ulong)
                .wrapping_add(offset as zend_ulong);
        }
        SEEK_SET => {
            temp = ((*data).zero as zend_ulong).wrapping_add(offset as zend_ulong);
        }
        _ => {
            temp = 0 as zend_ulong;
        }
    }
    let mut temp_signed: zend_off_t = temp as zend_off_t;
    if temp_signed > (*data).zero + (*entry).uncompressed_filesize as zend_off_t {
        return -(1 as ::core::ffi::c_int);
    }
    if temp_signed < (*data).zero {
        return -(1 as ::core::ffi::c_int);
    }
    res = _php_stream_seek((*data).fp, temp_signed, 0 as ::core::ffi::c_int);
    *newoffset = _php_stream_tell((*data).fp) - (*data).zero;
    (*data).position = *newoffset;
    return res;
}
unsafe extern "C" fn phar_stream_write(
    mut stream: *mut php_stream,
    mut buf: *const ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut data: *mut phar_entry_data = (*stream).abstract_0 as *mut phar_entry_data;
    _php_stream_seek(
        (*data).fp,
        (*data).position + (*data).zero,
        0 as ::core::ffi::c_int,
    );
    if count != _php_stream_write((*data).fp, buf, count) as size_t {
        php_stream_wrapper_log_error(
            (*stream).wrapper,
            (*stream).flags as ::core::ffi::c_int,
            b"phar error: Could not write %d characters to \"%s\" in phar \"%s\"\0"
                as *const u8 as *const ::core::ffi::c_char,
            count as ::core::ffi::c_int,
            &raw mut (*(*(*data).internal_file).filename).val
                as *mut ::core::ffi::c_char,
            (*(*data).phar).fname,
        );
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    (*data).position = _php_stream_tell((*data).fp) - (*data).zero;
    if (*data).position > (*(*data).internal_file).uncompressed_filesize as zend_off_t {
        (*(*data).internal_file).uncompressed_filesize = (*data).position as uint32_t;
    }
    (*(*data).internal_file).compressed_filesize = (*(*data).internal_file)
        .uncompressed_filesize;
    (*(*data).internal_file).old_flags = (*(*data).internal_file).flags;
    (*(*data).internal_file).set_is_modified(1 as uint32_t as uint32_t);
    return count as ssize_t;
}
unsafe extern "C" fn phar_stream_flush(
    mut stream: *mut php_stream,
) -> ::core::ffi::c_int {
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ret: ::core::ffi::c_int = 0;
    let mut data: *mut phar_entry_data = (*stream).abstract_0 as *mut phar_entry_data;
    if (*(*data).internal_file).is_modified() != 0 {
        (*(*data).internal_file).timestamp = time(::core::ptr::null_mut::<time_t>())
            as uint32_t;
        ret = phar_flush((*data).phar, &raw mut error);
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            php_stream_wrapper_log_error(
                (*stream).wrapper,
                REPORT_ERRORS,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
        }
        return ret;
    } else {
        return EOF
    };
}
#[no_mangle]
pub unsafe extern "C" fn phar_dostat(
    mut phar: *mut phar_archive_data,
    mut data: *mut phar_entry_info,
    mut ssb: *mut php_stream_statbuf,
    mut is_temp_dir: bool,
) {
    memset(
        ssb as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stream_statbuf>() as size_t,
    );
    if !is_temp_dir && (*data).is_dir() == 0 {
        (*ssb).sb.st_size = (*data).uncompressed_filesize as __off_t;
        (*ssb).sb.st_mode = ((*data).flags & PHAR_ENT_PERM_MASK as uint32_t) as __mode_t;
        (*ssb).sb.st_mode |= S_IFREG as __mode_t;
        (*ssb).sb.st_mtim.tv_sec = (*data).timestamp as __time_t;
        (*ssb).sb.st_atim.tv_sec = (*data).timestamp as __time_t;
        (*ssb).sb.st_ctim.tv_sec = (*data).timestamp as __time_t;
    } else if !is_temp_dir && (*data).is_dir() as ::core::ffi::c_int != 0 {
        (*ssb).sb.st_size = 0 as __off_t;
        (*ssb).sb.st_mode = ((*data).flags & PHAR_ENT_PERM_MASK as uint32_t) as __mode_t;
        (*ssb).sb.st_mode |= S_IFDIR as __mode_t;
        (*ssb).sb.st_mtim.tv_sec = (*data).timestamp as __time_t;
        (*ssb).sb.st_atim.tv_sec = (*data).timestamp as __time_t;
        (*ssb).sb.st_ctim.tv_sec = (*data).timestamp as __time_t;
    } else {
        (*ssb).sb.st_size = 0 as __off_t;
        (*ssb).sb.st_mode = 0o777 as __mode_t;
        (*ssb).sb.st_mode |= S_IFDIR as __mode_t;
        (*ssb).sb.st_mtim.tv_sec = (*phar).max_timestamp as __time_t;
        (*ssb).sb.st_atim.tv_sec = (*phar).max_timestamp as __time_t;
        (*ssb).sb.st_ctim.tv_sec = (*phar).max_timestamp as __time_t;
    }
    if (*phar).is_writeable() == 0 {
        (*ssb).sb.st_mode = (*ssb).sb.st_mode & 0o555 as __mode_t
            | (*ssb).sb.st_mode & !(0o777 as ::core::ffi::c_int) as __mode_t;
    }
    (*ssb).sb.st_nlink = 1 as __nlink_t;
    (*ssb).sb.st_rdev = -(1 as ::core::ffi::c_int) as __dev_t;
    (*ssb).sb.st_dev = 0xc as __dev_t;
    if !is_temp_dir {
        (*ssb).sb.st_ino = (*data).inode as __ino_t;
    }
    (*ssb).sb.st_blksize = -(1 as ::core::ffi::c_int) as __blksize_t;
    (*ssb).sb.st_blocks = -(1 as ::core::ffi::c_int) as __blkcnt_t;
}
unsafe extern "C" fn phar_stream_stat(
    mut stream: *mut php_stream,
    mut ssb: *mut php_stream_statbuf,
) -> ::core::ffi::c_int {
    let mut data: *mut phar_entry_data = (*stream).abstract_0 as *mut phar_entry_data;
    if php_zend_type_core::ptr_is_absent(ssb.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    phar_dostat((*data).phar, (*data).internal_file, ssb, 0 as ::core::ffi::c_int != 0);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn phar_wrapper_stat(
    mut wrapper: *mut php_stream_wrapper,
    mut url: *const ::core::ffi::c_char,
    mut flags: ::core::ffi::c_int,
    mut ssb: *mut php_stream_statbuf,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut resource: *mut php_url = ::core::ptr::null_mut::<php_url>();
    let mut internal_file: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    let mut entry: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    let mut internal_file_len: size_t = 0;
    resource = phar_parse_url(
        wrapper,
        url,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
        flags | PHP_STREAM_URL_STAT_QUIET,
    );
    if php_zend_type_core::ptr_is_absent(resource.is_null()) {
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_absent((*resource).scheme.is_null()) || php_zend_type_core::ptr_is_absent((*resource).host.is_null())
        || php_zend_type_core::ptr_is_absent((*resource).path.is_null())
    {
        php_url_free(resource);
        return FAILURE as ::core::ffi::c_int;
    }
    if !((*(*resource).scheme).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*(*resource).scheme).val as *mut ::core::ffi::c_char,
            (*(*resource).scheme).len,
            b"phar\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0)
    {
        php_url_free(resource);
        return FAILURE as ::core::ffi::c_int;
    }
    phar_request_initialize();
    internal_file = (&raw mut (*(*resource).path).val as *mut ::core::ffi::c_char)
        .offset(1 as ::core::ffi::c_int as isize);
    if FAILURE as ::core::ffi::c_int
        == phar_get_archive(
            &raw mut phar,
            &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
            (*(*resource).host).len,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            0 as size_t,
            &raw mut error,
        ) as ::core::ffi::c_int
    {
        php_url_free(resource);
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            _efree(error as *mut ::core::ffi::c_void);
        }
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        _efree(error as *mut ::core::ffi::c_void);
    }
    if *internal_file as ::core::ffi::c_int == '\0' as i32 {
        phar_dostat(
            phar,
            ::core::ptr::null_mut::<phar_entry_info>(),
            ssb,
            1 as ::core::ffi::c_int != 0,
        );
        php_url_free(resource);
        return SUCCESS as ::core::ffi::c_int;
    }
    if !(php_zend_type_core::flags_are_clear((*phar).manifest.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t))
    {
        php_url_free(resource);
        return FAILURE as ::core::ffi::c_int;
    }
    internal_file_len = strlen(internal_file);
    entry = zend_hash_str_find_ptr(
        &raw mut (*phar).manifest,
        internal_file,
        internal_file_len,
    ) as *mut phar_entry_info;
    if php_zend_type_core::ptr_is_present(entry.is_null()) {
        phar_dostat(phar, entry, ssb, 0 as ::core::ffi::c_int != 0);
        php_url_free(resource);
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_hash_str_exists(
        &raw mut (*phar).virtual_dirs,
        internal_file,
        internal_file_len,
    ) {
        phar_dostat(
            phar,
            ::core::ptr::null_mut::<phar_entry_info>(),
            ssb,
            1 as ::core::ffi::c_int != 0,
        );
        php_url_free(resource);
        return SUCCESS as ::core::ffi::c_int;
    }
    if php_zend_type_core::flags_are_clear((*phar).mounted_dirs.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t) && zend_hash_num_elements(&raw mut (*phar).mounted_dirs) != 0
    {
        let mut str_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut __ht: *const HashTable = &raw mut (*phar).mounted_dirs;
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
            if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                str_key = (*_p).key as *mut zend_string;
                if !((*str_key).len >= internal_file_len
                    || strncmp(
                        &raw mut (*str_key).val as *mut ::core::ffi::c_char,
                        internal_file,
                        (*str_key).len,
                    ) != 0)
                {
                    let mut test: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut test_len: size_t = 0;
                    let mut ssbi: php_stream_statbuf = _php_stream_statbuf {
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
                            st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
                            st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
                            st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
                            __glibc_reserved: [0; 3],
                        },
                    };
                    entry = zend_hash_find_ptr(
                        &raw mut (*phar).manifest,
                        str_key as *mut zend_string,
                    ) as *mut phar_entry_info;
                    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
                        break;
                    }
                    if php_zend_type_core::ptr_is_absent((*entry).tmp.is_null()) || (*entry).is_mounted() == 0 {
                        break;
                    }
                    test_len = zend_spprintf(
                        &raw mut test,
                        MAXPATHLEN as size_t,
                        b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                        (*entry).tmp,
                        internal_file.offset((*str_key).len as isize),
                    );
                    if SUCCESS as ::core::ffi::c_int
                        != _php_stream_stat_path(
                            test,
                            0 as ::core::ffi::c_int,
                            &raw mut ssbi,
                            ::core::ptr::null_mut::<php_stream_context>(),
                        )
                    {
                        _efree(test as *mut ::core::ffi::c_void);
                    } else if SUCCESS as ::core::ffi::c_int
                        != phar_mount_entry(
                            phar,
                            test,
                            test_len,
                            internal_file,
                            internal_file_len,
                        ) as ::core::ffi::c_int
                    {
                        _efree(test as *mut ::core::ffi::c_void);
                        break;
                    } else {
                        _efree(test as *mut ::core::ffi::c_void);
                        entry = zend_hash_str_find_ptr(
                            &raw mut (*phar).manifest,
                            internal_file,
                            internal_file_len,
                        ) as *mut phar_entry_info;
                        if php_zend_type_core::ptr_is_absent(entry.is_null()) {
                            break;
                        }
                        phar_dostat(phar, entry, ssb, 0 as ::core::ffi::c_int != 0);
                        php_url_free(resource);
                        return SUCCESS as ::core::ffi::c_int;
                    }
                }
            }
            _p = _p.offset(1);
        }
    }
    php_url_free(resource);
    return FAILURE as ::core::ffi::c_int;
}
unsafe extern "C" fn phar_wrapper_unlink(
    mut wrapper: *mut php_stream_wrapper,
    mut url: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut resource: *mut php_url = ::core::ptr::null_mut::<php_url>();
    let mut internal_file: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut internal_file_len: size_t = 0;
    let mut idata: *mut phar_entry_data = ::core::ptr::null_mut::<phar_entry_data>();
    let mut pphar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    resource = phar_parse_url(
        wrapper,
        url,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        options,
    );
    if php_zend_type_core::ptr_is_absent(resource.is_null()) {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"phar error: unlink failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_absent((*resource).scheme.is_null()) || php_zend_type_core::ptr_is_absent((*resource).host.is_null())
        || php_zend_type_core::ptr_is_absent((*resource).path.is_null())
    {
        php_url_free(resource);
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"phar error: invalid url \"%s\"\0" as *const u8
                as *const ::core::ffi::c_char,
            url,
        );
        return 0 as ::core::ffi::c_int;
    }
    if !((*(*resource).scheme).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*(*resource).scheme).val as *mut ::core::ffi::c_char,
            (*(*resource).scheme).len,
            b"phar\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0)
    {
        php_url_free(resource);
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"phar error: not a phar stream url \"%s\"\0" as *const u8
                as *const ::core::ffi::c_char,
            url,
        );
        return 0 as ::core::ffi::c_int;
    }
    phar_request_initialize();
    pphar = zend_hash_find_ptr(
        &raw mut phar_globals.phar_fname_map,
        (*resource).host as *mut zend_string,
    ) as *mut phar_archive_data;
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (php_zend_type_core::ptr_is_absent(pphar.is_null()) || (*pphar).is_data() == 0)
    {
        php_url_free(resource);
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"phar error: write operations disabled by the php.ini setting phar.readonly\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int;
    }
    internal_file = _estrndup(
        (&raw mut (*(*resource).path).val as *mut ::core::ffi::c_char)
            .offset(1 as ::core::ffi::c_int as isize),
        (*(*resource).path).len.wrapping_sub(1 as size_t),
    );
    internal_file_len = (*(*resource).path).len.wrapping_sub(1 as size_t);
    if FAILURE as ::core::ffi::c_int
        == phar_get_entry_data(
            &raw mut idata,
            &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
            (*(*resource).host).len,
            internal_file,
            internal_file_len,
            b"r\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            &raw mut error,
            1 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int
    {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"unlink of \"%s\" failed: %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                url,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
        } else {
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"unlink of \"%s\" failed, file does not exist\0" as *const u8
                    as *const ::core::ffi::c_char,
                url,
            );
        }
        _efree(internal_file as *mut ::core::ffi::c_void);
        php_url_free(resource);
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        _efree(error as *mut ::core::ffi::c_void);
    }
    if (*(*idata).internal_file).fp_refcount > 1 as ::core::ffi::c_int {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"phar error: \"%s\" in phar \"%s\", has open file pointers, cannot unlink\0"
                as *const u8 as *const ::core::ffi::c_char,
            internal_file,
            &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
        );
        _efree(internal_file as *mut ::core::ffi::c_void);
        php_url_free(resource);
        phar_entry_delref(idata);
        return 0 as ::core::ffi::c_int;
    }
    php_url_free(resource);
    _efree(internal_file as *mut ::core::ffi::c_void);
    phar_entry_remove(idata, &raw mut error);
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn phar_wrapper_rename(
    mut wrapper: *mut php_stream_wrapper,
    mut url_from: *const ::core::ffi::c_char,
    mut url_to: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut resource_from: *mut php_url = ::core::ptr::null_mut::<php_url>();
    let mut resource_to: *mut php_url = ::core::ptr::null_mut::<php_url>();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    let mut pfrom: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    let mut pto: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    let mut entry: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    let mut is_dir: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut is_modified: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    resource_from = phar_parse_url(
        wrapper,
        url_from,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
        options | PHP_STREAM_URL_STAT_QUIET,
    );
    if php_zend_type_core::ptr_is_absent(resource_from.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"phar error: cannot rename \"%s\" to \"%s\": invalid or non-writable url \"%s\"\0"
                as *const u8 as *const ::core::ffi::c_char,
            url_from,
            url_to,
            url_from,
        );
        return 0 as ::core::ffi::c_int;
    }
    if SUCCESS as ::core::ffi::c_int
        != phar_get_archive(
            &raw mut pfrom,
            &raw mut (*(*resource_from).host).val as *mut ::core::ffi::c_char,
            (*(*resource_from).host).len,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            0 as size_t,
            &raw mut error,
        ) as ::core::ffi::c_int
    {
        pfrom = ::core::ptr::null_mut::<phar_archive_data>();
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            _efree(error as *mut ::core::ffi::c_void);
        }
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (php_zend_type_core::ptr_is_absent(pfrom.is_null()) || (*pfrom).is_data() == 0)
    {
        php_url_free(resource_from);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"phar error: Write operations disabled by the php.ini setting phar.readonly\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int;
    }
    resource_to = phar_parse_url(
        wrapper,
        url_to,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
        options | PHP_STREAM_URL_STAT_QUIET,
    );
    if php_zend_type_core::ptr_is_absent(resource_to.is_null()) {
        php_url_free(resource_from);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"phar error: cannot rename \"%s\" to \"%s\": invalid or non-writable url \"%s\"\0"
                as *const u8 as *const ::core::ffi::c_char,
            url_from,
            url_to,
            url_to,
        );
        return 0 as ::core::ffi::c_int;
    }
    if SUCCESS as ::core::ffi::c_int
        != phar_get_archive(
            &raw mut pto,
            &raw mut (*(*resource_to).host).val as *mut ::core::ffi::c_char,
            (*(*resource_to).host).len,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            0 as size_t,
            &raw mut error,
        ) as ::core::ffi::c_int
    {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            _efree(error as *mut ::core::ffi::c_void);
        }
        pto = ::core::ptr::null_mut::<phar_archive_data>();
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (php_zend_type_core::ptr_is_absent(pto.is_null()) || (*pto).is_data() == 0)
    {
        php_url_free(resource_from);
        php_url_free(resource_to);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"phar error: Write operations disabled by the php.ini setting phar.readonly\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int;
    }
    if !zend_string_equals((*resource_from).host, (*resource_to).host) {
        php_url_free(resource_from);
        php_url_free(resource_to);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"phar error: cannot rename \"%s\" to \"%s\", not within the same phar archive\0"
                as *const u8 as *const ::core::ffi::c_char,
            url_from,
            url_to,
        );
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_absent((*resource_from).scheme.is_null()) || php_zend_type_core::ptr_is_absent((*resource_from).host.is_null())
        || php_zend_type_core::ptr_is_absent((*resource_from).path.is_null())
    {
        php_url_free(resource_from);
        php_url_free(resource_to);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"phar error: cannot rename \"%s\" to \"%s\": invalid url \"%s\"\0"
                as *const u8 as *const ::core::ffi::c_char,
            url_from,
            url_to,
            url_from,
        );
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_absent((*resource_to).scheme.is_null()) || php_zend_type_core::ptr_is_absent((*resource_to).host.is_null())
        || php_zend_type_core::ptr_is_absent((*resource_to).path.is_null())
    {
        php_url_free(resource_from);
        php_url_free(resource_to);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"phar error: cannot rename \"%s\" to \"%s\": invalid url \"%s\"\0"
                as *const u8 as *const ::core::ffi::c_char,
            url_from,
            url_to,
            url_to,
        );
        return 0 as ::core::ffi::c_int;
    }
    if !((*(*resource_from).scheme).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*(*resource_from).scheme).val as *mut ::core::ffi::c_char,
            (*(*resource_from).scheme).len,
            b"phar\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0)
    {
        php_url_free(resource_from);
        php_url_free(resource_to);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"phar error: cannot rename \"%s\" to \"%s\": not a phar stream url \"%s\"\0"
                as *const u8 as *const ::core::ffi::c_char,
            url_from,
            url_to,
            url_from,
        );
        return 0 as ::core::ffi::c_int;
    }
    if !((*(*resource_to).scheme).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*(*resource_to).scheme).val as *mut ::core::ffi::c_char,
            (*(*resource_to).scheme).len,
            b"phar\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0)
    {
        php_url_free(resource_from);
        php_url_free(resource_to);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"phar error: cannot rename \"%s\" to \"%s\": not a phar stream url \"%s\"\0"
                as *const u8 as *const ::core::ffi::c_char,
            url_from,
            url_to,
            url_to,
        );
        return 0 as ::core::ffi::c_int;
    }
    if SUCCESS as ::core::ffi::c_int
        != phar_get_archive(
            &raw mut phar,
            &raw mut (*(*resource_from).host).val as *mut ::core::ffi::c_char,
            (*(*resource_from).host).len,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            0 as size_t,
            &raw mut error,
        ) as ::core::ffi::c_int
    {
        php_url_free(resource_from);
        php_url_free(resource_to);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"phar error: cannot rename \"%s\" to \"%s\": %s\0" as *const u8
                as *const ::core::ffi::c_char,
            url_from,
            url_to,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
        return 0 as ::core::ffi::c_int;
    }
    if (*phar).is_persistent() as ::core::ffi::c_int != 0
        && FAILURE as ::core::ffi::c_int
            == phar_copy_on_write(&raw mut phar) as ::core::ffi::c_int
    {
        php_url_free(resource_from);
        php_url_free(resource_to);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"phar error: cannot rename \"%s\" to \"%s\": could not make cached phar writeable\0"
                as *const u8 as *const ::core::ffi::c_char,
            url_from,
            url_to,
        );
        return 0 as ::core::ffi::c_int;
    }
    entry = zend_hash_str_find_ptr(
        &raw mut (*phar).manifest,
        (&raw mut (*(*resource_from).path).val as *mut ::core::ffi::c_char)
            .offset(1 as ::core::ffi::c_int as isize),
        (*(*resource_from).path).len.wrapping_sub(1 as size_t),
    ) as *mut phar_entry_info;
    if php_zend_type_core::ptr_is_present(entry.is_null()) {
        let mut new: phar_entry_info = _phar_entry_info {
            uncompressed_filesize: 0,
            timestamp: 0,
            compressed_filesize: 0,
            crc32: 0,
            flags: 0,
            old_flags: 0,
            metadata_tracker: _phar_metadata_tracker {
                val: _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                },
                str_0: ::core::ptr::null_mut::<zend_string>(),
            },
            filename: ::core::ptr::null_mut::<zend_string>(),
            fp_type: PHAR_FP,
            offset_abs: 0,
            offset: 0,
            header_offset: 0,
            fp: ::core::ptr::null_mut::<php_stream>(),
            cfp: ::core::ptr::null_mut::<php_stream>(),
            fp_refcount: 0,
            fileinfo_lock_count: 0,
            tmp: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            phar: ::core::ptr::null_mut::<phar_archive_data>(),
            link: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            tar_type: 0,
            manifest_pos: 0,
            inode: 0,
            is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent: [0; 2],
            c2rust_padding: [0; 4],
        };
        let mut source: *mut phar_entry_info = ::core::ptr::null_mut::<
            phar_entry_info,
        >();
        if (*entry).is_deleted() != 0 {
            php_url_free(resource_from);
            php_url_free(resource_to);
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"phar error: cannot rename \"%s\" to \"%s\" from extracted phar archive, source has been deleted\0"
                    as *const u8 as *const ::core::ffi::c_char,
                url_from,
                url_to,
            );
            return 0 as ::core::ffi::c_int;
        }
        if zend_string_equals((*resource_from).path, (*resource_to).path) {
            php_url_free(resource_from);
            php_url_free(resource_to);
            return 1 as ::core::ffi::c_int;
        }
        memcpy(
            &raw mut new as *mut ::core::ffi::c_void,
            entry as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<phar_entry_info>() as size_t,
        );
        (*entry).set_is_deleted(1 as uint32_t as uint32_t);
        (*entry).fp = ::core::ptr::null_mut::<php_stream>();
        (*entry).metadata_tracker.val.u1.type_info = IS_UNDEF as uint32_t;
        (*entry).metadata_tracker.str_0 = ::core::ptr::null_mut::<zend_string>();
        (*entry).tmp = ::core::ptr::null_mut::<::core::ffi::c_char>();
        (*entry).link = (*entry).tmp;
        source = entry;
        entry = zend_hash_str_update_mem(
            &raw mut (*phar).manifest,
            (&raw mut (*(*resource_to).path).val as *mut ::core::ffi::c_char)
                .offset(1 as ::core::ffi::c_int as isize),
            (*(*resource_to).path).len.wrapping_sub(1 as size_t),
            &raw mut new as *mut *mut ::core::ffi::c_void as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<phar_entry_info>() as size_t,
        ) as *mut phar_entry_info;
        (*entry).filename = zend_string_init(
            (&raw mut (*(*resource_to).path).val as *mut ::core::ffi::c_char)
                .offset(1 as ::core::ffi::c_int as isize),
            (*(*resource_to).path).len.wrapping_sub(1 as size_t),
            false_0 != 0,
        ) as *mut zend_string;
        if FAILURE as ::core::ffi::c_int
            == phar_copy_entry_fp(source, entry, &raw mut error) as ::core::ffi::c_int
        {
            php_url_free(resource_from);
            php_url_free(resource_to);
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"phar error: cannot rename \"%s\" to \"%s\": %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                url_from,
                url_to,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
            zend_hash_del(
                &raw mut (*phar).manifest,
                (*entry).filename as *mut zend_string,
            );
            return 0 as ::core::ffi::c_int;
        }
        is_modified = 1 as ::core::ffi::c_int;
        (*entry).set_is_modified(1 as uint32_t as uint32_t);
        is_dir = (*entry).is_dir() as ::core::ffi::c_int;
    } else {
        is_dir = zend_hash_str_exists(
            &raw mut (*phar).virtual_dirs,
            (&raw mut (*(*resource_from).path).val as *mut ::core::ffi::c_char)
                .offset(1 as ::core::ffi::c_int as isize),
            (*(*resource_from).path).len.wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int;
        if php_zend_type_core::value_is_zero(is_dir) {
            php_url_free(resource_from);
            php_url_free(resource_to);
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"phar error: cannot rename \"%s\" to \"%s\" from extracted phar archive, source does not exist\0"
                    as *const u8 as *const ::core::ffi::c_char,
                url_from,
                url_to,
            );
            return 0 as ::core::ffi::c_int;
        }
    }
    if php_zend_type_core::value_is_nonzero(is_dir) {
        let mut b: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
        let mut str_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut new_str_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut from_len: size_t = (*(*resource_from).path)
            .len
            .wrapping_sub(1 as size_t);
        let mut to_len: size_t = (*(*resource_to).path).len.wrapping_sub(1 as size_t);
        let mut __ht: *const HashTable = &raw mut (*phar).manifest;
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
            if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                b = _p;
                str_key = (*b).key as *mut zend_string;
                entry = (*b).val.value.ptr as *mut phar_entry_info;
                if (*entry).is_deleted() == 0 && (*str_key).len > from_len
                    && memcmp(
                        &raw mut (*str_key).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        (&raw mut (*(*resource_from).path).val
                            as *mut ::core::ffi::c_char)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void,
                        from_len,
                    ) == 0 as ::core::ffi::c_int
                    && *(&raw mut (*str_key).val as *mut ::core::ffi::c_char)
                        .offset(from_len as isize) as ::core::ffi::c_int == '/' as i32
                {
                    new_str_key = zend_string_alloc(
                        (*str_key).len.wrapping_add(to_len).wrapping_sub(from_len),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    memcpy(
                        &raw mut (*new_str_key).val as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        (&raw mut (*(*resource_to).path).val as *mut ::core::ffi::c_char)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void,
                        to_len,
                    );
                    memcpy(
                        (&raw mut (*new_str_key).val as *mut ::core::ffi::c_char)
                            .offset(to_len as isize) as *mut ::core::ffi::c_void,
                        (&raw mut (*str_key).val as *mut ::core::ffi::c_char)
                            .offset(from_len as isize) as *const ::core::ffi::c_void,
                        (*str_key).len.wrapping_sub(from_len),
                    );
                    *(&raw mut (*new_str_key).val as *mut ::core::ffi::c_char)
                        .offset((*new_str_key).len as isize) = 0 as ::core::ffi::c_char;
                    is_modified = 1 as ::core::ffi::c_int;
                    (*entry).set_is_modified(1 as uint32_t as uint32_t);
                    zend_string_release((*entry).filename as *mut zend_string);
                    (*entry).filename = zend_string_copy(new_str_key as *mut zend_string)
                        as *mut zend_string;
                    zend_string_release_ex(
                        str_key as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (*b).h = zend_string_hash_val(new_str_key as *mut zend_string);
                    (*b).key = new_str_key as *mut zend_string;
                }
            }
            _p = _p.offset(1);
        }
        zend_hash_rehash(&raw mut (*phar).manifest);
        let mut __ht_0: *const HashTable = &raw mut (*phar).virtual_dirs;
        let mut _p_0: *mut Bucket = (*__ht_0)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_0: *const Bucket = (*__ht_0)
            .c2rust_unnamed
            .arData
            .offset((*__ht_0).nNumUsed as isize);
        while _p_0 != _end_0 as *mut Bucket {
            let mut _z_0: *mut zval = &raw mut (*_p_0).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_0 = (*_z_0).value.zv as *mut zval;
            }
            if !((zval_get_type(_z_0) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                b = _p_0;
                str_key = (*b).key as *mut zend_string;
                if zend_string_starts_with_cstr(
                    str_key,
                    (&raw mut (*(*resource_from).path).val as *mut ::core::ffi::c_char)
                        .offset(1 as ::core::ffi::c_int as isize),
                    from_len,
                ) as ::core::ffi::c_int != 0
                    && ((*str_key).len == from_len
                        || *(&raw mut (*str_key).val as *mut ::core::ffi::c_char)
                            .offset(from_len as isize) as ::core::ffi::c_int
                            == '/' as i32)
                {
                    new_str_key = zend_string_alloc(
                        (*str_key).len.wrapping_add(to_len).wrapping_sub(from_len),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    memcpy(
                        &raw mut (*new_str_key).val as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        (&raw mut (*(*resource_to).path).val as *mut ::core::ffi::c_char)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void,
                        to_len,
                    );
                    memcpy(
                        (&raw mut (*new_str_key).val as *mut ::core::ffi::c_char)
                            .offset(to_len as isize) as *mut ::core::ffi::c_void,
                        (&raw mut (*str_key).val as *mut ::core::ffi::c_char)
                            .offset(from_len as isize) as *const ::core::ffi::c_void,
                        (*str_key).len.wrapping_sub(from_len),
                    );
                    *(&raw mut (*new_str_key).val as *mut ::core::ffi::c_char)
                        .offset((*new_str_key).len as isize) = 0 as ::core::ffi::c_char;
                    zend_string_release_ex(
                        str_key as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (*b).h = zend_string_hash_val(new_str_key as *mut zend_string);
                    (*b).key = new_str_key as *mut zend_string;
                }
            }
            _p_0 = _p_0.offset(1);
        }
        zend_hash_rehash(&raw mut (*phar).virtual_dirs);
        let mut __ht_1: *const HashTable = &raw mut (*phar).mounted_dirs;
        let mut _p_1: *mut Bucket = (*__ht_1)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_1: *const Bucket = (*__ht_1)
            .c2rust_unnamed
            .arData
            .offset((*__ht_1).nNumUsed as isize);
        while _p_1 != _end_1 as *mut Bucket {
            let mut _z_1: *mut zval = &raw mut (*_p_1).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_1 = (*_z_1).value.zv as *mut zval;
            }
            if !((zval_get_type(_z_1) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                b = _p_1;
                str_key = (*b).key as *mut zend_string;
                if zend_string_starts_with_cstr(
                    str_key,
                    (&raw mut (*(*resource_from).path).val as *mut ::core::ffi::c_char)
                        .offset(1 as ::core::ffi::c_int as isize),
                    from_len,
                ) as ::core::ffi::c_int != 0
                    && ((*str_key).len == from_len
                        || *(&raw mut (*str_key).val as *mut ::core::ffi::c_char)
                            .offset(from_len as isize) as ::core::ffi::c_int
                            == '/' as i32)
                {
                    new_str_key = zend_string_alloc(
                        (*str_key).len.wrapping_add(to_len).wrapping_sub(from_len),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    memcpy(
                        &raw mut (*new_str_key).val as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        (&raw mut (*(*resource_to).path).val as *mut ::core::ffi::c_char)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void,
                        to_len,
                    );
                    memcpy(
                        (&raw mut (*new_str_key).val as *mut ::core::ffi::c_char)
                            .offset(to_len as isize) as *mut ::core::ffi::c_void,
                        (&raw mut (*str_key).val as *mut ::core::ffi::c_char)
                            .offset(from_len as isize) as *const ::core::ffi::c_void,
                        (*str_key).len.wrapping_sub(from_len),
                    );
                    *(&raw mut (*new_str_key).val as *mut ::core::ffi::c_char)
                        .offset((*new_str_key).len as isize) = 0 as ::core::ffi::c_char;
                    zend_string_release_ex(
                        str_key as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (*b).h = zend_string_hash_val(new_str_key as *mut zend_string);
                    (*b).key = new_str_key as *mut zend_string;
                }
            }
            _p_1 = _p_1.offset(1);
        }
        zend_hash_rehash(&raw mut (*phar).mounted_dirs);
    }
    if php_zend_type_core::value_is_nonzero(is_modified) {
        phar_flush(phar, &raw mut error);
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            php_url_free(resource_from);
            php_url_free(resource_to);
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"phar error: cannot rename \"%s\" to \"%s\": %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                url_from,
                url_to,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
            return 0 as ::core::ffi::c_int;
        }
    }
    php_url_free(resource_from);
    php_url_free(resource_to);
    return 1 as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PATH_MAX: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __S_IFDIR: ::core::ffi::c_int = 0o40000 as ::core::ffi::c_int;
pub const __S_IFREG: ::core::ffi::c_int = 0o100000 as ::core::ffi::c_int;
pub const MAXPATHLEN: ::core::ffi::c_int = PATH_MAX;
