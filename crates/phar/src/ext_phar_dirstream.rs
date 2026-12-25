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
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_256(_: *mut ::core::ffi::c_void);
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
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_binary_strcmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_sort(
        base: *mut ::core::ffi::c_void,
        nmemb: size_t,
        siz: size_t,
        cmp: compare_func_t,
        swp: swap_func_t,
    );
    static mut zend_one_char_string: [*mut zend_string; 256];
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn _php_stream_alloc(
        ops: *const php_stream_ops,
        abstract_0: *mut ::core::ffi::c_void,
        persistent_id: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> *mut php_stream;
    fn _php_stream_opendir(
        path: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn php_stream_wrapper_log_error(
        wrapper: *const php_stream_wrapper,
        options: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_add(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_str_del(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> zend_result;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_move_forward_ex(
        ht: *const HashTable,
        pos: *mut HashPosition,
    ) -> zend_result;
    fn zend_hash_get_current_key_ex(
        ht: *const HashTable,
        str_index: *mut *mut zend_string,
        num_index: *mut zend_ulong,
        pos: *const HashPosition,
    ) -> zend_hash_key_type;
    fn zend_hash_get_current_key_type_ex(
        ht: *const HashTable,
        pos: *const HashPosition,
    ) -> zend_hash_key_type;
    fn zend_hash_internal_pointer_reset_ex(ht: *const HashTable, pos: *mut HashPosition);
    fn zend_hash_sort_ex(
        ht: *mut HashTable,
        sort_func: sort_func_t,
        compare_func: bucket_compare_func_t,
        renumber: bool,
    );
    static mut phar_globals: zend_phar_globals;
    fn phar_request_initialize();
    fn phar_get_archive(
        archive: *mut *mut phar_archive_data,
        fname: *mut ::core::ffi::c_char,
        fname_len: size_t,
        alias: *mut ::core::ffi::c_char,
        alias_len: size_t,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn phar_add_virtual_dirs(
        phar: *mut phar_archive_data,
        filename: *mut ::core::ffi::c_char,
        filename_len: size_t,
    );
    fn phar_get_entry_info_dir(
        phar: *mut phar_archive_data,
        path: *mut ::core::ffi::c_char,
        path_len: size_t,
        dir: ::core::ffi::c_char,
        error: *mut *mut ::core::ffi::c_char,
        security: ::core::ffi::c_int,
    ) -> *mut phar_entry_info;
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
    fn phar_parse_url(
        wrapper: *mut php_stream_wrapper,
        filename: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
    ) -> *mut php_url;
    fn php_url_free(theurl: *mut php_url);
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
pub type compare_func_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type swap_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> (),
>;
pub type sort_func_t = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        size_t,
        size_t,
        compare_func_t,
        swap_func_t,
    ) -> (),
>;
pub type HashPosition = uint32_t;
pub type zend_hash_key_type = ::core::ffi::c_uint;
pub const HASH_KEY_NON_EXISTENT: zend_hash_key_type = 3;
pub const HASH_KEY_IS_LONG: zend_hash_key_type = 2;
pub const HASH_KEY_IS_STRING: zend_hash_key_type = 1;
pub type bucket_compare_func_t = Option<
    unsafe extern "C" fn(*mut Bucket, *mut Bucket) -> ::core::ffi::c_int,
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
pub struct _php_stream_dirent {
    pub d_name: [::core::ffi::c_char; 4096],
    pub d_type: ::core::ffi::c_uchar,
}
pub type php_stream_dirent = _php_stream_dirent;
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
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SEEK_END: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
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
unsafe extern "C" fn zend_string_efree(mut s: *mut zend_string) {
    _efree(s as *mut ::core::ffi::c_void);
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
pub const HASH_FLAG_UNINITIALIZED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_has_more_elements_ex(
    mut ht: *const HashTable,
    mut pos: *const HashPosition,
) -> zend_result {
    return (if zend_hash_get_current_key_type_ex(ht, pos) as ::core::ffi::c_uint
        == HASH_KEY_NON_EXISTENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        FAILURE as ::core::ffi::c_int
    } else {
        SUCCESS as ::core::ffi::c_int
    }) as zend_result;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_has_more_elements(
    mut ht: *const HashTable,
) -> zend_result {
    return zend_hash_has_more_elements_ex(ht, &raw const (*ht).nInternalPointer);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_move_forward(mut ht: *mut HashTable) -> zend_result {
    return zend_hash_move_forward_ex(ht, &raw mut (*ht).nInternalPointer);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_get_current_key(
    mut ht: *const HashTable,
    mut str_index: *mut *mut zend_string,
    mut num_index: *mut zend_ulong,
) -> zend_hash_key_type {
    return zend_hash_get_current_key_ex(
        ht,
        str_index,
        num_index,
        &raw const (*ht).nInternalPointer,
    );
}
#[inline(always)]
unsafe extern "C" fn zend_hash_internal_pointer_reset(mut ht: *mut HashTable) {
    zend_hash_internal_pointer_reset_ex(ht, &raw mut (*ht).nInternalPointer);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_sort(
    mut ht: *mut HashTable,
    mut compare_func: bucket_compare_func_t,
    mut renumber: bool,
) {
    zend_hash_sort_ex(
        ht,
        Some(
            zend_sort
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    size_t,
                    size_t,
                    compare_func_t,
                    swap_func_t,
                ) -> (),
        ),
        compare_func,
        renumber,
    );
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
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
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
pub const PHAR_ENT_PERM_DEF_DIR: ::core::ffi::c_int = 0x1ff as ::core::ffi::c_int;
pub const TAR_DIR: ::core::ffi::c_int = '5' as i32;
#[inline]
unsafe extern "C" fn phar_path_is_magic_phar_ex(
    mut path: *const ::core::ffi::c_char,
    mut path_len: size_t,
) -> bool {
    if php_zend_type_core::value_is_positive(path_len)
        && *path.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32
    {
        path = path.offset(1);
        path_len = path_len.wrapping_sub(1);
    }
    if path_len
        < (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
            .wrapping_sub(1 as usize)
        || memcmp(
            path as *const ::core::ffi::c_void,
            b".phar\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) != 0 as ::core::ffi::c_int
    {
        return false_0 != 0;
    }
    if path_len
        == (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
            .wrapping_sub(1 as usize)
    {
        return true_0 != 0;
    }
    return *path
        .offset(
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as isize,
        ) as ::core::ffi::c_int == '/' as i32
        || *path
            .offset(
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                    .wrapping_sub(1 as usize) as isize,
            ) as ::core::ffi::c_int == '\\' as i32;
}
#[inline]
unsafe extern "C" fn phar_is_magic_phar(mut path: *const zend_string) -> bool {
    return phar_path_is_magic_phar_ex(
        &raw const (*path).val as *const ::core::ffi::c_char,
        (*path).len,
    );
}
static mut phar_dir_ops: php_stream_ops = unsafe {
    _php_stream_ops {
        write: Some(
            phar_dir_write
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        read: Some(
            phar_dir_read
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        close: Some(
            phar_dir_close
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        flush: Some(
            phar_dir_flush as unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int,
        ),
        label: b"phar dir\0" as *const u8 as *const ::core::ffi::c_char,
        seek: Some(
            phar_dir_seek
                as unsafe extern "C" fn(
                    *mut php_stream,
                    zend_off_t,
                    ::core::ffi::c_int,
                    *mut zend_off_t,
                ) -> ::core::ffi::c_int,
        ),
        cast: None,
        stat: None,
        set_option: None,
    }
};
unsafe extern "C" fn phar_dir_close(
    mut stream: *mut php_stream,
    mut close_handle: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut data: *mut HashTable = (*stream).abstract_0 as *mut HashTable;
    if php_zend_type_core::ptr_is_present(data.is_null()) {
        zend_hash_destroy(data);
        if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _efree_8(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _efree_16(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _efree_24(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _efree_32(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _efree_40(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _efree_48(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _efree_56(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _efree_64(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _efree_80(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _efree_96(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _efree_112(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _efree_128(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _efree_160(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _efree_192(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _efree_224(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _efree_256(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _efree_320(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _efree_384(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _efree_448(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _efree_512(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _efree_640(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _efree_768(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _efree_896(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _efree_1024(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _efree_1280(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _efree_1536(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _efree_1792(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _efree_2048(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _efree_2560(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _efree_3072(data as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _efree_large(
                    data as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            } else {
                _efree_huge(
                    data as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            }
        } else {
            _efree(data as *mut ::core::ffi::c_void);
        }
        (*stream).abstract_0 = NULL_0;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn phar_dir_seek(
    mut stream: *mut php_stream,
    mut offset: zend_off_t,
    mut whence: ::core::ffi::c_int,
    mut newoffset: *mut zend_off_t,
) -> ::core::ffi::c_int {
    let mut data: *mut HashTable = (*stream).abstract_0 as *mut HashTable;
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    if whence == SEEK_END {
        whence = SEEK_SET;
        offset = zend_hash_num_elements(data) as zend_off_t + offset;
    }
    if whence == SEEK_SET {
        zend_hash_internal_pointer_reset(data);
    }
    if php_zend_type_core::value_is_negative(offset) {
        return -(1 as ::core::ffi::c_int)
    } else {
        *newoffset = 0 as zend_off_t;
        while *newoffset < offset
            && zend_hash_move_forward(data) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
        {
            *newoffset += 1;
        }
        return 0 as ::core::ffi::c_int;
    };
}
unsafe extern "C" fn phar_dir_read(
    mut stream: *mut php_stream,
    mut buf: *mut ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut data: *mut HashTable = (*stream).abstract_0 as *mut HashTable;
    let mut str_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut unused: zend_ulong = 0;
    if count != ::core::mem::size_of::<php_stream_dirent>() as usize {
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    if HASH_KEY_NON_EXISTENT as ::core::ffi::c_int as ::core::ffi::c_uint
        == zend_hash_get_current_key(data, &raw mut str_key, &raw mut unused)
            as ::core::ffi::c_uint
    {
        return 0 as ssize_t;
    }
    zend_hash_move_forward(data);
    let mut dirent: *mut php_stream_dirent = buf as *mut php_stream_dirent;
    if ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as usize <= (*str_key).len {
        return 0 as ssize_t;
    }
    memset(
        dirent as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stream_dirent>() as size_t,
    );
    let mut php_str_len: size_t = 0;
    if (*str_key).len >= ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as usize {
        php_str_len = (::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as usize)
            .wrapping_sub(1 as usize) as size_t;
    } else {
        php_str_len = (*str_key).len;
    }
    memcpy(
        &raw mut (*dirent).d_name as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_void,
        &raw mut (*str_key).val as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        php_str_len,
    );
    (*dirent).d_name[php_str_len as usize] = '\0' as i32 as ::core::ffi::c_char;
    return ::core::mem::size_of::<php_stream_dirent>() as ssize_t;
}
unsafe extern "C" fn phar_dir_write(
    mut stream: *mut php_stream,
    mut buf: *const ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    return -(1 as ::core::ffi::c_int) as ssize_t;
}
unsafe extern "C" fn phar_dir_flush(mut stream: *mut php_stream) -> ::core::ffi::c_int {
    return EOF;
}
unsafe extern "C" fn phar_compare_dir_name(
    mut f: *mut Bucket,
    mut s: *mut Bucket,
) -> ::core::ffi::c_int {
    let mut result: ::core::ffi::c_int = zend_binary_strcmp(
        &raw mut (*(*f).key).val as *mut ::core::ffi::c_char,
        (*(*f).key).len,
        &raw mut (*(*s).key).val as *mut ::core::ffi::c_char,
        (*(*s).key).len,
    );
    return if php_zend_type_core::value_is_nonzero(result) {
        if result < 0 as ::core::ffi::c_int {
            -(1 as ::core::ffi::c_int)
        } else {
            1 as ::core::ffi::c_int
        }
    } else {
        0 as ::core::ffi::c_int
    };
}
unsafe extern "C" fn phar_make_dirstream(
    mut dir: *const ::core::ffi::c_char,
    mut dirlen: size_t,
    mut manifest: *const HashTable,
) -> *mut php_stream {
    let mut data: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut entry: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    data = (if 0 != 0 {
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
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
    }) as *mut HashTable;
    _zend_hash_init(data, 64 as uint32_t, None, 0 as ::core::ffi::c_int != 0);
    if *dir as ::core::ffi::c_int == '/' as i32 && php_zend_type_core::value_is_one(dirlen)
        && php_zend_type_core::value_is_zero((*manifest).nNumOfElements)
        || phar_path_is_magic_phar_ex(dir, dirlen) as ::core::ffi::c_int != 0
    {
        return _php_stream_alloc(
            &raw const phar_dir_ops,
            data as *mut ::core::ffi::c_void,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"r\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    let mut str_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut __ht: *const HashTable = manifest;
    let mut _p: *mut Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end: *const Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset((*__ht).nNumUsed as isize);
    let mut save: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut has_slash_0: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut current_block_37: u64;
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
            let mut keylen: size_t = (*str_key).len;
            if keylen <= dirlen {
                if php_zend_type_core::value_is_zero(keylen) || keylen < dirlen
                    || strncmp(
                        &raw mut (*str_key).val as *mut ::core::ffi::c_char,
                        dir,
                        dirlen,
                    ) == 0
                {
                    current_block_37 = 7815301370352969686;
                } else {
                    current_block_37 = 12039483399334584727;
                }
            } else {
                current_block_37 = 12039483399334584727;
            }
            match current_block_37 {
                7815301370352969686 => {}
                _ => {
                    if *dir as ::core::ffi::c_int == '/' as i32 {
                        if phar_is_magic_phar(str_key) {
                            current_block_37 = 7815301370352969686;
                        } else {
                            let mut has_slash: *const ::core::ffi::c_char = memchr(
                                &raw mut (*str_key).val as *mut ::core::ffi::c_char
                                    as *const ::core::ffi::c_void,
                                '/' as i32,
                                keylen,
                            ) as *const ::core::ffi::c_char;
                            if php_zend_type_core::ptr_is_present(has_slash.is_null()) {
                                keylen = has_slash
                                    .offset_from(
                                        &raw mut (*str_key).val as *mut ::core::ffi::c_char,
                                    ) as ::core::ffi::c_long as size_t;
                            }
                            entry = _safe_emalloc(keylen, 1 as size_t, 1 as size_t)
                                as *mut ::core::ffi::c_char;
                            memcpy(
                                entry as *mut ::core::ffi::c_void,
                                &raw mut (*str_key).val as *mut ::core::ffi::c_char
                                    as *const ::core::ffi::c_void,
                                keylen,
                            );
                            *entry.offset(keylen as isize) = '\0' as i32
                                as ::core::ffi::c_char;
                            current_block_37 = 10430255916151223127;
                        }
                    } else if 0 as ::core::ffi::c_int
                        != memcmp(
                            &raw mut (*str_key).val as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            dir as *const ::core::ffi::c_void,
                            dirlen,
                        )
                    {
                        current_block_37 = 7815301370352969686;
                    } else if *(&raw mut (*str_key).val as *mut ::core::ffi::c_char)
                        .offset(dirlen as isize) as ::core::ffi::c_int != '/' as i32
                    {
                        current_block_37 = 7815301370352969686;
                    } else {
                        save = &raw mut (*str_key).val as *mut ::core::ffi::c_char;
                        save = save.offset(dirlen.wrapping_add(1 as size_t) as isize);
                        has_slash_0 = memchr(
                            save as *const ::core::ffi::c_void,
                            '/' as i32,
                            keylen.wrapping_sub(dirlen).wrapping_sub(1 as size_t),
                        ) as *const ::core::ffi::c_char;
                        if php_zend_type_core::ptr_is_present(has_slash_0.is_null()) {
                            save = save
                                .offset(-(dirlen.wrapping_add(1 as size_t) as isize));
                            entry = _safe_emalloc(
                                (has_slash_0.offset_from(save) as ::core::ffi::c_long
                                    as size_t)
                                    .wrapping_add(dirlen),
                                1 as size_t,
                                1 as size_t,
                            ) as *mut ::core::ffi::c_char;
                            memcpy(
                                entry as *mut ::core::ffi::c_void,
                                save
                                    .offset(dirlen as isize)
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    as *const ::core::ffi::c_void,
                                (has_slash_0.offset_from(save) as ::core::ffi::c_long
                                    as size_t)
                                    .wrapping_sub(dirlen)
                                    .wrapping_sub(1 as size_t),
                            );
                            keylen = (has_slash_0.offset_from(save)
                                as ::core::ffi::c_long as size_t)
                                .wrapping_sub(dirlen)
                                .wrapping_sub(1 as size_t);
                            *entry.offset(keylen as isize) = '\0' as i32
                                as ::core::ffi::c_char;
                        } else {
                            save = save
                                .offset(-(dirlen.wrapping_add(1 as size_t) as isize));
                            entry = _safe_emalloc(
                                keylen.wrapping_sub(dirlen),
                                1 as size_t,
                                1 as size_t,
                            ) as *mut ::core::ffi::c_char;
                            memcpy(
                                entry as *mut ::core::ffi::c_void,
                                save
                                    .offset(dirlen as isize)
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    as *const ::core::ffi::c_void,
                                keylen.wrapping_sub(dirlen).wrapping_sub(1 as size_t),
                            );
                            *entry
                                .offset(
                                    keylen.wrapping_sub(dirlen).wrapping_sub(1 as size_t)
                                        as isize,
                                ) = '\0' as i32 as ::core::ffi::c_char;
                            keylen = keylen
                                .wrapping_sub(dirlen)
                                .wrapping_sub(1 as size_t);
                        }
                        current_block_37 = 10430255916151223127;
                    }
                    match current_block_37 {
                        7815301370352969686 => {}
                        _ => {
                            if php_zend_type_core::value_is_nonzero(keylen) {
                                let mut dummy: zval = _zval_struct {
                                    value: _zend_value { lval: 0 },
                                    u1: C2RustUnnamed_0 { type_info: 0 },
                                    u2: C2RustUnnamed { next: 0 },
                                };
                                dummy.u1.type_info = IS_NULL as uint32_t;
                                zend_hash_str_update(data, entry, keylen, &raw mut dummy);
                            }
                            _efree(entry as *mut ::core::ffi::c_void);
                        }
                    }
                }
            }
        }
        _p = _p.offset(1);
    }
    if FAILURE as ::core::ffi::c_int
        != zend_hash_has_more_elements(data) as ::core::ffi::c_int
    {
        zend_hash_sort(
            data,
            Some(
                phar_compare_dir_name
                    as unsafe extern "C" fn(
                        *mut Bucket,
                        *mut Bucket,
                    ) -> ::core::ffi::c_int,
            ),
            0 as ::core::ffi::c_int != 0,
        );
        return _php_stream_alloc(
            &raw const phar_dir_ops,
            data as *mut ::core::ffi::c_void,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"r\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        return _php_stream_alloc(
            &raw const phar_dir_ops,
            data as *mut ::core::ffi::c_void,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"r\0" as *const u8 as *const ::core::ffi::c_char,
        )
    };
}
#[no_mangle]
pub unsafe extern "C" fn phar_wrapper_open_dir(
    mut wrapper: *mut php_stream_wrapper,
    mut path: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut opened_path: *mut *mut zend_string,
    mut context: *mut php_stream_context,
) -> *mut php_stream {
    let mut resource: *mut php_url = ::core::ptr::null_mut::<php_url>();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    resource = phar_parse_url(wrapper, path, mode, options);
    if php_zend_type_core::ptr_is_absent(resource.is_null()) {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"phar url \"%s\" is unknown\0" as *const u8 as *const ::core::ffi::c_char,
            path,
        );
        return ::core::ptr::null_mut::<php_stream>();
    }
    if php_zend_type_core::ptr_is_absent((*resource).scheme.is_null()) || php_zend_type_core::ptr_is_absent((*resource).host.is_null())
        || php_zend_type_core::ptr_is_absent((*resource).path.is_null())
    {
        if php_zend_type_core::ptr_is_present((*resource).host.is_null()) && php_zend_type_core::ptr_is_absent((*resource).path.is_null()) {
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"phar error: no directory in \"%s\", must have at least phar://%s/ for root directory (always use full path to a new phar)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                path,
                &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
            );
            php_url_free(resource);
            return ::core::ptr::null_mut::<php_stream>();
        }
        php_url_free(resource);
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"phar error: invalid url \"%s\", must have at least phar://%s/\0"
                as *const u8 as *const ::core::ffi::c_char,
            path,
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
            b"phar error: not a phar url \"%s\"\0" as *const u8
                as *const ::core::ffi::c_char,
            path,
        );
        return ::core::ptr::null_mut::<php_stream>();
    }
    phar_request_initialize();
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
                b"phar file \"%s\" is unknown\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
            );
        }
        php_url_free(resource);
        return ::core::ptr::null_mut::<php_stream>();
    }
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        _efree(error as *mut ::core::ffi::c_void);
    }
    if zend_string_equals((*resource).path, zend_one_char_string['/' as i32 as usize]) {
        php_url_free(resource);
        return phar_make_dirstream(
            b"/\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"/\0" as *const u8 as *const ::core::ffi::c_char),
            &raw mut (*phar).manifest,
        );
    }
    if !(php_zend_type_core::flags_are_clear((*phar).manifest.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t))
    {
        php_url_free(resource);
        return ::core::ptr::null_mut::<php_stream>();
    }
    let mut internal_file: *const ::core::ffi::c_char = (&raw mut (*(*resource).path).val
        as *mut ::core::ffi::c_char)
        .offset(1 as ::core::ffi::c_int as isize);
    let mut internal_file_len: size_t = (*(*resource).path)
        .len
        .wrapping_sub(1 as size_t);
    let mut entry: *mut phar_entry_info = zend_hash_str_find_ptr(
        &raw mut (*phar).manifest,
        internal_file,
        internal_file_len,
    ) as *mut phar_entry_info;
    let mut ret: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    if php_zend_type_core::ptr_is_present(entry.is_null()) && (*entry).is_dir() == 0 {
        php_url_free(resource);
        return ::core::ptr::null_mut::<php_stream>();
    } else if php_zend_type_core::ptr_is_present(entry.is_null()) && (*entry).is_dir() as ::core::ffi::c_int != 0 {
        if (*entry).is_mounted() != 0 {
            ret = _php_stream_opendir((*entry).tmp, options, context);
            php_url_free(resource);
            return ret;
        }
        ret = phar_make_dirstream(
            internal_file,
            internal_file_len,
            &raw mut (*phar).manifest,
        );
        php_url_free(resource);
        return ret;
    } else {
        let mut str_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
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
                str_key = (*_p).key as *mut zend_string;
                if zend_string_starts_with_cstr(
                    str_key,
                    internal_file,
                    internal_file_len,
                ) {
                    ret = phar_make_dirstream(
                        internal_file,
                        internal_file_len,
                        &raw mut (*phar).manifest,
                    );
                    php_url_free(resource);
                    return ret;
                }
            }
            _p = _p.offset(1);
        }
    }
    php_url_free(resource);
    return ::core::ptr::null_mut::<php_stream>();
}
#[no_mangle]
pub unsafe extern "C" fn phar_wrapper_mkdir(
    mut wrapper: *mut php_stream_wrapper,
    mut url_from: *const ::core::ffi::c_char,
    mut mode: ::core::ffi::c_int,
    mut options: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut entry: phar_entry_info = _phar_entry_info {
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
    let mut e: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut arch: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut entry2: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut arch_len: size_t = 0;
    let mut entry_len: size_t = 0;
    let mut resource: *mut php_url = ::core::ptr::null_mut::<php_url>();
    if FAILURE as ::core::ffi::c_int
        == phar_split_fname(
            url_from,
            strlen(url_from),
            &raw mut arch,
            &raw mut arch_len,
            &raw mut entry2,
            &raw mut entry_len,
            2 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int
    {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"phar error: cannot create directory \"%s\", no phar archive specified\0"
                as *const u8 as *const ::core::ffi::c_char,
            url_from,
        );
        return 0 as ::core::ffi::c_int;
    }
    if FAILURE as ::core::ffi::c_int
        == phar_get_archive(
            &raw mut phar,
            arch,
            arch_len,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            0 as size_t,
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        ) as ::core::ffi::c_int
    {
        phar = ::core::ptr::null_mut::<phar_archive_data>();
    }
    _efree(arch as *mut ::core::ffi::c_void);
    _efree(entry2 as *mut ::core::ffi::c_void);
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (php_zend_type_core::ptr_is_absent(phar.is_null()) || (*phar).is_data() == 0)
    {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"phar error: cannot create directory \"%s\", write operations disabled\0"
                as *const u8 as *const ::core::ffi::c_char,
            url_from,
        );
        return 0 as ::core::ffi::c_int;
    }
    resource = phar_parse_url(
        wrapper,
        url_from,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
        options,
    );
    if php_zend_type_core::ptr_is_absent(resource.is_null()) {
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
            url_from,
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
            url_from,
        );
        return 0 as ::core::ffi::c_int;
    }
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
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"phar error: cannot create directory \"%s\" in phar \"%s\", error retrieving phar information: %s\0"
                as *const u8 as *const ::core::ffi::c_char,
            (&raw mut (*(*resource).path).val as *mut ::core::ffi::c_char)
                .offset(1 as ::core::ffi::c_int as isize),
            &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
        php_url_free(resource);
        return 0 as ::core::ffi::c_int;
    }
    e = phar_get_entry_info_dir(
        phar,
        (&raw mut (*(*resource).path).val as *mut ::core::ffi::c_char)
            .offset(1 as ::core::ffi::c_int as isize),
        (*(*resource).path).len.wrapping_sub(1 as size_t),
        2 as ::core::ffi::c_char,
        &raw mut error,
        1 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_present(e.is_null()) {
        if (*e).is_temp_dir() != 0 {
            zend_string_efree((*e).filename as *mut zend_string);
            _efree(e as *mut ::core::ffi::c_void);
        }
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"phar error: cannot create directory \"%s\" in phar \"%s\", directory already exists\0"
                as *const u8 as *const ::core::ffi::c_char,
            (&raw mut (*(*resource).path).val as *mut ::core::ffi::c_char)
                .offset(1 as ::core::ffi::c_int as isize),
            &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
        );
        php_url_free(resource);
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"phar error: cannot create directory \"%s\" in phar \"%s\", %s\0"
                as *const u8 as *const ::core::ffi::c_char,
            (&raw mut (*(*resource).path).val as *mut ::core::ffi::c_char)
                .offset(1 as ::core::ffi::c_int as isize),
            &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
        php_url_free(resource);
        return 0 as ::core::ffi::c_int;
    }
    if !phar_get_entry_info_dir(
            phar,
            (&raw mut (*(*resource).path).val as *mut ::core::ffi::c_char)
                .offset(1 as ::core::ffi::c_int as isize),
            (*(*resource).path).len.wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_char,
            &raw mut error,
            1 as ::core::ffi::c_int,
        )
        .is_null()
    {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"phar error: cannot create directory \"%s\" in phar \"%s\", file already exists\0"
                as *const u8 as *const ::core::ffi::c_char,
            (&raw mut (*(*resource).path).val as *mut ::core::ffi::c_char)
                .offset(1 as ::core::ffi::c_int as isize),
            &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
        );
        php_url_free(resource);
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"phar error: cannot create directory \"%s\" in phar \"%s\", %s\0"
                as *const u8 as *const ::core::ffi::c_char,
            (&raw mut (*(*resource).path).val as *mut ::core::ffi::c_char)
                .offset(1 as ::core::ffi::c_int as isize),
            &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
        php_url_free(resource);
        return 0 as ::core::ffi::c_int;
    }
    memset(
        &raw mut entry as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<phar_entry_info>() as size_t,
    );
    if (*phar).is_zip() != 0 {
        entry.set_is_zip(1 as uint32_t as uint32_t);
    }
    entry.filename = zend_string_init(
        (&raw mut (*(*resource).path).val as *mut ::core::ffi::c_char)
            .offset(1 as ::core::ffi::c_int as isize),
        (*(*resource).path).len.wrapping_sub(1 as size_t),
        false_0 != 0,
    ) as *mut zend_string;
    if (*phar).is_tar() != 0 {
        entry.set_is_tar(1 as uint32_t as uint32_t);
        entry.tar_type = TAR_DIR as ::core::ffi::c_char;
    }
    php_url_free(resource);
    entry.set_is_dir(1 as uint32_t as uint32_t);
    entry.phar = phar;
    entry.set_is_modified(1 as uint32_t as uint32_t);
    entry.set_is_crc_checked(1 as uint32_t as uint32_t);
    entry.flags = PHAR_ENT_PERM_DEF_DIR as uint32_t;
    entry.old_flags = PHAR_ENT_PERM_DEF_DIR as uint32_t;
    if zend_hash_add_mem(
            &raw mut (*phar).manifest,
            entry.filename as *mut zend_string,
            &raw mut entry as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<phar_entry_info>() as size_t,
        )
        .is_null()
    {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"phar error: cannot create directory \"%s\" in phar \"%s\", adding to manifest failed\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*entry.filename).val as *mut ::core::ffi::c_char,
            (*phar).fname,
        );
        _efree(error as *mut ::core::ffi::c_void);
        zend_string_efree(entry.filename as *mut zend_string);
        return 0 as ::core::ffi::c_int;
    }
    phar_flush(phar, &raw mut error);
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"phar error: cannot create directory \"%s\" in phar \"%s\", %s\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*entry.filename).val as *mut ::core::ffi::c_char,
            (*phar).fname,
            error,
        );
        zend_hash_del(&raw mut (*phar).manifest, entry.filename as *mut zend_string);
        _efree(error as *mut ::core::ffi::c_void);
        return 0 as ::core::ffi::c_int;
    }
    phar_add_virtual_dirs(
        phar,
        &raw mut (*entry.filename).val as *mut ::core::ffi::c_char,
        (*entry.filename).len,
    );
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phar_wrapper_rmdir(
    mut wrapper: *mut php_stream_wrapper,
    mut url: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut entry: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut arch: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut entry2: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut arch_len: size_t = 0;
    let mut entry_len: size_t = 0;
    let mut resource: *mut php_url = ::core::ptr::null_mut::<php_url>();
    if FAILURE as ::core::ffi::c_int
        == phar_split_fname(
            url,
            strlen(url),
            &raw mut arch,
            &raw mut arch_len,
            &raw mut entry2,
            &raw mut entry_len,
            2 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int
    {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"phar error: cannot remove directory \"%s\", no phar archive specified, or phar archive does not exist\0"
                as *const u8 as *const ::core::ffi::c_char,
            url,
        );
        return 0 as ::core::ffi::c_int;
    }
    if FAILURE as ::core::ffi::c_int
        == phar_get_archive(
            &raw mut phar,
            arch,
            arch_len,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            0 as size_t,
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        ) as ::core::ffi::c_int
    {
        phar = ::core::ptr::null_mut::<phar_archive_data>();
    }
    _efree(arch as *mut ::core::ffi::c_void);
    _efree(entry2 as *mut ::core::ffi::c_void);
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (php_zend_type_core::ptr_is_absent(phar.is_null()) || (*phar).is_data() == 0)
    {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"phar error: cannot rmdir directory \"%s\", write operations disabled\0"
                as *const u8 as *const ::core::ffi::c_char,
            url,
        );
        return 0 as ::core::ffi::c_int;
    }
    resource = phar_parse_url(
        wrapper,
        url,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
        options,
    );
    if php_zend_type_core::ptr_is_absent(resource.is_null()) {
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
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"phar error: cannot remove directory \"%s\" in phar \"%s\", error retrieving phar information: %s\0"
                as *const u8 as *const ::core::ffi::c_char,
            (&raw mut (*(*resource).path).val as *mut ::core::ffi::c_char)
                .offset(1 as ::core::ffi::c_int as isize),
            &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
        php_url_free(resource);
        return 0 as ::core::ffi::c_int;
    }
    let mut path_len: size_t = (*(*resource).path).len.wrapping_sub(1 as size_t);
    entry = phar_get_entry_info_dir(
        phar,
        (&raw mut (*(*resource).path).val as *mut ::core::ffi::c_char)
            .offset(1 as ::core::ffi::c_int as isize),
        path_len,
        2 as ::core::ffi::c_char,
        &raw mut error,
        1 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"phar error: cannot remove directory \"%s\" in phar \"%s\", %s\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (&raw mut (*(*resource).path).val as *mut ::core::ffi::c_char)
                    .offset(1 as ::core::ffi::c_int as isize),
                &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
        } else {
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"phar error: cannot remove directory \"%s\" in phar \"%s\", directory does not exist\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (&raw mut (*(*resource).path).val as *mut ::core::ffi::c_char)
                    .offset(1 as ::core::ffi::c_int as isize),
                &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
            );
        }
        php_url_free(resource);
        return 0 as ::core::ffi::c_int;
    }
    if (*entry).is_deleted() == 0 {
        let mut str_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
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
                str_key = (*_p).key as *mut zend_string;
                if zend_string_starts_with_cstr(
                    str_key,
                    (&raw mut (*(*resource).path).val as *mut ::core::ffi::c_char)
                        .offset(1 as ::core::ffi::c_int as isize),
                    path_len,
                ) as ::core::ffi::c_int != 0
                    && *(&raw mut (*str_key).val as *mut ::core::ffi::c_char)
                        .offset(path_len as isize) as ::core::ffi::c_int == '/' as i32
                {
                    php_stream_wrapper_log_error(
                        wrapper,
                        options,
                        b"phar error: Directory not empty\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    if (*entry).is_temp_dir() != 0 {
                        zend_string_efree((*entry).filename as *mut zend_string);
                        _efree(entry as *mut ::core::ffi::c_void);
                    }
                    php_url_free(resource);
                    return 0 as ::core::ffi::c_int;
                }
            }
            _p = _p.offset(1);
        }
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
                str_key = (*_p_0).key as *mut zend_string;
                if zend_string_starts_with_cstr(
                    str_key,
                    (&raw mut (*(*resource).path).val as *mut ::core::ffi::c_char)
                        .offset(1 as ::core::ffi::c_int as isize),
                    path_len,
                ) as ::core::ffi::c_int != 0
                    && *(&raw mut (*str_key).val as *mut ::core::ffi::c_char)
                        .offset(path_len as isize) as ::core::ffi::c_int == '/' as i32
                {
                    php_stream_wrapper_log_error(
                        wrapper,
                        options,
                        b"phar error: Directory not empty\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    if (*entry).is_temp_dir() != 0 {
                        zend_string_efree((*entry).filename as *mut zend_string);
                        _efree(entry as *mut ::core::ffi::c_void);
                    }
                    php_url_free(resource);
                    return 0 as ::core::ffi::c_int;
                }
            }
            _p_0 = _p_0.offset(1);
        }
    }
    if (*entry).is_temp_dir() != 0 {
        zend_hash_str_del(
            &raw mut (*phar).virtual_dirs,
            (&raw mut (*(*resource).path).val as *mut ::core::ffi::c_char)
                .offset(1 as ::core::ffi::c_int as isize),
            path_len,
        );
        zend_string_efree((*entry).filename as *mut zend_string);
        _efree(entry as *mut ::core::ffi::c_void);
    } else {
        (*entry).set_is_deleted(1 as uint32_t as uint32_t);
        (*entry).set_is_modified(1 as uint32_t as uint32_t);
        phar_flush(phar, &raw mut error);
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"phar error: cannot remove directory \"%s\" in phar \"%s\", %s\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                (*phar).fname,
                error,
            );
            php_url_free(resource);
            _efree(error as *mut ::core::ffi::c_void);
            return 0 as ::core::ffi::c_int;
        }
    }
    php_url_free(resource);
    return 1 as ::core::ffi::c_int;
}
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
