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
pub struct _zend_encoding {
    _private: [u8; 0],
}
extern "C" {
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
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_parse_parameters_ex(
        flags: ::core::ffi::c_int,
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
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
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn getuid() -> __uid_t;
    fn getgid() -> __gid_t;
    fn getgroups(__size: ::core::ffi::c_int, __list: *mut __gid_t) -> ::core::ffi::c_int;
    static mut compiler_globals: _zend_compiler_globals;
    fn zend_get_executed_filename_ex() -> *mut zend_string;
    fn zend_fetch_resource_ex(
        res: *mut zval,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_string_concat3(
        str1: *const ::core::ffi::c_char,
        str1_len: size_t,
        str2: *const ::core::ffi::c_char,
        str2_len: size_t,
        str3: *const ::core::ffi::c_char,
        str3_len: size_t,
    ) -> *mut zend_string;
    static mut zend_empty_string: *mut zend_string;
    fn php_le_stream_context() -> ::core::ffi::c_int;
    fn php_stream_context_alloc() -> *mut php_stream_context;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_seek(
        stream: *mut php_stream,
        offset: zend_off_t,
        whence: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_opendir(
        path: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn _php_stream_copy_to_mem(
        src: *mut php_stream,
        maxlen: size_t,
        persistent: bool,
    ) -> *mut zend_string;
    fn _php_stream_passthru(src: *mut php_stream) -> ssize_t;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    static mut phar_globals: zend_phar_globals;
    fn phar_get_archive(
        archive: *mut *mut phar_archive_data,
        fname: *mut ::core::ffi::c_char,
        fname_len: size_t,
        alias: *mut ::core::ffi::c_char,
        alias_len: size_t,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn phar_find_in_include_path(
        file: *mut zend_string,
        pphar: *mut *mut phar_archive_data,
    ) -> *mut zend_string;
    fn phar_fix_filepath(
        path: *mut ::core::ffi::c_char,
        new_len: *mut size_t,
        use_cwd: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    static mut cached_phars: HashTable;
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
    static mut file_globals: php_file_globals;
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
pub type gid_t = __gid_t;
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
pub struct _zend_ast {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub lineno: uint32_t,
    pub child: [*mut zend_ast; 1],
}
pub type zend_ast = _zend_ast;
pub type zend_ast_attr = uint16_t;
pub type zend_ast_kind = uint16_t;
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
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_declarables {
    pub ticks: zend_long,
}
pub type zend_declarables = _zend_declarables;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_file_context {
    pub declarables: zend_declarables,
    pub current_namespace: *mut zend_string,
    pub in_namespace: bool,
    pub has_bracketed_namespaces: bool,
    pub imports: *mut HashTable,
    pub imports_function: *mut HashTable,
    pub imports_const: *mut HashTable,
    pub seen_symbols: HashTable,
}
pub type zend_file_context = _zend_file_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_brk_cont_element {
    pub start: ::core::ffi::c_int,
    pub cont: ::core::ffi::c_int,
    pub brk: ::core::ffi::c_int,
    pub parent: ::core::ffi::c_int,
    pub is_switch: bool,
}
pub type zend_brk_cont_element = _zend_brk_cont_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_oparray_context {
    pub prev: *mut _zend_oparray_context,
    pub op_array: *mut zend_op_array,
    pub opcodes_size: uint32_t,
    pub vars_size: ::core::ffi::c_int,
    pub literals_size: ::core::ffi::c_int,
    pub fast_call_var: uint32_t,
    pub try_catch_offset: uint32_t,
    pub current_brk_cont: ::core::ffi::c_int,
    pub last_brk_cont: ::core::ffi::c_int,
    pub brk_cont_array: *mut zend_brk_cont_element,
    pub labels: *mut HashTable,
    pub active_property_info_name: *mut zend_string,
    pub active_property_hook_kind: zend_property_hook_kind,
    pub in_jmp_frameless_branch: bool,
    pub has_assigned_to_http_response_header: bool,
}
pub type zend_oparray_context = _zend_oparray_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_compiler_globals {
    pub loop_var_stack: zend_stack,
    pub active_class_entry: *mut zend_class_entry,
    pub compiled_filename: *mut zend_string,
    pub zend_lineno: ::core::ffi::c_int,
    pub active_op_array: *mut zend_op_array,
    pub function_table: *mut HashTable,
    pub class_table: *mut HashTable,
    pub auto_globals: *mut HashTable,
    pub parse_error: uint8_t,
    pub in_compilation: bool,
    pub short_tags: bool,
    pub unclean_shutdown: bool,
    pub ini_parser_unbuffered_errors: bool,
    pub open_files: zend_llist,
    pub ini_parser_param: *mut _zend_ini_parser_param,
    pub skip_shebang: bool,
    pub increment_lineno: bool,
    pub variable_width_locale: bool,
    pub ascii_compatible_locale: bool,
    pub doc_comment: *mut zend_string,
    pub extra_fn_flags: uint32_t,
    pub compiler_options: uint32_t,
    pub context: zend_oparray_context,
    pub file_context: zend_file_context,
    pub arena: *mut zend_arena,
    pub interned_strings: HashTable,
    pub script_encoding_list: *mut *const zend_encoding,
    pub script_encoding_list_size: size_t,
    pub multibyte: bool,
    pub detect_unicode: bool,
    pub encoding_declared: bool,
    pub interned_strings_fallible: bool,
    pub ast: *mut zend_ast,
    pub ast_arena: *mut zend_arena,
    pub delayed_oplines_stack: zend_stack,
    pub memoized_exprs: *mut HashTable,
    pub memoize_mode: zend_memoize_mode,
    pub map_ptr_real_base: *mut ::core::ffi::c_void,
    pub map_ptr_base: *mut ::core::ffi::c_void,
    pub map_ptr_size: size_t,
    pub map_ptr_last: size_t,
    pub delayed_variance_obligations: *mut HashTable,
    pub delayed_autoloads: *mut HashTable,
    pub unlinked_uses: *mut HashTable,
    pub current_linking_class: *mut zend_class_entry,
    pub rtd_key_counter: uint32_t,
    pub internal_run_time_cache: *mut ::core::ffi::c_void,
    pub internal_run_time_cache_size: uint32_t,
    pub short_circuiting_opnums: zend_stack,
}
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
pub type zend_memoize_mode = ::core::ffi::c_uint;
pub const ZEND_MEMOIZE_FETCH: zend_memoize_mode = 2;
pub const ZEND_MEMOIZE_COMPILE: zend_memoize_mode = 1;
pub const ZEND_MEMOIZE_NONE: zend_memoize_mode = 0;
pub type zend_arena = _zend_arena;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arena {
    pub ptr: *mut ::core::ffi::c_char,
    pub end: *mut ::core::ffi::c_char,
    pub prev: *mut zend_arena,
}
pub type zend_encoding = _zend_encoding;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ini_parser_param {
    pub ini_parser_cb: zend_ini_parser_cb_t,
    pub arg: *mut ::core::ffi::c_void,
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
pub struct _phar_orig_functions {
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
}
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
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
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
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
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int = PHP_STREAM_FREE_CALL_DTOR
    | PHP_STREAM_FREE_RELEASE_STREAM;
pub const PHP_STREAM_COPY_ALL: size_t = -(1 as ::core::ffi::c_int) as size_t;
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
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
pub const S_IFMT: ::core::ffi::c_int = __S_IFMT;
pub const S_IFDIR: ::core::ffi::c_int = __S_IFDIR;
pub const S_IFREG: ::core::ffi::c_int = __S_IFREG;
pub const S_IFLNK: ::core::ffi::c_int = __S_IFLNK;
pub const S_IRUSR: ::core::ffi::c_int = __S_IREAD;
pub const S_IWUSR: ::core::ffi::c_int = __S_IWRITE;
pub const S_IXUSR: ::core::ffi::c_int = __S_IEXEC;
pub const S_IRGRP: ::core::ffi::c_int = S_IRUSR >> 3 as ::core::ffi::c_int;
pub const S_IWGRP: ::core::ffi::c_int = S_IWUSR >> 3 as ::core::ffi::c_int;
pub const S_IXGRP: ::core::ffi::c_int = S_IXUSR >> 3 as ::core::ffi::c_int;
pub const S_IROTH: ::core::ffi::c_int = S_IRGRP >> 3 as ::core::ffi::c_int;
pub const S_IWOTH: ::core::ffi::c_int = S_IWGRP >> 3 as ::core::ffi::c_int;
pub const S_IXOTH: ::core::ffi::c_int = S_IXGRP >> 3 as ::core::ffi::c_int;
pub const PHAR_ENT_PERM_MASK: ::core::ffi::c_int = 0x1ff as ::core::ffi::c_int;
pub const FS_PERMS: ::core::ffi::c_int = 0;
pub const FS_INODE: ::core::ffi::c_int = 1;
pub const FS_SIZE: ::core::ffi::c_int = 2;
pub const FS_OWNER: ::core::ffi::c_int = 3;
pub const FS_GROUP: ::core::ffi::c_int = 4;
pub const FS_ATIME: ::core::ffi::c_int = 5;
pub const FS_MTIME: ::core::ffi::c_int = 6;
pub const FS_CTIME: ::core::ffi::c_int = 7;
pub const FS_TYPE: ::core::ffi::c_int = 8;
pub const FS_IS_W: ::core::ffi::c_int = 9;
pub const FS_IS_R: ::core::ffi::c_int = 10;
pub const FS_IS_X: ::core::ffi::c_int = 11;
pub const FS_IS_FILE: ::core::ffi::c_int = 12;
pub const FS_IS_DIR: ::core::ffi::c_int = 13;
pub const FS_IS_LINK: ::core::ffi::c_int = 14;
pub const FS_EXISTS: ::core::ffi::c_int = 15;
pub const FS_LSTAT: ::core::ffi::c_int = 16;
pub const FS_STAT: ::core::ffi::c_int = 17;
#[no_mangle]
pub unsafe extern "C" fn zif_phar_opendir(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename_len: size_t = 0;
    let mut zcontext: *mut zval = ::core::ptr::null_mut::<zval>();
    if phar_globals.intercepted {
        if !(php_zend_type_core::flags_are_clear(phar_globals.phar_fname_map.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t)
            && zend_hash_num_elements(&raw mut phar_globals.phar_fname_map) == 0
            && !(php_zend_type_core::flags_are_clear(cached_phars.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t)))
        {
            if zend_parse_parameters(
                (*execute_data).This.u2.num_args,
                b"p|r!\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut filename,
                &raw mut filename_len,
                &raw mut zcontext,
            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
            {
                return;
            }
            if !(*filename.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '/' as i32)
                && strstr(filename, b"://\0" as *const u8 as *const ::core::ffi::c_char)
                    .is_null()
            {
                let mut arch: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                let mut entry: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                let mut arch_len: size_t = 0;
                let mut entry_len: size_t = 0;
                let mut fname: *mut zend_string = zend_get_executed_filename_ex();
                if !(php_zend_type_core::ptr_is_absent(fname.is_null())
                    || !zend_string_starts_with_cstr_ci(
                        fname,
                        b"phar://\0" as *const u8 as *const ::core::ffi::c_char,
                        strlen(b"phar://\0" as *const u8 as *const ::core::ffi::c_char),
                    ))
                {
                    if SUCCESS as ::core::ffi::c_int
                        == phar_split_fname(
                            &raw mut (*fname).val as *mut ::core::ffi::c_char,
                            (*fname).len,
                            &raw mut arch,
                            &raw mut arch_len,
                            &raw mut entry,
                            &raw mut entry_len,
                            2 as ::core::ffi::c_int,
                            0 as ::core::ffi::c_int,
                        ) as ::core::ffi::c_int
                    {
                        let mut context: *mut php_stream_context = ::core::ptr::null_mut::<
                            php_stream_context,
                        >();
                        let mut stream: *mut php_stream = ::core::ptr::null_mut::<
                            php_stream,
                        >();
                        let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                            ::core::ffi::c_char,
                        >();
                        _efree(entry as *mut ::core::ffi::c_void);
                        entry = _estrndup(filename, filename_len);
                        entry_len = filename_len;
                        entry = phar_fix_filepath(
                            entry,
                            &raw mut entry_len,
                            1 as ::core::ffi::c_int,
                        );
                        if *entry.offset(0 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int == '/' as i32
                        {
                            zend_spprintf(
                                &raw mut name,
                                4096 as size_t,
                                b"phar://%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                                arch,
                                entry,
                            );
                        } else {
                            zend_spprintf(
                                &raw mut name,
                                4096 as size_t,
                                b"phar://%s/%s\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                arch,
                                entry,
                            );
                        }
                        _efree(entry as *mut ::core::ffi::c_void);
                        _efree(arch as *mut ::core::ffi::c_void);
                        if php_zend_type_core::ptr_is_present(zcontext.is_null()) {
                            context = (if php_zend_type_core::ptr_is_present(zcontext.is_null()) {
                                zend_fetch_resource_ex(
                                    zcontext,
                                    b"Stream-Context\0" as *const u8
                                        as *const ::core::ffi::c_char,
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
                        stream = _php_stream_opendir(
                            name,
                            0x8 as ::core::ffi::c_int,
                            context,
                        );
                        _efree(name as *mut ::core::ffi::c_void);
                        if php_zend_type_core::ptr_is_absent(stream.is_null()) {
                            (*return_value).u1.type_info = IS_FALSE as uint32_t;
                            return;
                        }
                        let mut __z: *mut zval = return_value;
                        (*__z).value.res = (*stream).res;
                        (*__z).u1.type_info = IS_RESOURCE_EX as uint32_t;
                        (*stream).set___exposed(1 as uint16_t as uint16_t);
                        return;
                    }
                }
            }
        }
    }
    phar_globals
        .orig_opendir
        .expect("non-null function pointer")(execute_data, return_value);
}
unsafe extern "C" fn phar_get_name_for_relative_paths(
    mut filename: *mut zend_string,
    mut using_include_path: bool,
) -> *mut zend_string {
    let mut arch: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut entry: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut arch_len: size_t = 0;
    let mut entry_len: size_t = 0;
    let mut fname: *mut zend_string = zend_get_executed_filename_ex();
    if php_zend_type_core::ptr_is_absent(fname.is_null())
        || !zend_string_starts_with_cstr_ci(
            fname,
            b"phar://\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"phar://\0" as *const u8 as *const ::core::ffi::c_char),
        )
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    if FAILURE as ::core::ffi::c_int
        == phar_split_fname(
            &raw mut (*fname).val as *mut ::core::ffi::c_char,
            (*fname).len,
            &raw mut arch,
            &raw mut arch_len,
            &raw mut entry,
            &raw mut entry_len,
            2 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    _efree(entry as *mut ::core::ffi::c_void);
    entry = ::core::ptr::null_mut::<::core::ffi::c_char>();
    entry_len = 0 as size_t;
    let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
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
        _efree(arch as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<zend_string>();
    }
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if using_include_path {
        name = phar_find_in_include_path(
            filename,
            ::core::ptr::null_mut::<*mut phar_archive_data>(),
        );
        if php_zend_type_core::ptr_is_absent(name.is_null()) {
            _efree(arch as *mut ::core::ffi::c_void);
            return ::core::ptr::null_mut::<zend_string>();
        }
    } else {
        entry_len = (*filename).len;
        entry = phar_fix_filepath(
            _estrndup(
                &raw mut (*filename).val as *mut ::core::ffi::c_char,
                (*filename).len,
            ),
            &raw mut entry_len,
            1 as ::core::ffi::c_int,
        );
        let mut current_block_22: u64;
        if *entry.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32
        {
            if !zend_hash_str_exists(
                &raw mut (*phar).manifest,
                entry.offset(1 as ::core::ffi::c_int as isize),
                entry_len.wrapping_sub(1 as size_t),
            ) {
                current_block_22 = 15392462801252172567;
            } else {
                current_block_22 = 11042950489265723346;
            }
        } else if !zend_hash_str_exists(&raw mut (*phar).manifest, entry, entry_len) {
            current_block_22 = 15392462801252172567;
        } else {
            current_block_22 = 11042950489265723346;
        }
        match current_block_22 {
            11042950489265723346 => {}
            _ => {
                _efree(entry as *mut ::core::ffi::c_void);
                _efree(arch as *mut ::core::ffi::c_void);
                return ::core::ptr::null_mut::<zend_string>();
            }
        }
        if *entry.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32
        {
            name = zend_string_concat3(
                b"phar://\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"phar://\0" as *const u8 as *const ::core::ffi::c_char),
                arch,
                arch_len,
                entry,
                entry_len,
            ) as *mut zend_string;
        } else {
            name = zend_strpprintf(
                4096 as size_t,
                b"phar://%s/%s\0" as *const u8 as *const ::core::ffi::c_char,
                arch,
                entry,
            );
        }
        _efree(entry as *mut ::core::ffi::c_void);
    }
    _efree(arch as *mut ::core::ffi::c_void);
    return name;
}
#[no_mangle]
pub unsafe extern "C" fn zif_phar_file_get_contents(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut contents: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut use_include_path: bool = 0 as ::core::ffi::c_int != 0;
    let mut offset: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    let mut maxlen: zend_long = 0;
    let mut maxlen_is_null: bool = 1 as ::core::ffi::c_int != 0;
    let mut zcontext: *mut zval = ::core::ptr::null_mut::<zval>();
    if phar_globals.intercepted {
        if !(php_zend_type_core::flags_are_clear(phar_globals.phar_fname_map.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t)
            && zend_hash_num_elements(&raw mut phar_globals.phar_fname_map) == 0
            && !(php_zend_type_core::flags_are_clear(cached_phars.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t)))
        {
            if !(zend_parse_parameters_ex(
                ZEND_PARSE_PARAMS_QUIET,
                (*execute_data).This.u2.num_args,
                b"P|br!ll!\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut filename,
                &raw mut use_include_path,
                &raw mut zcontext,
                &raw mut offset,
                &raw mut maxlen,
                &raw mut maxlen_is_null,
            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
            {
                if maxlen_is_null {
                    maxlen = PHP_STREAM_COPY_ALL as ssize_t as zend_long;
                } else if php_zend_type_core::value_is_negative(maxlen) {
                    zend_argument_value_error(
                        5 as uint32_t,
                        b"must be greater than or equal to 0\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    return;
                }
                if use_include_path as ::core::ffi::c_int != 0
                    || !(*(&raw mut (*filename).val as *mut ::core::ffi::c_char)
                        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == '/' as i32)
                        && strstr(
                                &raw mut (*filename).val as *mut ::core::ffi::c_char,
                                b"://\0" as *const u8 as *const ::core::ffi::c_char,
                            )
                            .is_null()
                {
                    let mut name: *mut zend_string = phar_get_name_for_relative_paths(
                        filename,
                        use_include_path,
                    );
                    if php_zend_type_core::ptr_is_present(name.is_null()) {
                        let mut context: *mut php_stream_context = ::core::ptr::null_mut::<
                            php_stream_context,
                        >();
                        let mut stream: *mut php_stream = ::core::ptr::null_mut::<
                            php_stream,
                        >();
                        if php_zend_type_core::ptr_is_present(zcontext.is_null()) {
                            context = (if php_zend_type_core::ptr_is_present(zcontext.is_null()) {
                                zend_fetch_resource_ex(
                                    zcontext,
                                    b"Stream-Context\0" as *const u8
                                        as *const ::core::ffi::c_char,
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
                        stream = _php_stream_open_wrapper_ex(
                            &raw mut (*name).val as *mut ::core::ffi::c_char,
                            b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                            0 as ::core::ffi::c_int | 0x8 as ::core::ffi::c_int,
                            ::core::ptr::null_mut::<*mut zend_string>(),
                            context,
                        );
                        zend_string_release_ex(name as *mut zend_string, false_0 != 0);
                        if php_zend_type_core::ptr_is_absent(stream.is_null()) {
                            (*return_value).u1.type_info = IS_FALSE as uint32_t;
                            return;
                        }
                        if php_zend_type_core::value_is_positive(offset)
                            && _php_stream_seek(
                                stream,
                                offset as zend_off_t,
                                0 as ::core::ffi::c_int,
                            ) < 0 as ::core::ffi::c_int
                        {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Failed to seek to position %ld in the stream\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                offset,
                            );
                            _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                            (*return_value).u1.type_info = IS_FALSE as uint32_t;
                            return;
                        }
                        contents = _php_stream_copy_to_mem(
                            stream,
                            maxlen as size_t,
                            0 as ::core::ffi::c_int != 0,
                        );
                        if php_zend_type_core::ptr_is_present(contents.is_null()) && php_zend_type_core::value_is_positive((*contents).len) {
                            let mut __z: *mut zval = return_value;
                            let mut __s: *mut zend_string = contents;
                            (*__z).value.str_0 = __s as *mut zend_string;
                            (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags(
                                (*__s).gc.u.type_info,
                            ), IS_STR_INTERNED as uint32_t)
                            {
                                IS_INTERNED_STRING_EX
                            } else {
                                IS_STRING_EX
                            }) as uint32_t;
                        } else if php_zend_type_core::ptr_is_present(contents.is_null()) {
                            zend_string_release_ex(
                                contents as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                            let mut __z_0: *mut zval = return_value;
                            let mut __s_0: *mut zend_string = zend_empty_string
                                as *mut zend_string;
                            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                            (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                        } else {
                            (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        }
                        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                        return;
                    }
                }
            }
        }
    }
    phar_globals
        .orig_file_get_contents
        .expect("non-null function pointer")(execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zif_phar_readfile(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut use_include_path: bool = 0 as ::core::ffi::c_int != 0;
    let mut zcontext: *mut zval = ::core::ptr::null_mut::<zval>();
    if phar_globals.intercepted {
        if !(php_zend_type_core::flags_are_clear(phar_globals.phar_fname_map.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t)
            && zend_hash_num_elements(&raw mut phar_globals.phar_fname_map) == 0
            && !(php_zend_type_core::flags_are_clear(cached_phars.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t)))
        {
            if !(zend_parse_parameters_ex(
                ZEND_PARSE_PARAMS_QUIET,
                (*execute_data).This.u2.num_args,
                b"P|br!\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut filename,
                &raw mut use_include_path,
                &raw mut zcontext,
            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
            {
                if use_include_path as ::core::ffi::c_int != 0
                    || !(*(&raw mut (*filename).val as *mut ::core::ffi::c_char)
                        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == '/' as i32)
                        && strstr(
                                &raw mut (*filename).val as *mut ::core::ffi::c_char,
                                b"://\0" as *const u8 as *const ::core::ffi::c_char,
                            )
                            .is_null()
                {
                    let mut name: *mut zend_string = phar_get_name_for_relative_paths(
                        filename,
                        use_include_path,
                    );
                    if php_zend_type_core::ptr_is_present(name.is_null()) {
                        let mut stream: *mut php_stream = ::core::ptr::null_mut::<
                            php_stream,
                        >();
                        let mut context: *mut php_stream_context = (if !zcontext
                            .is_null()
                        {
                            zend_fetch_resource_ex(
                                zcontext,
                                b"Stream-Context\0" as *const u8
                                    as *const ::core::ffi::c_char,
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
                        stream = _php_stream_open_wrapper_ex(
                            &raw mut (*name).val as *mut ::core::ffi::c_char,
                            b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                            0 as ::core::ffi::c_int | 0x8 as ::core::ffi::c_int,
                            ::core::ptr::null_mut::<*mut zend_string>(),
                            context,
                        );
                        zend_string_release_ex(name as *mut zend_string, false_0 != 0);
                        if php_zend_type_core::ptr_is_absent(stream.is_null()) {
                            (*return_value).u1.type_info = IS_FALSE as uint32_t;
                            return;
                        }
                        let mut size: ssize_t = _php_stream_passthru(stream);
                        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                        let mut __z: *mut zval = return_value;
                        (*__z).value.lval = size as zend_long;
                        (*__z).u1.type_info = IS_LONG as uint32_t;
                        return;
                    }
                }
            }
        }
    }
    phar_globals
        .orig_readfile
        .expect("non-null function pointer")(execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zif_phar_fopen(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut mode: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut mode_len: size_t = 0;
    let mut use_include_path: bool = 0 as ::core::ffi::c_int != 0;
    let mut zcontext: *mut zval = ::core::ptr::null_mut::<zval>();
    if phar_globals.intercepted {
        if !(php_zend_type_core::flags_are_clear(phar_globals.phar_fname_map.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t)
            && zend_hash_num_elements(&raw mut phar_globals.phar_fname_map) == 0
            && !(php_zend_type_core::flags_are_clear(cached_phars.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t)))
        {
            if !(zend_parse_parameters_ex(
                ZEND_PARSE_PARAMS_QUIET,
                (*execute_data).This.u2.num_args,
                b"Ps|br!\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut filename,
                &raw mut mode,
                &raw mut mode_len,
                &raw mut use_include_path,
                &raw mut zcontext,
            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
            {
                if use_include_path as ::core::ffi::c_int != 0
                    || !(*(&raw mut (*filename).val as *mut ::core::ffi::c_char)
                        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == '/' as i32)
                        && strstr(
                                &raw mut (*filename).val as *mut ::core::ffi::c_char,
                                b"://\0" as *const u8 as *const ::core::ffi::c_char,
                            )
                            .is_null()
                {
                    let mut name: *mut zend_string = phar_get_name_for_relative_paths(
                        filename,
                        use_include_path,
                    );
                    if php_zend_type_core::ptr_is_present(name.is_null()) {
                        let mut stream: *mut php_stream = ::core::ptr::null_mut::<
                            php_stream,
                        >();
                        let mut context: *mut php_stream_context = (if !zcontext
                            .is_null()
                        {
                            zend_fetch_resource_ex(
                                zcontext,
                                b"Stream-Context\0" as *const u8
                                    as *const ::core::ffi::c_char,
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
                        stream = _php_stream_open_wrapper_ex(
                            &raw mut (*name).val as *mut ::core::ffi::c_char,
                            mode,
                            0 as ::core::ffi::c_int | 0x8 as ::core::ffi::c_int,
                            ::core::ptr::null_mut::<*mut zend_string>(),
                            context,
                        );
                        zend_string_release_ex(name as *mut zend_string, false_0 != 0);
                        if php_zend_type_core::ptr_is_absent(stream.is_null()) {
                            (*return_value).u1.type_info = IS_FALSE as uint32_t;
                            return;
                        }
                        let mut __z: *mut zval = return_value;
                        (*__z).value.res = (*stream).res;
                        (*__z).u1.type_info = IS_RESOURCE_EX as uint32_t;
                        (*stream).set___exposed(1 as uint16_t as uint16_t);
                        if php_zend_type_core::ptr_is_present(zcontext.is_null()) {
                            zval_addref_p(zcontext as *mut zval);
                        }
                        return;
                    }
                }
            }
        }
    }
    phar_globals
        .orig_fopen
        .expect("non-null function pointer")(execute_data, return_value);
}
unsafe extern "C" fn phar_fancy_stat(
    mut stat_sb: *mut zend_stat_t,
    mut type_0: ::core::ffi::c_int,
    mut return_value: *mut zval,
) {
    let mut stat_dev: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_ino: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_mode: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_nlink: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_uid: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_gid: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_rdev: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_size: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_atime: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_mtime: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_ctime: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_blksize: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_blocks: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut rmask: ::core::ffi::c_int = S_IROTH;
    let mut wmask: ::core::ffi::c_int = S_IWOTH;
    let mut xmask: ::core::ffi::c_int = S_IXOTH;
    let mut stat_sb_names: [*mut ::core::ffi::c_char; 13] = [
        b"dev\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"ino\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"mode\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"nlink\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        b"uid\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"gid\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"rdev\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"size\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"atime\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        b"mtime\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        b"ctime\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        b"blksize\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        b"blocks\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    ];
    if type_0 >= FS_IS_W && type_0 <= FS_IS_X {
        if (*stat_sb).st_uid == getuid() {
            rmask = S_IRUSR;
            wmask = S_IWUSR;
            xmask = S_IXUSR;
        } else if (*stat_sb).st_gid == getgid() {
            rmask = S_IRGRP;
            wmask = S_IWGRP;
            xmask = S_IXGRP;
        } else {
            let mut groups: ::core::ffi::c_int = 0;
            let mut n: ::core::ffi::c_int = 0;
            let mut i: ::core::ffi::c_int = 0;
            let mut gids: *mut gid_t = ::core::ptr::null_mut::<gid_t>();
            groups = getgroups(
                0 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<__gid_t>(),
            );
            if groups > 0 as ::core::ffi::c_int {
                gids = _safe_emalloc(
                    groups as size_t,
                    ::core::mem::size_of::<gid_t>() as size_t,
                    0 as size_t,
                ) as *mut gid_t;
                n = getgroups(groups, gids as *mut __gid_t);
                i = 0 as ::core::ffi::c_int;
                while i < n {
                    if (*stat_sb).st_gid == *gids.offset(i as isize) {
                        rmask = S_IRGRP;
                        wmask = S_IWGRP;
                        xmask = S_IXGRP;
                        break;
                    } else {
                        i += 1;
                    }
                }
                _efree(gids as *mut ::core::ffi::c_void);
            }
        }
    }
    match type_0 {
        FS_PERMS => {
            let mut __z: *mut zval = return_value;
            (*__z).value.lval = (*stat_sb).st_mode as zend_long;
            (*__z).u1.type_info = IS_LONG as uint32_t;
            return;
        }
        FS_INODE => {
            let mut __z_0: *mut zval = return_value;
            (*__z_0).value.lval = (*stat_sb).st_ino as zend_long;
            (*__z_0).u1.type_info = IS_LONG as uint32_t;
            return;
        }
        FS_SIZE => {
            let mut __z_1: *mut zval = return_value;
            (*__z_1).value.lval = (*stat_sb).st_size as zend_long;
            (*__z_1).u1.type_info = IS_LONG as uint32_t;
            return;
        }
        FS_OWNER => {
            let mut __z_2: *mut zval = return_value;
            (*__z_2).value.lval = (*stat_sb).st_uid as zend_long;
            (*__z_2).u1.type_info = IS_LONG as uint32_t;
            return;
        }
        FS_GROUP => {
            let mut __z_3: *mut zval = return_value;
            (*__z_3).value.lval = (*stat_sb).st_gid as zend_long;
            (*__z_3).u1.type_info = IS_LONG as uint32_t;
            return;
        }
        FS_ATIME => {
            let mut __z_4: *mut zval = return_value;
            (*__z_4).value.lval = (*stat_sb).st_atim.tv_sec as zend_long;
            (*__z_4).u1.type_info = IS_LONG as uint32_t;
            return;
        }
        FS_MTIME => {
            let mut __z_5: *mut zval = return_value;
            (*__z_5).value.lval = (*stat_sb).st_mtim.tv_sec as zend_long;
            (*__z_5).u1.type_info = IS_LONG as uint32_t;
            return;
        }
        FS_CTIME => {
            let mut __z_6: *mut zval = return_value;
            (*__z_6).value.lval = (*stat_sb).st_ctim.tv_sec as zend_long;
            (*__z_6).u1.type_info = IS_LONG as uint32_t;
            return;
        }
        FS_TYPE => {
            if (*stat_sb).st_mode & __S_IFMT as __mode_t == 0o120000 as __mode_t {
                let mut _s: *const ::core::ffi::c_char = b"link\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut __z_7: *mut zval = return_value;
                let mut __s: *mut zend_string = zend_string_init(
                    _s,
                    strlen(_s),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_7).value.str_0 = __s as *mut zend_string;
                (*__z_7).u1.type_info = IS_STRING_EX as uint32_t;
                return;
            }
            match (*stat_sb).st_mode & S_IFMT as __mode_t {
                16384 => {
                    let mut _s_0: *const ::core::ffi::c_char = b"dir\0" as *const u8
                        as *const ::core::ffi::c_char;
                    let mut __z_8: *mut zval = return_value;
                    let mut __s_0: *mut zend_string = zend_string_init(
                        _s_0,
                        strlen(_s_0),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_8).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_8).u1.type_info = IS_STRING_EX as uint32_t;
                    return;
                }
                32768 => {
                    let mut _s_1: *const ::core::ffi::c_char = b"file\0" as *const u8
                        as *const ::core::ffi::c_char;
                    let mut __z_9: *mut zval = return_value;
                    let mut __s_1: *mut zend_string = zend_string_init(
                        _s_1,
                        strlen(_s_1),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_9).value.str_0 = __s_1 as *mut zend_string;
                    (*__z_9).u1.type_info = IS_STRING_EX as uint32_t;
                    return;
                }
                _ => {}
            }
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_NOTICE,
                b"Unknown file type (%u)\0" as *const u8 as *const ::core::ffi::c_char,
                (*stat_sb).st_mode & S_IFMT as __mode_t,
            );
            let mut _s_2: *const ::core::ffi::c_char = b"unknown\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut __z_10: *mut zval = return_value;
            let mut __s_2: *mut zend_string = zend_string_init(
                _s_2,
                strlen(_s_2),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_10).value.str_0 = __s_2 as *mut zend_string;
            (*__z_10).u1.type_info = IS_STRING_EX as uint32_t;
            return;
        }
        FS_IS_W => {
            (*return_value).u1.type_info = (if (*stat_sb).st_mode & wmask as __mode_t
                != 0 as __mode_t
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
        FS_IS_R => {
            (*return_value).u1.type_info = (if (*stat_sb).st_mode & rmask as __mode_t
                != 0 as __mode_t
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
        FS_IS_X => {
            (*return_value).u1.type_info = (if (*stat_sb).st_mode & xmask as __mode_t
                != 0 as __mode_t
                && !((*stat_sb).st_mode & 0o170000 as __mode_t == 0o40000 as __mode_t)
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
        FS_IS_FILE => {
            (*return_value).u1.type_info = (if (*stat_sb).st_mode & 0o170000 as __mode_t
                == 0o100000 as __mode_t
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
        FS_IS_DIR => {
            (*return_value).u1.type_info = (if (*stat_sb).st_mode & 0o170000 as __mode_t
                == 0o40000 as __mode_t
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
        FS_IS_LINK => {
            (*return_value).u1.type_info = (if (*stat_sb).st_mode & 0o170000 as __mode_t
                == 0o120000 as __mode_t
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
        FS_EXISTS => {
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
        FS_LSTAT | FS_STAT => {
            let mut __arr: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_11: *mut zval = return_value;
            (*__z_11).value.arr = __arr as *mut zend_array;
            (*__z_11).u1.type_info = IS_ARRAY_EX as uint32_t;
            let mut __z_12: *mut zval = &raw mut stat_dev;
            (*__z_12).value.lval = (*stat_sb).st_dev as zend_long;
            (*__z_12).u1.type_info = IS_LONG as uint32_t;
            let mut __z_13: *mut zval = &raw mut stat_ino;
            (*__z_13).value.lval = (*stat_sb).st_ino as zend_long;
            (*__z_13).u1.type_info = IS_LONG as uint32_t;
            let mut __z_14: *mut zval = &raw mut stat_mode;
            (*__z_14).value.lval = (*stat_sb).st_mode as zend_long;
            (*__z_14).u1.type_info = IS_LONG as uint32_t;
            let mut __z_15: *mut zval = &raw mut stat_nlink;
            (*__z_15).value.lval = (*stat_sb).st_nlink as zend_long;
            (*__z_15).u1.type_info = IS_LONG as uint32_t;
            let mut __z_16: *mut zval = &raw mut stat_uid;
            (*__z_16).value.lval = (*stat_sb).st_uid as zend_long;
            (*__z_16).u1.type_info = IS_LONG as uint32_t;
            let mut __z_17: *mut zval = &raw mut stat_gid;
            (*__z_17).value.lval = (*stat_sb).st_gid as zend_long;
            (*__z_17).u1.type_info = IS_LONG as uint32_t;
            let mut __z_18: *mut zval = &raw mut stat_rdev;
            (*__z_18).value.lval = (*stat_sb).st_rdev as zend_long;
            (*__z_18).u1.type_info = IS_LONG as uint32_t;
            let mut __z_19: *mut zval = &raw mut stat_size;
            (*__z_19).value.lval = (*stat_sb).st_size as zend_long;
            (*__z_19).u1.type_info = IS_LONG as uint32_t;
            let mut __z_20: *mut zval = &raw mut stat_atime;
            (*__z_20).value.lval = (*stat_sb).st_atim.tv_sec as zend_long;
            (*__z_20).u1.type_info = IS_LONG as uint32_t;
            let mut __z_21: *mut zval = &raw mut stat_mtime;
            (*__z_21).value.lval = (*stat_sb).st_mtim.tv_sec as zend_long;
            (*__z_21).u1.type_info = IS_LONG as uint32_t;
            let mut __z_22: *mut zval = &raw mut stat_ctime;
            (*__z_22).value.lval = (*stat_sb).st_ctim.tv_sec as zend_long;
            (*__z_22).u1.type_info = IS_LONG as uint32_t;
            let mut __z_23: *mut zval = &raw mut stat_blksize;
            (*__z_23).value.lval = (*stat_sb).st_blksize as zend_long;
            (*__z_23).u1.type_info = IS_LONG as uint32_t;
            let mut __z_24: *mut zval = &raw mut stat_blocks;
            (*__z_24).value.lval = (*stat_sb).st_blocks as zend_long;
            (*__z_24).u1.type_info = IS_LONG as uint32_t;
            zend_hash_next_index_insert(
                (*return_value).value.arr as *mut HashTable,
                &raw mut stat_dev,
            );
            zend_hash_next_index_insert(
                (*return_value).value.arr as *mut HashTable,
                &raw mut stat_ino,
            );
            zend_hash_next_index_insert(
                (*return_value).value.arr as *mut HashTable,
                &raw mut stat_mode,
            );
            zend_hash_next_index_insert(
                (*return_value).value.arr as *mut HashTable,
                &raw mut stat_nlink,
            );
            zend_hash_next_index_insert(
                (*return_value).value.arr as *mut HashTable,
                &raw mut stat_uid,
            );
            zend_hash_next_index_insert(
                (*return_value).value.arr as *mut HashTable,
                &raw mut stat_gid,
            );
            zend_hash_next_index_insert(
                (*return_value).value.arr as *mut HashTable,
                &raw mut stat_rdev,
            );
            zend_hash_next_index_insert(
                (*return_value).value.arr as *mut HashTable,
                &raw mut stat_size,
            );
            zend_hash_next_index_insert(
                (*return_value).value.arr as *mut HashTable,
                &raw mut stat_atime,
            );
            zend_hash_next_index_insert(
                (*return_value).value.arr as *mut HashTable,
                &raw mut stat_mtime,
            );
            zend_hash_next_index_insert(
                (*return_value).value.arr as *mut HashTable,
                &raw mut stat_ctime,
            );
            zend_hash_next_index_insert(
                (*return_value).value.arr as *mut HashTable,
                &raw mut stat_blksize,
            );
            zend_hash_next_index_insert(
                (*return_value).value.arr as *mut HashTable,
                &raw mut stat_blocks,
            );
            zend_hash_str_update(
                (*return_value).value.arr as *mut HashTable,
                stat_sb_names[0 as ::core::ffi::c_int as usize],
                strlen(stat_sb_names[0 as ::core::ffi::c_int as usize]),
                &raw mut stat_dev,
            );
            zend_hash_str_update(
                (*return_value).value.arr as *mut HashTable,
                stat_sb_names[1 as ::core::ffi::c_int as usize],
                strlen(stat_sb_names[1 as ::core::ffi::c_int as usize]),
                &raw mut stat_ino,
            );
            zend_hash_str_update(
                (*return_value).value.arr as *mut HashTable,
                stat_sb_names[2 as ::core::ffi::c_int as usize],
                strlen(stat_sb_names[2 as ::core::ffi::c_int as usize]),
                &raw mut stat_mode,
            );
            zend_hash_str_update(
                (*return_value).value.arr as *mut HashTable,
                stat_sb_names[3 as ::core::ffi::c_int as usize],
                strlen(stat_sb_names[3 as ::core::ffi::c_int as usize]),
                &raw mut stat_nlink,
            );
            zend_hash_str_update(
                (*return_value).value.arr as *mut HashTable,
                stat_sb_names[4 as ::core::ffi::c_int as usize],
                strlen(stat_sb_names[4 as ::core::ffi::c_int as usize]),
                &raw mut stat_uid,
            );
            zend_hash_str_update(
                (*return_value).value.arr as *mut HashTable,
                stat_sb_names[5 as ::core::ffi::c_int as usize],
                strlen(stat_sb_names[5 as ::core::ffi::c_int as usize]),
                &raw mut stat_gid,
            );
            zend_hash_str_update(
                (*return_value).value.arr as *mut HashTable,
                stat_sb_names[6 as ::core::ffi::c_int as usize],
                strlen(stat_sb_names[6 as ::core::ffi::c_int as usize]),
                &raw mut stat_rdev,
            );
            zend_hash_str_update(
                (*return_value).value.arr as *mut HashTable,
                stat_sb_names[7 as ::core::ffi::c_int as usize],
                strlen(stat_sb_names[7 as ::core::ffi::c_int as usize]),
                &raw mut stat_size,
            );
            zend_hash_str_update(
                (*return_value).value.arr as *mut HashTable,
                stat_sb_names[8 as ::core::ffi::c_int as usize],
                strlen(stat_sb_names[8 as ::core::ffi::c_int as usize]),
                &raw mut stat_atime,
            );
            zend_hash_str_update(
                (*return_value).value.arr as *mut HashTable,
                stat_sb_names[9 as ::core::ffi::c_int as usize],
                strlen(stat_sb_names[9 as ::core::ffi::c_int as usize]),
                &raw mut stat_mtime,
            );
            zend_hash_str_update(
                (*return_value).value.arr as *mut HashTable,
                stat_sb_names[10 as ::core::ffi::c_int as usize],
                strlen(stat_sb_names[10 as ::core::ffi::c_int as usize]),
                &raw mut stat_ctime,
            );
            zend_hash_str_update(
                (*return_value).value.arr as *mut HashTable,
                stat_sb_names[11 as ::core::ffi::c_int as usize],
                strlen(stat_sb_names[11 as ::core::ffi::c_int as usize]),
                &raw mut stat_blksize,
            );
            zend_hash_str_update(
                (*return_value).value.arr as *mut HashTable,
                stat_sb_names[12 as ::core::ffi::c_int as usize],
                strlen(stat_sb_names[12 as ::core::ffi::c_int as usize]),
                &raw mut stat_blocks,
            );
            return;
        }
        _ => {}
    }
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"Didn't understand stat call\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
unsafe extern "C" fn phar_file_stat(
    mut filename: *const ::core::ffi::c_char,
    mut filename_length: size_t,
    mut type_0: ::core::ffi::c_int,
    mut orig_stat_func: zif_handler,
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut save: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut save_len: size_t = 0;
    let mut current_block: u64;
    if php_zend_type_core::value_is_zero(filename_length) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if !(*filename.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '/' as i32)
        && strstr(filename, b"://\0" as *const u8 as *const ::core::ffi::c_char)
            .is_null()
    {
        let mut arch: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut entry: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut arch_len: size_t = 0;
        let mut entry_len: size_t = 0;
        let mut fname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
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
            st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
            __glibc_reserved: [0; 3],
        };
        let mut data: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
        let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<
            phar_archive_data,
        >();
        fname = zend_get_executed_filename_ex();
        if !(php_zend_type_core::ptr_is_absent(fname.is_null())
            || !zend_string_starts_with_cstr_ci(
                fname,
                b"phar://\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"phar://\0" as *const u8 as *const ::core::ffi::c_char),
            ))
        {
            if php_zend_type_core::ptr_is_present(phar_globals.last_phar.is_null())
                && (*fname).len.wrapping_sub(7 as size_t)
                    >= phar_globals.last_phar_name_len as size_t
                && memcmp(
                    (&raw mut (*fname).val as *mut ::core::ffi::c_char)
                        .offset(7 as ::core::ffi::c_int as isize)
                        as *const ::core::ffi::c_void,
                    phar_globals.last_phar_name as *const ::core::ffi::c_void,
                    phar_globals.last_phar_name_len as size_t,
                ) == 0
            {
                arch = _estrndup(
                    phar_globals.last_phar_name,
                    phar_globals.last_phar_name_len as size_t,
                );
                arch_len = phar_globals.last_phar_name_len as size_t;
                entry = _estrndup(filename, filename_length);
                entry_len = filename_length;
                phar = phar_globals.last_phar;
                current_block = 12156186478519801659;
            } else if SUCCESS as ::core::ffi::c_int
                == phar_split_fname(
                    &raw mut (*fname).val as *mut ::core::ffi::c_char,
                    (*fname).len,
                    &raw mut arch,
                    &raw mut arch_len,
                    &raw mut entry,
                    &raw mut entry_len,
                    2 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                ) as ::core::ffi::c_int
            {
                _efree(entry as *mut ::core::ffi::c_void);
                entry = _estrndup(filename, filename_length);
                entry_len = filename_length;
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
                    _efree(arch as *mut ::core::ffi::c_void);
                    _efree(entry as *mut ::core::ffi::c_void);
                    current_block = 14840259708755967591;
                } else {
                    current_block = 12156186478519801659;
                }
            } else {
                current_block = 14840259708755967591;
            }
            match current_block {
                14840259708755967591 => {}
                _ => {
                    entry = phar_fix_filepath(
                        entry,
                        &raw mut entry_len,
                        1 as ::core::ffi::c_int,
                    );
                    if *entry.offset(0 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int == '/' as i32
                    {
                        data = zend_hash_str_find_ptr(
                            &raw mut (*phar).manifest,
                            entry.offset(1 as ::core::ffi::c_int as isize),
                            entry_len.wrapping_sub(1 as size_t),
                        ) as *mut phar_entry_info;
                        if php_zend_type_core::ptr_is_present(data.is_null()) {
                            _efree(entry as *mut ::core::ffi::c_void);
                            current_block = 15378787981355771508;
                        } else {
                            current_block = 594988248650217894;
                        }
                    } else {
                        data = zend_hash_str_find_ptr(
                            &raw mut (*phar).manifest,
                            entry,
                            entry_len,
                        ) as *mut phar_entry_info;
                        if php_zend_type_core::ptr_is_present(data.is_null()) {
                            _efree(entry as *mut ::core::ffi::c_void);
                            current_block = 15378787981355771508;
                        } else if zend_hash_str_exists(
                            &raw mut (*phar).virtual_dirs,
                            entry,
                            entry_len,
                        ) {
                            _efree(entry as *mut ::core::ffi::c_void);
                            _efree(arch as *mut ::core::ffi::c_void);
                            if type_0 == FS_EXISTS || type_0 == FS_IS_W
                                || type_0 == FS_IS_R || type_0 == FS_IS_X
                                || type_0 == FS_IS_FILE || type_0 == FS_IS_DIR
                                || type_0 == FS_IS_LINK
                            {
                                (*return_value).u1.type_info = IS_TRUE as uint32_t;
                                return;
                            }
                            sb.st_size = 0 as __off_t;
                            sb.st_mode = 0o777 as __mode_t;
                            sb.st_mode |= S_IFDIR as __mode_t;
                            sb.st_mtim.tv_sec = (*phar).max_timestamp as __time_t;
                            sb.st_atim.tv_sec = (*phar).max_timestamp as __time_t;
                            sb.st_ctim.tv_sec = (*phar).max_timestamp as __time_t;
                            current_block = 2643060163087297340;
                        } else {
                            save = ::core::ptr::null_mut::<::core::ffi::c_char>();
                            save_len = 0;
                            current_block = 594988248650217894;
                        }
                    }
                    match current_block {
                        594988248650217894 => {
                            _efree(entry as *mut ::core::ffi::c_void);
                            save = phar_globals.cwd;
                            save_len = phar_globals.cwd_len as size_t;
                            entry = _estrndup(filename, filename_length);
                            entry_len = filename_length;
                            phar_globals.cwd = b"/\0" as *const u8
                                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                            phar_globals.cwd_len = 0 as uint32_t;
                            entry = phar_fix_filepath(
                                entry,
                                &raw mut entry_len,
                                1 as ::core::ffi::c_int,
                            );
                            data = zend_hash_str_find_ptr(
                                &raw mut (*phar).manifest,
                                entry.offset(1 as ::core::ffi::c_int as isize),
                                entry_len.wrapping_sub(1 as size_t),
                            ) as *mut phar_entry_info;
                            if php_zend_type_core::ptr_is_present(data.is_null()) {
                                phar_globals.cwd = save;
                                phar_globals.cwd_len = save_len as uint32_t;
                                _efree(entry as *mut ::core::ffi::c_void);
                                if type_0 == FS_EXISTS || type_0 == FS_IS_W
                                    || type_0 == FS_IS_R || type_0 == FS_IS_X
                                    || type_0 == FS_IS_FILE || type_0 == FS_IS_DIR
                                    || type_0 == FS_IS_LINK
                                {
                                    _efree(arch as *mut ::core::ffi::c_void);
                                    (*return_value).u1.type_info = IS_TRUE as uint32_t;
                                    return;
                                }
                                current_block = 15378787981355771508;
                            } else {
                                if zend_hash_str_exists(
                                    &raw mut (*phar).virtual_dirs,
                                    entry.offset(1 as ::core::ffi::c_int as isize),
                                    entry_len.wrapping_sub(1 as size_t),
                                ) {
                                    phar_globals.cwd = save;
                                    phar_globals.cwd_len = save_len as uint32_t;
                                    _efree(entry as *mut ::core::ffi::c_void);
                                    _efree(arch as *mut ::core::ffi::c_void);
                                    if type_0 == FS_EXISTS || type_0 == FS_IS_W
                                        || type_0 == FS_IS_R || type_0 == FS_IS_X
                                        || type_0 == FS_IS_FILE || type_0 == FS_IS_DIR
                                        || type_0 == FS_IS_LINK
                                    {
                                        (*return_value).u1.type_info = IS_TRUE as uint32_t;
                                        return;
                                    }
                                    sb.st_size = 0 as __off_t;
                                    sb.st_mode = 0o777 as __mode_t;
                                    sb.st_mode |= S_IFDIR as __mode_t;
                                    sb.st_mtim.tv_sec = (*phar).max_timestamp as __time_t;
                                    sb.st_atim.tv_sec = (*phar).max_timestamp as __time_t;
                                    sb.st_ctim.tv_sec = (*phar).max_timestamp as __time_t;
                                } else {
                                    phar_globals.cwd = save;
                                    phar_globals.cwd_len = save_len as uint32_t;
                                    _efree(entry as *mut ::core::ffi::c_void);
                                    _efree(arch as *mut ::core::ffi::c_void);
                                    if !(type_0 == FS_EXISTS || type_0 == FS_IS_W
                                        || type_0 == FS_IS_R || type_0 == FS_IS_X
                                        || type_0 == FS_IS_FILE || type_0 == FS_IS_DIR
                                        || type_0 == FS_IS_LINK)
                                    {
                                        php_error_docref(
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                            E_WARNING,
                                            b"%sstat failed for %s\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            if type_0 == FS_TYPE || type_0 == FS_IS_LINK
                                                || type_0 == FS_LSTAT
                                            {
                                                b"L\0" as *const u8 as *const ::core::ffi::c_char
                                            } else {
                                                b"\0" as *const u8 as *const ::core::ffi::c_char
                                            },
                                            filename,
                                        );
                                    }
                                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                                    return;
                                }
                                current_block = 2643060163087297340;
                            }
                        }
                        _ => {}
                    }
                    match current_block {
                        15378787981355771508 => {
                            _efree(arch as *mut ::core::ffi::c_void);
                            if (*data).is_dir() == 0 {
                                sb.st_size = (*data).uncompressed_filesize as __off_t;
                                sb.st_mode = ((*data).flags
                                    & PHAR_ENT_PERM_MASK as uint32_t) as __mode_t;
                                if php_zend_type_core::ptr_is_present((*data).link.is_null()) {
                                    sb.st_mode |= (S_IFREG | S_IFLNK) as __mode_t;
                                } else {
                                    sb.st_mode |= S_IFREG as __mode_t;
                                }
                                sb.st_mtim.tv_sec = (*data).timestamp as __time_t;
                                sb.st_atim.tv_sec = (*data).timestamp as __time_t;
                                sb.st_ctim.tv_sec = (*data).timestamp as __time_t;
                            } else {
                                sb.st_size = 0 as __off_t;
                                sb.st_mode = ((*data).flags
                                    & PHAR_ENT_PERM_MASK as uint32_t) as __mode_t;
                                sb.st_mode |= S_IFDIR as __mode_t;
                                if php_zend_type_core::ptr_is_present((*data).link.is_null()) {
                                    sb.st_mode |= S_IFLNK as __mode_t;
                                }
                                sb.st_mtim.tv_sec = (*data).timestamp as __time_t;
                                sb.st_atim.tv_sec = (*data).timestamp as __time_t;
                                sb.st_ctim.tv_sec = (*data).timestamp as __time_t;
                            }
                        }
                        _ => {}
                    }
                    if (*phar).is_writeable() == 0 {
                        sb.st_mode = sb.st_mode & 0o555 as __mode_t
                            | sb.st_mode & !(0o777 as ::core::ffi::c_int) as __mode_t;
                    }
                    sb.st_nlink = 1 as __nlink_t;
                    sb.st_rdev = -(1 as ::core::ffi::c_int) as __dev_t;
                    sb.st_dev = 0xc as __dev_t;
                    if php_zend_type_core::ptr_is_present(data.is_null()) {
                        sb.st_ino = (*data).inode as __ino_t;
                    }
                    sb.st_blksize = -(1 as ::core::ffi::c_int) as __blksize_t;
                    sb.st_blocks = -(1 as ::core::ffi::c_int) as __blkcnt_t;
                    phar_fancy_stat(&raw mut sb, type_0, return_value);
                    return;
                }
            }
        }
    }
    orig_stat_func.expect("non-null function pointer")(execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zif_phar_fileperms(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if !phar_globals.intercepted {
        phar_globals
            .orig_fileperms
            .expect("non-null function pointer")(execute_data, return_value);
    } else {
        let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut filename_len: size_t = 0;
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"p\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut filename,
            &raw mut filename_len,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        phar_file_stat(
            filename,
            filename_len,
            0 as ::core::ffi::c_int,
            phar_globals.orig_fileperms,
            execute_data,
            return_value,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_phar_fileinode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if !phar_globals.intercepted {
        phar_globals
            .orig_fileinode
            .expect("non-null function pointer")(execute_data, return_value);
    } else {
        let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut filename_len: size_t = 0;
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"p\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut filename,
            &raw mut filename_len,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        phar_file_stat(
            filename,
            filename_len,
            1 as ::core::ffi::c_int,
            phar_globals.orig_fileinode,
            execute_data,
            return_value,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_phar_filesize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if !phar_globals.intercepted {
        phar_globals
            .orig_filesize
            .expect("non-null function pointer")(execute_data, return_value);
    } else {
        let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut filename_len: size_t = 0;
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"p\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut filename,
            &raw mut filename_len,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        phar_file_stat(
            filename,
            filename_len,
            2 as ::core::ffi::c_int,
            phar_globals.orig_filesize,
            execute_data,
            return_value,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_phar_fileowner(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if !phar_globals.intercepted {
        phar_globals
            .orig_fileowner
            .expect("non-null function pointer")(execute_data, return_value);
    } else {
        let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut filename_len: size_t = 0;
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"p\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut filename,
            &raw mut filename_len,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        phar_file_stat(
            filename,
            filename_len,
            3 as ::core::ffi::c_int,
            phar_globals.orig_fileowner,
            execute_data,
            return_value,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_phar_filegroup(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if !phar_globals.intercepted {
        phar_globals
            .orig_filegroup
            .expect("non-null function pointer")(execute_data, return_value);
    } else {
        let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut filename_len: size_t = 0;
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"p\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut filename,
            &raw mut filename_len,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        phar_file_stat(
            filename,
            filename_len,
            4 as ::core::ffi::c_int,
            phar_globals.orig_filegroup,
            execute_data,
            return_value,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_phar_fileatime(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if !phar_globals.intercepted {
        phar_globals
            .orig_fileatime
            .expect("non-null function pointer")(execute_data, return_value);
    } else {
        let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut filename_len: size_t = 0;
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"p\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut filename,
            &raw mut filename_len,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        phar_file_stat(
            filename,
            filename_len,
            5 as ::core::ffi::c_int,
            phar_globals.orig_fileatime,
            execute_data,
            return_value,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_phar_filemtime(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if !phar_globals.intercepted {
        phar_globals
            .orig_filemtime
            .expect("non-null function pointer")(execute_data, return_value);
    } else {
        let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut filename_len: size_t = 0;
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"p\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut filename,
            &raw mut filename_len,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        phar_file_stat(
            filename,
            filename_len,
            6 as ::core::ffi::c_int,
            phar_globals.orig_filemtime,
            execute_data,
            return_value,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_phar_filectime(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if !phar_globals.intercepted {
        phar_globals
            .orig_filectime
            .expect("non-null function pointer")(execute_data, return_value);
    } else {
        let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut filename_len: size_t = 0;
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"p\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut filename,
            &raw mut filename_len,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        phar_file_stat(
            filename,
            filename_len,
            7 as ::core::ffi::c_int,
            phar_globals.orig_filectime,
            execute_data,
            return_value,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_phar_filetype(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if !phar_globals.intercepted {
        phar_globals
            .orig_filetype
            .expect("non-null function pointer")(execute_data, return_value);
    } else {
        let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut filename_len: size_t = 0;
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"p\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut filename,
            &raw mut filename_len,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        phar_file_stat(
            filename,
            filename_len,
            8 as ::core::ffi::c_int,
            phar_globals.orig_filetype,
            execute_data,
            return_value,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_phar_is_writable(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if !phar_globals.intercepted {
        phar_globals
            .orig_is_writable
            .expect("non-null function pointer")(execute_data, return_value);
    } else {
        let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut filename_len: size_t = 0;
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"p\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut filename,
            &raw mut filename_len,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        phar_file_stat(
            filename,
            filename_len,
            9 as ::core::ffi::c_int,
            phar_globals.orig_is_writable,
            execute_data,
            return_value,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_phar_is_readable(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if !phar_globals.intercepted {
        phar_globals
            .orig_is_readable
            .expect("non-null function pointer")(execute_data, return_value);
    } else {
        let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut filename_len: size_t = 0;
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"p\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut filename,
            &raw mut filename_len,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        phar_file_stat(
            filename,
            filename_len,
            10 as ::core::ffi::c_int,
            phar_globals.orig_is_readable,
            execute_data,
            return_value,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_phar_is_executable(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if !phar_globals.intercepted {
        phar_globals
            .orig_is_executable
            .expect("non-null function pointer")(execute_data, return_value);
    } else {
        let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut filename_len: size_t = 0;
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"p\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut filename,
            &raw mut filename_len,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        phar_file_stat(
            filename,
            filename_len,
            11 as ::core::ffi::c_int,
            phar_globals.orig_is_executable,
            execute_data,
            return_value,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_phar_file_exists(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if !phar_globals.intercepted {
        phar_globals
            .orig_file_exists
            .expect("non-null function pointer")(execute_data, return_value);
    } else {
        let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut filename_len: size_t = 0;
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"p\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut filename,
            &raw mut filename_len,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        phar_file_stat(
            filename,
            filename_len,
            15 as ::core::ffi::c_int,
            phar_globals.orig_file_exists,
            execute_data,
            return_value,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_phar_is_dir(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if !phar_globals.intercepted {
        phar_globals
            .orig_is_dir
            .expect("non-null function pointer")(execute_data, return_value);
    } else {
        let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut filename_len: size_t = 0;
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"p\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut filename,
            &raw mut filename_len,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        phar_file_stat(
            filename,
            filename_len,
            13 as ::core::ffi::c_int,
            phar_globals.orig_is_dir,
            execute_data,
            return_value,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_phar_is_file(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename_len: size_t = 0;
    if phar_globals.intercepted {
        if !(php_zend_type_core::flags_are_clear(phar_globals.phar_fname_map.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t)
            && zend_hash_num_elements(&raw mut phar_globals.phar_fname_map) == 0
            && !(php_zend_type_core::flags_are_clear(cached_phars.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t)))
        {
            if !(zend_parse_parameters_ex(
                ZEND_PARSE_PARAMS_QUIET,
                (*execute_data).This.u2.num_args,
                b"p\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut filename,
                &raw mut filename_len,
            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
            {
                if !(*filename.offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int == '/' as i32)
                    && strstr(
                            filename,
                            b"://\0" as *const u8 as *const ::core::ffi::c_char,
                        )
                        .is_null()
                {
                    let mut arch: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut entry: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut arch_len: size_t = 0;
                    let mut entry_len: size_t = 0;
                    let mut fname: *mut zend_string = zend_get_executed_filename_ex();
                    if !(php_zend_type_core::ptr_is_absent(fname.is_null())
                        || !zend_string_starts_with_cstr_ci(
                            fname,
                            b"phar://\0" as *const u8 as *const ::core::ffi::c_char,
                            strlen(
                                b"phar://\0" as *const u8 as *const ::core::ffi::c_char,
                            ),
                        ))
                    {
                        if SUCCESS as ::core::ffi::c_int
                            == phar_split_fname(
                                &raw mut (*fname).val as *mut ::core::ffi::c_char,
                                (*fname).len,
                                &raw mut arch,
                                &raw mut arch_len,
                                &raw mut entry,
                                &raw mut entry_len,
                                2 as ::core::ffi::c_int,
                                0 as ::core::ffi::c_int,
                            ) as ::core::ffi::c_int
                        {
                            let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<
                                phar_archive_data,
                            >();
                            _efree(entry as *mut ::core::ffi::c_void);
                            entry = filename;
                            entry_len = filename_len;
                            if SUCCESS as ::core::ffi::c_int
                                == phar_get_archive(
                                    &raw mut phar,
                                    arch,
                                    arch_len,
                                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                    0 as size_t,
                                    ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                                ) as ::core::ffi::c_int
                            {
                                let mut etemp: *mut phar_entry_info = ::core::ptr::null_mut::<
                                    phar_entry_info,
                                >();
                                entry = phar_fix_filepath(
                                    _estrndup(entry, entry_len),
                                    &raw mut entry_len,
                                    1 as ::core::ffi::c_int,
                                );
                                let mut current_block_11: u64;
                                if *entry.offset(0 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_int == '/' as i32
                                {
                                    etemp = zend_hash_str_find_ptr(
                                        &raw mut (*phar).manifest,
                                        entry.offset(1 as ::core::ffi::c_int as isize),
                                        entry_len.wrapping_sub(1 as size_t),
                                    ) as *mut phar_entry_info;
                                    if php_zend_type_core::ptr_is_present(etemp.is_null()) {
                                        current_block_11 = 1973840357316000173;
                                    } else {
                                        current_block_11 = 5634871135123216486;
                                    }
                                } else {
                                    etemp = zend_hash_str_find_ptr(
                                        &raw mut (*phar).manifest,
                                        entry,
                                        entry_len,
                                    ) as *mut phar_entry_info;
                                    if php_zend_type_core::ptr_is_present(etemp.is_null()) {
                                        current_block_11 = 1973840357316000173;
                                    } else {
                                        current_block_11 = 5634871135123216486;
                                    }
                                }
                                match current_block_11 {
                                    5634871135123216486 => {}
                                    _ => {
                                        _efree(entry as *mut ::core::ffi::c_void);
                                        _efree(arch as *mut ::core::ffi::c_void);
                                        (*return_value).u1.type_info = (if (*etemp).is_dir() == 0 {
                                            IS_TRUE
                                        } else {
                                            IS_FALSE
                                        }) as uint32_t;
                                        return;
                                    }
                                }
                            }
                            if entry != filename {
                                _efree(entry as *mut ::core::ffi::c_void);
                            }
                            _efree(arch as *mut ::core::ffi::c_void);
                            (*return_value).u1.type_info = IS_FALSE as uint32_t;
                            return;
                        }
                    }
                }
            }
        }
    }
    phar_globals
        .orig_is_file
        .expect("non-null function pointer")(execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zif_phar_is_link(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename_len: size_t = 0;
    if phar_globals.intercepted {
        if !(php_zend_type_core::flags_are_clear(phar_globals.phar_fname_map.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t)
            && zend_hash_num_elements(&raw mut phar_globals.phar_fname_map) == 0
            && !(php_zend_type_core::flags_are_clear(cached_phars.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t)))
        {
            if !(zend_parse_parameters_ex(
                ZEND_PARSE_PARAMS_QUIET,
                (*execute_data).This.u2.num_args,
                b"p\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut filename,
                &raw mut filename_len,
            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
            {
                if !(*filename.offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int == '/' as i32)
                    && strstr(
                            filename,
                            b"://\0" as *const u8 as *const ::core::ffi::c_char,
                        )
                        .is_null()
                {
                    let mut arch: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut entry: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut arch_len: size_t = 0;
                    let mut entry_len: size_t = 0;
                    let mut fname: *mut zend_string = zend_get_executed_filename_ex();
                    if !(php_zend_type_core::ptr_is_absent(fname.is_null())
                        || !zend_string_starts_with_cstr_ci(
                            fname,
                            b"phar://\0" as *const u8 as *const ::core::ffi::c_char,
                            strlen(
                                b"phar://\0" as *const u8 as *const ::core::ffi::c_char,
                            ),
                        ))
                    {
                        if SUCCESS as ::core::ffi::c_int
                            == phar_split_fname(
                                &raw mut (*fname).val as *mut ::core::ffi::c_char,
                                (*fname).len,
                                &raw mut arch,
                                &raw mut arch_len,
                                &raw mut entry,
                                &raw mut entry_len,
                                2 as ::core::ffi::c_int,
                                0 as ::core::ffi::c_int,
                            ) as ::core::ffi::c_int
                        {
                            let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<
                                phar_archive_data,
                            >();
                            _efree(entry as *mut ::core::ffi::c_void);
                            entry = filename;
                            entry_len = filename_len;
                            if SUCCESS as ::core::ffi::c_int
                                == phar_get_archive(
                                    &raw mut phar,
                                    arch,
                                    arch_len,
                                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                    0 as size_t,
                                    ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                                ) as ::core::ffi::c_int
                            {
                                let mut etemp: *mut phar_entry_info = ::core::ptr::null_mut::<
                                    phar_entry_info,
                                >();
                                entry = phar_fix_filepath(
                                    _estrndup(entry, entry_len),
                                    &raw mut entry_len,
                                    1 as ::core::ffi::c_int,
                                );
                                let mut current_block_11: u64;
                                if *entry.offset(0 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_int == '/' as i32
                                {
                                    etemp = zend_hash_str_find_ptr(
                                        &raw mut (*phar).manifest,
                                        entry.offset(1 as ::core::ffi::c_int as isize),
                                        entry_len.wrapping_sub(1 as size_t),
                                    ) as *mut phar_entry_info;
                                    if php_zend_type_core::ptr_is_present(etemp.is_null()) {
                                        current_block_11 = 547654403660372041;
                                    } else {
                                        current_block_11 = 5634871135123216486;
                                    }
                                } else {
                                    etemp = zend_hash_str_find_ptr(
                                        &raw mut (*phar).manifest,
                                        entry,
                                        entry_len,
                                    ) as *mut phar_entry_info;
                                    if php_zend_type_core::ptr_is_present(etemp.is_null()) {
                                        current_block_11 = 547654403660372041;
                                    } else {
                                        current_block_11 = 5634871135123216486;
                                    }
                                }
                                match current_block_11 {
                                    5634871135123216486 => {}
                                    _ => {
                                        _efree(entry as *mut ::core::ffi::c_void);
                                        _efree(arch as *mut ::core::ffi::c_void);
                                        (*return_value).u1.type_info = (if php_zend_type_core::ptr_is_present((*etemp).link.is_null())
                                        {
                                            IS_TRUE
                                        } else {
                                            IS_FALSE
                                        }) as uint32_t;
                                        return;
                                    }
                                }
                            }
                            _efree(entry as *mut ::core::ffi::c_void);
                            _efree(arch as *mut ::core::ffi::c_void);
                            (*return_value).u1.type_info = IS_FALSE as uint32_t;
                            return;
                        }
                    }
                }
            }
        }
    }
    phar_globals
        .orig_is_link
        .expect("non-null function pointer")(execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zif_phar_lstat(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if !phar_globals.intercepted {
        phar_globals
            .orig_lstat
            .expect("non-null function pointer")(execute_data, return_value);
    } else {
        let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut filename_len: size_t = 0;
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"p\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut filename,
            &raw mut filename_len,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        phar_file_stat(
            filename,
            filename_len,
            16 as ::core::ffi::c_int,
            phar_globals.orig_lstat,
            execute_data,
            return_value,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_phar_stat(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if !phar_globals.intercepted {
        phar_globals
            .orig_stat
            .expect("non-null function pointer")(execute_data, return_value);
    } else {
        let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut filename_len: size_t = 0;
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"p\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut filename,
            &raw mut filename_len,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        phar_file_stat(
            filename,
            filename_len,
            17 as ::core::ffi::c_int,
            phar_globals.orig_stat,
            execute_data,
            return_value,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn phar_intercept_functions() {
    if !phar_globals.request_init {
        phar_globals.cwd = ::core::ptr::null_mut::<::core::ffi::c_char>();
        phar_globals.cwd_len = 0 as uint32_t;
    }
    phar_globals.intercepted = 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn phar_release_functions() {
    phar_globals.intercepted = 0 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn phar_intercept_functions_init() {
    let mut orig: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    phar_globals.orig_fopen = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"fopen\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_fopen = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_fopen
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.orig_file_get_contents = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"file_get_contents\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_file_get_contents = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_file_get_contents
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.orig_is_file = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"is_file\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_is_file = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_is_file
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.orig_is_link = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"is_link\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_is_link = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_is_link
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.orig_is_dir = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"is_dir\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_is_dir = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_is_dir
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.orig_opendir = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"opendir\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_opendir = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_opendir
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.orig_file_exists = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"file_exists\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_file_exists = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_file_exists
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.orig_fileperms = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"fileperms\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_fileperms = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_fileperms
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.orig_fileinode = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"fileinode\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_fileinode = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_fileinode
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.orig_filesize = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"filesize\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_filesize = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_filesize
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.orig_fileowner = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"fileowner\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_fileowner = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_fileowner
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.orig_filegroup = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"filegroup\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_filegroup = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_filegroup
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.orig_fileatime = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"fileatime\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_fileatime = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_fileatime
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.orig_filemtime = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"filemtime\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_filemtime = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_filemtime
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.orig_filectime = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"filectime\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_filectime = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_filectime
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.orig_filetype = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"filetype\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_filetype = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_filetype
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.orig_is_writable = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"is_writable\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_is_writable = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_is_writable
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.orig_is_readable = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"is_readable\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_is_readable = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_is_readable
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.orig_is_executable = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"is_executable\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_is_executable = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_is_executable
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.orig_lstat = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"lstat\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_lstat = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_lstat
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.orig_stat = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"stat\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_stat = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_stat
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.orig_readfile = None;
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"readfile\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        phar_globals.orig_readfile = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_phar_readfile
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    phar_globals.intercepted = 0 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn phar_intercept_functions_shutdown() {
    let mut orig: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    if phar_globals.orig_fopen.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"fopen\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_fopen;
    }
    phar_globals.orig_fopen = None;
    if phar_globals.orig_file_get_contents.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"file_get_contents\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_file_get_contents;
    }
    phar_globals.orig_file_get_contents = None;
    if phar_globals.orig_is_file.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"is_file\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_is_file;
    }
    phar_globals.orig_is_file = None;
    if phar_globals.orig_is_link.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"is_link\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_is_link;
    }
    phar_globals.orig_is_link = None;
    if phar_globals.orig_is_dir.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"is_dir\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_is_dir;
    }
    phar_globals.orig_is_dir = None;
    if phar_globals.orig_opendir.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"opendir\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_opendir;
    }
    phar_globals.orig_opendir = None;
    if phar_globals.orig_file_exists.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"file_exists\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_file_exists;
    }
    phar_globals.orig_file_exists = None;
    if phar_globals.orig_fileperms.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"fileperms\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_fileperms;
    }
    phar_globals.orig_fileperms = None;
    if phar_globals.orig_fileinode.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"fileinode\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_fileinode;
    }
    phar_globals.orig_fileinode = None;
    if phar_globals.orig_filesize.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"filesize\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_filesize;
    }
    phar_globals.orig_filesize = None;
    if phar_globals.orig_fileowner.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"fileowner\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_fileowner;
    }
    phar_globals.orig_fileowner = None;
    if phar_globals.orig_filegroup.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"filegroup\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_filegroup;
    }
    phar_globals.orig_filegroup = None;
    if phar_globals.orig_fileatime.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"fileatime\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_fileatime;
    }
    phar_globals.orig_fileatime = None;
    if phar_globals.orig_filemtime.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"filemtime\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_filemtime;
    }
    phar_globals.orig_filemtime = None;
    if phar_globals.orig_filectime.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"filectime\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_filectime;
    }
    phar_globals.orig_filectime = None;
    if phar_globals.orig_filetype.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"filetype\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_filetype;
    }
    phar_globals.orig_filetype = None;
    if phar_globals.orig_is_writable.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"is_writable\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_is_writable;
    }
    phar_globals.orig_is_writable = None;
    if phar_globals.orig_is_readable.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"is_readable\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_is_readable;
    }
    phar_globals.orig_is_readable = None;
    if phar_globals.orig_is_executable.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"is_executable\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_is_executable;
    }
    phar_globals.orig_is_executable = None;
    if phar_globals.orig_lstat.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"lstat\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_lstat;
    }
    phar_globals.orig_lstat = None;
    if phar_globals.orig_stat.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"stat\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_stat;
    }
    phar_globals.orig_stat = None;
    if phar_globals.orig_readfile.is_some()
        && {
            orig = zend_hash_str_find_ptr(
                compiler_globals.function_table,
                b"readfile\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            php_zend_type_core::ptr_is_present(orig.is_null())
        }
    {
        (*orig).internal_function.handler = phar_globals.orig_readfile;
    }
    phar_globals.orig_readfile = None;
    phar_globals.intercepted = 0 as ::core::ffi::c_int != 0;
}
static mut phar_orig_functions: _phar_orig_functions = _phar_orig_functions {
    orig_fopen: None,
    orig_file_get_contents: None,
    orig_is_file: None,
    orig_is_link: None,
    orig_is_dir: None,
    orig_opendir: None,
    orig_file_exists: None,
    orig_fileperms: None,
    orig_fileinode: None,
    orig_filesize: None,
    orig_fileowner: None,
    orig_filegroup: None,
    orig_fileatime: None,
    orig_filemtime: None,
    orig_filectime: None,
    orig_filetype: None,
    orig_is_writable: None,
    orig_is_readable: None,
    orig_is_executable: None,
    orig_lstat: None,
    orig_readfile: None,
    orig_stat: None,
};
#[no_mangle]
pub unsafe extern "C" fn phar_save_orig_functions() {
    phar_orig_functions.orig_fopen = phar_globals.orig_fopen;
    phar_orig_functions.orig_file_get_contents = phar_globals.orig_file_get_contents;
    phar_orig_functions.orig_is_file = phar_globals.orig_is_file;
    phar_orig_functions.orig_is_link = phar_globals.orig_is_link;
    phar_orig_functions.orig_is_dir = phar_globals.orig_is_dir;
    phar_orig_functions.orig_opendir = phar_globals.orig_opendir;
    phar_orig_functions.orig_file_exists = phar_globals.orig_file_exists;
    phar_orig_functions.orig_fileperms = phar_globals.orig_fileperms;
    phar_orig_functions.orig_fileinode = phar_globals.orig_fileinode;
    phar_orig_functions.orig_filesize = phar_globals.orig_filesize;
    phar_orig_functions.orig_fileowner = phar_globals.orig_fileowner;
    phar_orig_functions.orig_filegroup = phar_globals.orig_filegroup;
    phar_orig_functions.orig_fileatime = phar_globals.orig_fileatime;
    phar_orig_functions.orig_filemtime = phar_globals.orig_filemtime;
    phar_orig_functions.orig_filectime = phar_globals.orig_filectime;
    phar_orig_functions.orig_filetype = phar_globals.orig_filetype;
    phar_orig_functions.orig_is_writable = phar_globals.orig_is_writable;
    phar_orig_functions.orig_is_readable = phar_globals.orig_is_readable;
    phar_orig_functions.orig_is_executable = phar_globals.orig_is_executable;
    phar_orig_functions.orig_lstat = phar_globals.orig_lstat;
    phar_orig_functions.orig_readfile = phar_globals.orig_readfile;
    phar_orig_functions.orig_stat = phar_globals.orig_stat;
}
#[no_mangle]
pub unsafe extern "C" fn phar_restore_orig_functions() {
    phar_globals.orig_fopen = phar_orig_functions.orig_fopen;
    phar_globals.orig_file_get_contents = phar_orig_functions.orig_file_get_contents;
    phar_globals.orig_is_file = phar_orig_functions.orig_is_file;
    phar_globals.orig_is_link = phar_orig_functions.orig_is_link;
    phar_globals.orig_is_dir = phar_orig_functions.orig_is_dir;
    phar_globals.orig_opendir = phar_orig_functions.orig_opendir;
    phar_globals.orig_file_exists = phar_orig_functions.orig_file_exists;
    phar_globals.orig_fileperms = phar_orig_functions.orig_fileperms;
    phar_globals.orig_fileinode = phar_orig_functions.orig_fileinode;
    phar_globals.orig_filesize = phar_orig_functions.orig_filesize;
    phar_globals.orig_fileowner = phar_orig_functions.orig_fileowner;
    phar_globals.orig_filegroup = phar_orig_functions.orig_filegroup;
    phar_globals.orig_fileatime = phar_orig_functions.orig_fileatime;
    phar_globals.orig_filemtime = phar_orig_functions.orig_filemtime;
    phar_globals.orig_filectime = phar_orig_functions.orig_filectime;
    phar_globals.orig_filetype = phar_orig_functions.orig_filetype;
    phar_globals.orig_is_writable = phar_orig_functions.orig_is_writable;
    phar_globals.orig_is_readable = phar_orig_functions.orig_is_readable;
    phar_globals.orig_is_executable = phar_orig_functions.orig_is_executable;
    phar_globals.orig_lstat = phar_orig_functions.orig_lstat;
    phar_globals.orig_readfile = phar_orig_functions.orig_readfile;
    phar_globals.orig_stat = phar_orig_functions.orig_stat;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
pub const __S_IFDIR: ::core::ffi::c_int = 0o40000 as ::core::ffi::c_int;
pub const __S_IFREG: ::core::ffi::c_int = 0o100000 as ::core::ffi::c_int;
pub const __S_IFLNK: ::core::ffi::c_int = 0o120000 as ::core::ffi::c_int;
pub const __S_IREAD: ::core::ffi::c_int = 0o400 as ::core::ffi::c_int;
pub const __S_IWRITE: ::core::ffi::c_int = 0o200 as ::core::ffi::c_int;
pub const __S_IEXEC: ::core::ffi::c_int = 0o100 as ::core::ffi::c_int;
