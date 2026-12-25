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
    fn mktime(__tp: *mut tm) -> time_t;
    fn localtime_r(__timer: *const time_t, __tp: *mut tm) -> *mut tm;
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
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memrchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_strndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_calloc(nmemb: size_t, len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_memnrstr_ex(
        haystack: *const ::core::ffi::c_char,
        needle: *const ::core::ffi::c_char,
        needle_len: size_t,
        end: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn zend_hash_func(str: *const ::core::ffi::c_char, len: size_t) -> zend_ulong;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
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
    fn _php_stream_flush(
        stream: *mut php_stream,
        closing: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_copy_to_stream_ex(
        src: *mut php_stream,
        dest: *mut php_stream,
        maxlen: size_t,
        len: *mut size_t,
    ) -> zend_result;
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
    fn _php_stream_filter_append(
        chain: *mut php_stream_filter_chain,
        filter: *mut php_stream_filter,
    );
    fn _php_stream_filter_flush(
        filter: *mut php_stream_filter,
        finish: bool,
    ) -> zend_result;
    fn php_stream_filter_remove(
        filter: *mut php_stream_filter,
        call_dtor: bool,
    ) -> *mut php_stream_filter;
    fn php_stream_filter_free(filter: *mut php_stream_filter);
    fn php_stream_filter_create(
        filtername: *const ::core::ffi::c_char,
        filterparams: *mut zval,
        persistent: uint8_t,
    ) -> *mut php_stream_filter;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_update(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_add(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_add(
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
    fn _php_stream_fopen_tmpfile(dummy: ::core::ffi::c_int) -> *mut php_stream;
    static mut phar_globals: zend_phar_globals;
    fn phar_create_or_parse_filename(
        fname: *mut ::core::ffi::c_char,
        fname_len: size_t,
        alias: *mut ::core::ffi::c_char,
        alias_len: size_t,
        is_data: bool,
        options: uint32_t,
        pphar: *mut *mut phar_archive_data,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn phar_free_alias(
        phar: *mut phar_archive_data,
        alias: *mut ::core::ffi::c_char,
        alias_len: size_t,
    ) -> zend_result;
    fn phar_get_archive(
        archive: *mut *mut phar_archive_data,
        fname: *mut ::core::ffi::c_char,
        fname_len: size_t,
        alias: *mut ::core::ffi::c_char,
        alias_len: size_t,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn phar_verify_signature(
        fp: *mut php_stream,
        end_of_phar: size_t,
        sig_type: uint32_t,
        sig: *mut ::core::ffi::c_char,
        sig_len: size_t,
        fname: *mut ::core::ffi::c_char,
        signature: *mut *mut ::core::ffi::c_char,
        signature_len: *mut size_t,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn phar_create_signature(
        phar: *mut phar_archive_data,
        fp: *mut php_stream,
        signature: *mut *mut ::core::ffi::c_char,
        signature_length: *mut size_t,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn phar_compress_filter(
        entry: *mut phar_entry_info,
        return_unknown: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn phar_add_virtual_dirs(
        phar: *mut phar_archive_data,
        filename: *mut ::core::ffi::c_char,
        filename_len: size_t,
    );
    fn phar_parse_metadata_lazy(
        buffer: *const ::core::ffi::c_char,
        tracker: *mut phar_metadata_tracker,
        zip_metadata_len: uint32_t,
        persistent: bool,
    );
    fn phar_metadata_tracker_has_data(
        tracker: *const phar_metadata_tracker,
        persistent: bool,
    ) -> bool;
    fn phar_metadata_tracker_free(val: *mut phar_metadata_tracker, persistent: bool);
    fn phar_metadata_tracker_try_ensure_has_serialized_data(
        tracker: *mut phar_metadata_tracker,
        persistent: bool,
    );
    fn destroy_phar_manifest_entry(zv: *mut zval);
    fn phar_seek_efp(
        entry: *mut phar_entry_info,
        offset: zend_off_t,
        whence: ::core::ffi::c_int,
        position: zend_off_t,
        follow_links: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn phar_get_efp(
        entry: *mut phar_entry_info,
        follow_links: ::core::ffi::c_int,
    ) -> *mut php_stream;
    fn phar_open_entry_fp(
        entry: *mut phar_entry_info,
        error: *mut *mut ::core::ffi::c_char,
        follow_links: ::core::ffi::c_int,
    ) -> zend_result;
    fn phar_fp_in_use(phar: *const phar_archive_data, fp: *const php_stream) -> bool;
    fn php_crc32_stream_bulk_update(
        crc: *mut uint32_t,
        fp: *mut php_stream,
        nr: size_t,
    ) -> zend_result;
    fn php_stristr(
        s: *const ::core::ffi::c_char,
        t: *const ::core::ffi::c_char,
        s_len: size_t,
        t_len: size_t,
    ) -> *mut ::core::ffi::c_char;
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
pub struct tm {
    pub tm_sec: ::core::ffi::c_int,
    pub tm_min: ::core::ffi::c_int,
    pub tm_hour: ::core::ffi::c_int,
    pub tm_mday: ::core::ffi::c_int,
    pub tm_mon: ::core::ffi::c_int,
    pub tm_year: ::core::ffi::c_int,
    pub tm_wday: ::core::ffi::c_int,
    pub tm_yday: ::core::ffi::c_int,
    pub tm_isdst: ::core::ffi::c_int,
    pub tm_gmtoff: ::core::ffi::c_long,
    pub tm_zone: *const ::core::ffi::c_char,
}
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
pub type ptrdiff_t = isize;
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
pub type apply_func_arg_t = Option<
    unsafe extern "C" fn(*mut zval, *mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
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
pub struct _phar_zip_file_header {
    pub signature: [::core::ffi::c_char; 4],
    pub zipversion: [::core::ffi::c_char; 2],
    pub flags: [::core::ffi::c_char; 2],
    pub compressed: [::core::ffi::c_char; 2],
    pub timestamp: [::core::ffi::c_char; 2],
    pub datestamp: [::core::ffi::c_char; 2],
    pub crc32: [::core::ffi::c_char; 4],
    pub compsize: [::core::ffi::c_char; 4],
    pub uncompsize: [::core::ffi::c_char; 4],
    pub filename_len: [::core::ffi::c_char; 2],
    pub extra_len: [::core::ffi::c_char; 2],
}
pub type phar_zip_file_header = _phar_zip_file_header;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_zip_extra_field_header {
    pub tag: [::core::ffi::c_char; 2],
    pub size: [::core::ffi::c_char; 2],
}
pub type phar_zip_extra_field_header = _phar_zip_extra_field_header;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_zip_unix3 {
    pub tag: [::core::ffi::c_char; 2],
    pub size: [::core::ffi::c_char; 2],
    pub crc32: [::core::ffi::c_char; 4],
    pub perms: [::core::ffi::c_char; 2],
    pub symlinksize: [::core::ffi::c_char; 4],
    pub uid: [::core::ffi::c_char; 2],
    pub gid: [::core::ffi::c_char; 2],
}
pub type phar_zip_unix3 = _phar_zip_unix3;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_zip_unix_time {
    pub header: phar_zip_extra_field_header,
    pub flags: ::core::ffi::c_char,
    pub time: [::core::ffi::c_char; 4],
}
pub type phar_zip_unix_time = _phar_zip_unix_time;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_zip_central_dir_file {
    pub signature: [::core::ffi::c_char; 4],
    pub madeby: [::core::ffi::c_char; 2],
    pub zipversion: [::core::ffi::c_char; 2],
    pub flags: [::core::ffi::c_char; 2],
    pub compressed: [::core::ffi::c_char; 2],
    pub timestamp: [::core::ffi::c_char; 2],
    pub datestamp: [::core::ffi::c_char; 2],
    pub crc32: [::core::ffi::c_char; 4],
    pub compsize: [::core::ffi::c_char; 4],
    pub uncompsize: [::core::ffi::c_char; 4],
    pub filename_len: [::core::ffi::c_char; 2],
    pub extra_len: [::core::ffi::c_char; 2],
    pub comment_len: [::core::ffi::c_char; 2],
    pub disknumber: [::core::ffi::c_char; 2],
    pub internal_atts: [::core::ffi::c_char; 2],
    pub external_atts: [::core::ffi::c_char; 4],
    pub offset: [::core::ffi::c_char; 4],
}
pub type phar_zip_central_dir_file = _phar_zip_central_dir_file;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_zip_dir_end {
    pub signature: [::core::ffi::c_char; 4],
    pub disknumber: [::core::ffi::c_char; 2],
    pub centraldisk: [::core::ffi::c_char; 2],
    pub counthere: [::core::ffi::c_char; 2],
    pub count: [::core::ffi::c_char; 2],
    pub cdir_size: [::core::ffi::c_char; 4],
    pub cdir_offset: [::core::ffi::c_char; 4],
    pub comment_len: [::core::ffi::c_char; 2],
}
pub type phar_zip_dir_end = _phar_zip_dir_end;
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
pub union C2RustUnnamed_15 {
    pub header: phar_zip_extra_field_header,
    pub unix3: phar_zip_unix3,
    pub time: phar_zip_unix_time,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_zip_pass {
    pub filefp: *mut php_stream,
    pub centralfp: *mut php_stream,
    pub old: *mut php_stream,
    pub error: *mut *mut ::core::ffi::c_char,
    pub count: uint32_t,
}
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_memrchr(
    mut s: *const ::core::ffi::c_void,
    mut c: ::core::ffi::c_int,
    mut n: size_t,
) -> *const ::core::ffi::c_void {
    return memrchr(s, c, n) as *const ::core::ffi::c_void;
}
#[inline(always)]
unsafe extern "C" fn zend_memnrstr(
    mut haystack: *const ::core::ffi::c_char,
    mut needle: *const ::core::ffi::c_char,
    mut needle_len: size_t,
    mut end: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut p: *const ::core::ffi::c_char = end;
    let mut off_p: ptrdiff_t = 0;
    let mut off_s: size_t = 0;
    if php_zend_type_core::value_is_zero(needle_len) {
        return p;
    }
    if php_zend_type_core::value_is_one(needle_len) {
        return zend_memrchr(
            haystack as *const ::core::ffi::c_void,
            *needle as ::core::ffi::c_int,
            p.offset_from(haystack) as ::core::ffi::c_long as size_t,
        ) as *const ::core::ffi::c_char;
    }
    off_p = end.offset_from(haystack) as ::core::ffi::c_long as ptrdiff_t;
    off_s = if php_zend_type_core::value_is_positive(off_p) { off_p as size_t } else { 0 as size_t };
    if needle_len > off_s {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if (off_s < 1024 as size_t || needle_len < 3 as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        let ne: ::core::ffi::c_char = *needle
            .offset(needle_len.wrapping_sub(1 as size_t) as isize);
        p = p.offset(-(needle_len as isize));
        loop {
            p = zend_memrchr(
                haystack as *const ::core::ffi::c_void,
                *needle as ::core::ffi::c_int,
                (p.offset_from(haystack) as ::core::ffi::c_long
                    + 1 as ::core::ffi::c_long) as size_t,
            ) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_absent(p.is_null()) {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            if ne as ::core::ffi::c_int
                == *p.offset(needle_len.wrapping_sub(1 as size_t) as isize)
                    as ::core::ffi::c_int
                && memcmp(
                    needle.offset(1 as ::core::ffi::c_int as isize)
                        as *const ::core::ffi::c_void,
                    p.offset(1 as ::core::ffi::c_int as isize)
                        as *const ::core::ffi::c_void,
                    needle_len.wrapping_sub(2 as size_t),
                ) == 0
            {
                return p;
            }
            let fresh0 = p;
            p = p.offset(-1);
            if !(fresh0 >= haystack) {
                break;
            }
        }
        return ::core::ptr::null::<::core::ffi::c_char>();
    } else {
        return zend_memnrstr_ex(haystack, needle, needle_len, end)
    };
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
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int = PHP_STREAM_FREE_CALL_DTOR
    | PHP_STREAM_FREE_RELEASE_STREAM;
pub const HASH_FLAG_UNINITIALIZED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_KEEP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_REMOVE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_STOP: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_exists(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> bool {
    return !zend_hash_find(ht, key).is_null();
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
unsafe extern "C" fn zend_hash_str_add_ptr(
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
    zv = zend_hash_str_add(ht, str, len, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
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
unsafe extern "C" fn zend_hash_add_mem(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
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
    zv = zend_hash_add(ht, key, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        (*zv).value.ptr = if zval_gc_flags((*ht).gc.u.type_info)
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
        memcpy((*zv).value.ptr, pData, size);
        return (*zv).value.ptr;
    }
    return NULL;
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
    return zend_hash_update_ptr(ht, key, p);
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
pub const PHAR_ZIP_FLAG_ENCRYPTED: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PHAR_ZIP_COMP_NONE: ::core::ffi::c_int = 0;
pub const PHAR_ZIP_COMP_DEFLATE: ::core::ffi::c_int = 8;
pub const PHAR_ZIP_COMP_BZIP2: ::core::ffi::c_int = 12;
pub const PHAR_SIG_SHA256: ::core::ffi::c_int = 0x3 as ::core::ffi::c_int;
pub const PHAR_ENT_COMPRESSION_MASK: ::core::ffi::c_int = 0xf000 as ::core::ffi::c_int;
pub const PHAR_ENT_COMPRESSED_GZ: ::core::ffi::c_int = 0x1000 as ::core::ffi::c_int;
pub const PHAR_ENT_COMPRESSED_BZ2: ::core::ffi::c_int = 0x2000 as ::core::ffi::c_int;
pub const PHAR_ENT_PERM_MASK: ::core::ffi::c_int = 0x1ff as ::core::ffi::c_int;
pub const PHAR_ENT_PERM_DEF_FILE: ::core::ffi::c_int = 0x1b6 as ::core::ffi::c_int;
pub const PHAR_ENT_PERM_DEF_DIR: ::core::ffi::c_int = 0x1ff as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn phar_validate_alias(
    mut alias: *const ::core::ffi::c_char,
    mut alias_len: size_t,
) -> bool {
    return !(!memchr(alias as *const ::core::ffi::c_void, '/' as i32, alias_len)
        .is_null()
        || !memchr(alias as *const ::core::ffi::c_void, '\\' as i32, alias_len).is_null()
        || !memchr(alias as *const ::core::ffi::c_void, ':' as i32, alias_len).is_null()
        || !memchr(alias as *const ::core::ffi::c_void, ';' as i32, alias_len).is_null()
        || !memchr(alias as *const ::core::ffi::c_void, '\n' as i32, alias_len).is_null()
        || !memchr(alias as *const ::core::ffi::c_void, '\r' as i32, alias_len)
            .is_null());
}
#[inline]
unsafe extern "C" fn phar_set_inode(mut entry: *mut phar_entry_info) {
    let mut tmp: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut tmp_len: size_t = 0;
    let mut len1: size_t = 0;
    let mut len2: size_t = 0;
    tmp_len = if (4096 as size_t)
        < (*(*entry).filename).len.wrapping_add((*(*entry).phar).fname_len as size_t)
    {
        4096 as size_t
    } else {
        (*(*entry).filename).len.wrapping_add((*(*entry).phar).fname_len as size_t)
    };
    len1 = if ((*(*entry).phar).fname_len as size_t) < tmp_len {
        (*(*entry).phar).fname_len as size_t
    } else {
        tmp_len
    };
    if !(*(*entry).phar).fname.is_null() {
        memcpy(
            &raw mut tmp as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            (*(*entry).phar).fname as *const ::core::ffi::c_void,
            len1,
        );
    }
    len2 = if tmp_len.wrapping_sub(len1) < (*(*entry).filename).len {
        tmp_len.wrapping_sub(len1)
    } else {
        (*(*entry).filename).len
    };
    memcpy(
        (&raw mut tmp as *mut ::core::ffi::c_char).offset(len1 as isize)
            as *mut ::core::ffi::c_void,
        &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        len2,
    );
    (*entry).inode = zend_hash_func(&raw mut tmp as *mut ::core::ffi::c_char, tmp_len)
        as ::core::ffi::c_ushort;
}
#[inline]
unsafe extern "C" fn phar_entry_can_remove(mut entry: *mut phar_entry_info) -> bool {
    return (*entry).fp_refcount == 0 as ::core::ffi::c_int
        && (*entry).fileinfo_lock_count == 0 as ::core::ffi::c_uint;
}
#[inline]
unsafe extern "C" fn phar_write_32(
    mut buffer: *mut ::core::ffi::c_char,
    mut value: uint32_t,
) {
    *buffer.offset(3 as ::core::ffi::c_int as isize) = ((value & 0xff000000 as uint32_t)
        >> 24 as ::core::ffi::c_int) as ::core::ffi::c_uchar as ::core::ffi::c_char;
    *buffer.offset(2 as ::core::ffi::c_int as isize) = ((value & 0xff0000 as uint32_t)
        >> 16 as ::core::ffi::c_int) as ::core::ffi::c_uchar as ::core::ffi::c_char;
    *buffer.offset(1 as ::core::ffi::c_int as isize) = ((value & 0xff00 as uint32_t)
        >> 8 as ::core::ffi::c_int) as ::core::ffi::c_uchar as ::core::ffi::c_char;
    *buffer.offset(0 as ::core::ffi::c_int as isize) = (value & 0xff as uint32_t)
        as ::core::ffi::c_uchar as ::core::ffi::c_char;
}
#[inline]
unsafe extern "C" fn phar_write_16(
    mut buffer: *mut ::core::ffi::c_char,
    mut value: uint32_t,
) {
    *buffer.offset(1 as ::core::ffi::c_int as isize) = ((value & 0xff00 as uint32_t)
        >> 8 as ::core::ffi::c_int) as ::core::ffi::c_uchar as ::core::ffi::c_char;
    *buffer.offset(0 as ::core::ffi::c_int as isize) = (value & 0xff as uint32_t)
        as ::core::ffi::c_uchar as ::core::ffi::c_char;
}
unsafe extern "C" fn phar_zip_process_extra(
    mut fp: *mut php_stream,
    mut entry: *mut phar_entry_info,
    mut extra_len: uint16_t,
) -> ::core::ffi::c_int {
    let mut h: C2RustUnnamed_15 = C2RustUnnamed_15 {
        header: _phar_zip_extra_field_header {
            tag: [0; 2],
            size: [0; 2],
        },
    };
    let mut len: size_t = extra_len as size_t;
    let mut read: size_t = 0;
    while php_zend_type_core::value_is_nonzero(len) {
        let mut header_size: size_t = 0;
        if len < ::core::mem::size_of::<phar_zip_extra_field_header>() as usize {
            return FAILURE as ::core::ffi::c_int;
        }
        if ::core::mem::size_of::<phar_zip_extra_field_header>() as usize
            != _php_stream_read(
                fp,
                &raw mut h.header as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<phar_zip_extra_field_header>() as size_t,
            ) as usize
        {
            return FAILURE as ::core::ffi::c_int;
        }
        len = (len as ::core::ffi::c_ulong)
            .wrapping_sub(
                ::core::mem::size_of::<phar_zip_extra_field_header>() as usize
                    as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        header_size = (h.header.size[0 as ::core::ffi::c_int as usize] as uint16_t
            as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
            | (h.header.size[1 as ::core::ffi::c_int as usize] as uint16_t
                as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int) as uint16_t as size_t;
        if header_size > len {
            return FAILURE as ::core::ffi::c_int;
        }
        if h.header.tag[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
            == 'U' as i32
            && h.header.tag[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                == 'T' as i32
        {
            let min_size: size_t = 5 as size_t;
            if header_size >= min_size {
                read = _php_stream_read(fp, &raw mut h.time.flags, min_size) as size_t;
                if read != min_size {
                    return FAILURE as ::core::ffi::c_int;
                }
                if h.time.flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
                {
                    (*entry).timestamp = h.time.time[0 as ::core::ffi::c_int as usize]
                        as uint32_t & 0xff as uint32_t
                        | (h.time.time[1 as ::core::ffi::c_int as usize] as uint32_t
                            & 0xff as uint32_t) << 8 as ::core::ffi::c_int
                        | (h.time.time[2 as ::core::ffi::c_int as usize] as uint32_t
                            & 0xff as uint32_t) << 16 as ::core::ffi::c_int
                        | (h.time.time[3 as ::core::ffi::c_int as usize] as uint32_t
                            & 0xff as uint32_t) << 24 as ::core::ffi::c_int;
                }
                if header_size != read
                    && -(1 as ::core::ffi::c_int)
                        == _php_stream_seek(
                            fp,
                            header_size.wrapping_sub(read) as zend_off_t,
                            1 as ::core::ffi::c_int,
                        )
                {
                    return FAILURE as ::core::ffi::c_int;
                }
                len = len.wrapping_sub(header_size);
                continue;
            }
        }
        if h.header.tag[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
            != 'n' as i32
            || h.header.tag[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                != 'u' as i32
        {
            if php_zend_type_core::value_is_nonzero(header_size)
                && -(1 as ::core::ffi::c_int)
                    == _php_stream_seek(
                        fp,
                        header_size as zend_off_t,
                        1 as ::core::ffi::c_int,
                    )
            {
                return FAILURE as ::core::ffi::c_int;
            }
            len = len.wrapping_sub(header_size);
        } else {
            let mut unix3_size: size_t = (::core::mem::size_of::<phar_zip_unix3>()
                as size_t)
                .wrapping_sub(
                    ::core::mem::size_of::<phar_zip_extra_field_header>() as size_t,
                );
            let mut field_size: size_t = header_size;
            if field_size
                == unix3_size
                    .wrapping_sub(
                        ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t,
                    )
            {
                field_size = unix3_size;
            }
            if field_size < unix3_size || field_size > len {
                return FAILURE as ::core::ffi::c_int;
            }
            read = _php_stream_read(
                fp,
                &raw mut h.unix3.crc32 as *mut ::core::ffi::c_char,
                unix3_size,
            ) as size_t;
            if unix3_size != read {
                return FAILURE as ::core::ffi::c_int;
            }
            if field_size > unix3_size {
                if -(1 as ::core::ffi::c_int)
                    == _php_stream_seek(
                        fp,
                        field_size.wrapping_sub(unix3_size) as zend_off_t,
                        1 as ::core::ffi::c_int,
                    )
                {
                    return FAILURE as ::core::ffi::c_int;
                }
            }
            len = len.wrapping_sub(field_size);
            (*entry).flags &= PHAR_ENT_COMPRESSION_MASK as uint32_t;
            if (*entry).is_dir() != 0 {
                (*entry).flags
                    |= ((h.unix3.perms[0 as ::core::ffi::c_int as usize] as uint16_t
                        as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                        | (h.unix3.perms[1 as ::core::ffi::c_int as usize] as uint16_t
                            as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                            << 8 as ::core::ffi::c_int) as uint16_t as ::core::ffi::c_int
                        & PHAR_ENT_PERM_MASK) as uint32_t;
            } else {
                (*entry).flags
                    |= ((h.unix3.perms[0 as ::core::ffi::c_int as usize] as uint16_t
                        as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                        | (h.unix3.perms[1 as ::core::ffi::c_int as usize] as uint16_t
                            as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                            << 8 as ::core::ffi::c_int) as uint16_t as ::core::ffi::c_int
                        & PHAR_ENT_PERM_MASK) as uint32_t;
            }
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn phar_zip_d2u_time(
    mut cdtime: *const ::core::ffi::c_char,
    mut cddate: *const ::core::ffi::c_char,
) -> time_t {
    let mut dtime: ::core::ffi::c_int = (*cdtime.offset(0 as ::core::ffi::c_int as isize)
        as uint16_t as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
        | (*cdtime.offset(1 as ::core::ffi::c_int as isize) as uint16_t
            as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as uint16_t as ::core::ffi::c_int;
    let mut ddate: ::core::ffi::c_int = (*cddate.offset(0 as ::core::ffi::c_int as isize)
        as uint16_t as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
        | (*cddate.offset(1 as ::core::ffi::c_int as isize) as uint16_t
            as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as uint16_t as ::core::ffi::c_int;
    let mut tm: *mut tm = ::core::ptr::null_mut::<tm>();
    let mut tmbuf: tm = tm {
        tm_sec: 0,
        tm_min: 0,
        tm_hour: 0,
        tm_mday: 0,
        tm_mon: 0,
        tm_year: 0,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: 0,
        tm_gmtoff: 0,
        tm_zone: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    let mut now: time_t = 0;
    now = time(::core::ptr::null_mut::<time_t>());
    tm = localtime_r(&raw mut now, &raw mut tmbuf);
    (*tm).tm_year = (ddate >> 9 as ::core::ffi::c_int & 127 as ::core::ffi::c_int)
        + 1980 as ::core::ffi::c_int - 1900 as ::core::ffi::c_int;
    (*tm).tm_mon = (ddate >> 5 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
        - 1 as ::core::ffi::c_int;
    (*tm).tm_mday = ddate & 31 as ::core::ffi::c_int;
    (*tm).tm_hour = dtime >> 11 as ::core::ffi::c_int & 31 as ::core::ffi::c_int;
    (*tm).tm_min = dtime >> 5 as ::core::ffi::c_int & 63 as ::core::ffi::c_int;
    (*tm).tm_sec = dtime << 1 as ::core::ffi::c_int & 62 as ::core::ffi::c_int;
    return mktime(tm);
}
unsafe extern "C" fn phar_zip_u2d_time(
    mut time_0: time_t,
    mut dtime: *mut ::core::ffi::c_char,
    mut ddate: *mut ::core::ffi::c_char,
) {
    let mut ctime: uint16_t = 0;
    let mut cdate: uint16_t = 0;
    let mut tm: *mut tm = ::core::ptr::null_mut::<tm>();
    let mut tmbuf: tm = tm {
        tm_sec: 0,
        tm_min: 0,
        tm_hour: 0,
        tm_mday: 0,
        tm_mon: 0,
        tm_year: 0,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: 0,
        tm_gmtoff: 0,
        tm_zone: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    tm = localtime_r(&raw mut time_0, &raw mut tmbuf);
    if (*tm).tm_year >= 80 as ::core::ffi::c_int {
        cdate = ((((*tm).tm_year + 1900 as ::core::ffi::c_int
            - 1980 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
            + (((*tm).tm_mon + 1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
            + (*tm).tm_mday) as uint16_t;
        ctime = (((*tm).tm_hour << 11 as ::core::ffi::c_int)
            + ((*tm).tm_min << 5 as ::core::ffi::c_int)
            + ((*tm).tm_sec >> 1 as ::core::ffi::c_int)) as uint16_t;
    } else {
        cdate = (((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
            + 1 as ::core::ffi::c_int) as uint16_t;
        ctime = 0 as uint16_t;
    }
    phar_write_16(dtime as *mut ::core::ffi::c_char, ctime as uint32_t);
    phar_write_16(ddate as *mut ::core::ffi::c_char, cdate as uint32_t);
}
unsafe extern "C" fn phar_find_eocd(
    mut s: *const ::core::ffi::c_char,
    mut n: size_t,
) -> *mut ::core::ffi::c_char {
    let mut end: *const ::core::ffi::c_char = s
        .offset(n as isize)
        .offset(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize as isize)
        .offset(-(1 as ::core::ffi::c_int as isize))
        .offset(-(::core::mem::size_of::<phar_zip_dir_end>() as usize as isize));
    loop {
        let mut comment_len: uint16_t = 0;
        let mut eocd_start: *const ::core::ffi::c_char = zend_memnrstr(
            s,
            b"PK\x05\x06\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            end,
        );
        if php_zend_type_core::ptr_is_absent(eocd_start.is_null()) {
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        comment_len = ((*(eocd_start as *mut phar_zip_dir_end))
            .comment_len[0 as ::core::ffi::c_int as usize] as uint16_t
            as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
            | ((*(eocd_start as *mut phar_zip_dir_end))
                .comment_len[1 as ::core::ffi::c_int as usize] as uint16_t
                as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int) as uint16_t;
        if eocd_start
            .offset(::core::mem::size_of::<phar_zip_dir_end>() as usize as isize)
            .offset(comment_len as ::core::ffi::c_int as isize) == s.offset(n as isize)
        {
            return eocd_start as *mut ::core::ffi::c_char;
        }
        end = eocd_start;
        if !(end > s) {
            break;
        }
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn phar_parse_zipfile(
    mut fp: *mut php_stream,
    mut fname: *mut ::core::ffi::c_char,
    mut fname_len: size_t,
    mut alias: *mut ::core::ffi::c_char,
    mut alias_len: size_t,
    mut pphar: *mut *mut phar_archive_data,
    mut error: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut locator: phar_zip_dir_end = _phar_zip_dir_end {
        signature: [0; 4],
        disknumber: [0; 2],
        centraldisk: [0; 2],
        counthere: [0; 2],
        count: [0; 2],
        cdir_size: [0; 4],
        cdir_offset: [0; 4],
        comment_len: [0; 2],
    };
    let mut buf: [::core::ffi::c_char; 65558] = [0; 65558];
    let mut size: zend_off_t = 0;
    let mut i: uint16_t = 0;
    let mut mydata: *mut phar_archive_data = ::core::ptr::null_mut::<
        phar_archive_data,
    >();
    let mut entry: phar_entry_info = {
        let mut init = _phar_entry_info {
            is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent: [0; 2],
            c2rust_padding: [0; 4],
            uncompressed_filesize: 0 as uint32_t,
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
        };
        init.set_is_crc_checked(0);
        init.set_is_modified(0);
        init.set_is_deleted(0);
        init.set_is_dir(0);
        init.set_is_mounted(0);
        init.set_is_temp_dir(0);
        init.set_is_tar(0);
        init.set_is_zip(0);
        init.set_is_persistent(0);
        init
    };
    let mut p: *mut ::core::ffi::c_char = &raw mut buf as *mut ::core::ffi::c_char;
    let mut ext: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut actual_alias: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut metadata: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    size = _php_stream_tell(fp);
    if size as usize
        > (::core::mem::size_of::<phar_zip_dir_end>() as usize)
            .wrapping_add(65536 as ::core::ffi::c_int as usize)
    {
        size = (::core::mem::size_of::<phar_zip_dir_end>() as usize)
            .wrapping_add(65536 as ::core::ffi::c_int as usize) as zend_off_t;
        if FAILURE as ::core::ffi::c_int
            == _php_stream_seek(fp, -size, 2 as ::core::ffi::c_int)
        {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    4096 as size_t,
                    b"phar error: unable to search for end of central directory in zip-based phar \"%s\"\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    fname,
                );
            }
            return FAILURE as ::core::ffi::c_int;
        }
    } else {
        _php_stream_seek(fp, 0 as zend_off_t, 0 as ::core::ffi::c_int);
    }
    if _php_stream_read(fp, &raw mut buf as *mut ::core::ffi::c_char, size as size_t)
        == 0
    {
        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                4096 as size_t,
                b"phar error: unable to read in data to search for end of central directory in zip-based phar \"%s\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fname,
            );
        }
        return FAILURE as ::core::ffi::c_int;
    }
    p = phar_find_eocd(&raw mut buf as *mut ::core::ffi::c_char, size as size_t);
    if php_zend_type_core::ptr_is_present(p.is_null()) {
        memcpy(
            &raw mut locator as *mut ::core::ffi::c_void,
            p as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<phar_zip_dir_end>() as size_t,
        );
        if (locator.centraldisk[0 as ::core::ffi::c_int as usize] as uint16_t
            as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
            | (locator.centraldisk[1 as ::core::ffi::c_int as usize] as uint16_t
                as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int) as uint16_t as ::core::ffi::c_int
            != 0 as ::core::ffi::c_int
            || (locator.disknumber[0 as ::core::ffi::c_int as usize] as uint16_t
                as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                | (locator.disknumber[1 as ::core::ffi::c_int as usize] as uint16_t
                    as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int) as uint16_t as ::core::ffi::c_int
                != 0 as ::core::ffi::c_int
        {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    4096 as size_t,
                    b"phar error: split archives spanning multiple zips cannot be processed in zip-based phar \"%s\"\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    fname,
                );
            }
            return FAILURE as ::core::ffi::c_int;
        }
        if (locator.counthere[0 as ::core::ffi::c_int as usize] as uint16_t
            as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
            | (locator.counthere[1 as ::core::ffi::c_int as usize] as uint16_t
                as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int) as uint16_t as ::core::ffi::c_int
            != (locator.count[0 as ::core::ffi::c_int as usize] as uint16_t
                as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                | (locator.count[1 as ::core::ffi::c_int as usize] as uint16_t
                    as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int) as uint16_t as ::core::ffi::c_int
        {
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    4096 as size_t,
                    b"phar error: corrupt zip archive, conflicting file count in end of central directory record in zip-based phar \"%s\"\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    fname,
                );
            }
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
            return FAILURE as ::core::ffi::c_int;
        }
        mydata = (if phar_globals.persist as ::core::ffi::c_int != 0 {
            __zend_calloc(
                1 as size_t,
                ::core::mem::size_of::<phar_archive_data>() as size_t,
            )
        } else {
            _ecalloc(1 as size_t, ::core::mem::size_of::<phar_archive_data>() as size_t)
        }) as *mut phar_archive_data;
        (*mydata).set_is_persistent(phar_globals.persist as uint32_t as uint32_t);
        if (locator.comment_len[0 as ::core::ffi::c_int as usize] as uint16_t
            as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
            | (locator.comment_len[1 as ::core::ffi::c_int as usize] as uint16_t
                as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int) as uint16_t != 0
        {
            metadata = p
                .offset(::core::mem::size_of::<phar_zip_dir_end>() as usize as isize);
            if (locator.comment_len[0 as ::core::ffi::c_int as usize] as uint16_t
                as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                | (locator.comment_len[1 as ::core::ffi::c_int as usize] as uint16_t
                    as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int) as uint16_t as zend_off_t
                != size
                    - metadata.offset_from(&raw mut buf as *mut ::core::ffi::c_char)
                        as zend_off_t
            {
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        4096 as size_t,
                        b"phar error: corrupt zip archive, zip file comment truncated in zip-based phar \"%s\"\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        fname,
                    );
                }
                _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                    free(mydata as *mut ::core::ffi::c_void);
                } else {
                    _efree(mydata as *mut ::core::ffi::c_void);
                };
                return FAILURE as ::core::ffi::c_int;
            }
            phar_parse_metadata_lazy(
                metadata,
                &raw mut (*mydata).metadata_tracker,
                (locator.comment_len[0 as ::core::ffi::c_int as usize] as uint16_t
                    as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                    | (locator.comment_len[1 as ::core::ffi::c_int as usize] as uint16_t
                        as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int) as uint16_t as uint32_t,
                (*mydata).is_persistent() != 0,
            );
        } else {
            (*mydata).metadata_tracker.val.u1.type_info = IS_UNDEF as uint32_t;
        }
        (*mydata).fname = if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
            zend_strndup(fname, fname_len)
        } else {
            _estrndup(fname, fname_len)
        };
        (*mydata).set_is_zip(1 as uint32_t as uint32_t);
        (*mydata).fname_len = fname_len as uint32_t;
        ext = strrchr((*mydata).fname, '/' as i32);
        if php_zend_type_core::ptr_is_present(ext.is_null()) {
            (*mydata).ext = memchr(
                ext as *const ::core::ffi::c_void,
                '.' as i32,
                (*mydata).fname.offset(fname_len as isize).offset_from(ext)
                    as ::core::ffi::c_long as size_t,
            ) as *mut ::core::ffi::c_char;
            if (*mydata).ext == ext {
                (*mydata).ext = memchr(
                    ext.offset(1 as ::core::ffi::c_int as isize)
                        as *const ::core::ffi::c_void,
                    '.' as i32,
                    ((*mydata).fname.offset(fname_len as isize).offset_from(ext)
                        as ::core::ffi::c_long - 1 as ::core::ffi::c_long) as size_t,
                ) as *mut ::core::ffi::c_char;
            }
            if php_zend_type_core::ptr_is_present((*mydata).ext.is_null()) {
                (*mydata).ext_len = (*mydata)
                    .fname
                    .offset(fname_len as isize)
                    .offset_from((*mydata).ext) as ::core::ffi::c_long as uint32_t;
            }
        }
        _php_stream_seek(
            fp,
            (locator.cdir_offset[0 as ::core::ffi::c_int as usize] as uint32_t
                & 0xff as uint32_t
                | (locator.cdir_offset[1 as ::core::ffi::c_int as usize] as uint32_t
                    & 0xff as uint32_t) << 8 as ::core::ffi::c_int
                | (locator.cdir_offset[2 as ::core::ffi::c_int as usize] as uint32_t
                    & 0xff as uint32_t) << 16 as ::core::ffi::c_int
                | (locator.cdir_offset[3 as ::core::ffi::c_int as usize] as uint32_t
                    & 0xff as uint32_t) << 24 as ::core::ffi::c_int) as zend_off_t,
            0 as ::core::ffi::c_int,
        );
        _zend_hash_init(
            &raw mut (*mydata).manifest,
            (locator.count[0 as ::core::ffi::c_int as usize] as uint16_t
                as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                | (locator.count[1 as ::core::ffi::c_int as usize] as uint16_t
                    as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int) as uint16_t as uint32_t,
            Some(destroy_phar_manifest_entry as unsafe extern "C" fn(*mut zval) -> ()),
            (*mydata).is_persistent() != 0,
        );
        _zend_hash_init(
            &raw mut (*mydata).mounted_dirs,
            5 as uint32_t,
            None,
            (*mydata).is_persistent() != 0,
        );
        _zend_hash_init(
            &raw mut (*mydata).virtual_dirs,
            ((locator.count[0 as ::core::ffi::c_int as usize] as uint16_t
                as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                | (locator.count[1 as ::core::ffi::c_int as usize] as uint16_t
                    as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int) as uint16_t as ::core::ffi::c_int
                * 2 as ::core::ffi::c_int) as uint32_t,
            None,
            (*mydata).is_persistent() != 0,
        );
        entry.phar = mydata;
        entry.set_is_zip(1 as uint32_t as uint32_t);
        entry.fp_type = PHAR_FP;
        entry.set_is_persistent((*mydata).is_persistent() as uint32_t);
        i = 0 as uint16_t;
        while (i as ::core::ffi::c_int)
            < (locator.count[0 as ::core::ffi::c_int as usize] as uint16_t
                as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                | (locator.count[1 as ::core::ffi::c_int as usize] as uint16_t
                    as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int) as uint16_t as ::core::ffi::c_int
        {
            let mut zipentry: phar_zip_central_dir_file = _phar_zip_central_dir_file {
                signature: [0; 4],
                madeby: [0; 2],
                zipversion: [0; 2],
                flags: [0; 2],
                compressed: [0; 2],
                timestamp: [0; 2],
                datestamp: [0; 2],
                crc32: [0; 4],
                compsize: [0; 4],
                uncompsize: [0; 4],
                filename_len: [0; 2],
                extra_len: [0; 2],
                comment_len: [0; 2],
                disknumber: [0; 2],
                internal_atts: [0; 2],
                external_atts: [0; 4],
                offset: [0; 4],
            };
            let mut beforeus: zend_off_t = _php_stream_tell(fp);
            entry.metadata_tracker.val.u1.type_info = IS_UNDEF as uint32_t;
            entry.metadata_tracker.str_0 = ::core::ptr::null_mut::<zend_string>();
            if ::core::mem::size_of::<phar_zip_central_dir_file>() as usize
                != _php_stream_read(
                    fp,
                    &raw mut zipentry as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<phar_zip_central_dir_file>() as size_t,
                ) as usize
            {
                _efree(actual_alias as *mut ::core::ffi::c_void);
                zend_hash_destroy(&raw mut (*mydata).manifest);
                (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                phar_metadata_tracker_free(
                    &raw mut (*mydata).metadata_tracker,
                    (*mydata).is_persistent() != 0,
                );
                if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                    _efree((*mydata).signature as *mut ::core::ffi::c_void);
                }
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        4096 as size_t,
                        b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"unable to read central directory entry, truncated\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*mydata).fname,
                    );
                }
                if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                    free((*mydata).fname as *mut ::core::ffi::c_void);
                } else {
                    _efree((*mydata).fname as *mut ::core::ffi::c_void);
                };
                if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                    if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                        free((*mydata).alias as *mut ::core::ffi::c_void);
                    } else {
                        _efree((*mydata).alias as *mut ::core::ffi::c_void);
                    };
                }
                if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                    free(mydata as *mut ::core::ffi::c_void);
                } else {
                    _efree(mydata as *mut ::core::ffi::c_void);
                };
                return FAILURE as ::core::ffi::c_int;
            }
            if memcmp(
                b"PK\x01\x02\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                &raw mut zipentry.signature as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                4 as size_t,
            ) != 0
            {
                _efree(actual_alias as *mut ::core::ffi::c_void);
                zend_hash_destroy(&raw mut (*mydata).manifest);
                (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                phar_metadata_tracker_free(
                    &raw mut (*mydata).metadata_tracker,
                    (*mydata).is_persistent() != 0,
                );
                if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                    _efree((*mydata).signature as *mut ::core::ffi::c_void);
                }
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        4096 as size_t,
                        b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"corrupted central directory entry, no magic signature\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*mydata).fname,
                    );
                }
                if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                    free((*mydata).fname as *mut ::core::ffi::c_void);
                } else {
                    _efree((*mydata).fname as *mut ::core::ffi::c_void);
                };
                if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                    if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                        free((*mydata).alias as *mut ::core::ffi::c_void);
                    } else {
                        _efree((*mydata).alias as *mut ::core::ffi::c_void);
                    };
                }
                if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                    free(mydata as *mut ::core::ffi::c_void);
                } else {
                    _efree(mydata as *mut ::core::ffi::c_void);
                };
                return FAILURE as ::core::ffi::c_int;
            }
            if entry.is_persistent() != 0 {
                entry.manifest_pos = i as uint32_t;
            }
            entry.compressed_filesize = zipentry
                .compsize[0 as ::core::ffi::c_int as usize] as uint32_t
                & 0xff as uint32_t
                | (zipentry.compsize[1 as ::core::ffi::c_int as usize] as uint32_t
                    & 0xff as uint32_t) << 8 as ::core::ffi::c_int
                | (zipentry.compsize[2 as ::core::ffi::c_int as usize] as uint32_t
                    & 0xff as uint32_t) << 16 as ::core::ffi::c_int
                | (zipentry.compsize[3 as ::core::ffi::c_int as usize] as uint32_t
                    & 0xff as uint32_t) << 24 as ::core::ffi::c_int;
            entry.uncompressed_filesize = zipentry
                .uncompsize[0 as ::core::ffi::c_int as usize] as uint32_t
                & 0xff as uint32_t
                | (zipentry.uncompsize[1 as ::core::ffi::c_int as usize] as uint32_t
                    & 0xff as uint32_t) << 8 as ::core::ffi::c_int
                | (zipentry.uncompsize[2 as ::core::ffi::c_int as usize] as uint32_t
                    & 0xff as uint32_t) << 16 as ::core::ffi::c_int
                | (zipentry.uncompsize[3 as ::core::ffi::c_int as usize] as uint32_t
                    & 0xff as uint32_t) << 24 as ::core::ffi::c_int;
            entry.crc32 = zipentry.crc32[0 as ::core::ffi::c_int as usize] as uint32_t
                & 0xff as uint32_t
                | (zipentry.crc32[1 as ::core::ffi::c_int as usize] as uint32_t
                    & 0xff as uint32_t) << 8 as ::core::ffi::c_int
                | (zipentry.crc32[2 as ::core::ffi::c_int as usize] as uint32_t
                    & 0xff as uint32_t) << 16 as ::core::ffi::c_int
                | (zipentry.crc32[3 as ::core::ffi::c_int as usize] as uint32_t
                    & 0xff as uint32_t) << 24 as ::core::ffi::c_int;
            entry.timestamp = phar_zip_d2u_time(
                &raw mut zipentry.timestamp as *mut ::core::ffi::c_char,
                &raw mut zipentry.datestamp as *mut ::core::ffi::c_char,
            ) as uint32_t;
            entry.flags = PHAR_ENT_PERM_DEF_FILE as uint32_t;
            entry.header_offset = (zipentry.offset[0 as ::core::ffi::c_int as usize]
                as uint32_t & 0xff as uint32_t
                | (zipentry.offset[1 as ::core::ffi::c_int as usize] as uint32_t
                    & 0xff as uint32_t) << 8 as ::core::ffi::c_int
                | (zipentry.offset[2 as ::core::ffi::c_int as usize] as uint32_t
                    & 0xff as uint32_t) << 16 as ::core::ffi::c_int
                | (zipentry.offset[3 as ::core::ffi::c_int as usize] as uint32_t
                    & 0xff as uint32_t) << 24 as ::core::ffi::c_int) as zend_long;
            if (zipentry.flags[0 as ::core::ffi::c_int as usize] as uint16_t
                as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                | (zipentry.flags[1 as ::core::ffi::c_int as usize] as uint16_t
                    as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int) as uint16_t as ::core::ffi::c_int
                & PHAR_ZIP_FLAG_ENCRYPTED != 0
            {
                _efree(actual_alias as *mut ::core::ffi::c_void);
                zend_hash_destroy(&raw mut (*mydata).manifest);
                (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                phar_metadata_tracker_free(
                    &raw mut (*mydata).metadata_tracker,
                    (*mydata).is_persistent() != 0,
                );
                if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                    _efree((*mydata).signature as *mut ::core::ffi::c_void);
                }
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        4096 as size_t,
                        b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"Cannot process encrypted zip files\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*mydata).fname,
                    );
                }
                if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                    free((*mydata).fname as *mut ::core::ffi::c_void);
                } else {
                    _efree((*mydata).fname as *mut ::core::ffi::c_void);
                };
                if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                    if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                        free((*mydata).alias as *mut ::core::ffi::c_void);
                    } else {
                        _efree((*mydata).alias as *mut ::core::ffi::c_void);
                    };
                }
                if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                    free(mydata as *mut ::core::ffi::c_void);
                } else {
                    _efree(mydata as *mut ::core::ffi::c_void);
                };
                return FAILURE as ::core::ffi::c_int;
            }
            if (zipentry.filename_len[0 as ::core::ffi::c_int as usize] as uint16_t
                as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                | (zipentry.filename_len[1 as ::core::ffi::c_int as usize] as uint16_t
                    as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int) as uint16_t == 0
            {
                _efree(actual_alias as *mut ::core::ffi::c_void);
                zend_hash_destroy(&raw mut (*mydata).manifest);
                (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                phar_metadata_tracker_free(
                    &raw mut (*mydata).metadata_tracker,
                    (*mydata).is_persistent() != 0,
                );
                if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                    _efree((*mydata).signature as *mut ::core::ffi::c_void);
                }
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        4096 as size_t,
                        b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"Cannot process zips created from stdin (zero-length filename)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*mydata).fname,
                    );
                }
                if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                    free((*mydata).fname as *mut ::core::ffi::c_void);
                } else {
                    _efree((*mydata).fname as *mut ::core::ffi::c_void);
                };
                if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                    if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                        free((*mydata).alias as *mut ::core::ffi::c_void);
                    } else {
                        _efree((*mydata).alias as *mut ::core::ffi::c_void);
                    };
                }
                if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                    free(mydata as *mut ::core::ffi::c_void);
                } else {
                    _efree(mydata as *mut ::core::ffi::c_void);
                };
                return FAILURE as ::core::ffi::c_int;
            }
            let mut filename_len: uint32_t = (zipentry
                .filename_len[0 as ::core::ffi::c_int as usize] as uint16_t
                as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                | (zipentry.filename_len[1 as ::core::ffi::c_int as usize] as uint16_t
                    as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int) as uint16_t as uint32_t;
            entry.filename = zend_string_alloc(
                filename_len as size_t,
                entry.is_persistent() != 0,
            ) as *mut zend_string;
            if filename_len as ssize_t
                != _php_stream_read(
                    fp,
                    &raw mut (*entry.filename).val as *mut ::core::ffi::c_char,
                    filename_len as size_t,
                )
            {
                zend_string_free(entry.filename as *mut zend_string);
                _efree(actual_alias as *mut ::core::ffi::c_void);
                zend_hash_destroy(&raw mut (*mydata).manifest);
                (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                phar_metadata_tracker_free(
                    &raw mut (*mydata).metadata_tracker,
                    (*mydata).is_persistent() != 0,
                );
                if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                    _efree((*mydata).signature as *mut ::core::ffi::c_void);
                }
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        4096 as size_t,
                        b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"unable to read in filename from central directory, truncated\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*mydata).fname,
                    );
                }
                if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                    free((*mydata).fname as *mut ::core::ffi::c_void);
                } else {
                    _efree((*mydata).fname as *mut ::core::ffi::c_void);
                };
                if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                    if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                        free((*mydata).alias as *mut ::core::ffi::c_void);
                    } else {
                        _efree((*mydata).alias as *mut ::core::ffi::c_void);
                    };
                }
                if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                    free(mydata as *mut ::core::ffi::c_void);
                } else {
                    _efree(mydata as *mut ::core::ffi::c_void);
                };
                return FAILURE as ::core::ffi::c_int;
            }
            if *(&raw mut (*entry.filename).val as *mut ::core::ffi::c_char)
                .offset(filename_len.wrapping_sub(1 as uint32_t) as isize)
                as ::core::ffi::c_int == '/' as i32
            {
                entry.set_is_dir(1 as uint32_t as uint32_t);
                if filename_len > 1 as uint32_t {
                    filename_len = filename_len.wrapping_sub(1);
                    (*entry.filename).len = (*entry.filename).len.wrapping_sub(1);
                }
                entry.flags |= PHAR_ENT_PERM_DEF_DIR as uint32_t;
            } else {
                entry.set_is_dir(0 as uint32_t as uint32_t);
            }
            *(&raw mut (*entry.filename).val as *mut ::core::ffi::c_char)
                .offset(filename_len as isize) = '\0' as i32 as ::core::ffi::c_char;
            let mut local: phar_zip_file_header = _phar_zip_file_header {
                signature: [0; 4],
                zipversion: [0; 2],
                flags: [0; 2],
                compressed: [0; 2],
                timestamp: [0; 2],
                datestamp: [0; 2],
                crc32: [0; 4],
                compsize: [0; 4],
                uncompsize: [0; 4],
                filename_len: [0; 2],
                extra_len: [0; 2],
            };
            if entry.is_dir() == 0 {
                let mut current_central_dir_pos: zend_off_t = _php_stream_tell(fp);
                _php_stream_seek(
                    fp,
                    entry.header_offset as zend_off_t,
                    0 as ::core::ffi::c_int,
                );
                if ::core::mem::size_of::<phar_zip_file_header>() as usize
                    != _php_stream_read(
                        fp,
                        &raw mut local as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<phar_zip_file_header>() as size_t,
                    ) as usize
                {
                    zend_string_free(entry.filename as *mut zend_string);
                    _efree(actual_alias as *mut ::core::ffi::c_void);
                    zend_hash_destroy(&raw mut (*mydata).manifest);
                    (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                    zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                    (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                    zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                    (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    phar_metadata_tracker_free(
                        &raw mut (*mydata).metadata_tracker,
                        (*mydata).is_persistent() != 0,
                    );
                    if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                        _efree((*mydata).signature as *mut ::core::ffi::c_void);
                    }
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            4096 as size_t,
                            b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"phar error: internal corruption (cannot read local file header)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*mydata).fname,
                        );
                    }
                    if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                        free((*mydata).fname as *mut ::core::ffi::c_void);
                    } else {
                        _efree((*mydata).fname as *mut ::core::ffi::c_void);
                    };
                    if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).alias as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).alias as *mut ::core::ffi::c_void);
                        };
                    }
                    if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                        free(mydata as *mut ::core::ffi::c_void);
                    } else {
                        _efree(mydata as *mut ::core::ffi::c_void);
                    };
                    return FAILURE as ::core::ffi::c_int;
                }
                _php_stream_seek(fp, current_central_dir_pos, 0 as ::core::ffi::c_int);
                if (*entry.filename).len
                    != (local.filename_len[0 as ::core::ffi::c_int as usize] as uint16_t
                        as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                        | (local.filename_len[1 as ::core::ffi::c_int as usize]
                            as uint16_t as ::core::ffi::c_int
                            & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        as uint16_t as size_t
                {
                    zend_string_free(entry.filename as *mut zend_string);
                    _efree(actual_alias as *mut ::core::ffi::c_void);
                    zend_hash_destroy(&raw mut (*mydata).manifest);
                    (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                    zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                    (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                    zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                    (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    phar_metadata_tracker_free(
                        &raw mut (*mydata).metadata_tracker,
                        (*mydata).is_persistent() != 0,
                    );
                    if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                        _efree((*mydata).signature as *mut ::core::ffi::c_void);
                    }
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            4096 as size_t,
                            b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"phar error: internal corruption (local file header does not match central directory)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*mydata).fname,
                        );
                    }
                    if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                        free((*mydata).fname as *mut ::core::ffi::c_void);
                    } else {
                        _efree((*mydata).fname as *mut ::core::ffi::c_void);
                    };
                    if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).alias as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).alias as *mut ::core::ffi::c_void);
                        };
                    }
                    if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                        free(mydata as *mut ::core::ffi::c_void);
                    } else {
                        _efree(mydata as *mut ::core::ffi::c_void);
                    };
                    return FAILURE as ::core::ffi::c_int;
                }
                entry.offset_abs = (entry.header_offset as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<phar_zip_file_header>() as usize,
                    )
                    .wrapping_add((*entry.filename).len as usize)
                    .wrapping_add(
                        (local.extra_len[0 as ::core::ffi::c_int as usize] as uint16_t
                            as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                            | (local.extra_len[1 as ::core::ffi::c_int as usize]
                                as uint16_t as ::core::ffi::c_int
                                & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            as uint16_t as usize,
                    ) as zend_long;
                entry.offset = entry.offset_abs;
            } else {
                entry.offset_abs = (entry.header_offset as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<phar_zip_file_header>() as usize,
                    )
                    .wrapping_add((*entry.filename).len as usize)
                    .wrapping_add(
                        (zipentry.extra_len[0 as ::core::ffi::c_int as usize] as uint16_t
                            as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                            | (zipentry.extra_len[1 as ::core::ffi::c_int as usize]
                                as uint16_t as ::core::ffi::c_int
                                & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            as uint16_t as usize,
                    ) as zend_long;
                entry.offset = entry.offset_abs;
            }
            if zend_string_equals_cstr(
                entry.filename,
                b".phar/signature.bin\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) {
                let mut read: size_t = 0;
                let mut sigfile: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
                let mut sig: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                let mut sig_len: size_t = 0;
                zend_string_free(entry.filename as *mut zend_string);
                if entry.uncompressed_filesize > 0x10000 as uint32_t {
                    _efree(actual_alias as *mut ::core::ffi::c_void);
                    zend_hash_destroy(&raw mut (*mydata).manifest);
                    (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                    zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                    (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                    zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                    (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    phar_metadata_tracker_free(
                        &raw mut (*mydata).metadata_tracker,
                        (*mydata).is_persistent() != 0,
                    );
                    if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                        _efree((*mydata).signature as *mut ::core::ffi::c_void);
                    }
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            4096 as size_t,
                            b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"signatures larger than 64 KiB are not supported\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*mydata).fname,
                        );
                    }
                    if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                        free((*mydata).fname as *mut ::core::ffi::c_void);
                    } else {
                        _efree((*mydata).fname as *mut ::core::ffi::c_void);
                    };
                    if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).alias as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).alias as *mut ::core::ffi::c_void);
                        };
                    }
                    if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                        free(mydata as *mut ::core::ffi::c_void);
                    } else {
                        _efree(mydata as *mut ::core::ffi::c_void);
                    };
                    return FAILURE as ::core::ffi::c_int;
                }
                sigfile = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
                if php_zend_type_core::ptr_is_absent(sigfile.is_null()) {
                    _efree(actual_alias as *mut ::core::ffi::c_void);
                    zend_hash_destroy(&raw mut (*mydata).manifest);
                    (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                    zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                    (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                    zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                    (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    phar_metadata_tracker_free(
                        &raw mut (*mydata).metadata_tracker,
                        (*mydata).is_persistent() != 0,
                    );
                    if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                        _efree((*mydata).signature as *mut ::core::ffi::c_void);
                    }
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            4096 as size_t,
                            b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"couldn't open temporary file\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*mydata).fname,
                        );
                    }
                    if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                        free((*mydata).fname as *mut ::core::ffi::c_void);
                    } else {
                        _efree((*mydata).fname as *mut ::core::ffi::c_void);
                    };
                    if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).alias as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).alias as *mut ::core::ffi::c_void);
                        };
                    }
                    if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                        free(mydata as *mut ::core::ffi::c_void);
                    } else {
                        _efree(mydata as *mut ::core::ffi::c_void);
                    };
                    return FAILURE as ::core::ffi::c_int;
                }
                _php_stream_seek(fp, 0 as zend_off_t, 0 as ::core::ffi::c_int);
                _php_stream_copy_to_stream_ex(
                    fp,
                    sigfile,
                    entry.header_offset as size_t,
                    ::core::ptr::null_mut::<size_t>(),
                );
                _php_stream_seek(
                    fp,
                    (locator.cdir_offset[0 as ::core::ffi::c_int as usize] as uint32_t
                        & 0xff as uint32_t
                        | (locator.cdir_offset[1 as ::core::ffi::c_int as usize]
                            as uint32_t & 0xff as uint32_t) << 8 as ::core::ffi::c_int
                        | (locator.cdir_offset[2 as ::core::ffi::c_int as usize]
                            as uint32_t & 0xff as uint32_t) << 16 as ::core::ffi::c_int
                        | (locator.cdir_offset[3 as ::core::ffi::c_int as usize]
                            as uint32_t & 0xff as uint32_t) << 24 as ::core::ffi::c_int)
                        as zend_off_t,
                    0 as ::core::ffi::c_int,
                );
                _php_stream_copy_to_stream_ex(
                    fp,
                    sigfile,
                    (beforeus
                        - (locator.cdir_offset[0 as ::core::ffi::c_int as usize]
                            as uint32_t & 0xff as uint32_t
                            | (locator.cdir_offset[1 as ::core::ffi::c_int as usize]
                                as uint32_t & 0xff as uint32_t) << 8 as ::core::ffi::c_int
                            | (locator.cdir_offset[2 as ::core::ffi::c_int as usize]
                                as uint32_t & 0xff as uint32_t) << 16 as ::core::ffi::c_int
                            | (locator.cdir_offset[3 as ::core::ffi::c_int as usize]
                                as uint32_t & 0xff as uint32_t) << 24 as ::core::ffi::c_int)
                            as zend_off_t) as size_t,
                    ::core::ptr::null_mut::<size_t>(),
                );
                if php_zend_type_core::ptr_is_present(metadata.is_null()) {
                    _php_stream_write(
                        sigfile,
                        metadata,
                        (locator.comment_len[0 as ::core::ffi::c_int as usize]
                            as uint16_t as ::core::ffi::c_int
                            & 0xff as ::core::ffi::c_int
                            | (locator.comment_len[1 as ::core::ffi::c_int as usize]
                                as uint16_t as ::core::ffi::c_int
                                & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            as uint16_t as size_t,
                    );
                }
                _php_stream_seek(
                    fp,
                    entry.offset as zend_off_t,
                    0 as ::core::ffi::c_int,
                );
                sig = (if 0 != 0 {
                    if entry.uncompressed_filesize <= 8 as uint32_t {
                        _emalloc_8()
                    } else if entry.uncompressed_filesize <= 16 as uint32_t {
                        _emalloc_16()
                    } else if entry.uncompressed_filesize <= 24 as uint32_t {
                        _emalloc_24()
                    } else if entry.uncompressed_filesize <= 32 as uint32_t {
                        _emalloc_32()
                    } else if entry.uncompressed_filesize <= 40 as uint32_t {
                        _emalloc_40()
                    } else if entry.uncompressed_filesize <= 48 as uint32_t {
                        _emalloc_48()
                    } else if entry.uncompressed_filesize <= 56 as uint32_t {
                        _emalloc_56()
                    } else if entry.uncompressed_filesize <= 64 as uint32_t {
                        _emalloc_64()
                    } else if entry.uncompressed_filesize <= 80 as uint32_t {
                        _emalloc_80()
                    } else if entry.uncompressed_filesize <= 96 as uint32_t {
                        _emalloc_96()
                    } else if entry.uncompressed_filesize <= 112 as uint32_t {
                        _emalloc_112()
                    } else if entry.uncompressed_filesize <= 128 as uint32_t {
                        _emalloc_128()
                    } else if entry.uncompressed_filesize <= 160 as uint32_t {
                        _emalloc_160()
                    } else if entry.uncompressed_filesize <= 192 as uint32_t {
                        _emalloc_192()
                    } else if entry.uncompressed_filesize <= 224 as uint32_t {
                        _emalloc_224()
                    } else if entry.uncompressed_filesize <= 256 as uint32_t {
                        _emalloc_256()
                    } else if entry.uncompressed_filesize <= 320 as uint32_t {
                        _emalloc_320()
                    } else if entry.uncompressed_filesize <= 384 as uint32_t {
                        _emalloc_384()
                    } else if entry.uncompressed_filesize <= 448 as uint32_t {
                        _emalloc_448()
                    } else if entry.uncompressed_filesize <= 512 as uint32_t {
                        _emalloc_512()
                    } else if entry.uncompressed_filesize <= 640 as uint32_t {
                        _emalloc_640()
                    } else if entry.uncompressed_filesize <= 768 as uint32_t {
                        _emalloc_768()
                    } else if entry.uncompressed_filesize <= 896 as uint32_t {
                        _emalloc_896()
                    } else if entry.uncompressed_filesize <= 1024 as uint32_t {
                        _emalloc_1024()
                    } else if entry.uncompressed_filesize <= 1280 as uint32_t {
                        _emalloc_1280()
                    } else if entry.uncompressed_filesize <= 1536 as uint32_t {
                        _emalloc_1536()
                    } else if entry.uncompressed_filesize <= 1792 as uint32_t {
                        _emalloc_1792()
                    } else if entry.uncompressed_filesize <= 2048 as uint32_t {
                        _emalloc_2048()
                    } else if entry.uncompressed_filesize <= 2560 as uint32_t {
                        _emalloc_2560()
                    } else if entry.uncompressed_filesize <= 3072 as uint32_t {
                        _emalloc_3072()
                    } else if entry.uncompressed_filesize as size_t
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(entry.uncompressed_filesize as size_t)
                    } else {
                        _emalloc_huge(entry.uncompressed_filesize as size_t)
                    }
                } else {
                    _emalloc(entry.uncompressed_filesize as size_t)
                }) as *mut ::core::ffi::c_char;
                read = _php_stream_read(fp, sig, entry.uncompressed_filesize as size_t)
                    as size_t;
                if read != entry.uncompressed_filesize as size_t || read <= 8 as size_t {
                    _php_stream_free(sigfile, PHP_STREAM_FREE_CLOSE);
                    _efree(sig as *mut ::core::ffi::c_void);
                    _efree(actual_alias as *mut ::core::ffi::c_void);
                    zend_hash_destroy(&raw mut (*mydata).manifest);
                    (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                    zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                    (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                    zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                    (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    phar_metadata_tracker_free(
                        &raw mut (*mydata).metadata_tracker,
                        (*mydata).is_persistent() != 0,
                    );
                    if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                        _efree((*mydata).signature as *mut ::core::ffi::c_void);
                    }
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            4096 as size_t,
                            b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"signature cannot be read\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*mydata).fname,
                        );
                    }
                    if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                        free((*mydata).fname as *mut ::core::ffi::c_void);
                    } else {
                        _efree((*mydata).fname as *mut ::core::ffi::c_void);
                    };
                    if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).alias as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).alias as *mut ::core::ffi::c_void);
                        };
                    }
                    if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                        free(mydata as *mut ::core::ffi::c_void);
                    } else {
                        _efree(mydata as *mut ::core::ffi::c_void);
                    };
                    return FAILURE as ::core::ffi::c_int;
                }
                (*mydata).sig_flags = *sig.offset(0 as ::core::ffi::c_int as isize)
                    as uint32_t & 0xff as uint32_t
                    | (*sig.offset(1 as ::core::ffi::c_int as isize) as uint32_t
                        & 0xff as uint32_t) << 8 as ::core::ffi::c_int
                    | (*sig.offset(2 as ::core::ffi::c_int as isize) as uint32_t
                        & 0xff as uint32_t) << 16 as ::core::ffi::c_int
                    | (*sig.offset(3 as ::core::ffi::c_int as isize) as uint32_t
                        & 0xff as uint32_t) << 24 as ::core::ffi::c_int;
                if FAILURE as ::core::ffi::c_int
                    == phar_verify_signature(
                        sigfile,
                        _php_stream_tell(sigfile) as size_t,
                        (*mydata).sig_flags,
                        sig.offset(8 as ::core::ffi::c_int as isize),
                        entry.uncompressed_filesize.wrapping_sub(8 as uint32_t)
                            as size_t,
                        fname,
                        &raw mut (*mydata).signature,
                        &raw mut sig_len,
                        error,
                    ) as ::core::ffi::c_int
                {
                    _efree(sig as *mut ::core::ffi::c_void);
                    _php_stream_free(sigfile, PHP_STREAM_FREE_CLOSE);
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        let mut errmsg: [::core::ffi::c_char; 128] = [0; 128];
                        ap_php_snprintf(
                            &raw mut errmsg as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 128]>()
                                as size_t,
                            b"signature cannot be verified: %s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            *error,
                        );
                        _efree(*error as *mut ::core::ffi::c_void);
                        _efree(actual_alias as *mut ::core::ffi::c_void);
                        zend_hash_destroy(&raw mut (*mydata).manifest);
                        (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                        (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                        (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                        phar_metadata_tracker_free(
                            &raw mut (*mydata).metadata_tracker,
                            (*mydata).is_persistent() != 0,
                        );
                        if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                            _efree((*mydata).signature as *mut ::core::ffi::c_void);
                        }
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut errmsg as *mut ::core::ffi::c_char,
                                (*mydata).fname,
                            );
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).fname as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).fname as *mut ::core::ffi::c_void);
                        };
                        if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).alias as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).alias as *mut ::core::ffi::c_void);
                            };
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free(mydata as *mut ::core::ffi::c_void);
                        } else {
                            _efree(mydata as *mut ::core::ffi::c_void);
                        };
                        return FAILURE as ::core::ffi::c_int;
                    } else {
                        _efree(actual_alias as *mut ::core::ffi::c_void);
                        zend_hash_destroy(&raw mut (*mydata).manifest);
                        (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                        (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                        (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                        phar_metadata_tracker_free(
                            &raw mut (*mydata).metadata_tracker,
                            (*mydata).is_persistent() != 0,
                        );
                        if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                            _efree((*mydata).signature as *mut ::core::ffi::c_void);
                        }
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"signature cannot be verified\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                (*mydata).fname,
                            );
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).fname as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).fname as *mut ::core::ffi::c_void);
                        };
                        if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).alias as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).alias as *mut ::core::ffi::c_void);
                            };
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free(mydata as *mut ::core::ffi::c_void);
                        } else {
                            _efree(mydata as *mut ::core::ffi::c_void);
                        };
                        return FAILURE as ::core::ffi::c_int;
                    }
                }
                (*mydata).sig_len = sig_len as uint32_t;
                _php_stream_free(sigfile, PHP_STREAM_FREE_CLOSE);
                _efree(sig as *mut ::core::ffi::c_void);
                if i as ::core::ffi::c_int
                    != (locator.count[0 as ::core::ffi::c_int as usize] as uint16_t
                        as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                        | (locator.count[1 as ::core::ffi::c_int as usize] as uint16_t
                            as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                            << 8 as ::core::ffi::c_int) as uint16_t as ::core::ffi::c_int
                        - 1 as ::core::ffi::c_int
                {
                    _efree(actual_alias as *mut ::core::ffi::c_void);
                    zend_hash_destroy(&raw mut (*mydata).manifest);
                    (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                    zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                    (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                    zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                    (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    phar_metadata_tracker_free(
                        &raw mut (*mydata).metadata_tracker,
                        (*mydata).is_persistent() != 0,
                    );
                    if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                        _efree((*mydata).signature as *mut ::core::ffi::c_void);
                    }
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            4096 as size_t,
                            b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"entries exist after signature, invalid phar\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*mydata).fname,
                        );
                    }
                    if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                        free((*mydata).fname as *mut ::core::ffi::c_void);
                    } else {
                        _efree((*mydata).fname as *mut ::core::ffi::c_void);
                    };
                    if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).alias as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).alias as *mut ::core::ffi::c_void);
                        };
                    }
                    if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                        free(mydata as *mut ::core::ffi::c_void);
                    } else {
                        _efree(mydata as *mut ::core::ffi::c_void);
                    };
                    return FAILURE as ::core::ffi::c_int;
                }
            } else {
                phar_add_virtual_dirs(
                    mydata,
                    &raw mut (*entry.filename).val as *mut ::core::ffi::c_char,
                    (*entry.filename).len,
                );
                if (zipentry.extra_len[0 as ::core::ffi::c_int as usize] as uint16_t
                    as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                    | (zipentry.extra_len[1 as ::core::ffi::c_int as usize] as uint16_t
                        as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int) as uint16_t != 0
                {
                    let mut loc: zend_off_t = _php_stream_tell(fp);
                    if FAILURE as ::core::ffi::c_int
                        == phar_zip_process_extra(
                            fp,
                            &raw mut entry,
                            (zipentry.extra_len[0 as ::core::ffi::c_int as usize]
                                as uint16_t as ::core::ffi::c_int
                                & 0xff as ::core::ffi::c_int
                                | (zipentry.extra_len[1 as ::core::ffi::c_int as usize]
                                    as uint16_t as ::core::ffi::c_int
                                    & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                as uint16_t,
                        )
                    {
                        zend_string_release_ex(
                            entry.filename as *mut zend_string,
                            entry.is_persistent() != 0,
                        );
                        _efree(actual_alias as *mut ::core::ffi::c_void);
                        zend_hash_destroy(&raw mut (*mydata).manifest);
                        (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                        (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                        (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                        phar_metadata_tracker_free(
                            &raw mut (*mydata).metadata_tracker,
                            (*mydata).is_persistent() != 0,
                        );
                        if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                            _efree((*mydata).signature as *mut ::core::ffi::c_void);
                        }
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"Unable to process extra field header for file in central directory\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*mydata).fname,
                            );
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).fname as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).fname as *mut ::core::ffi::c_void);
                        };
                        if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).alias as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).alias as *mut ::core::ffi::c_void);
                            };
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free(mydata as *mut ::core::ffi::c_void);
                        } else {
                            _efree(mydata as *mut ::core::ffi::c_void);
                        };
                        return FAILURE as ::core::ffi::c_int;
                    }
                    _php_stream_seek(
                        fp,
                        loc
                            + (zipentry.extra_len[0 as ::core::ffi::c_int as usize]
                                as uint16_t as ::core::ffi::c_int
                                & 0xff as ::core::ffi::c_int
                                | (zipentry.extra_len[1 as ::core::ffi::c_int as usize]
                                    as uint16_t as ::core::ffi::c_int
                                    & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                as uint16_t as zend_off_t,
                        0 as ::core::ffi::c_int,
                    );
                }
                match (zipentry.compressed[0 as ::core::ffi::c_int as usize] as uint16_t
                    as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                    | (zipentry.compressed[1 as ::core::ffi::c_int as usize] as uint16_t
                        as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int) as uint16_t as ::core::ffi::c_int
                {
                    PHAR_ZIP_COMP_NONE => {}
                    PHAR_ZIP_COMP_DEFLATE => {
                        entry.flags |= PHAR_ENT_COMPRESSED_GZ as uint32_t;
                        if !phar_globals.has_zlib {
                            zend_string_release_ex(
                                entry.filename as *mut zend_string,
                                entry.is_persistent() != 0,
                            );
                            _efree(actual_alias as *mut ::core::ffi::c_void);
                            zend_hash_destroy(&raw mut (*mydata).manifest);
                            (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED
                                as uint32_t;
                            zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                            (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                                as uint32_t;
                            zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                            (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                                as uint32_t;
                            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                            phar_metadata_tracker_free(
                                &raw mut (*mydata).metadata_tracker,
                                (*mydata).is_persistent() != 0,
                            );
                            if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                                _efree((*mydata).signature as *mut ::core::ffi::c_void);
                            }
                            if php_zend_type_core::ptr_is_present(error.is_null()) {
                                zend_spprintf(
                                    error,
                                    4096 as size_t,
                                    b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"zlib extension is required\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*mydata).fname,
                                );
                            }
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).fname as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).fname as *mut ::core::ffi::c_void);
                            };
                            if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                                if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                    free((*mydata).alias as *mut ::core::ffi::c_void);
                                } else {
                                    _efree((*mydata).alias as *mut ::core::ffi::c_void);
                                };
                            }
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free(mydata as *mut ::core::ffi::c_void);
                            } else {
                                _efree(mydata as *mut ::core::ffi::c_void);
                            };
                            return FAILURE as ::core::ffi::c_int;
                        }
                    }
                    PHAR_ZIP_COMP_BZIP2 => {
                        entry.flags |= PHAR_ENT_COMPRESSED_BZ2 as uint32_t;
                        if !phar_globals.has_bz2 {
                            zend_string_release_ex(
                                entry.filename as *mut zend_string,
                                entry.is_persistent() != 0,
                            );
                            _efree(actual_alias as *mut ::core::ffi::c_void);
                            zend_hash_destroy(&raw mut (*mydata).manifest);
                            (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED
                                as uint32_t;
                            zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                            (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                                as uint32_t;
                            zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                            (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                                as uint32_t;
                            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                            phar_metadata_tracker_free(
                                &raw mut (*mydata).metadata_tracker,
                                (*mydata).is_persistent() != 0,
                            );
                            if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                                _efree((*mydata).signature as *mut ::core::ffi::c_void);
                            }
                            if php_zend_type_core::ptr_is_present(error.is_null()) {
                                zend_spprintf(
                                    error,
                                    4096 as size_t,
                                    b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"bzip2 extension is required\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*mydata).fname,
                                );
                            }
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).fname as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).fname as *mut ::core::ffi::c_void);
                            };
                            if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                                if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                    free((*mydata).alias as *mut ::core::ffi::c_void);
                                } else {
                                    _efree((*mydata).alias as *mut ::core::ffi::c_void);
                                };
                            }
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free(mydata as *mut ::core::ffi::c_void);
                            } else {
                                _efree(mydata as *mut ::core::ffi::c_void);
                            };
                            return FAILURE as ::core::ffi::c_int;
                        }
                    }
                    1 => {
                        zend_string_release_ex(
                            entry.filename as *mut zend_string,
                            entry.is_persistent() != 0,
                        );
                        _efree(actual_alias as *mut ::core::ffi::c_void);
                        zend_hash_destroy(&raw mut (*mydata).manifest);
                        (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                        (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                        (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                        phar_metadata_tracker_free(
                            &raw mut (*mydata).metadata_tracker,
                            (*mydata).is_persistent() != 0,
                        );
                        if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                            _efree((*mydata).signature as *mut ::core::ffi::c_void);
                        }
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"unsupported compression method (Shrunk) used in this zip\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*mydata).fname,
                            );
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).fname as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).fname as *mut ::core::ffi::c_void);
                        };
                        if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).alias as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).alias as *mut ::core::ffi::c_void);
                            };
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free(mydata as *mut ::core::ffi::c_void);
                        } else {
                            _efree(mydata as *mut ::core::ffi::c_void);
                        };
                        return FAILURE as ::core::ffi::c_int;
                    }
                    2 | 3 | 4 | 5 => {
                        zend_string_release_ex(
                            entry.filename as *mut zend_string,
                            entry.is_persistent() != 0,
                        );
                        _efree(actual_alias as *mut ::core::ffi::c_void);
                        zend_hash_destroy(&raw mut (*mydata).manifest);
                        (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                        (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                        (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                        phar_metadata_tracker_free(
                            &raw mut (*mydata).metadata_tracker,
                            (*mydata).is_persistent() != 0,
                        );
                        if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                            _efree((*mydata).signature as *mut ::core::ffi::c_void);
                        }
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"unsupported compression method (Reduce) used in this zip\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*mydata).fname,
                            );
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).fname as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).fname as *mut ::core::ffi::c_void);
                        };
                        if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).alias as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).alias as *mut ::core::ffi::c_void);
                            };
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free(mydata as *mut ::core::ffi::c_void);
                        } else {
                            _efree(mydata as *mut ::core::ffi::c_void);
                        };
                        return FAILURE as ::core::ffi::c_int;
                    }
                    6 => {
                        zend_string_release_ex(
                            entry.filename as *mut zend_string,
                            entry.is_persistent() != 0,
                        );
                        _efree(actual_alias as *mut ::core::ffi::c_void);
                        zend_hash_destroy(&raw mut (*mydata).manifest);
                        (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                        (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                        (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                        phar_metadata_tracker_free(
                            &raw mut (*mydata).metadata_tracker,
                            (*mydata).is_persistent() != 0,
                        );
                        if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                            _efree((*mydata).signature as *mut ::core::ffi::c_void);
                        }
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"unsupported compression method (Implode) used in this zip\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*mydata).fname,
                            );
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).fname as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).fname as *mut ::core::ffi::c_void);
                        };
                        if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).alias as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).alias as *mut ::core::ffi::c_void);
                            };
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free(mydata as *mut ::core::ffi::c_void);
                        } else {
                            _efree(mydata as *mut ::core::ffi::c_void);
                        };
                        return FAILURE as ::core::ffi::c_int;
                    }
                    7 => {
                        zend_string_release_ex(
                            entry.filename as *mut zend_string,
                            entry.is_persistent() != 0,
                        );
                        _efree(actual_alias as *mut ::core::ffi::c_void);
                        zend_hash_destroy(&raw mut (*mydata).manifest);
                        (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                        (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                        (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                        phar_metadata_tracker_free(
                            &raw mut (*mydata).metadata_tracker,
                            (*mydata).is_persistent() != 0,
                        );
                        if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                            _efree((*mydata).signature as *mut ::core::ffi::c_void);
                        }
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"unsupported compression method (Tokenize) used in this zip\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*mydata).fname,
                            );
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).fname as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).fname as *mut ::core::ffi::c_void);
                        };
                        if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).alias as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).alias as *mut ::core::ffi::c_void);
                            };
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free(mydata as *mut ::core::ffi::c_void);
                        } else {
                            _efree(mydata as *mut ::core::ffi::c_void);
                        };
                        return FAILURE as ::core::ffi::c_int;
                    }
                    9 => {
                        zend_string_release_ex(
                            entry.filename as *mut zend_string,
                            entry.is_persistent() != 0,
                        );
                        _efree(actual_alias as *mut ::core::ffi::c_void);
                        zend_hash_destroy(&raw mut (*mydata).manifest);
                        (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                        (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                        (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                        phar_metadata_tracker_free(
                            &raw mut (*mydata).metadata_tracker,
                            (*mydata).is_persistent() != 0,
                        );
                        if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                            _efree((*mydata).signature as *mut ::core::ffi::c_void);
                        }
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"unsupported compression method (Deflate64) used in this zip\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*mydata).fname,
                            );
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).fname as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).fname as *mut ::core::ffi::c_void);
                        };
                        if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).alias as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).alias as *mut ::core::ffi::c_void);
                            };
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free(mydata as *mut ::core::ffi::c_void);
                        } else {
                            _efree(mydata as *mut ::core::ffi::c_void);
                        };
                        return FAILURE as ::core::ffi::c_int;
                    }
                    10 => {
                        zend_string_release_ex(
                            entry.filename as *mut zend_string,
                            entry.is_persistent() != 0,
                        );
                        _efree(actual_alias as *mut ::core::ffi::c_void);
                        zend_hash_destroy(&raw mut (*mydata).manifest);
                        (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                        (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                        (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                        phar_metadata_tracker_free(
                            &raw mut (*mydata).metadata_tracker,
                            (*mydata).is_persistent() != 0,
                        );
                        if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                            _efree((*mydata).signature as *mut ::core::ffi::c_void);
                        }
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"unsupported compression method (PKWare Implode/old IBM TERSE) used in this zip\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*mydata).fname,
                            );
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).fname as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).fname as *mut ::core::ffi::c_void);
                        };
                        if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).alias as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).alias as *mut ::core::ffi::c_void);
                            };
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free(mydata as *mut ::core::ffi::c_void);
                        } else {
                            _efree(mydata as *mut ::core::ffi::c_void);
                        };
                        return FAILURE as ::core::ffi::c_int;
                    }
                    14 => {
                        zend_string_release_ex(
                            entry.filename as *mut zend_string,
                            entry.is_persistent() != 0,
                        );
                        _efree(actual_alias as *mut ::core::ffi::c_void);
                        zend_hash_destroy(&raw mut (*mydata).manifest);
                        (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                        (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                        (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                        phar_metadata_tracker_free(
                            &raw mut (*mydata).metadata_tracker,
                            (*mydata).is_persistent() != 0,
                        );
                        if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                            _efree((*mydata).signature as *mut ::core::ffi::c_void);
                        }
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"unsupported compression method (LZMA) used in this zip\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*mydata).fname,
                            );
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).fname as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).fname as *mut ::core::ffi::c_void);
                        };
                        if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).alias as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).alias as *mut ::core::ffi::c_void);
                            };
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free(mydata as *mut ::core::ffi::c_void);
                        } else {
                            _efree(mydata as *mut ::core::ffi::c_void);
                        };
                        return FAILURE as ::core::ffi::c_int;
                    }
                    18 => {
                        zend_string_release_ex(
                            entry.filename as *mut zend_string,
                            entry.is_persistent() != 0,
                        );
                        _efree(actual_alias as *mut ::core::ffi::c_void);
                        zend_hash_destroy(&raw mut (*mydata).manifest);
                        (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                        (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                        (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                        phar_metadata_tracker_free(
                            &raw mut (*mydata).metadata_tracker,
                            (*mydata).is_persistent() != 0,
                        );
                        if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                            _efree((*mydata).signature as *mut ::core::ffi::c_void);
                        }
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"unsupported compression method (IBM TERSE) used in this zip\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*mydata).fname,
                            );
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).fname as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).fname as *mut ::core::ffi::c_void);
                        };
                        if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).alias as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).alias as *mut ::core::ffi::c_void);
                            };
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free(mydata as *mut ::core::ffi::c_void);
                        } else {
                            _efree(mydata as *mut ::core::ffi::c_void);
                        };
                        return FAILURE as ::core::ffi::c_int;
                    }
                    19 => {
                        zend_string_release_ex(
                            entry.filename as *mut zend_string,
                            entry.is_persistent() != 0,
                        );
                        _efree(actual_alias as *mut ::core::ffi::c_void);
                        zend_hash_destroy(&raw mut (*mydata).manifest);
                        (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                        (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                        (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                        phar_metadata_tracker_free(
                            &raw mut (*mydata).metadata_tracker,
                            (*mydata).is_persistent() != 0,
                        );
                        if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                            _efree((*mydata).signature as *mut ::core::ffi::c_void);
                        }
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"unsupported compression method (IBM LZ77) used in this zip\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*mydata).fname,
                            );
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).fname as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).fname as *mut ::core::ffi::c_void);
                        };
                        if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).alias as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).alias as *mut ::core::ffi::c_void);
                            };
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free(mydata as *mut ::core::ffi::c_void);
                        } else {
                            _efree(mydata as *mut ::core::ffi::c_void);
                        };
                        return FAILURE as ::core::ffi::c_int;
                    }
                    97 => {
                        zend_string_release_ex(
                            entry.filename as *mut zend_string,
                            entry.is_persistent() != 0,
                        );
                        _efree(actual_alias as *mut ::core::ffi::c_void);
                        zend_hash_destroy(&raw mut (*mydata).manifest);
                        (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                        (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                        (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                        phar_metadata_tracker_free(
                            &raw mut (*mydata).metadata_tracker,
                            (*mydata).is_persistent() != 0,
                        );
                        if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                            _efree((*mydata).signature as *mut ::core::ffi::c_void);
                        }
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"unsupported compression method (WavPack) used in this zip\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*mydata).fname,
                            );
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).fname as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).fname as *mut ::core::ffi::c_void);
                        };
                        if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).alias as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).alias as *mut ::core::ffi::c_void);
                            };
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free(mydata as *mut ::core::ffi::c_void);
                        } else {
                            _efree(mydata as *mut ::core::ffi::c_void);
                        };
                        return FAILURE as ::core::ffi::c_int;
                    }
                    98 => {
                        zend_string_release_ex(
                            entry.filename as *mut zend_string,
                            entry.is_persistent() != 0,
                        );
                        _efree(actual_alias as *mut ::core::ffi::c_void);
                        zend_hash_destroy(&raw mut (*mydata).manifest);
                        (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                        (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                        (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                        phar_metadata_tracker_free(
                            &raw mut (*mydata).metadata_tracker,
                            (*mydata).is_persistent() != 0,
                        );
                        if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                            _efree((*mydata).signature as *mut ::core::ffi::c_void);
                        }
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"unsupported compression method (PPMd) used in this zip\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*mydata).fname,
                            );
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).fname as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).fname as *mut ::core::ffi::c_void);
                        };
                        if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).alias as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).alias as *mut ::core::ffi::c_void);
                            };
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free(mydata as *mut ::core::ffi::c_void);
                        } else {
                            _efree(mydata as *mut ::core::ffi::c_void);
                        };
                        return FAILURE as ::core::ffi::c_int;
                    }
                    _ => {
                        zend_string_release_ex(
                            entry.filename as *mut zend_string,
                            entry.is_persistent() != 0,
                        );
                        _efree(actual_alias as *mut ::core::ffi::c_void);
                        zend_hash_destroy(&raw mut (*mydata).manifest);
                        (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                        (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                        (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                        phar_metadata_tracker_free(
                            &raw mut (*mydata).metadata_tracker,
                            (*mydata).is_persistent() != 0,
                        );
                        if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                            _efree((*mydata).signature as *mut ::core::ffi::c_void);
                        }
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"unsupported compression method (unknown) used in this zip\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*mydata).fname,
                            );
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).fname as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).fname as *mut ::core::ffi::c_void);
                        };
                        if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).alias as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).alias as *mut ::core::ffi::c_void);
                            };
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free(mydata as *mut ::core::ffi::c_void);
                        } else {
                            _efree(mydata as *mut ::core::ffi::c_void);
                        };
                        return FAILURE as ::core::ffi::c_int;
                    }
                }
                if (zipentry.comment_len[0 as ::core::ffi::c_int as usize] as uint16_t
                    as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                    | (zipentry.comment_len[1 as ::core::ffi::c_int as usize] as uint16_t
                        as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int) as uint16_t != 0
                {
                    if (zipentry.comment_len[0 as ::core::ffi::c_int as usize]
                        as uint16_t as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                        | (zipentry.comment_len[1 as ::core::ffi::c_int as usize]
                            as uint16_t as ::core::ffi::c_int
                            & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        as uint16_t as ssize_t
                        != _php_stream_read(
                            fp,
                            &raw mut buf as *mut ::core::ffi::c_char,
                            (zipentry.comment_len[0 as ::core::ffi::c_int as usize]
                                as uint16_t as ::core::ffi::c_int
                                & 0xff as ::core::ffi::c_int
                                | (zipentry.comment_len[1 as ::core::ffi::c_int as usize]
                                    as uint16_t as ::core::ffi::c_int
                                    & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                as uint16_t as size_t,
                        )
                    {
                        zend_string_release_ex(
                            entry.filename as *mut zend_string,
                            entry.is_persistent() != 0,
                        );
                        _efree(actual_alias as *mut ::core::ffi::c_void);
                        zend_hash_destroy(&raw mut (*mydata).manifest);
                        (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                        (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                        (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                        phar_metadata_tracker_free(
                            &raw mut (*mydata).metadata_tracker,
                            (*mydata).is_persistent() != 0,
                        );
                        if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                            _efree((*mydata).signature as *mut ::core::ffi::c_void);
                        }
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"unable to read in file comment, truncated\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                (*mydata).fname,
                            );
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).fname as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).fname as *mut ::core::ffi::c_void);
                        };
                        if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).alias as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).alias as *mut ::core::ffi::c_void);
                            };
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free(mydata as *mut ::core::ffi::c_void);
                        } else {
                            _efree(mydata as *mut ::core::ffi::c_void);
                        };
                        return FAILURE as ::core::ffi::c_int;
                    }
                    p = &raw mut buf as *mut ::core::ffi::c_char;
                    phar_parse_metadata_lazy(
                        &raw mut buf as *mut ::core::ffi::c_char,
                        &raw mut entry.metadata_tracker,
                        (zipentry.comment_len[0 as ::core::ffi::c_int as usize]
                            as uint16_t as ::core::ffi::c_int
                            & 0xff as ::core::ffi::c_int
                            | (zipentry.comment_len[1 as ::core::ffi::c_int as usize]
                                as uint16_t as ::core::ffi::c_int
                                & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            as uint16_t as uint32_t,
                        entry.is_persistent() != 0,
                    );
                } else {
                    entry.metadata_tracker.val.u1.type_info = IS_UNDEF as uint32_t;
                }
                if php_zend_type_core::ptr_is_absent(actual_alias.is_null())
                    && zend_string_equals_cstr(
                        entry.filename,
                        b".phar/alias.txt\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as ::core::ffi::c_int != 0
                {
                    let mut filter: *mut php_stream_filter = ::core::ptr::null_mut::<
                        php_stream_filter,
                    >();
                    if entry.crc32
                        != local.crc32[0 as ::core::ffi::c_int as usize] as uint32_t
                            & 0xff as uint32_t
                            | (local.crc32[1 as ::core::ffi::c_int as usize] as uint32_t
                                & 0xff as uint32_t) << 8 as ::core::ffi::c_int
                            | (local.crc32[2 as ::core::ffi::c_int as usize] as uint32_t
                                & 0xff as uint32_t) << 16 as ::core::ffi::c_int
                            | (local.crc32[3 as ::core::ffi::c_int as usize] as uint32_t
                                & 0xff as uint32_t) << 24 as ::core::ffi::c_int
                        || entry.uncompressed_filesize
                            != local.uncompsize[0 as ::core::ffi::c_int as usize]
                                as uint32_t & 0xff as uint32_t
                                | (local.uncompsize[1 as ::core::ffi::c_int as usize]
                                    as uint32_t & 0xff as uint32_t) << 8 as ::core::ffi::c_int
                                | (local.uncompsize[2 as ::core::ffi::c_int as usize]
                                    as uint32_t & 0xff as uint32_t) << 16 as ::core::ffi::c_int
                                | (local.uncompsize[3 as ::core::ffi::c_int as usize]
                                    as uint32_t & 0xff as uint32_t) << 24 as ::core::ffi::c_int
                        || entry.compressed_filesize
                            != local.compsize[0 as ::core::ffi::c_int as usize]
                                as uint32_t & 0xff as uint32_t
                                | (local.compsize[1 as ::core::ffi::c_int as usize]
                                    as uint32_t & 0xff as uint32_t) << 8 as ::core::ffi::c_int
                                | (local.compsize[2 as ::core::ffi::c_int as usize]
                                    as uint32_t & 0xff as uint32_t) << 16 as ::core::ffi::c_int
                                | (local.compsize[3 as ::core::ffi::c_int as usize]
                                    as uint32_t & 0xff as uint32_t) << 24 as ::core::ffi::c_int
                    {
                        zend_string_release_ex(
                            entry.filename as *mut zend_string,
                            entry.is_persistent() != 0,
                        );
                        _efree(actual_alias as *mut ::core::ffi::c_void);
                        zend_hash_destroy(&raw mut (*mydata).manifest);
                        (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                        (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                        (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                            as uint32_t;
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                        phar_metadata_tracker_free(
                            &raw mut (*mydata).metadata_tracker,
                            (*mydata).is_persistent() != 0,
                        );
                        if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                            _efree((*mydata).signature as *mut ::core::ffi::c_void);
                        }
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"phar error: internal corruption of zip-based phar (local header of alias does not match central directory)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*mydata).fname,
                            );
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free((*mydata).fname as *mut ::core::ffi::c_void);
                        } else {
                            _efree((*mydata).fname as *mut ::core::ffi::c_void);
                        };
                        if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).alias as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).alias as *mut ::core::ffi::c_void);
                            };
                        }
                        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                            free(mydata as *mut ::core::ffi::c_void);
                        } else {
                            _efree(mydata as *mut ::core::ffi::c_void);
                        };
                        return FAILURE as ::core::ffi::c_int;
                    }
                    let mut restore_pos: zend_off_t = _php_stream_tell(fp);
                    _php_stream_seek(
                        fp,
                        entry.offset as zend_off_t,
                        0 as ::core::ffi::c_int,
                    );
                    (*fp).writepos = 0 as zend_off_t;
                    (*fp).readpos = 0 as zend_off_t;
                    _php_stream_seek(
                        fp,
                        entry.offset as zend_off_t,
                        0 as ::core::ffi::c_int,
                    );
                    (*fp).writepos = 0 as zend_off_t;
                    (*fp).readpos = 0 as zend_off_t;
                    if php_zend_type_core::flags_any_set(entry.flags, PHAR_ENT_COMPRESSED_GZ as uint32_t) {
                        filter = php_stream_filter_create(
                            b"zlib.inflate\0" as *const u8 as *const ::core::ffi::c_char,
                            ::core::ptr::null_mut::<zval>(),
                            (*fp).is_persistent() as uint8_t,
                        );
                        if php_zend_type_core::ptr_is_absent(filter.is_null()) {
                            zend_string_release_ex(
                                entry.filename as *mut zend_string,
                                entry.is_persistent() != 0,
                            );
                            _efree(actual_alias as *mut ::core::ffi::c_void);
                            zend_hash_destroy(&raw mut (*mydata).manifest);
                            (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED
                                as uint32_t;
                            zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                            (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                                as uint32_t;
                            zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                            (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                                as uint32_t;
                            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                            phar_metadata_tracker_free(
                                &raw mut (*mydata).metadata_tracker,
                                (*mydata).is_persistent() != 0,
                            );
                            if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                                _efree((*mydata).signature as *mut ::core::ffi::c_void);
                            }
                            if php_zend_type_core::ptr_is_present(error.is_null()) {
                                zend_spprintf(
                                    error,
                                    4096 as size_t,
                                    b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"unable to decompress alias, zlib filter creation failed\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    (*mydata).fname,
                                );
                            }
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).fname as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).fname as *mut ::core::ffi::c_void);
                            };
                            if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                                if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                    free((*mydata).alias as *mut ::core::ffi::c_void);
                                } else {
                                    _efree((*mydata).alias as *mut ::core::ffi::c_void);
                                };
                            }
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free(mydata as *mut ::core::ffi::c_void);
                            } else {
                                _efree(mydata as *mut ::core::ffi::c_void);
                            };
                            return FAILURE as ::core::ffi::c_int;
                        }
                        _php_stream_filter_append(&raw mut (*fp).readfilters, filter);
                        let mut str: *mut zend_string = _php_stream_copy_to_mem(
                            fp,
                            entry.uncompressed_filesize as size_t,
                            0 as ::core::ffi::c_int != 0,
                        );
                        if php_zend_type_core::ptr_is_present(str.is_null()) {
                            entry.uncompressed_filesize = (*str).len as uint32_t;
                            actual_alias = _estrndup(
                                &raw mut (*str).val as *mut ::core::ffi::c_char,
                                (*str).len,
                            );
                            zend_string_release_ex(
                                str as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                        } else {
                            actual_alias = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            entry.uncompressed_filesize = 0 as uint32_t;
                        }
                        if php_zend_type_core::value_is_zero(entry.uncompressed_filesize) {
                            php_stream_filter_remove(
                                filter,
                                1 as ::core::ffi::c_int != 0,
                            );
                            zend_string_release_ex(
                                entry.filename as *mut zend_string,
                                entry.is_persistent() != 0,
                            );
                            _efree(actual_alias as *mut ::core::ffi::c_void);
                            zend_hash_destroy(&raw mut (*mydata).manifest);
                            (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED
                                as uint32_t;
                            zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                            (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                                as uint32_t;
                            zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                            (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                                as uint32_t;
                            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                            phar_metadata_tracker_free(
                                &raw mut (*mydata).metadata_tracker,
                                (*mydata).is_persistent() != 0,
                            );
                            if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                                _efree((*mydata).signature as *mut ::core::ffi::c_void);
                            }
                            if php_zend_type_core::ptr_is_present(error.is_null()) {
                                zend_spprintf(
                                    error,
                                    4096 as size_t,
                                    b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"unable to read in alias, truncated\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*mydata).fname,
                                );
                            }
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).fname as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).fname as *mut ::core::ffi::c_void);
                            };
                            if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                                if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                    free((*mydata).alias as *mut ::core::ffi::c_void);
                                } else {
                                    _efree((*mydata).alias as *mut ::core::ffi::c_void);
                                };
                            }
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free(mydata as *mut ::core::ffi::c_void);
                            } else {
                                _efree(mydata as *mut ::core::ffi::c_void);
                            };
                            return FAILURE as ::core::ffi::c_int;
                        }
                        _php_stream_filter_flush(filter, 1 as ::core::ffi::c_int != 0);
                        php_stream_filter_remove(filter, 1 as ::core::ffi::c_int != 0);
                    } else if php_zend_type_core::flags_any_set(entry.flags, PHAR_ENT_COMPRESSED_BZ2 as uint32_t) {
                        filter = php_stream_filter_create(
                            b"bzip2.decompress\0" as *const u8
                                as *const ::core::ffi::c_char,
                            ::core::ptr::null_mut::<zval>(),
                            (*fp).is_persistent() as uint8_t,
                        );
                        if php_zend_type_core::ptr_is_absent(filter.is_null()) {
                            zend_string_release_ex(
                                entry.filename as *mut zend_string,
                                entry.is_persistent() != 0,
                            );
                            _efree(actual_alias as *mut ::core::ffi::c_void);
                            zend_hash_destroy(&raw mut (*mydata).manifest);
                            (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED
                                as uint32_t;
                            zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                            (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                                as uint32_t;
                            zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                            (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                                as uint32_t;
                            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                            phar_metadata_tracker_free(
                                &raw mut (*mydata).metadata_tracker,
                                (*mydata).is_persistent() != 0,
                            );
                            if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                                _efree((*mydata).signature as *mut ::core::ffi::c_void);
                            }
                            if php_zend_type_core::ptr_is_present(error.is_null()) {
                                zend_spprintf(
                                    error,
                                    4096 as size_t,
                                    b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"unable to read in alias, bzip2 filter creation failed\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    (*mydata).fname,
                                );
                            }
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).fname as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).fname as *mut ::core::ffi::c_void);
                            };
                            if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                                if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                    free((*mydata).alias as *mut ::core::ffi::c_void);
                                } else {
                                    _efree((*mydata).alias as *mut ::core::ffi::c_void);
                                };
                            }
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free(mydata as *mut ::core::ffi::c_void);
                            } else {
                                _efree(mydata as *mut ::core::ffi::c_void);
                            };
                            return FAILURE as ::core::ffi::c_int;
                        }
                        _php_stream_filter_append(&raw mut (*fp).readfilters, filter);
                        let mut str_0: *mut zend_string = _php_stream_copy_to_mem(
                            fp,
                            entry.uncompressed_filesize as size_t,
                            0 as ::core::ffi::c_int != 0,
                        );
                        if php_zend_type_core::ptr_is_present(str_0.is_null()) {
                            entry.uncompressed_filesize = (*str_0).len as uint32_t;
                            actual_alias = _estrndup(
                                &raw mut (*str_0).val as *mut ::core::ffi::c_char,
                                (*str_0).len,
                            );
                            zend_string_release_ex(
                                str_0 as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                        } else {
                            actual_alias = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            entry.uncompressed_filesize = 0 as uint32_t;
                        }
                        if php_zend_type_core::value_is_zero(entry.uncompressed_filesize) {
                            php_stream_filter_remove(
                                filter,
                                1 as ::core::ffi::c_int != 0,
                            );
                            zend_string_release_ex(
                                entry.filename as *mut zend_string,
                                entry.is_persistent() != 0,
                            );
                            _efree(actual_alias as *mut ::core::ffi::c_void);
                            zend_hash_destroy(&raw mut (*mydata).manifest);
                            (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED
                                as uint32_t;
                            zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                            (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                                as uint32_t;
                            zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                            (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                                as uint32_t;
                            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                            phar_metadata_tracker_free(
                                &raw mut (*mydata).metadata_tracker,
                                (*mydata).is_persistent() != 0,
                            );
                            if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                                _efree((*mydata).signature as *mut ::core::ffi::c_void);
                            }
                            if php_zend_type_core::ptr_is_present(error.is_null()) {
                                zend_spprintf(
                                    error,
                                    4096 as size_t,
                                    b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"unable to read in alias, truncated\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*mydata).fname,
                                );
                            }
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).fname as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).fname as *mut ::core::ffi::c_void);
                            };
                            if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                                if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                    free((*mydata).alias as *mut ::core::ffi::c_void);
                                } else {
                                    _efree((*mydata).alias as *mut ::core::ffi::c_void);
                                };
                            }
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free(mydata as *mut ::core::ffi::c_void);
                            } else {
                                _efree(mydata as *mut ::core::ffi::c_void);
                            };
                            return FAILURE as ::core::ffi::c_int;
                        }
                        _php_stream_filter_flush(filter, 1 as ::core::ffi::c_int != 0);
                        php_stream_filter_remove(filter, 1 as ::core::ffi::c_int != 0);
                    } else {
                        let mut str_1: *mut zend_string = _php_stream_copy_to_mem(
                            fp,
                            entry.uncompressed_filesize as size_t,
                            0 as ::core::ffi::c_int != 0,
                        );
                        if php_zend_type_core::ptr_is_present(str_1.is_null()) {
                            entry.uncompressed_filesize = (*str_1).len as uint32_t;
                            actual_alias = _estrndup(
                                &raw mut (*str_1).val as *mut ::core::ffi::c_char,
                                (*str_1).len,
                            );
                            zend_string_release_ex(
                                str_1 as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                        } else {
                            actual_alias = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            entry.uncompressed_filesize = 0 as uint32_t;
                        }
                        if php_zend_type_core::value_is_zero(entry.uncompressed_filesize) {
                            zend_string_release_ex(
                                entry.filename as *mut zend_string,
                                entry.is_persistent() != 0,
                            );
                            _efree(actual_alias as *mut ::core::ffi::c_void);
                            zend_hash_destroy(&raw mut (*mydata).manifest);
                            (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED
                                as uint32_t;
                            zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
                            (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                                as uint32_t;
                            zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
                            (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED
                                as uint32_t;
                            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                            phar_metadata_tracker_free(
                                &raw mut (*mydata).metadata_tracker,
                                (*mydata).is_persistent() != 0,
                            );
                            if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                                _efree((*mydata).signature as *mut ::core::ffi::c_void);
                            }
                            if php_zend_type_core::ptr_is_present(error.is_null()) {
                                zend_spprintf(
                                    error,
                                    4096 as size_t,
                                    b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"unable to read in alias, truncated\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*mydata).fname,
                                );
                            }
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free((*mydata).fname as *mut ::core::ffi::c_void);
                            } else {
                                _efree((*mydata).fname as *mut ::core::ffi::c_void);
                            };
                            if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                                if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                    free((*mydata).alias as *mut ::core::ffi::c_void);
                                } else {
                                    _efree((*mydata).alias as *mut ::core::ffi::c_void);
                                };
                            }
                            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                                free(mydata as *mut ::core::ffi::c_void);
                            } else {
                                _efree(mydata as *mut ::core::ffi::c_void);
                            };
                            return FAILURE as ::core::ffi::c_int;
                        }
                    }
                    (*mydata).alias_len = entry.uncompressed_filesize;
                    _php_stream_seek(fp, restore_pos, 0 as ::core::ffi::c_int);
                }
                phar_set_inode(&raw mut entry);
                zend_hash_add_mem(
                    &raw mut (*mydata).manifest,
                    entry.filename as *mut zend_string,
                    &raw mut entry as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<phar_entry_info>() as size_t,
                );
            }
            i = i.wrapping_add(1);
        }
        if zend_hash_str_exists(
            &raw mut (*mydata).manifest,
            b".phar/stub.php\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            (*mydata).set_is_data(0 as uint32_t as uint32_t);
        } else {
            (*mydata).set_is_data(1 as uint32_t as uint32_t);
        }
        if (*mydata).is_data() == 0
            && phar_globals.require_hash as ::core::ffi::c_int != 0
            && php_zend_type_core::ptr_is_absent((*mydata).signature.is_null())
        {
            _efree(actual_alias as *mut ::core::ffi::c_void);
            zend_hash_destroy(&raw mut (*mydata).manifest);
            (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
            zend_hash_destroy(&raw mut (*mydata).mounted_dirs);
            (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
            zend_hash_destroy(&raw mut (*mydata).virtual_dirs);
            (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
            phar_metadata_tracker_free(
                &raw mut (*mydata).metadata_tracker,
                (*mydata).is_persistent() != 0,
            );
            if php_zend_type_core::ptr_is_present((*mydata).signature.is_null()) {
                _efree((*mydata).signature as *mut ::core::ffi::c_void);
            }
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    4096 as size_t,
                    b"phar error: %s in zip-based phar \"%s\"\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"signature is missing\0" as *const u8 as *const ::core::ffi::c_char,
                    (*mydata).fname,
                );
            }
            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                free((*mydata).fname as *mut ::core::ffi::c_void);
            } else {
                _efree((*mydata).fname as *mut ::core::ffi::c_void);
            };
            if php_zend_type_core::ptr_is_present((*mydata).alias.is_null()) {
                if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                    free((*mydata).alias as *mut ::core::ffi::c_void);
                } else {
                    _efree((*mydata).alias as *mut ::core::ffi::c_void);
                };
            }
            if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
                free(mydata as *mut ::core::ffi::c_void);
            } else {
                _efree(mydata as *mut ::core::ffi::c_void);
            };
            return FAILURE as ::core::ffi::c_int;
        }
        (*mydata).fp = fp;
        zend_hash_str_add_ptr(
            &raw mut phar_globals.phar_fname_map,
            (*mydata).fname,
            fname_len,
            mydata as *mut ::core::ffi::c_void,
        );
        if php_zend_type_core::ptr_is_present(actual_alias.is_null()) {
            let mut fd_ptr: *mut phar_archive_data = ::core::ptr::null_mut::<
                phar_archive_data,
            >();
            if !phar_validate_alias(actual_alias, (*mydata).alias_len as size_t) {
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        4096 as size_t,
                        b"phar error: invalid alias \"%s\" in zip-based phar \"%s\"\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        actual_alias,
                        fname,
                    );
                }
                _efree(actual_alias as *mut ::core::ffi::c_void);
                zend_hash_str_del(
                    &raw mut phar_globals.phar_fname_map,
                    (*mydata).fname,
                    fname_len,
                );
                return FAILURE as ::core::ffi::c_int;
            }
            (*mydata).set_is_temporary_alias(0 as uint32_t as uint32_t);
            fd_ptr = zend_hash_str_find_ptr(
                &raw mut phar_globals.phar_alias_map,
                actual_alias,
                (*mydata).alias_len as size_t,
            ) as *mut phar_archive_data;
            if php_zend_type_core::ptr_is_present(fd_ptr.is_null()) {
                if SUCCESS as ::core::ffi::c_int
                    != phar_free_alias(
                        fd_ptr,
                        actual_alias,
                        (*mydata).alias_len as size_t,
                    ) as ::core::ffi::c_int
                {
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            4096 as size_t,
                            b"phar error: Unable to add zip-based phar \"%s\" with implicit alias, alias is already in use\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            fname,
                        );
                    }
                    _efree(actual_alias as *mut ::core::ffi::c_void);
                    zend_hash_str_del(
                        &raw mut phar_globals.phar_fname_map,
                        (*mydata).fname,
                        fname_len,
                    );
                    return FAILURE as ::core::ffi::c_int;
                }
            }
            (*mydata).alias = if entry.is_persistent() as ::core::ffi::c_int != 0 {
                if 1 as ::core::ffi::c_int != 0 {
                    zend_strndup(actual_alias, (*mydata).alias_len as size_t)
                } else {
                    _estrndup(actual_alias, (*mydata).alias_len as size_t)
                }
            } else {
                actual_alias
            };
            if entry.is_persistent() != 0 {
                _efree(actual_alias as *mut ::core::ffi::c_void);
            }
            zend_hash_str_add_ptr(
                &raw mut phar_globals.phar_alias_map,
                (*mydata).alias,
                (*mydata).alias_len as size_t,
                mydata as *mut ::core::ffi::c_void,
            );
        } else {
            let mut fd_ptr_0: *mut phar_archive_data = ::core::ptr::null_mut::<
                phar_archive_data,
            >();
            if php_zend_type_core::value_is_nonzero(alias_len) {
                fd_ptr_0 = zend_hash_str_find_ptr(
                    &raw mut phar_globals.phar_alias_map,
                    alias,
                    alias_len,
                ) as *mut phar_archive_data;
                if php_zend_type_core::ptr_is_present(fd_ptr_0.is_null()) {
                    if SUCCESS as ::core::ffi::c_int
                        != phar_free_alias(fd_ptr_0, alias, alias_len)
                            as ::core::ffi::c_int
                    {
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: Unable to add zip-based phar \"%s\" with explicit alias, alias is already in use\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                fname,
                            );
                        }
                        zend_hash_str_del(
                            &raw mut phar_globals.phar_fname_map,
                            (*mydata).fname,
                            fname_len,
                        );
                        return FAILURE as ::core::ffi::c_int;
                    }
                }
                zend_hash_str_add_ptr(
                    &raw mut phar_globals.phar_alias_map,
                    alias,
                    alias_len,
                    mydata as *mut ::core::ffi::c_void,
                );
                (*mydata).alias = if (*mydata).is_persistent() as ::core::ffi::c_int != 0
                {
                    zend_strndup(alias, alias_len)
                } else {
                    _estrndup(alias, alias_len)
                };
                (*mydata).alias_len = alias_len as uint32_t;
            } else {
                (*mydata).alias = if (*mydata).is_persistent() as ::core::ffi::c_int != 0
                {
                    zend_strndup((*mydata).fname, fname_len)
                } else {
                    _estrndup((*mydata).fname, fname_len)
                };
                (*mydata).alias_len = fname_len as uint32_t;
            }
            (*mydata).set_is_temporary_alias(1 as uint32_t as uint32_t);
        }
        if php_zend_type_core::ptr_is_present(pphar.is_null()) {
            *pphar = mydata;
        }
        return SUCCESS as ::core::ffi::c_int;
    } else {
        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                4096 as size_t,
                b"phar error: end of central directory not found in zip-based phar \"%s\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fname,
            );
        }
        return FAILURE as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn phar_open_or_create_zip(
    mut fname: *mut ::core::ffi::c_char,
    mut fname_len: size_t,
    mut alias: *mut ::core::ffi::c_char,
    mut alias_len: size_t,
    mut is_data: ::core::ffi::c_int,
    mut options: uint32_t,
    mut pphar: *mut *mut phar_archive_data,
    mut error: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    let mut ret: ::core::ffi::c_int = phar_create_or_parse_filename(
        fname,
        fname_len,
        alias,
        alias_len,
        php_zend_type_core::value_is_nonzero(is_data),
        options,
        &raw mut phar,
        error,
    ) as ::core::ffi::c_int;
    if FAILURE as ::core::ffi::c_int == ret {
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(pphar.is_null()) {
        *pphar = phar;
    }
    (*phar).set_is_data(is_data as uint32_t as uint32_t);
    if (*phar).is_zip() != 0 {
        return ret;
    }
    if (*phar).is_brandnew() != 0 {
        (*phar).set_is_zip(1 as uint32_t as uint32_t);
        (*phar).set_is_tar(0 as uint32_t as uint32_t);
        return SUCCESS as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        zend_spprintf(
            error,
            4096 as size_t,
            b"phar zip error: phar \"%s\" already exists as a regular phar and must be deleted from disk prior to creating as a zip-based phar\0"
                as *const u8 as *const ::core::ffi::c_char,
            fname,
        );
    }
    return FAILURE as ::core::ffi::c_int;
}
unsafe extern "C" fn phar_zip_changed_apply_int(
    mut entry: *mut phar_entry_info,
    mut arg: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut local: phar_zip_file_header = _phar_zip_file_header {
        signature: [0; 4],
        zipversion: [0; 2],
        flags: [0; 2],
        compressed: [0; 2],
        timestamp: [0; 2],
        datestamp: [0; 2],
        crc32: [0; 4],
        compsize: [0; 4],
        uncompsize: [0; 4],
        filename_len: [0; 2],
        extra_len: [0; 2],
    };
    let mut perms: phar_zip_unix3 = _phar_zip_unix3 {
        tag: [0; 2],
        size: [0; 2],
        crc32: [0; 4],
        perms: [0; 2],
        symlinksize: [0; 4],
        uid: [0; 2],
        gid: [0; 2],
    };
    let mut central: phar_zip_central_dir_file = _phar_zip_central_dir_file {
        signature: [0; 4],
        madeby: [0; 2],
        zipversion: [0; 2],
        flags: [0; 2],
        compressed: [0; 2],
        timestamp: [0; 2],
        datestamp: [0; 2],
        crc32: [0; 4],
        compsize: [0; 4],
        uncompsize: [0; 4],
        filename_len: [0; 2],
        extra_len: [0; 2],
        comment_len: [0; 2],
        disknumber: [0; 2],
        internal_atts: [0; 2],
        external_atts: [0; 4],
        offset: [0; 4],
    };
    let mut p: *mut _phar_zip_pass = ::core::ptr::null_mut::<_phar_zip_pass>();
    let mut newcrc32: uint32_t = 0;
    let mut offset: zend_off_t = 0;
    let mut not_really_modified: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    p = arg as *mut _phar_zip_pass;
    let mut general_purpose_flags: uint16_t = 0;
    if (*entry).is_mounted() != 0 {
        return ZEND_HASH_APPLY_KEEP;
    }
    if (*entry).is_deleted() != 0 {
        if phar_entry_can_remove(entry) {
            return ZEND_HASH_APPLY_REMOVE
        } else {
            return ZEND_HASH_APPLY_KEEP
        }
    }
    phar_add_virtual_dirs(
        (*entry).phar,
        &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
        (*(*entry).filename).len,
    );
    memset(
        &raw mut local as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<phar_zip_file_header>() as size_t,
    );
    memset(
        &raw mut central as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<phar_zip_central_dir_file>() as size_t,
    );
    memset(
        &raw mut perms as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<phar_zip_unix3>() as size_t,
    );
    memcpy(
        &raw mut local.signature as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        b"PK\x03\x04\0" as *const u8 as *const ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        4 as size_t,
    );
    memcpy(
        &raw mut central.signature as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_void,
        b"PK\x01\x02\0" as *const u8 as *const ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        4 as size_t,
    );
    phar_write_16(
        &raw mut central.extra_len as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<phar_zip_unix3>() as uint16_t as uint32_t,
    );
    phar_write_16(
        &raw mut local.extra_len as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<phar_zip_unix3>() as uint16_t as uint32_t,
    );
    perms.tag[0 as ::core::ffi::c_int as usize] = 'n' as i32 as ::core::ffi::c_char;
    perms.tag[1 as ::core::ffi::c_int as usize] = 'u' as i32 as ::core::ffi::c_char;
    phar_write_16(
        &raw mut perms.size as *mut ::core::ffi::c_char,
        (::core::mem::size_of::<phar_zip_unix3>() as usize).wrapping_sub(4 as usize)
            as uint16_t as uint32_t,
    );
    phar_write_16(
        &raw mut perms.perms as *mut ::core::ffi::c_char,
        ((*entry).flags & 0x1ff as uint32_t) as uint16_t as uint32_t,
    );
    let mut crc: uint32_t = (0 as ::core::ffi::c_uint
        ^ 0xffffffff as ::core::ffi::c_uint) as uint32_t;
    crc = crc >> 8 as ::core::ffi::c_int
        ^ crc32tab[((crc ^ perms.perms[0 as ::core::ffi::c_int as usize] as uint32_t)
            & 0xff as uint32_t) as usize];
    crc = crc >> 8 as ::core::ffi::c_int
        ^ crc32tab[((crc ^ perms.perms[1 as ::core::ffi::c_int as usize] as uint32_t)
            & 0xff as uint32_t) as usize];
    phar_write_32(
        &raw mut perms.crc32 as *mut ::core::ffi::c_char,
        crc ^ 0xffffffff as uint32_t,
    );
    if php_zend_type_core::flags_any_set((*entry).flags, PHAR_ENT_COMPRESSED_GZ as uint32_t) {
        phar_write_16(
            &raw mut central.compressed as *mut ::core::ffi::c_char,
            8 as ::core::ffi::c_int as uint16_t as uint32_t,
        );
        phar_write_16(
            &raw mut local.compressed as *mut ::core::ffi::c_char,
            8 as ::core::ffi::c_int as uint16_t as uint32_t,
        );
    }
    if php_zend_type_core::flags_any_set((*entry).flags, PHAR_ENT_COMPRESSED_BZ2 as uint32_t) {
        phar_write_16(
            &raw mut central.compressed as *mut ::core::ffi::c_char,
            12 as ::core::ffi::c_int as uint16_t as uint32_t,
        );
        phar_write_16(
            &raw mut local.compressed as *mut ::core::ffi::c_char,
            12 as ::core::ffi::c_int as uint16_t as uint32_t,
        );
    }
    phar_zip_u2d_time(
        (*entry).timestamp as time_t,
        &raw mut local.timestamp as *mut ::core::ffi::c_char,
        &raw mut local.datestamp as *mut ::core::ffi::c_char,
    );
    memcpy(
        &raw mut central.timestamp as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_void,
        &raw mut local.timestamp as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t,
    );
    memcpy(
        &raw mut central.datestamp as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_void,
        &raw mut local.datestamp as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t,
    );
    phar_write_16(
        &raw mut central.filename_len as *mut ::core::ffi::c_char,
        (*(*entry).filename)
            .len
            .wrapping_add(
                (if (*entry).is_dir() as ::core::ffi::c_int != 0 {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                }) as size_t,
            ) as uint16_t as uint32_t,
    );
    phar_write_16(
        &raw mut local.filename_len as *mut ::core::ffi::c_char,
        (*(*entry).filename)
            .len
            .wrapping_add(
                (if (*entry).is_dir() as ::core::ffi::c_int != 0 {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                }) as size_t,
            ) as uint16_t as uint32_t,
    );
    general_purpose_flags = (central.flags[0 as ::core::ffi::c_int as usize] as uint16_t
        as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
        | (central.flags[1 as ::core::ffi::c_int as usize] as uint16_t
            as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as uint16_t;
    phar_write_16(
        &raw mut central.flags as *mut ::core::ffi::c_char,
        (general_purpose_flags as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint16_t
            as uint32_t,
    );
    general_purpose_flags = (local.flags[0 as ::core::ffi::c_int as usize] as uint16_t
        as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
        | (local.flags[1 as ::core::ffi::c_int as usize] as uint16_t
            as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as uint16_t;
    phar_write_16(
        &raw mut local.flags as *mut ::core::ffi::c_char,
        (general_purpose_flags as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint16_t
            as uint32_t,
    );
    phar_write_32(
        &raw mut central.offset as *mut ::core::ffi::c_char,
        _php_stream_tell((*p).filefp) as uint32_t,
    );
    if (*entry).is_modified() != 0 {
        let mut filter: *mut php_stream_filter = ::core::ptr::null_mut::<
            php_stream_filter,
        >();
        let mut efp: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
        if (*entry).is_dir() != 0 {
            (*entry).set_is_modified(0 as uint32_t as uint32_t);
            if (*entry).fp_type as ::core::ffi::c_uint
                == PHAR_MOD as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*entry).fp != (*(*entry).phar).fp
                && (*entry).fp != (*(*entry).phar).ufp
            {
                _php_stream_free((*entry).fp, PHP_STREAM_FREE_CLOSE);
                (*entry).fp = ::core::ptr::null_mut::<php_stream>();
                (*entry).fp_type = PHAR_FP;
            }
            current_block = 6576066587535209422;
        } else {
            if FAILURE as ::core::ffi::c_int
                == phar_open_entry_fp(entry, (*p).error, 0 as ::core::ffi::c_int)
                    as ::core::ffi::c_int
            {
                zend_spprintf(
                    (*p).error,
                    0 as size_t,
                    b"unable to open file contents of file \"%s\" in zip-based phar \"%s\"\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                    (*(*entry).phar).fname,
                );
                return ZEND_HASH_APPLY_STOP;
            }
            if php_zend_type_core::flags_any_set((*entry).flags, PHAR_ENT_COMPRESSION_MASK as uint32_t)
                && ((*entry).old_flags == (*entry).flags || php_zend_type_core::value_is_zero((*entry).old_flags))
            {
                not_really_modified = 1 as ::core::ffi::c_int;
                current_block = 13830371553641227122;
            } else {
                if -(1 as ::core::ffi::c_int)
                    == phar_seek_efp(
                        entry,
                        0 as zend_off_t,
                        SEEK_SET,
                        0 as zend_off_t,
                        0 as ::core::ffi::c_int,
                    )
                {
                    zend_spprintf(
                        (*p).error,
                        0 as size_t,
                        b"unable to seek to start of file \"%s\" to zip-based phar \"%s\"\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                        (*(*entry).phar).fname,
                    );
                    return ZEND_HASH_APPLY_STOP;
                }
                efp = phar_get_efp(entry, 0 as ::core::ffi::c_int);
                newcrc32 = (0 as ::core::ffi::c_uint ^ 0xffffffff as ::core::ffi::c_uint)
                    as uint32_t;
                php_crc32_stream_bulk_update(
                    &raw mut newcrc32,
                    efp,
                    (*entry).uncompressed_filesize as size_t,
                );
                (*entry).crc32 = newcrc32 ^ 0xffffffff as uint32_t;
                phar_write_32(
                    &raw mut central.uncompsize as *mut ::core::ffi::c_char,
                    (*entry).uncompressed_filesize,
                );
                phar_write_32(
                    &raw mut local.uncompsize as *mut ::core::ffi::c_char,
                    (*entry).uncompressed_filesize,
                );
                if php_zend_type_core::flags_are_clear((*entry).flags, PHAR_ENT_COMPRESSION_MASK as uint32_t) {
                    (*entry).compressed_filesize = (*entry).uncompressed_filesize;
                    phar_write_32(
                        &raw mut central.compsize as *mut ::core::ffi::c_char,
                        (*entry).uncompressed_filesize,
                    );
                    phar_write_32(
                        &raw mut local.compsize as *mut ::core::ffi::c_char,
                        (*entry).uncompressed_filesize,
                    );
                } else {
                    filter = php_stream_filter_create(
                        phar_compress_filter(entry, 0 as ::core::ffi::c_int),
                        ::core::ptr::null_mut::<zval>(),
                        0 as uint8_t,
                    );
                    if php_zend_type_core::ptr_is_absent(filter.is_null()) {
                        if php_zend_type_core::flags_any_set((*entry).flags, PHAR_ENT_COMPRESSED_GZ as uint32_t) {
                            zend_spprintf(
                                (*p).error,
                                0 as size_t,
                                b"unable to gzip compress file \"%s\" to zip-based phar \"%s\"\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                &raw mut (*(*entry).filename).val
                                    as *mut ::core::ffi::c_char,
                                (*(*entry).phar).fname,
                            );
                        } else {
                            zend_spprintf(
                                (*p).error,
                                0 as size_t,
                                b"unable to bzip2 compress file \"%s\" to zip-based phar \"%s\"\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                &raw mut (*(*entry).filename).val
                                    as *mut ::core::ffi::c_char,
                                (*(*entry).phar).fname,
                            );
                        }
                        return ZEND_HASH_APPLY_STOP;
                    }
                    (*entry).cfp = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
                    if php_zend_type_core::ptr_is_absent((*entry).cfp.is_null()) {
                        php_stream_filter_free(filter);
                        zend_spprintf(
                            (*p).error,
                            0 as size_t,
                            b"unable to create temporary file for file \"%s\" while creating zip-based phar \"%s\"\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut (*(*entry).filename).val
                                as *mut ::core::ffi::c_char,
                            (*(*entry).phar).fname,
                        );
                        return ZEND_HASH_APPLY_STOP;
                    }
                    _php_stream_flush(efp, 0 as ::core::ffi::c_int);
                    if -(1 as ::core::ffi::c_int)
                        == phar_seek_efp(
                            entry,
                            0 as zend_off_t,
                            SEEK_SET,
                            0 as zend_off_t,
                            0 as ::core::ffi::c_int,
                        )
                    {
                        php_stream_filter_free(filter);
                        zend_spprintf(
                            (*p).error,
                            0 as size_t,
                            b"unable to seek to start of file \"%s\" to zip-based phar \"%s\"\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut (*(*entry).filename).val
                                as *mut ::core::ffi::c_char,
                            (*(*entry).phar).fname,
                        );
                        return ZEND_HASH_APPLY_STOP;
                    }
                    _php_stream_filter_append(
                        &raw mut (*(*entry).cfp).writefilters,
                        filter,
                    );
                    if SUCCESS as ::core::ffi::c_int
                        != _php_stream_copy_to_stream_ex(
                            efp,
                            (*entry).cfp,
                            (*entry).uncompressed_filesize as size_t,
                            ::core::ptr::null_mut::<size_t>(),
                        ) as ::core::ffi::c_int
                    {
                        php_stream_filter_remove(filter, 1 as ::core::ffi::c_int != 0);
                        zend_spprintf(
                            (*p).error,
                            0 as size_t,
                            b"unable to copy compressed file contents of file \"%s\" while creating new phar \"%s\"\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut (*(*entry).filename).val
                                as *mut ::core::ffi::c_char,
                            (*(*entry).phar).fname,
                        );
                        return ZEND_HASH_APPLY_STOP;
                    }
                    _php_stream_filter_flush(filter, 1 as ::core::ffi::c_int != 0);
                    _php_stream_flush((*entry).cfp, 0 as ::core::ffi::c_int);
                    php_stream_filter_remove(filter, 1 as ::core::ffi::c_int != 0);
                    _php_stream_seek(
                        (*entry).cfp,
                        0 as zend_off_t,
                        2 as ::core::ffi::c_int,
                    );
                    (*entry).compressed_filesize = _php_stream_tell((*entry).cfp)
                        as uint32_t;
                    phar_write_32(
                        &raw mut central.compsize as *mut ::core::ffi::c_char,
                        (*entry).compressed_filesize,
                    );
                    phar_write_32(
                        &raw mut local.compsize as *mut ::core::ffi::c_char,
                        (*entry).compressed_filesize,
                    );
                    _php_stream_seek((*entry).cfp, 0 as zend_off_t, SEEK_SET);
                    (*entry).old_flags = (*entry).flags;
                    (*entry).set_is_modified(1 as uint32_t as uint32_t);
                }
                current_block = 814231904574879336;
            }
        }
    } else {
        current_block = 13830371553641227122;
    }
    match current_block {
        13830371553641227122 => {
            phar_write_32(
                &raw mut central.uncompsize as *mut ::core::ffi::c_char,
                (*entry).uncompressed_filesize,
            );
            phar_write_32(
                &raw mut local.uncompsize as *mut ::core::ffi::c_char,
                (*entry).uncompressed_filesize,
            );
            phar_write_32(
                &raw mut central.compsize as *mut ::core::ffi::c_char,
                (*entry).compressed_filesize,
            );
            phar_write_32(
                &raw mut local.compsize as *mut ::core::ffi::c_char,
                (*entry).compressed_filesize,
            );
            if php_zend_type_core::ptr_is_present((*p).old.is_null()) {
                if -(1 as ::core::ffi::c_int)
                    == _php_stream_seek(
                        (*p).old,
                        (*entry).offset_abs as zend_off_t,
                        0 as ::core::ffi::c_int,
                    )
                {
                    zend_spprintf(
                        (*p).error,
                        0 as size_t,
                        b"unable to seek to start of file \"%s\" while creating zip-based phar \"%s\"\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                        (*(*entry).phar).fname,
                    );
                    return ZEND_HASH_APPLY_STOP;
                }
            }
            current_block = 814231904574879336;
        }
        _ => {}
    }
    match current_block {
        814231904574879336 => {
            phar_write_32(
                &raw mut central.crc32 as *mut ::core::ffi::c_char,
                (*entry).crc32,
            );
            phar_write_32(
                &raw mut local.crc32 as *mut ::core::ffi::c_char,
                (*entry).crc32,
            );
        }
        _ => {}
    }
    if phar_metadata_tracker_has_data(
        &raw mut (*entry).metadata_tracker,
        (*entry).is_persistent() != 0,
    ) {
        phar_metadata_tracker_try_ensure_has_serialized_data(
            &raw mut (*entry).metadata_tracker,
            (*entry).is_persistent() != 0,
        );
        phar_write_16(
            &raw mut central.comment_len as *mut ::core::ffi::c_char,
            (if php_zend_type_core::ptr_is_present((*entry).metadata_tracker.str_0.is_null()) {
                (*(*entry).metadata_tracker.str_0).len
            } else {
                0 as size_t
            }) as uint16_t as uint32_t,
        );
    }
    (*entry).header_offset = _php_stream_tell((*p).filefp) as zend_long;
    offset = ((*entry).header_offset as usize)
        .wrapping_add(::core::mem::size_of::<phar_zip_file_header>() as usize)
        .wrapping_add((*(*entry).filename).len as usize)
        .wrapping_add(
            (if (*entry).is_dir() as ::core::ffi::c_int != 0 {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) as usize,
        )
        .wrapping_add(::core::mem::size_of::<phar_zip_unix3>() as usize) as zend_off_t;
    if ::core::mem::size_of::<phar_zip_file_header>() as usize
        != _php_stream_write(
            (*p).filefp,
            &raw mut local as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<phar_zip_file_header>() as size_t,
        ) as usize
    {
        zend_spprintf(
            (*p).error,
            0 as size_t,
            b"unable to write local file header of file \"%s\" to zip-based phar \"%s\"\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
            (*(*entry).phar).fname,
        );
        return ZEND_HASH_APPLY_STOP;
    }
    if ::core::mem::size_of::<phar_zip_central_dir_file>() as usize
        != _php_stream_write(
            (*p).centralfp,
            &raw mut central as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<phar_zip_central_dir_file>() as size_t,
        ) as usize
    {
        zend_spprintf(
            (*p).error,
            0 as size_t,
            b"unable to write central directory entry for file \"%s\" while creating zip-based phar \"%s\"\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
            (*(*entry).phar).fname,
        );
        return ZEND_HASH_APPLY_STOP;
    }
    if (*entry).is_dir() != 0 {
        if (*(*entry).filename).len
            != _php_stream_write(
                (*p).filefp,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                (*(*entry).filename).len,
            ) as size_t
        {
            zend_spprintf(
                (*p).error,
                0 as size_t,
                b"unable to write filename to local directory entry for directory \"%s\" while creating zip-based phar \"%s\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                (*(*entry).phar).fname,
            );
            return ZEND_HASH_APPLY_STOP;
        }
        if 1 as ssize_t
            != _php_stream_write(
                (*p).filefp,
                b"/\0" as *const u8 as *const ::core::ffi::c_char,
                1 as size_t,
            )
        {
            zend_spprintf(
                (*p).error,
                0 as size_t,
                b"unable to write filename to local directory entry for directory \"%s\" while creating zip-based phar \"%s\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                (*(*entry).phar).fname,
            );
            return ZEND_HASH_APPLY_STOP;
        }
        if (*(*entry).filename).len
            != _php_stream_write(
                (*p).centralfp,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                (*(*entry).filename).len,
            ) as size_t
        {
            zend_spprintf(
                (*p).error,
                0 as size_t,
                b"unable to write filename to central directory entry for directory \"%s\" while creating zip-based phar \"%s\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                (*(*entry).phar).fname,
            );
            return ZEND_HASH_APPLY_STOP;
        }
        if 1 as ssize_t
            != _php_stream_write(
                (*p).centralfp,
                b"/\0" as *const u8 as *const ::core::ffi::c_char,
                1 as size_t,
            )
        {
            zend_spprintf(
                (*p).error,
                0 as size_t,
                b"unable to write filename to central directory entry for directory \"%s\" while creating zip-based phar \"%s\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                (*(*entry).phar).fname,
            );
            return ZEND_HASH_APPLY_STOP;
        }
    } else {
        if (*(*entry).filename).len
            != _php_stream_write(
                (*p).filefp,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                (*(*entry).filename).len,
            ) as size_t
        {
            zend_spprintf(
                (*p).error,
                0 as size_t,
                b"unable to write filename to local directory entry for file \"%s\" while creating zip-based phar \"%s\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                (*(*entry).phar).fname,
            );
            return ZEND_HASH_APPLY_STOP;
        }
        if (*(*entry).filename).len
            != _php_stream_write(
                (*p).centralfp,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                (*(*entry).filename).len,
            ) as size_t
        {
            zend_spprintf(
                (*p).error,
                0 as size_t,
                b"unable to write filename to central directory entry for file \"%s\" while creating zip-based phar \"%s\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                (*(*entry).phar).fname,
            );
            return ZEND_HASH_APPLY_STOP;
        }
    }
    if ::core::mem::size_of::<phar_zip_unix3>() as usize
        != _php_stream_write(
            (*p).filefp,
            &raw mut perms as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<phar_zip_unix3>() as size_t,
        ) as usize
    {
        zend_spprintf(
            (*p).error,
            0 as size_t,
            b"unable to write local extra permissions file header of file \"%s\" to zip-based phar \"%s\"\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
            (*(*entry).phar).fname,
        );
        return ZEND_HASH_APPLY_STOP;
    }
    if ::core::mem::size_of::<phar_zip_unix3>() as usize
        != _php_stream_write(
            (*p).centralfp,
            &raw mut perms as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<phar_zip_unix3>() as size_t,
        ) as usize
    {
        zend_spprintf(
            (*p).error,
            0 as size_t,
            b"unable to write central extra permissions file header of file \"%s\" to zip-based phar \"%s\"\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
            (*(*entry).phar).fname,
        );
        return ZEND_HASH_APPLY_STOP;
    }
    if php_zend_type_core::value_is_zero(not_really_modified) && (*entry).is_modified() as ::core::ffi::c_int != 0 {
        if php_zend_type_core::ptr_is_present((*entry).cfp.is_null()) {
            if SUCCESS as ::core::ffi::c_int
                != _php_stream_copy_to_stream_ex(
                    (*entry).cfp,
                    (*p).filefp,
                    (*entry).compressed_filesize as size_t,
                    ::core::ptr::null_mut::<size_t>(),
                ) as ::core::ffi::c_int
            {
                zend_spprintf(
                    (*p).error,
                    0 as size_t,
                    b"unable to write compressed contents of file \"%s\" in zip-based phar \"%s\"\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                    (*(*entry).phar).fname,
                );
                return ZEND_HASH_APPLY_STOP;
            }
            _php_stream_free((*entry).cfp, PHP_STREAM_FREE_CLOSE);
            (*entry).cfp = ::core::ptr::null_mut::<php_stream>();
        } else {
            if FAILURE as ::core::ffi::c_int
                == phar_open_entry_fp(entry, (*p).error, 0 as ::core::ffi::c_int)
                    as ::core::ffi::c_int
            {
                return ZEND_HASH_APPLY_STOP;
            }
            phar_seek_efp(
                entry,
                0 as zend_off_t,
                SEEK_SET,
                0 as zend_off_t,
                0 as ::core::ffi::c_int,
            );
            if SUCCESS as ::core::ffi::c_int
                != _php_stream_copy_to_stream_ex(
                    phar_get_efp(entry, 0 as ::core::ffi::c_int),
                    (*p).filefp,
                    (*entry).uncompressed_filesize as size_t,
                    ::core::ptr::null_mut::<size_t>(),
                ) as ::core::ffi::c_int
            {
                zend_spprintf(
                    (*p).error,
                    0 as size_t,
                    b"unable to write contents of file \"%s\" in zip-based phar \"%s\"\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                    (*(*entry).phar).fname,
                );
                return ZEND_HASH_APPLY_STOP;
            }
        }
        if (*entry).fp_type as ::core::ffi::c_uint
            == PHAR_MOD as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*entry).fp != (*(*entry).phar).fp && (*entry).fp != (*(*entry).phar).ufp
            && (*entry).fp_refcount == 0 as ::core::ffi::c_int
        {
            _php_stream_free((*entry).fp, PHP_STREAM_FREE_CLOSE);
        }
        (*entry).set_is_modified(0 as uint32_t as uint32_t);
    } else {
        (*entry).set_is_modified(0 as uint32_t as uint32_t);
        if (*entry).is_dir() == 0 && php_zend_type_core::value_is_nonzero((*entry).compressed_filesize)
            && (php_zend_type_core::ptr_is_absent((*p).old.is_null())
                || SUCCESS as ::core::ffi::c_int
                    != _php_stream_copy_to_stream_ex(
                        (*p).old,
                        (*p).filefp,
                        (*entry).compressed_filesize as size_t,
                        ::core::ptr::null_mut::<size_t>(),
                    ) as ::core::ffi::c_int)
        {
            zend_spprintf(
                (*p).error,
                0 as size_t,
                b"unable to copy contents of file \"%s\" while creating zip-based phar \"%s\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                (*(*entry).phar).fname,
            );
            return ZEND_HASH_APPLY_STOP;
        }
    }
    (*entry).fp = ::core::ptr::null_mut::<php_stream>();
    (*entry).offset_abs = offset as zend_long;
    (*entry).offset = (*entry).offset_abs;
    (*entry).fp_type = PHAR_FP;
    if php_zend_type_core::ptr_is_present((*entry).metadata_tracker.str_0.is_null()) {
        if (*(*entry).metadata_tracker.str_0).len
            != _php_stream_write(
                (*p).centralfp,
                &raw mut (*(*entry).metadata_tracker.str_0).val
                    as *mut ::core::ffi::c_char,
                (*(*entry).metadata_tracker.str_0).len,
            ) as size_t
        {
            zend_spprintf(
                (*p).error,
                0 as size_t,
                b"unable to write metadata as file comment for file \"%s\" while creating zip-based phar \"%s\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                (*(*entry).phar).fname,
            );
            return ZEND_HASH_APPLY_STOP;
        }
    }
    (*p).count = (*p).count.wrapping_add(1);
    return ZEND_HASH_APPLY_KEEP;
}
unsafe extern "C" fn phar_zip_changed_apply(
    mut zv: *mut zval,
    mut arg: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    return phar_zip_changed_apply_int((*zv).value.ptr as *mut phar_entry_info, arg);
}
unsafe extern "C" fn phar_zip_applysignature(
    mut phar: *mut phar_archive_data,
    mut pass: *mut _phar_zip_pass,
) -> ::core::ffi::c_int {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    if (*phar).is_data() == 0 || php_zend_type_core::value_is_nonzero((*phar).sig_flags) {
        let mut signature_length: size_t = 0;
        let mut signature: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut sigbuf: [::core::ffi::c_char; 8] = [0; 8];
        let mut entry: phar_entry_info = {
            let mut init = _phar_entry_info {
                is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent: [0; 2],
                c2rust_padding: [0; 4],
                uncompressed_filesize: 0 as uint32_t,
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
            };
            init.set_is_crc_checked(0);
            init.set_is_modified(0);
            init.set_is_deleted(0);
            init.set_is_dir(0);
            init.set_is_mounted(0);
            init.set_is_temp_dir(0);
            init.set_is_tar(0);
            init.set_is_zip(0);
            init.set_is_persistent(0);
            init
        };
        let mut newfile: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
        let mut tell: zend_off_t = 0;
        newfile = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
        if php_zend_type_core::ptr_is_absent(newfile.is_null()) {
            zend_spprintf(
                (*pass).error,
                0 as size_t,
                b"phar error: unable to create temporary file for the signature file\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return FAILURE as ::core::ffi::c_int;
        }
        tell = _php_stream_tell((*pass).filefp);
        _php_stream_seek((*pass).filefp, 0 as zend_off_t, 0 as ::core::ffi::c_int);
        _php_stream_copy_to_stream_ex(
            (*pass).filefp,
            newfile,
            tell as size_t,
            ::core::ptr::null_mut::<size_t>(),
        );
        tell = _php_stream_tell((*pass).centralfp);
        _php_stream_seek((*pass).centralfp, 0 as zend_off_t, 0 as ::core::ffi::c_int);
        _php_stream_copy_to_stream_ex(
            (*pass).centralfp,
            newfile,
            tell as size_t,
            ::core::ptr::null_mut::<size_t>(),
        );
        if php_zend_type_core::ptr_is_present((*phar).metadata_tracker.str_0.is_null()) {
            _php_stream_write(
                newfile,
                &raw mut (*(*phar).metadata_tracker.str_0).val
                    as *mut ::core::ffi::c_char,
                (*(*phar).metadata_tracker.str_0).len,
            );
        }
        if FAILURE as ::core::ffi::c_int
            == phar_create_signature(
                phar,
                newfile,
                &raw mut signature,
                &raw mut signature_length,
                (*pass).error,
            ) as ::core::ffi::c_int
        {
            if php_zend_type_core::ptr_is_present((*pass).error.is_null()) {
                let mut save: *mut ::core::ffi::c_char = *(*pass).error;
                zend_spprintf(
                    (*pass).error,
                    0 as size_t,
                    b"phar error: unable to write signature to zip-based phar: %s\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    save,
                );
                _efree(save as *mut ::core::ffi::c_void);
            }
            _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
            return FAILURE as ::core::ffi::c_int;
        }
        entry.fp = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
        entry.fp_type = PHAR_MOD;
        entry.set_is_modified(1 as uint32_t as uint32_t);
        if php_zend_type_core::ptr_is_absent(entry.fp.is_null()) {
            _efree(signature as *mut ::core::ffi::c_void);
            zend_spprintf(
                (*pass).error,
                0 as size_t,
                b"phar error: unable to create temporary file for signature\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
            return FAILURE as ::core::ffi::c_int;
        }
        phar_write_32(&raw mut sigbuf as *mut ::core::ffi::c_char, (*phar).sig_flags);
        phar_write_32(
            (&raw mut sigbuf as *mut ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize),
            signature_length as uint32_t,
        );
        if 8 as ::core::ffi::c_ulong
            != _php_stream_write(
                entry.fp,
                &raw mut sigbuf as *mut ::core::ffi::c_char,
                8 as size_t,
            ) as ::core::ffi::c_ulong
            || signature_length
                != _php_stream_write(entry.fp, signature, signature_length) as size_t
        {
            _efree(signature as *mut ::core::ffi::c_void);
            if php_zend_type_core::ptr_is_present((*pass).error.is_null()) {
                zend_spprintf(
                    (*pass).error,
                    0 as size_t,
                    b"phar error: unable to write signature to zip-based phar %s\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*phar).fname,
                );
            }
            _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
            return FAILURE as ::core::ffi::c_int;
        }
        let mut use_heap: bool = false;
        use_heap = ((24 as usize)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
            .wrapping_sub(1 as usize)
            .wrapping_add(1 as usize)
            .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize)
            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
            > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0;
        entry.filename = (if use_heap as ::core::ffi::c_int != 0 {
            if 0 != 0 {
                if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 8 as usize
                {
                    _emalloc_8()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if (24 as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_add(
                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                    ) & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        (24 as size_t)
                            .wrapping_add(
                                ::core::mem::size_of::<[::core::ffi::c_char; 20]>()
                                    as size_t,
                            )
                            .wrapping_sub(1 as size_t)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                                    as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                                as size_t,
                    )
                } else {
                    _emalloc_huge(
                        (24 as size_t)
                            .wrapping_add(
                                ::core::mem::size_of::<[::core::ffi::c_char; 20]>()
                                    as size_t,
                            )
                            .wrapping_sub(1 as size_t)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                                    as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                                as size_t,
                    )
                }
            } else {
                _emalloc(
                    (24 as size_t)
                        .wrapping_add(
                            ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t,
                        )
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(
                            (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                        )
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                )
            }
        } else {
            alloca_allocations
                .push(
                    ::std::vec::from_elem(
                        0,
                        ((24 as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize,
                            )
                            .wrapping_sub(1 as usize)
                            .wrapping_add(1 as usize)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                                as usize) as usize,
                    ),
                );
            alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
        }) as *mut zend_string;
        zend_gc_set_refcount(&raw mut (*entry.filename).gc, 1 as uint32_t);
        (*entry.filename).gc.u.type_info = GC_STRING as uint32_t;
        (*entry.filename).h = 0 as zend_ulong;
        (*entry.filename).len = (::core::mem::size_of::<[::core::ffi::c_char; 20]>()
            as usize)
            .wrapping_sub(1 as usize) as size_t;
        memcpy(
            &raw mut (*entry.filename).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
            b".phar/signature.bin\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        *(&raw mut (*entry.filename).val as *mut ::core::ffi::c_char)
            .offset(
                (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                    .wrapping_sub(1 as usize) as isize,
            ) = '\0' as i32 as ::core::ffi::c_char;
        _efree(signature as *mut ::core::ffi::c_void);
        entry.compressed_filesize = signature_length.wrapping_add(8 as size_t)
            as uint32_t;
        entry.uncompressed_filesize = entry.compressed_filesize;
        entry.phar = phar;
        phar_zip_changed_apply_int(&raw mut entry, pass as *mut ::core::ffi::c_void);
        if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            _efree(entry.filename as *mut ::core::ffi::c_void);
        }
        _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
        if php_zend_type_core::ptr_is_present((*pass).error.is_null()) && !(*(*pass).error).is_null() {
            return FAILURE as ::core::ffi::c_int;
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phar_zip_flush(
    mut phar: *mut phar_archive_data,
    mut user_stub: *mut zend_string,
    mut is_default_stub: bool,
    mut error: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    static mut newstub: [::core::ffi::c_char; 61] = unsafe {
        ::core::mem::transmute::<
            [u8; 61],
            [::core::ffi::c_char; 61],
        >(*b"<?php // zip-based phar archive stub file\n__HALT_COMPILER();\0")
    };
    static mut halt_stub: [::core::ffi::c_char; 19] = unsafe {
        ::core::mem::transmute::<
            [u8; 19],
            [::core::ffi::c_char; 19],
        >(*b"__HALT_COMPILER();\0")
    };
    let mut oldfile: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut must_close_old_file: bool = false_0 != 0;
    let mut entry: phar_entry_info = {
        let mut init = _phar_entry_info {
            is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent: [0; 2],
            c2rust_padding: [0; 4],
            uncompressed_filesize: 0 as uint32_t,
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
        };
        init.set_is_crc_checked(0);
        init.set_is_modified(0);
        init.set_is_deleted(0);
        init.set_is_dir(0);
        init.set_is_mounted(0);
        init.set_is_temp_dir(0);
        init.set_is_tar(0);
        init.set_is_zip(0);
        init.set_is_persistent(0);
        init
    };
    let mut temperr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pass: _phar_zip_pass = _phar_zip_pass {
        filefp: ::core::ptr::null_mut::<php_stream>(),
        centralfp: ::core::ptr::null_mut::<php_stream>(),
        old: ::core::ptr::null_mut::<php_stream>(),
        error: ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        count: 0,
    };
    let mut eocd: phar_zip_dir_end = _phar_zip_dir_end {
        signature: [0; 4],
        disknumber: [0; 2],
        centraldisk: [0; 2],
        counthere: [0; 2],
        count: [0; 2],
        cdir_size: [0; 4],
        cdir_offset: [0; 4],
        comment_len: [0; 2],
    };
    let mut cdir_size: uint32_t = 0;
    let mut cdir_offset: uint32_t = 0;
    pass.error = &raw mut temperr;
    entry.flags = PHAR_ENT_PERM_DEF_FILE as uint32_t;
    entry.timestamp = time(::core::ptr::null_mut::<time_t>()) as uint32_t;
    entry.set_is_modified(1 as uint32_t as uint32_t);
    entry.set_is_zip(true_0 as uint32_t as uint32_t);
    entry.phar = phar;
    entry.fp_type = PHAR_MOD;
    if (*phar).is_persistent() != 0 {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"internal error: attempt to flush cached zip-based phar \"%s\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*phar).fname,
            );
        }
        return EOF;
    }
    if !((*phar).is_data() != 0) {
        if (*phar).is_temporary_alias() == 0 && php_zend_type_core::value_is_nonzero((*phar).alias_len) {
            entry.fp = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
            if php_zend_type_core::ptr_is_absent(entry.fp.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"phar error: unable to create temporary file\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return EOF;
            }
            if (*phar).alias_len as ssize_t
                != _php_stream_write(
                    entry.fp,
                    (*phar).alias,
                    (*phar).alias_len as size_t,
                )
            {
                _php_stream_free(entry.fp, PHP_STREAM_FREE_CLOSE);
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"unable to set alias in zip-based phar \"%s\"\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*phar).fname,
                    );
                }
                return EOF;
            }
            entry.compressed_filesize = (*phar).alias_len;
            entry.uncompressed_filesize = entry.compressed_filesize;
            entry.filename = zend_string_init(
                b".phar/alias.txt\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b".phar/alias.txt\0" as *const u8 as *const ::core::ffi::c_char),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            zend_hash_update_mem(
                &raw mut (*phar).manifest,
                entry.filename as *mut zend_string,
                &raw mut entry as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<phar_entry_info>() as size_t,
            );
        } else {
            zend_hash_str_del(
                &raw mut (*phar).manifest,
                b".phar/alias.txt\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
        }
        if php_zend_type_core::value_is_nonzero((*phar).alias_len) {
            if FAILURE as ::core::ffi::c_int
                == phar_get_archive(
                    &raw mut phar,
                    (*phar).fname,
                    (*phar).fname_len as size_t,
                    (*phar).alias,
                    (*phar).alias_len as size_t,
                    error,
                ) as ::core::ffi::c_int
            {
                return EOF;
            }
        }
        if php_zend_type_core::ptr_is_present(user_stub.is_null()) && !is_default_stub {
            let mut pos: *mut ::core::ffi::c_char = php_stristr(
                &raw mut (*user_stub).val as *mut ::core::ffi::c_char,
                &raw const halt_stub as *const ::core::ffi::c_char,
                (*user_stub).len,
                strlen(&raw const halt_stub as *const ::core::ffi::c_char),
            );
            if php_zend_type_core::ptr_is_absent(pos.is_null()) {
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"illegal stub for zip-based phar \"%s\"\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*phar).fname,
                    );
                }
                return EOF;
            }
            let mut len: size_t = (pos
                .offset_from(&raw mut (*user_stub).val as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as size_t)
                .wrapping_add(
                    strlen(&raw const halt_stub as *const ::core::ffi::c_char),
                );
            let end_sequence: [::core::ffi::c_char; 6] = ::core::mem::transmute::<
                [u8; 6],
                [::core::ffi::c_char; 6],
            >(*b" ?>\r\n\0");
            let mut end_sequence_len: size_t = strlen(
                &raw const end_sequence as *const ::core::ffi::c_char,
            );
            entry.fp = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
            if php_zend_type_core::ptr_is_absent(entry.fp.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"phar error: unable to create temporary file\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return EOF;
            }
            entry.uncompressed_filesize = len.wrapping_add(end_sequence_len) as uint32_t;
            if len
                != _php_stream_write(
                    entry.fp,
                    &raw mut (*user_stub).val as *mut ::core::ffi::c_char,
                    len,
                ) as size_t
                || end_sequence_len
                    != _php_stream_write(
                        entry.fp,
                        &raw const end_sequence as *const ::core::ffi::c_char,
                        end_sequence_len,
                    ) as size_t
            {
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"unable to create stub from string in new zip-based phar \"%s\"\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*phar).fname,
                    );
                }
                _php_stream_free(entry.fp, PHP_STREAM_FREE_CLOSE);
                return EOF;
            }
            entry.filename = zend_string_init(
                b".phar/stub.php\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b".phar/stub.php\0" as *const u8 as *const ::core::ffi::c_char),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            zend_hash_update_mem(
                &raw mut (*phar).manifest,
                entry.filename as *mut zend_string,
                &raw mut entry as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<phar_entry_info>() as size_t,
            );
        } else {
            entry.fp = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
            if php_zend_type_core::ptr_is_absent(entry.fp.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"phar error: unable to create temporary file\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return EOF;
            }
            if (::core::mem::size_of::<[::core::ffi::c_char; 61]>() as usize)
                .wrapping_sub(1 as usize)
                != _php_stream_write(
                    entry.fp,
                    &raw const newstub as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 61]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as usize
            {
                _php_stream_free(entry.fp, PHP_STREAM_FREE_CLOSE);
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"unable to %s stub in%szip-based phar \"%s\", failed\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        if php_zend_type_core::ptr_is_present(user_stub.is_null()) {
                            b"overwrite\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"create\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        if php_zend_type_core::ptr_is_present(user_stub.is_null()) {
                            b" \0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b" new \0" as *const u8 as *const ::core::ffi::c_char
                        },
                        (*phar).fname,
                    );
                }
                return EOF;
            }
            entry.compressed_filesize = (::core::mem::size_of::<
                [::core::ffi::c_char; 61],
            >() as usize)
                .wrapping_sub(1 as usize) as uint32_t;
            entry.uncompressed_filesize = entry.compressed_filesize;
            entry.filename = zend_string_init(
                b".phar/stub.php\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b".phar/stub.php\0" as *const u8 as *const ::core::ffi::c_char),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            if !is_default_stub {
                if !zend_hash_exists(
                    &raw mut (*phar).manifest,
                    entry.filename as *mut zend_string,
                ) {
                    if zend_hash_add_mem(
                            &raw mut (*phar).manifest,
                            entry.filename as *mut zend_string,
                            &raw mut entry as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<phar_entry_info>() as size_t,
                        )
                        .is_null()
                    {
                        _php_stream_free(entry.fp, PHP_STREAM_FREE_CLOSE);
                        zend_string_efree(entry.filename as *mut zend_string);
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                0 as size_t,
                                b"unable to create stub in zip-based phar \"%s\"\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*phar).fname,
                            );
                        }
                        return EOF;
                    }
                } else {
                    _php_stream_free(entry.fp, PHP_STREAM_FREE_CLOSE);
                    zend_string_efree(entry.filename as *mut zend_string);
                }
            } else {
                zend_hash_update_mem(
                    &raw mut (*phar).manifest,
                    entry.filename as *mut zend_string,
                    &raw mut entry as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<phar_entry_info>() as size_t,
                );
            }
        }
    }
    if php_zend_type_core::ptr_is_present((*phar).fp.is_null()) && (*phar).is_brandnew() == 0 {
        oldfile = (*phar).fp;
        must_close_old_file = false_0 != 0;
        _php_stream_seek(oldfile, 0 as zend_off_t, SEEK_SET);
    } else {
        oldfile = _php_stream_open_wrapper_ex(
            (*phar).fname,
            b"rb\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<*mut zend_string>(),
            ::core::ptr::null_mut::<php_stream_context>(),
        );
        must_close_old_file = php_zend_type_core::ptr_is_present(oldfile.is_null());
    }
    pass.old = oldfile;
    pass.filefp = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_present(pass.filefp.is_null()) {
        pass.centralfp = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
        if php_zend_type_core::ptr_is_absent(pass.centralfp.is_null()) {
            _php_stream_free(pass.filefp, PHP_STREAM_FREE_CLOSE);
        } else {
            pass.count = 0 as uint32_t;
            memset(
                &raw mut eocd as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<phar_zip_dir_end>() as size_t,
            );
            memcpy(
                &raw mut eocd.signature as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                b"PK\x05\x06\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                4 as size_t,
            );
            if (*phar).is_data() == 0 && php_zend_type_core::value_is_zero((*phar).sig_flags) {
                (*phar).sig_flags = PHAR_SIG_SHA256 as uint32_t;
            }
            zend_hash_apply_with_argument(
                &raw mut (*phar).manifest,
                Some(
                    phar_zip_changed_apply
                        as unsafe extern "C" fn(
                            *mut zval,
                            *mut ::core::ffi::c_void,
                        ) -> ::core::ffi::c_int,
                ),
                &raw mut pass as *mut ::core::ffi::c_void,
            );
            phar_metadata_tracker_try_ensure_has_serialized_data(
                &raw mut (*phar).metadata_tracker,
                (*phar).is_persistent() != 0,
            );
            if php_zend_type_core::ptr_is_present(temperr.is_null()) {
                current_block = 12854276232254581326;
            } else if FAILURE as ::core::ffi::c_int
                == phar_zip_applysignature(phar, &raw mut pass)
            {
                current_block = 12854276232254581326;
            } else {
                phar_write_16(
                    &raw mut eocd.counthere as *mut ::core::ffi::c_char,
                    pass.count as uint16_t as uint32_t,
                );
                phar_write_16(
                    &raw mut eocd.count as *mut ::core::ffi::c_char,
                    pass.count as uint16_t as uint32_t,
                );
                cdir_size = _php_stream_tell(pass.centralfp) as uint32_t;
                cdir_offset = _php_stream_tell(pass.filefp) as uint32_t;
                phar_write_32(
                    &raw mut eocd.cdir_size as *mut ::core::ffi::c_char,
                    cdir_size,
                );
                phar_write_32(
                    &raw mut eocd.cdir_offset as *mut ::core::ffi::c_char,
                    cdir_offset,
                );
                _php_stream_seek(
                    pass.centralfp,
                    0 as zend_off_t,
                    0 as ::core::ffi::c_int,
                );
                let mut clen: size_t = 0;
                let mut ret: ::core::ffi::c_int = _php_stream_copy_to_stream_ex(
                    pass.centralfp,
                    pass.filefp,
                    -(1 as ::core::ffi::c_int) as size_t,
                    &raw mut clen,
                ) as ::core::ffi::c_int;
                if SUCCESS as ::core::ffi::c_int != ret || clen != cdir_size as size_t {
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            4096 as size_t,
                            b"phar zip flush of \"%s\" failed: unable to write central-directory\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*phar).fname,
                        );
                    }
                    current_block = 13868885393643476317;
                } else {
                    _php_stream_free(pass.centralfp, PHP_STREAM_FREE_CLOSE);
                    phar_metadata_tracker_try_ensure_has_serialized_data(
                        &raw mut (*phar).metadata_tracker,
                        (*phar).is_persistent() != 0,
                    );
                    if php_zend_type_core::ptr_is_present((*phar).metadata_tracker.str_0.is_null()) {
                        phar_write_16(
                            &raw mut eocd.comment_len as *mut ::core::ffi::c_char,
                            (*(*phar).metadata_tracker.str_0).len as uint16_t as uint32_t,
                        );
                        if ::core::mem::size_of::<phar_zip_dir_end>() as usize
                            != _php_stream_write(
                                pass.filefp,
                                &raw mut eocd as *mut ::core::ffi::c_char,
                                ::core::mem::size_of::<phar_zip_dir_end>() as size_t,
                            ) as usize
                        {
                            if php_zend_type_core::ptr_is_present(error.is_null()) {
                                zend_spprintf(
                                    error,
                                    4096 as size_t,
                                    b"phar zip flush of \"%s\" failed: unable to write end of central-directory\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    (*phar).fname,
                                );
                            }
                            current_block = 3899559157132457130;
                        } else if (*(*phar).metadata_tracker.str_0).len
                            != _php_stream_write(
                                pass.filefp,
                                &raw mut (*(*phar).metadata_tracker.str_0).val
                                    as *mut ::core::ffi::c_char,
                                (*(*phar).metadata_tracker.str_0).len,
                            ) as size_t
                        {
                            if php_zend_type_core::ptr_is_present(error.is_null()) {
                                zend_spprintf(
                                    error,
                                    4096 as size_t,
                                    b"phar zip flush of \"%s\" failed: unable to write metadata to zip comment\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    (*phar).fname,
                                );
                            }
                            current_block = 3899559157132457130;
                        } else {
                            current_block = 9437385368411212698;
                        }
                    } else if ::core::mem::size_of::<phar_zip_dir_end>() as usize
                        != _php_stream_write(
                            pass.filefp,
                            &raw mut eocd as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<phar_zip_dir_end>() as size_t,
                        ) as usize
                    {
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar zip flush of \"%s\" failed: unable to write end of central-directory\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*phar).fname,
                            );
                        }
                        current_block = 3899559157132457130;
                    } else {
                        current_block = 9437385368411212698;
                    }
                    match current_block {
                        3899559157132457130 => {}
                        _ => {
                            if php_zend_type_core::ptr_is_present((*phar).fp.is_null()) && !phar_fp_in_use(phar, (*phar).fp)
                            {
                                _php_stream_free((*phar).fp, PHP_STREAM_FREE_CLOSE);
                            }
                            if php_zend_type_core::ptr_is_present((*phar).ufp.is_null()) {
                                if !phar_fp_in_use(phar, (*phar).ufp) {
                                    _php_stream_free((*phar).ufp, PHP_STREAM_FREE_CLOSE);
                                }
                                (*phar).ufp = ::core::ptr::null_mut::<php_stream>();
                            }
                            (*phar).set_is_brandnew(0 as uint32_t as uint32_t);
                            if (*phar).donotflush() != 0 {
                                (*phar).fp = pass.filefp;
                            } else {
                                (*phar).fp = _php_stream_open_wrapper_ex(
                                    (*phar).fname,
                                    b"w+b\0" as *const u8 as *const ::core::ffi::c_char,
                                    0x2 as ::core::ffi::c_int | 0x10 as ::core::ffi::c_int
                                        | 0x8 as ::core::ffi::c_int,
                                    ::core::ptr::null_mut::<*mut zend_string>(),
                                    ::core::ptr::null_mut::<php_stream_context>(),
                                );
                                if php_zend_type_core::ptr_is_absent((*phar).fp.is_null()) {
                                    if must_close_old_file {
                                        _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
                                    }
                                    (*phar).fp = pass.filefp;
                                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                                        zend_spprintf(
                                            error,
                                            4096 as size_t,
                                            b"unable to open new phar \"%s\" for writing\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            (*phar).fname,
                                        );
                                    }
                                    return EOF;
                                }
                                _php_stream_seek(pass.filefp, 0 as zend_off_t, SEEK_SET);
                                _php_stream_copy_to_stream_ex(
                                    pass.filefp,
                                    (*phar).fp,
                                    -(1 as ::core::ffi::c_int) as size_t,
                                    ::core::ptr::null_mut::<size_t>(),
                                );
                                _php_stream_free(pass.filefp, PHP_STREAM_FREE_CLOSE);
                            }
                            if must_close_old_file {
                                _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
                            }
                            return 0 as ::core::ffi::c_int;
                        }
                    }
                }
            }
            match current_block {
                12854276232254581326 => {
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            4096 as size_t,
                            b"phar zip flush of \"%s\" failed: %s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*phar).fname,
                            temperr,
                        );
                    }
                    _efree(temperr as *mut ::core::ffi::c_void);
                    current_block = 13868885393643476317;
                }
                _ => {}
            }
            match current_block {
                13868885393643476317 => {
                    _php_stream_free(pass.centralfp, PHP_STREAM_FREE_CLOSE);
                }
                _ => {}
            }
            _php_stream_free(pass.filefp, PHP_STREAM_FREE_CLOSE);
            if must_close_old_file {
                _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
            }
            return EOF;
        }
    }
    if must_close_old_file {
        _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
    }
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        zend_spprintf(
            error,
            4096 as size_t,
            b"phar zip flush of \"%s\" failed: unable to open temporary file\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*phar).fname,
        );
    }
    return EOF;
}
static mut crc32tab: [::core::ffi::c_uint; 256] = [
    0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x77073096 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xee0e612c as ::core::ffi::c_uint,
    0x990951ba as ::core::ffi::c_uint,
    0x76dc419 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x706af48f as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xe963a535 as ::core::ffi::c_uint,
    0x9e6495a3 as ::core::ffi::c_uint,
    0xedb8832 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x79dcb8a4 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xe0d5e91e as ::core::ffi::c_uint,
    0x97d2d988 as ::core::ffi::c_uint,
    0x9b64c2b as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x7eb17cbd as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xe7b82d07 as ::core::ffi::c_uint,
    0x90bf1d91 as ::core::ffi::c_uint,
    0x1db71064 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x6ab020f2 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xf3b97148 as ::core::ffi::c_uint,
    0x84be41de as ::core::ffi::c_uint,
    0x1adad47d as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x6ddde4eb as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xf4d4b551 as ::core::ffi::c_uint,
    0x83d385c7 as ::core::ffi::c_uint,
    0x136c9856 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x646ba8c0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xfd62f97a as ::core::ffi::c_uint,
    0x8a65c9ec as ::core::ffi::c_uint,
    0x14015c4f as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x63066cd9 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xfa0f3d63 as ::core::ffi::c_uint,
    0x8d080df5 as ::core::ffi::c_uint,
    0x3b6e20c8 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x4c69105e as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xd56041e4 as ::core::ffi::c_uint,
    0xa2677172 as ::core::ffi::c_uint,
    0x3c03e4d1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x4b04d447 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xd20d85fd as ::core::ffi::c_uint,
    0xa50ab56b as ::core::ffi::c_uint,
    0x35b5a8fa as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x42b2986c as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xdbbbc9d6 as ::core::ffi::c_uint,
    0xacbcf940 as ::core::ffi::c_uint,
    0x32d86ce3 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x45df5c75 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xdcd60dcf as ::core::ffi::c_uint,
    0xabd13d59 as ::core::ffi::c_uint,
    0x26d930ac as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x51de003a as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xc8d75180 as ::core::ffi::c_uint,
    0xbfd06116 as ::core::ffi::c_uint,
    0x21b4f4b5 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x56b3c423 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xcfba9599 as ::core::ffi::c_uint,
    0xb8bda50f as ::core::ffi::c_uint,
    0x2802b89e as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x5f058808 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xc60cd9b2 as ::core::ffi::c_uint,
    0xb10be924 as ::core::ffi::c_uint,
    0x2f6f7c87 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x58684c11 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xc1611dab as ::core::ffi::c_uint,
    0xb6662d3d as ::core::ffi::c_uint,
    0x76dc4190 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x1db7106 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x98d220bc as ::core::ffi::c_uint,
    0xefd5102a as ::core::ffi::c_uint,
    0x71b18589 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x6b6b51f as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x9fbfe4a5 as ::core::ffi::c_uint,
    0xe8b8d433 as ::core::ffi::c_uint,
    0x7807c9a2 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xf00f934 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x9609a88e as ::core::ffi::c_uint,
    0xe10e9818 as ::core::ffi::c_uint,
    0x7f6a0dbb as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x86d3d2d as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x91646c97 as ::core::ffi::c_uint,
    0xe6635c01 as ::core::ffi::c_uint,
    0x6b6b51f4 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x1c6c6162 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x856530d8 as ::core::ffi::c_uint,
    0xf262004e as ::core::ffi::c_uint,
    0x6c0695ed as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x1b01a57b as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x8208f4c1 as ::core::ffi::c_uint,
    0xf50fc457 as ::core::ffi::c_uint,
    0x65b0d9c6 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x12b7e950 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x8bbeb8ea as ::core::ffi::c_uint,
    0xfcb9887c as ::core::ffi::c_uint,
    0x62dd1ddf as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x15da2d49 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x8cd37cf3 as ::core::ffi::c_uint,
    0xfbd44c65 as ::core::ffi::c_uint,
    0x4db26158 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x3ab551ce as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xa3bc0074 as ::core::ffi::c_uint,
    0xd4bb30e2 as ::core::ffi::c_uint,
    0x4adfa541 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x3dd895d7 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xa4d1c46d as ::core::ffi::c_uint,
    0xd3d6f4fb as ::core::ffi::c_uint,
    0x4369e96a as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x346ed9fc as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xad678846 as ::core::ffi::c_uint,
    0xda60b8d0 as ::core::ffi::c_uint,
    0x44042d73 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x33031de5 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xaa0a4c5f as ::core::ffi::c_uint,
    0xdd0d7cc9 as ::core::ffi::c_uint,
    0x5005713c as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x270241aa as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xbe0b1010 as ::core::ffi::c_uint,
    0xc90c2086 as ::core::ffi::c_uint,
    0x5768b525 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x206f85b3 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xb966d409 as ::core::ffi::c_uint,
    0xce61e49f as ::core::ffi::c_uint,
    0x5edef90e as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x29d9c998 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xb0d09822 as ::core::ffi::c_uint,
    0xc7d7a8b4 as ::core::ffi::c_uint,
    0x59b33d17 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x2eb40d81 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xb7bd5c3b as ::core::ffi::c_uint,
    0xc0ba6cad as ::core::ffi::c_uint,
    0xedb88320 as ::core::ffi::c_uint,
    0x9abfb3b6 as ::core::ffi::c_uint,
    0x3b6e20c as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x74b1d29a as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xead54739 as ::core::ffi::c_uint,
    0x9dd277af as ::core::ffi::c_uint,
    0x4db2615 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x73dc1683 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xe3630b12 as ::core::ffi::c_uint,
    0x94643b84 as ::core::ffi::c_uint,
    0xd6d6a3e as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x7a6a5aa8 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xe40ecf0b as ::core::ffi::c_uint,
    0x9309ff9d as ::core::ffi::c_uint,
    0xa00ae27 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x7d079eb1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xf00f9344 as ::core::ffi::c_uint,
    0x8708a3d2 as ::core::ffi::c_uint,
    0x1e01f268 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x6906c2fe as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xf762575d as ::core::ffi::c_uint,
    0x806567cb as ::core::ffi::c_uint,
    0x196c3671 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x6e6b06e7 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xfed41b76 as ::core::ffi::c_uint,
    0x89d32be0 as ::core::ffi::c_uint,
    0x10da7a5a as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x67dd4acc as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xf9b9df6f as ::core::ffi::c_uint,
    0x8ebeeff9 as ::core::ffi::c_uint,
    0x17b7be43 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x60b08ed5 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xd6d6a3e8 as ::core::ffi::c_uint,
    0xa1d1937e as ::core::ffi::c_uint,
    0x38d8c2c4 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x4fdff252 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xd1bb67f1 as ::core::ffi::c_uint,
    0xa6bc5767 as ::core::ffi::c_uint,
    0x3fb506dd as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x48b2364b as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xd80d2bda as ::core::ffi::c_uint,
    0xaf0a1b4c as ::core::ffi::c_uint,
    0x36034af6 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x41047a60 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xdf60efc3 as ::core::ffi::c_uint,
    0xa867df55 as ::core::ffi::c_uint,
    0x316e8eef as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x4669be79 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xcb61b38c as ::core::ffi::c_uint,
    0xbc66831a as ::core::ffi::c_uint,
    0x256fd2a0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x5268e236 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xcc0c7795 as ::core::ffi::c_uint,
    0xbb0b4703 as ::core::ffi::c_uint,
    0x220216b9 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x5505262f as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xc5ba3bbe as ::core::ffi::c_uint,
    0xb2bd0b28 as ::core::ffi::c_uint,
    0x2bb45a92 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x5cb36a04 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xc2d7ffa7 as ::core::ffi::c_uint,
    0xb5d0cf31 as ::core::ffi::c_uint,
    0x2cd99e8b as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x5bdeae1d as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x9b64c2b0 as ::core::ffi::c_uint,
    0xec63f226 as ::core::ffi::c_uint,
    0x756aa39c as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x26d930a as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x9c0906a9 as ::core::ffi::c_uint,
    0xeb0e363f as ::core::ffi::c_uint,
    0x72076785 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x5005713 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x95bf4a82 as ::core::ffi::c_uint,
    0xe2b87a14 as ::core::ffi::c_uint,
    0x7bb12bae as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xcb61b38 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x92d28e9b as ::core::ffi::c_uint,
    0xe5d5be0d as ::core::ffi::c_uint,
    0x7cdcefb7 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xbdbdf21 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x86d3d2d4 as ::core::ffi::c_uint,
    0xf1d4e242 as ::core::ffi::c_uint,
    0x68ddb3f8 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x1fda836e as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x81be16cd as ::core::ffi::c_uint,
    0xf6b9265b as ::core::ffi::c_uint,
    0x6fb077e1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x18b74777 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x88085ae6 as ::core::ffi::c_uint,
    0xff0f6a70 as ::core::ffi::c_uint,
    0x66063bca as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x11010b5c as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x8f659eff as ::core::ffi::c_uint,
    0xf862ae69 as ::core::ffi::c_uint,
    0x616bffd3 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x166ccf45 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xa00ae278 as ::core::ffi::c_uint,
    0xd70dd2ee as ::core::ffi::c_uint,
    0x4e048354 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x3903b3c2 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xa7672661 as ::core::ffi::c_uint,
    0xd06016f7 as ::core::ffi::c_uint,
    0x4969474d as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x3e6e77db as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xaed16a4a as ::core::ffi::c_uint,
    0xd9d65adc as ::core::ffi::c_uint,
    0x40df0b66 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x37d83bf0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xa9bcae53 as ::core::ffi::c_uint,
    0xdebb9ec5 as ::core::ffi::c_uint,
    0x47b2cf7f as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x30b5ffe9 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xbdbdf21c as ::core::ffi::c_uint,
    0xcabac28a as ::core::ffi::c_uint,
    0x53b39330 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x24b4a3a6 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xbad03605 as ::core::ffi::c_uint,
    0xcdd70693 as ::core::ffi::c_uint,
    0x54de5729 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x23d967bf as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xb3667a2e as ::core::ffi::c_uint,
    0xc4614ab8 as ::core::ffi::c_uint,
    0x5d681b02 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x2a6f2b94 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0xb40bbe37 as ::core::ffi::c_uint,
    0xc30c8ea1 as ::core::ffi::c_uint,
    0x5a05df1b as ::core::ffi::c_int as ::core::ffi::c_uint,
    0x2d02ef8d as ::core::ffi::c_int as ::core::ffi::c_uint,
];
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
