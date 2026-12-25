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
extern "C" {
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_ini_string(
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        orig: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn zend_is_callable_ex(
        callable: *mut zval,
        object: *mut zend_object,
        check_flags: uint32_t,
        callable_name: *mut *mut zend_string,
        fcc: *mut zend_fcall_info_cache,
        error: *mut *mut ::core::ffi::c_char,
    ) -> bool;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn _call_user_function_impl(
        object: *mut zval,
        function_name: *mut zval,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    ) -> zend_result;
    fn zend_call_function(
        fci: *mut zend_fcall_info,
        fci_cache: *mut zend_fcall_info_cache,
    ) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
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
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn __ctype_toupper_loc() -> *mut *const __int32_t;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn php_hash_fetch_ops(algo: *mut zend_string) -> *const php_hash_ops;
    static mut redis_ce: *mut zend_class_entry;
    fn redis_sock_create(
        type_0: RedisSockType,
        host: *const ::core::ffi::c_char,
        host_len: ::core::ffi::c_int,
        port: ::core::ffi::c_int,
        timeout: ::core::ffi::c_double,
        read_timeout: ::core::ffi::c_double,
        persistent: ::core::ffi::c_int,
        persistent_id: *const ::core::ffi::c_char,
        retry_interval: ::core::ffi::c_long,
    ) -> *mut RedisSock;
    fn redis_sock_server_open(redis_sock: *mut RedisSock) -> ::core::ffi::c_int;
    fn redis_sock_set_auth(
        redis_sock: *mut RedisSock,
        user: *mut zend_string,
        pass: *mut zend_string,
    );
    fn redis_hash_str_find_type(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        keylen: ::core::ffi::c_int,
        type_0: ::core::ffi::c_int,
    ) -> *mut zval;
    fn redis_conf_double(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        keylen: ::core::ffi::c_int,
        dval: *mut ::core::ffi::c_double,
    );
    fn redis_conf_zend_bool(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        keylen: ::core::ffi::c_int,
        bval: *mut zend_bool,
    );
    fn redis_conf_long(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        keylen: ::core::ffi::c_int,
        lval: *mut zend_long,
    );
    fn redis_conf_string(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        keylen: size_t,
        sval: *mut *mut zend_string,
    );
    fn redis_conf_zval(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        keylen: size_t,
        zret: *mut zval,
        copy: ::core::ffi::c_int,
        dtor: ::core::ffi::c_int,
    );
    fn redis_conf_auth(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        keylen: size_t,
        user: *mut *mut zend_string,
        pass: *mut *mut zend_string,
    );
    static mut sapi_module: sapi_module_struct;
    fn PHP_MD5InitArgs(context: *mut PHP_MD5_CTX, args: *mut HashTable);
    fn PHP_MD5Update(
        ctx: *mut PHP_MD5_CTX,
        data: *const ::core::ffi::c_void,
        size: size_t,
    );
    fn PHP_MD5Final(result: *mut ::core::ffi::c_uchar, ctx: *mut PHP_MD5_CTX);
}
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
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
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type size_t = usize;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type ssize_t = isize;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_string {
    pub c: *mut ::core::ffi::c_char,
    pub len: size_t,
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
pub type zend_function_entry = _zend_function_entry;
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
// Hand-written bitfield accessors (round 525, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
pub type zend_bool = bool;
pub type hash_spec_result = ::core::ffi::c_int;
pub const CONTEXT_VALIDATION_FAILURE: hash_spec_result = -2000;
pub const BYTE_OFFSET_POS_ERROR: hash_spec_result = -1000;
pub const WRONG_CONTEXT_SIZE: hash_spec_result = -999;
pub const HASH_SPEC_FAILURE: hash_spec_result = -1;
pub const HASH_SPEC_SUCCESS: hash_spec_result = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_hashcontext_object {
    pub ops: *const php_hash_ops,
    pub context: *mut ::core::ffi::c_void,
    pub options: zend_long,
    pub key: *mut ::core::ffi::c_uchar,
    pub std: zend_object,
}
pub type php_hash_ops = _php_hash_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_hash_ops {
    pub algo: *const ::core::ffi::c_char,
    pub hash_init: php_hash_init_func_t,
    pub hash_update: php_hash_update_func_t,
    pub hash_final: php_hash_final_func_t,
    pub hash_copy: php_hash_copy_func_t,
    pub hash_serialize: php_hash_serialize_func_t,
    pub hash_unserialize: php_hash_unserialize_func_t,
    pub serialize_spec: *const ::core::ffi::c_char,
    pub digest_size: size_t,
    pub block_size: size_t,
    pub context_size: size_t,
    pub is_crypto: [u8; 1],
    pub c2rust_padding: [u8; 7],
    pub context_align: size_t,
}
// Hand-written bitfield accessors (round 525, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_hash_ops {
    pub fn is_crypto(&self) -> u32 {
        ((u8::from_le_bytes(self.is_crypto) >> 0) & 1) as u32
    }
    pub fn set_is_crypto(&mut self, value: u32) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.is_crypto);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_crypto = bits.to_le_bytes();
    }
}
pub type php_hash_unserialize_func_t = Option<
    unsafe extern "C" fn(
        *mut php_hashcontext_object,
        zend_long,
        *const zval,
    ) -> hash_spec_result,
>;
pub type php_hashcontext_object = _php_hashcontext_object;
pub type php_hash_serialize_func_t = Option<
    unsafe extern "C" fn(
        *const php_hashcontext_object,
        *mut zend_long,
        *mut zval,
    ) -> hash_spec_result,
>;
pub type php_hash_copy_func_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
        *mut ::core::ffi::c_void,
    ) -> zend_result,
>;
pub type php_hash_final_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut ::core::ffi::c_void) -> (),
>;
pub type php_hash_update_func_t = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const ::core::ffi::c_uchar,
        size_t,
    ) -> (),
>;
pub type php_hash_init_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut HashTable) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct RedisBackoff {
    pub algorithm: ::core::ffi::c_uint,
    pub base: zend_ulong,
    pub cap: zend_ulong,
    pub previous_backoff: zend_ulong,
}
pub type redis_sock_status = ::core::ffi::c_int;
pub const REDIS_SOCK_STATUS_READY: redis_sock_status = 3;
pub const REDIS_SOCK_STATUS_AUTHENTICATED: redis_sock_status = 2;
pub const REDIS_SOCK_STATUS_CONNECTED: redis_sock_status = 1;
pub const REDIS_SOCK_STATUS_DISCONNECTED: redis_sock_status = 0;
pub const REDIS_SOCK_STATUS_FAILED: redis_sock_status = -1;
pub type redis_serializer = ::core::ffi::c_uint;
pub const REDIS_SERIALIZER_PHPSER: redis_serializer = 5;
pub const REDIS_SERIALIZER_JSON: redis_serializer = 4;
pub const REDIS_SERIALIZER_MSGPACK: redis_serializer = 3;
pub const REDIS_SERIALIZER_IGBINARY: redis_serializer = 2;
pub const REDIS_SERIALIZER_PHP: redis_serializer = 1;
pub const REDIS_SERIALIZER_NONE: redis_serializer = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct RedisHello {
    pub server: *mut zend_string,
    pub version: *mut zend_string,
}
pub type RedisSockType = ::core::ffi::c_uint;
pub const REDIS_SOCK_SESSION: RedisSockType = 4;
pub const REDIS_SOCK_SENTINEL: RedisSockType = 3;
pub const REDIS_SOCK_CLUSTER: RedisSockType = 2;
pub const REDIS_SOCK_ARRAY: RedisSockType = 1;
pub const REDIS_SOCK_STANDALONE: RedisSockType = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct RedisSock {
    pub type_0: RedisSockType,
    pub stream: *mut php_stream,
    pub host: *mut zend_string,
    pub port: ::core::ffi::c_int,
    pub user: *mut zend_string,
    pub pass: *mut zend_string,
    pub context: *mut HashTable,
    pub timeout: ::core::ffi::c_double,
    pub read_timeout: ::core::ffi::c_double,
    pub retry_interval: ::core::ffi::c_long,
    pub max_retries: ::core::ffi::c_int,
    pub backoff: RedisBackoff,
    pub status: redis_sock_status,
    pub persistent: zend_bool,
    pub watching: zend_bool,
    pub persistent_id: *mut zend_string,
    pub subs: [*mut HashTable; 3],
    pub serializer: redis_serializer,
    pub pack_ignore_numbers: zend_bool,
    pub compression: ::core::ffi::c_int,
    pub compression_level: ::core::ffi::c_int,
    pub dbNumber: ::core::ffi::c_long,
    pub prefix: *mut zend_string,
    pub hello: RedisHello,
    pub mode: ::core::ffi::c_short,
    pub reply_callback: *mut fold_item,
    pub reply_callback_count: size_t,
    pub reply_callback_capacity: size_t,
    pub pipeline_cmd: smart_string,
    pub err: *mut zend_string,
    pub scan: ::core::ffi::c_int,
    pub readonly: zend_bool,
    pub reply_literal: zend_bool,
    pub null_mbulk_as_null: zend_bool,
    pub tcp_keepalive: zend_bool,
    pub txBytes: size_t,
    pub rxBytes: size_t,
    pub flags: uint8_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fold_item {
    pub fun: FailableResultCallback,
    pub ctx: RedisCmdCtx,
    pub flags: uint8_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct RedisCmdCtx {
    pub c2rust_unnamed: C2RustUnnamed_15,
    pub dtor: Option<RedisCmdCtxDtor>,
}
pub type RedisCmdCtxDtor = unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ();
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub ptr: *mut ::core::ffi::c_void,
    pub mode: RedisCtxMode,
}
pub type RedisCtxMode = ::core::ffi::c_uint;
pub const REDIS_CTX_HELLO_VERSION: RedisCtxMode = 23;
pub const REDIS_CTX_HELLO_SERVER: RedisCtxMode = 22;
pub const REDIS_CTX_DECODE_JSON: RedisCtxMode = 21;
pub const REDIS_CTX_XAUTOCLAIM: RedisCtxMode = 20;
pub const REDIS_CTX_INCR: RedisCtxMode = 19;
pub const REDIS_CTX_WITHVALUES: RedisCtxMode = 18;
pub const REDIS_CTX_WITHSCORES: RedisCtxMode = 17;
pub const REDIS_CTX_COUNT: RedisCtxMode = 16;
pub const REDIS_CTX_FUNCTION: RedisCtxMode = 15;
pub const REDIS_CTX_COMMAND_INFO: RedisCtxMode = 14;
pub const REDIS_CTX_CLIENT_TRACKINGINFO: RedisCtxMode = 13;
pub const REDIS_CTX_CLIENT_LIST: RedisCtxMode = 12;
pub const REDIS_CTX_CLIENT_INFO: RedisCtxMode = 11;
pub const REDIS_CTX_ACL_LOG: RedisCtxMode = 10;
pub const REDIS_CTX_ACL_GETUSER: RedisCtxMode = 9;
pub const REDIS_CTX_VARIANT_STRINGS: RedisCtxMode = 8;
pub const REDIS_CTX_ZIPPED_INT: RedisCtxMode = 7;
pub const REDIS_CTX_ZIPPED_RAW: RedisCtxMode = 6;
pub const REDIS_CTX_MULTIBULK_RAW: RedisCtxMode = 5;
pub const REDIS_CTX_VARIANT: RedisCtxMode = 4;
pub const REDIS_CTX_LONG: RedisCtxMode = 3;
pub const REDIS_CTX_STRING: RedisCtxMode = 2;
pub const REDIS_CTX_BOOL: RedisCtxMode = 1;
pub const REDIS_CTX_DEFAULT: RedisCtxMode = 0;
pub type FailableResultCallback = Option<
    unsafe extern "C" fn(
        *mut zend_execute_data,
        *mut zval,
        *mut RedisSock,
        *mut zval,
        RedisCmdCtx,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct redis_object {
    pub sock: *mut RedisSock,
    pub std: zend_object,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ContinuumPoint {
    pub value: uint32_t,
    pub index: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Continuum {
    pub nb_points: size_t,
    pub points: *mut ContinuumPoint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct RedisArray_ {
    pub count: ::core::ffi::c_int,
    pub hosts: *mut *mut zend_string,
    pub redis: *mut zval,
    pub z_multi_exec: *mut zval,
    pub index: zend_bool,
    pub auto_rehash: zend_bool,
    pub pconnect: zend_bool,
    pub z_fun: zval,
    pub z_dist: zval,
    pub algorithm: *mut zend_string,
    pub pure_cmds: *mut HashTable,
    pub connect_timeout: ::core::ffi::c_double,
    pub read_timeout: ::core::ffi::c_double,
    pub continuum: *mut Continuum,
    pub prev: *mut RedisArray_,
}
pub type RedisArray = RedisArray_;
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
pub type sapi_module_struct = _sapi_module_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_module_struct {
    pub name: *mut ::core::ffi::c_char,
    pub pretty_name: *mut ::core::ffi::c_char,
    pub startup: Option<
        unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int,
    >,
    pub shutdown: Option<
        unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int,
    >,
    pub activate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub deactivate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub ub_write: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
    >,
    pub flush: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub get_stat: Option<unsafe extern "C" fn() -> *mut zend_stat_t>,
    pub getenv: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            size_t,
        ) -> *mut ::core::ffi::c_char,
    >,
    pub sapi_error: Option<
        unsafe extern "C" fn(::core::ffi::c_int, *const ::core::ffi::c_char, ...) -> (),
    >,
    pub header_handler: Option<
        unsafe extern "C" fn(
            *mut sapi_header_struct,
            sapi_header_op_enum,
            *mut sapi_headers_struct,
        ) -> ::core::ffi::c_int,
    >,
    pub send_headers: Option<
        unsafe extern "C" fn(*mut sapi_headers_struct) -> ::core::ffi::c_int,
    >,
    pub send_header: Option<
        unsafe extern "C" fn(*mut sapi_header_struct, *mut ::core::ffi::c_void) -> (),
    >,
    pub read_post: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_char, size_t) -> size_t,
    >,
    pub read_cookies: Option<unsafe extern "C" fn() -> *mut ::core::ffi::c_char>,
    pub register_server_variables: Option<unsafe extern "C" fn(*mut zval) -> ()>,
    pub log_message: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, ::core::ffi::c_int) -> (),
    >,
    pub get_request_time: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_double) -> zend_result,
    >,
    pub terminate_process: Option<unsafe extern "C" fn() -> ()>,
    pub php_ini_path_override: *mut ::core::ffi::c_char,
    pub default_post_reader: Option<unsafe extern "C" fn() -> ()>,
    pub treat_data: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut ::core::ffi::c_char,
            *mut zval,
        ) -> (),
    >,
    pub executable_location: *mut ::core::ffi::c_char,
    pub php_ini_ignore: ::core::ffi::c_int,
    pub php_ini_ignore_cwd: ::core::ffi::c_int,
    pub get_fd: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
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
pub union C2RustUnnamed_16 {
    pub align: ::core::ffi::c_double,
    pub buf: [::core::ffi::c_uchar; 256],
}
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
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
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
    }
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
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
unsafe extern "C" fn zval_get_string(mut op: *mut zval) -> *mut zend_string {
    return if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_string_copy((*op).value.str_0 as *mut zend_string) as *mut zend_string
    } else {
        zval_get_string_func(op)
    };
}
#[inline]
unsafe extern "C" fn toupper(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if __c >= -(128 as ::core::ffi::c_int) && __c < 256 as ::core::ffi::c_int {
        *(*__ctype_toupper_loc()).offset(__c as isize) as ::core::ffi::c_int
    } else {
        __c
    };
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
#[inline(always)]
unsafe extern "C" fn redis_hash_fetch_ops(
    mut zstr: *mut zend_string,
) -> *const php_hash_ops {
    return php_hash_fetch_ops(zstr);
}
#[inline(always)]
unsafe extern "C" fn phpredis_zval_object(mut zv: *mut zval) -> *mut zend_object {
    return (*zv).value.obj as *mut zend_object;
}
pub const REDIS_STRING: ::core::ffi::c_long = 1 as ::core::ffi::c_long;
pub const REDIS_SET: ::core::ffi::c_long = 2 as ::core::ffi::c_long;
pub const REDIS_LIST: ::core::ffi::c_long = 3 as ::core::ffi::c_long;
pub const REDIS_ZSET: ::core::ffi::c_long = 4 as ::core::ffi::c_long;
pub const REDIS_HASH: ::core::ffi::c_long = 5 as ::core::ffi::c_long;
pub const MULTI: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PIPELINE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn redis_strncmp(
    mut s1: *const ::core::ffi::c_char,
    mut s2: *const ::core::ffi::c_char,
    mut n: size_t,
) -> ::core::ffi::c_int {
    return strncmp(s1, s2, n);
}
unsafe extern "C" fn ra_load_hosts(
    mut ra: *mut RedisArray,
    mut hosts: *mut HashTable,
    mut user: *mut zend_string,
    mut pass: *mut zend_string,
    mut retry_interval: ::core::ffi::c_long,
    mut b_lazy_connect: zend_bool,
) -> *mut RedisArray {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut host_len: ::core::ffi::c_int = 0;
    let mut host: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut port: ::core::ffi::c_short = 0;
    let mut zpData: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut redis: *mut redis_object = ::core::ptr::null_mut::<redis_object>();
    let mut __ht: *const HashTable = hosts;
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
            zpData = _z;
            if zval_get_type(zpData) as ::core::ffi::c_int != IS_STRING {
                return ::core::ptr::null_mut::<RedisArray>();
            }
            host = &raw mut (*(*zpData).value.str_0).val as *mut ::core::ffi::c_char;
            host_len = (*(*zpData).value.str_0).len as ::core::ffi::c_int;
            let ref mut fresh1 = *(*ra).hosts.offset(i as isize);
            *fresh1 = zend_string_init(
                host,
                host_len as size_t,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            port = 6379 as ::core::ffi::c_short;
            p = strrchr(host, ':' as i32);
            if php_zend_type_core::ptr_is_present(p.is_null()) {
                host_len = p.offset_from(host) as ::core::ffi::c_long
                    as ::core::ffi::c_int;
                port = atoi(p.offset(1 as ::core::ffi::c_int as isize))
                    as ::core::ffi::c_short;
            } else if !strchr(host, '/' as i32).is_null() {
                port = -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
            }
            object_init_ex((*ra).redis.offset(i as isize) as *mut zval, redis_ce);
            redis = (phpredis_zval_object((*ra).redis.offset(i as isize) as *mut zval)
                as *mut ::core::ffi::c_char)
                .offset(-(8 as ::core::ffi::c_ulong as isize)) as *mut redis_object;
            (*redis).sock = redis_sock_create(
                REDIS_SOCK_ARRAY,
                host,
                host_len,
                port as ::core::ffi::c_int,
                (*ra).connect_timeout,
                (*ra).read_timeout,
                (*ra).pconnect as ::core::ffi::c_int,
                ::core::ptr::null::<::core::ffi::c_char>(),
                retry_interval,
            );
            redis_sock_set_auth((*redis).sock, user, pass);
            if !b_lazy_connect {
                if redis_sock_server_open((*redis).sock) < 0 as ::core::ffi::c_int {
                    i += 1;
                    (*ra).count = i;
                    return ::core::ptr::null_mut::<RedisArray>();
                }
            }
            i += 1;
            (*ra).count = i;
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    return ra;
}
#[no_mangle]
pub unsafe extern "C" fn ra_init_function_table(mut ra: *mut RedisArray) {
    (*ra).pure_cmds = (if 0 != 0 {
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
    _zend_hash_init((*ra).pure_cmds, 0 as uint32_t, None, 0 as ::core::ffi::c_int != 0);
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"BITRANGEINTARRAY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"EXISTS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"GET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"GETBIT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"GETRANGE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"HEXISTS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"HGET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"HGETALL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"HKEYS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"HLEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"HMGET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"HVALS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"LINDEX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"LLEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"LRANGE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"OBJECT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"SCARD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"SDIFF\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"SINTER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"SISMEMBER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"SMEMBERS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"SRANDMEMBER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"STRLEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"SUNION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"TYPE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"ZCARD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"ZCOUNT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"ZRANGE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"ZRANK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"ZREVRANGE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"ZREVRANGEBYSCORE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"ZREVRANK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_hash_str_add_empty_element(
        (*ra).pure_cmds,
        b"ZSCORE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
}
unsafe extern "C" fn ra_find_name(
    mut name: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut ini_names: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut next: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    ini_names = zend_ini_string(
        b"redis.arrays.names\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    p = ini_names;
    while php_zend_type_core::ptr_is_present(p.is_null()) {
        next = strchr(p, ',' as i32);
        if php_zend_type_core::ptr_is_present(next.is_null()) {
            if redis_strncmp(
                p,
                name,
                next.offset_from(p) as ::core::ffi::c_long as size_t,
            ) == 0 as ::core::ffi::c_int
            {
                return 1 as ::core::ffi::c_int;
            }
            p = next.offset(1 as ::core::ffi::c_int as isize);
        } else {
            if strcmp(p, name) == 0 as ::core::ffi::c_int {
                return 1 as ::core::ffi::c_int;
            }
            break;
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ra_load_array(
    mut name: *const ::core::ffi::c_char,
) -> *mut RedisArray {
    let mut z_data: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_fun: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_dist: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_params_hosts: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_params_prev: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    let mut algorithm: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut user: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut pass: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut b_index: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut b_autorehash: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut b_pconnect: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut consistent: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut l_retry_interval: zend_long = 0 as zend_long;
    let mut b_lazy_connect: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut d_connect_timeout: ::core::ffi::c_double = 0 as ::core::ffi::c_int
        as ::core::ffi::c_double;
    let mut read_timeout: ::core::ffi::c_double = 0.0f64;
    let mut hHosts: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut hPrev: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut name_len: size_t = strlen(name);
    let mut iptr: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    if ra_find_name(name) == 0 {
        return ra;
    }
    z_fun.u1.type_info = IS_NULL as uint32_t;
    z_dist.u1.type_info = IS_NULL as uint32_t;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = &raw mut z_params_hosts;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    iptr = zend_ini_string(
        b"redis.arrays.hosts\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_present(iptr.is_null()) {
        sapi_module
            .treat_data
            .expect(
                "non-null function pointer",
            )(PARSE_STRING, _estrdup(iptr), &raw mut z_params_hosts);
        z_data = redis_hash_str_find_type(
            z_params_hosts.value.arr,
            name,
            name_len as ::core::ffi::c_int,
            IS_ARRAY,
        );
        if php_zend_type_core::ptr_is_present(z_data.is_null()) {
            hHosts = (*z_data).value.arr as *mut HashTable;
        }
    }
    let mut __arr_0: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_0: *mut zval = &raw mut z_params_prev;
    (*__z_0).value.arr = __arr_0 as *mut zend_array;
    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
    iptr = zend_ini_string(
        b"redis.arrays.previous\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_present(iptr.is_null()) {
        sapi_module
            .treat_data
            .expect(
                "non-null function pointer",
            )(PARSE_STRING, _estrdup(iptr), &raw mut z_params_prev);
        z_data = zend_hash_str_find(z_params_prev.value.arr, name, name_len)
            as *mut zval;
        if php_zend_type_core::ptr_is_present(z_data.is_null()) {
            if zval_get_type(z_data) as ::core::ffi::c_int == IS_ARRAY {
                hPrev = (*z_data).value.arr as *mut HashTable;
            }
        }
    }
    iptr = zend_ini_string(
        b"redis.arrays.functions\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_present(iptr.is_null()) {
        let mut __arr_1: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_1: *mut zval = &raw mut z_tmp;
        (*__z_1).value.arr = __arr_1 as *mut zend_array;
        (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
        sapi_module
            .treat_data
            .expect(
                "non-null function pointer",
            )(PARSE_STRING, _estrdup(iptr), &raw mut z_tmp);
        redis_conf_zval(
            z_tmp.value.arr as *mut HashTable,
            name,
            name_len,
            &raw mut z_fun,
            1 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        zval_ptr_dtor_nogc(&raw mut z_tmp);
    }
    iptr = zend_ini_string(
        b"redis.arrays.distributor\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_present(iptr.is_null()) {
        let mut __arr_2: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_2: *mut zval = &raw mut z_tmp;
        (*__z_2).value.arr = __arr_2 as *mut zend_array;
        (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
        sapi_module
            .treat_data
            .expect(
                "non-null function pointer",
            )(PARSE_STRING, _estrdup(iptr), &raw mut z_tmp);
        redis_conf_zval(
            z_tmp.value.arr as *mut HashTable,
            name,
            name_len,
            &raw mut z_dist,
            1 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        zval_ptr_dtor_nogc(&raw mut z_tmp);
    }
    iptr = zend_ini_string(
        b"redis.arrays.algorithm\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_present(iptr.is_null()) {
        let mut __arr_3: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_3: *mut zval = &raw mut z_tmp;
        (*__z_3).value.arr = __arr_3 as *mut zend_array;
        (*__z_3).u1.type_info = IS_ARRAY_EX as uint32_t;
        sapi_module
            .treat_data
            .expect(
                "non-null function pointer",
            )(PARSE_STRING, _estrdup(iptr), &raw mut z_tmp);
        redis_conf_string(z_tmp.value.arr, name, name_len, &raw mut algorithm);
        zval_ptr_dtor_nogc(&raw mut z_tmp);
    }
    iptr = zend_ini_string(
        b"redis.arrays.index\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_present(iptr.is_null()) {
        let mut __arr_4: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_4: *mut zval = &raw mut z_tmp;
        (*__z_4).value.arr = __arr_4 as *mut zend_array;
        (*__z_4).u1.type_info = IS_ARRAY_EX as uint32_t;
        sapi_module
            .treat_data
            .expect(
                "non-null function pointer",
            )(PARSE_STRING, _estrdup(iptr), &raw mut z_tmp);
        redis_conf_zend_bool(
            z_tmp.value.arr,
            name,
            name_len as ::core::ffi::c_int,
            &raw mut b_index,
        );
        zval_ptr_dtor_nogc(&raw mut z_tmp);
    }
    iptr = zend_ini_string(
        b"redis.arrays.autorehash\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_present(iptr.is_null()) {
        let mut __arr_5: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_5: *mut zval = &raw mut z_tmp;
        (*__z_5).value.arr = __arr_5 as *mut zend_array;
        (*__z_5).u1.type_info = IS_ARRAY_EX as uint32_t;
        sapi_module
            .treat_data
            .expect(
                "non-null function pointer",
            )(PARSE_STRING, _estrdup(iptr), &raw mut z_tmp);
        redis_conf_zend_bool(
            z_tmp.value.arr,
            name,
            name_len as ::core::ffi::c_int,
            &raw mut b_autorehash,
        );
        zval_ptr_dtor_nogc(&raw mut z_tmp);
    }
    iptr = zend_ini_string(
        b"redis.arrays.retryinterval\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_present(iptr.is_null()) {
        let mut __arr_6: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_6: *mut zval = &raw mut z_tmp;
        (*__z_6).value.arr = __arr_6 as *mut zend_array;
        (*__z_6).u1.type_info = IS_ARRAY_EX as uint32_t;
        sapi_module
            .treat_data
            .expect(
                "non-null function pointer",
            )(PARSE_STRING, _estrdup(iptr), &raw mut z_tmp);
        redis_conf_long(
            z_tmp.value.arr,
            name,
            name_len as ::core::ffi::c_int,
            &raw mut l_retry_interval,
        );
        zval_ptr_dtor_nogc(&raw mut z_tmp);
    }
    iptr = zend_ini_string(
        b"redis.arrays.pconnect\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_present(iptr.is_null()) {
        let mut __arr_7: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_7: *mut zval = &raw mut z_tmp;
        (*__z_7).value.arr = __arr_7 as *mut zend_array;
        (*__z_7).u1.type_info = IS_ARRAY_EX as uint32_t;
        sapi_module
            .treat_data
            .expect(
                "non-null function pointer",
            )(PARSE_STRING, _estrdup(iptr), &raw mut z_tmp);
        redis_conf_zend_bool(
            z_tmp.value.arr,
            name,
            name_len as ::core::ffi::c_int,
            &raw mut b_pconnect,
        );
        zval_ptr_dtor_nogc(&raw mut z_tmp);
    }
    iptr = zend_ini_string(
        b"redis.arrays.lazyconnect\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_present(iptr.is_null()) {
        let mut __arr_8: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_8: *mut zval = &raw mut z_tmp;
        (*__z_8).value.arr = __arr_8 as *mut zend_array;
        (*__z_8).u1.type_info = IS_ARRAY_EX as uint32_t;
        sapi_module
            .treat_data
            .expect(
                "non-null function pointer",
            )(PARSE_STRING, _estrdup(iptr), &raw mut z_tmp);
        redis_conf_zend_bool(
            z_tmp.value.arr,
            name,
            name_len as ::core::ffi::c_int,
            &raw mut b_lazy_connect,
        );
        zval_ptr_dtor_nogc(&raw mut z_tmp);
    }
    iptr = zend_ini_string(
        b"redis.arrays.connecttimeout\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_present(iptr.is_null()) {
        let mut __arr_9: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_9: *mut zval = &raw mut z_tmp;
        (*__z_9).value.arr = __arr_9 as *mut zend_array;
        (*__z_9).u1.type_info = IS_ARRAY_EX as uint32_t;
        sapi_module
            .treat_data
            .expect(
                "non-null function pointer",
            )(PARSE_STRING, _estrdup(iptr), &raw mut z_tmp);
        redis_conf_double(
            z_tmp.value.arr,
            name,
            name_len as ::core::ffi::c_int,
            &raw mut d_connect_timeout,
        );
        zval_ptr_dtor_nogc(&raw mut z_tmp);
    }
    iptr = zend_ini_string(
        b"redis.arrays.readtimeout\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_present(iptr.is_null()) {
        let mut __arr_10: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_10: *mut zval = &raw mut z_tmp;
        (*__z_10).value.arr = __arr_10 as *mut zend_array;
        (*__z_10).u1.type_info = IS_ARRAY_EX as uint32_t;
        sapi_module
            .treat_data
            .expect(
                "non-null function pointer",
            )(PARSE_STRING, _estrdup(iptr), &raw mut z_tmp);
        redis_conf_double(
            z_tmp.value.arr,
            name,
            name_len as ::core::ffi::c_int,
            &raw mut read_timeout,
        );
        zval_ptr_dtor_nogc(&raw mut z_tmp);
    }
    iptr = zend_ini_string(
        b"redis.arrays.consistent\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_present(iptr.is_null()) {
        let mut __arr_11: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_11: *mut zval = &raw mut z_tmp;
        (*__z_11).value.arr = __arr_11 as *mut zend_array;
        (*__z_11).u1.type_info = IS_ARRAY_EX as uint32_t;
        sapi_module
            .treat_data
            .expect(
                "non-null function pointer",
            )(PARSE_STRING, _estrdup(iptr), &raw mut z_tmp);
        z_data = zend_hash_str_find(z_tmp.value.arr, name, name_len) as *mut zval;
        if php_zend_type_core::ptr_is_present(z_data.is_null()) {
            consistent = zval_get_type(z_data) as ::core::ffi::c_int == IS_STRING
                && redis_strncmp(
                    &raw mut (*(*z_data).value.str_0).val as *mut ::core::ffi::c_char,
                    b"1\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0 as ::core::ffi::c_int;
        }
        zval_ptr_dtor_nogc(&raw mut z_tmp);
    }
    iptr = zend_ini_string(
        b"redis.arrays.auth\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_present(iptr.is_null()) {
        let mut __arr_12: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_12: *mut zval = &raw mut z_tmp;
        (*__z_12).value.arr = __arr_12 as *mut zend_array;
        (*__z_12).u1.type_info = IS_ARRAY_EX as uint32_t;
        sapi_module
            .treat_data
            .expect(
                "non-null function pointer",
            )(PARSE_STRING, _estrdup(iptr), &raw mut z_tmp);
        redis_conf_auth(z_tmp.value.arr, name, name_len, &raw mut user, &raw mut pass);
        zval_ptr_dtor_nogc(&raw mut z_tmp);
    }
    ra = ra_make_array(
        hHosts,
        &raw mut z_fun,
        &raw mut z_dist,
        hPrev,
        b_index,
        b_pconnect,
        l_retry_interval as ::core::ffi::c_long,
        b_lazy_connect,
        d_connect_timeout,
        read_timeout,
        consistent,
        algorithm,
        user,
        pass,
    );
    if php_zend_type_core::ptr_is_present(ra.is_null()) {
        (*ra).auto_rehash = b_autorehash;
        if php_zend_type_core::ptr_is_present((*ra).prev.is_null()) {
            (*(*ra).prev).auto_rehash = b_autorehash;
        }
    }
    if php_zend_type_core::ptr_is_present(algorithm.is_null()) {
        zend_string_release(algorithm as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present(user.is_null()) {
        zend_string_release(user as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present(pass.is_null()) {
        zend_string_release(pass as *mut zend_string);
    }
    zval_ptr_dtor_nogc(&raw mut z_params_hosts);
    zval_ptr_dtor_nogc(&raw mut z_params_prev);
    zval_ptr_dtor_nogc(&raw mut z_dist);
    zval_ptr_dtor_nogc(&raw mut z_fun);
    return ra;
}
unsafe extern "C" fn ra_points_cmp(
    mut v1: *const ::core::ffi::c_void,
    mut v2: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut p1: *const ContinuumPoint = v1 as *const ContinuumPoint;
    let mut p2: *const ContinuumPoint = v2 as *const ContinuumPoint;
    return if (*p1).value < (*p2).value {
        -(1 as ::core::ffi::c_int)
    } else {
        ((*p1).value > (*p2).value) as ::core::ffi::c_int
    };
}
unsafe extern "C" fn ra_make_continuum(
    mut hosts: *mut *mut zend_string,
    mut nb_hosts: ::core::ffi::c_int,
) -> *mut Continuum {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int = 0;
    let mut idx: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut host: [::core::ffi::c_char; 64] = [0; 64];
    let mut digest: [::core::ffi::c_uchar; 16] = [0; 16];
    let mut ctx: PHP_MD5_CTX = PHP_MD5_CTX {
        lo: 0,
        hi: 0,
        a: 0,
        b: 0,
        c: 0,
        d: 0,
        buffer: [0; 64],
        block: [0; 16],
    };
    let mut c: *mut Continuum = ::core::ptr::null_mut::<Continuum>();
    c = _ecalloc(1 as size_t, ::core::mem::size_of::<Continuum>() as size_t)
        as *mut Continuum;
    (*c).nb_points = (nb_hosts * 160 as ::core::ffi::c_int) as size_t;
    (*c).points = _ecalloc(
        (*c).nb_points,
        ::core::mem::size_of::<ContinuumPoint>() as size_t,
    ) as *mut ContinuumPoint;
    i = 0 as ::core::ffi::c_int;
    while i < nb_hosts {
        j = 0 as ::core::ffi::c_int;
        while j < 40 as ::core::ffi::c_int {
            len = ap_php_snprintf(
                &raw mut host as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 64]>() as size_t,
                b"%.*s-%u\0" as *const u8 as *const ::core::ffi::c_char,
                (**hosts.offset(i as isize)).len as ::core::ffi::c_int,
                &raw mut (**hosts.offset(i as isize)).val as *mut ::core::ffi::c_char,
                j,
            );
            PHP_MD5InitArgs(&raw mut ctx, ::core::ptr::null_mut::<HashTable>());
            PHP_MD5Update(
                &raw mut ctx,
                &raw mut host as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                len as size_t,
            );
            PHP_MD5Final(&raw mut digest as *mut ::core::ffi::c_uchar, &raw mut ctx);
            k = 0 as ::core::ffi::c_int;
            while k < 4 as ::core::ffi::c_int {
                (*(*c).points.offset(idx as isize)).index = i;
                let fresh0 = idx;
                idx = idx + 1;
                (*(*c).points.offset(fresh0 as isize)).value = ((digest[(3
                    as ::core::ffi::c_int + k * 4 as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int) << 24 as ::core::ffi::c_int
                    | (digest[(2 as ::core::ffi::c_int + k * 4 as ::core::ffi::c_int)
                        as usize] as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                    | (digest[(1 as ::core::ffi::c_int + k * 4 as ::core::ffi::c_int)
                        as usize] as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | digest[(k * 4 as ::core::ffi::c_int) as usize]
                        as ::core::ffi::c_int) as uint32_t;
                k += 1;
            }
            j += 1;
        }
        i += 1;
    }
    qsort(
        (*c).points as *mut ::core::ffi::c_void,
        (*c).nb_points,
        ::core::mem::size_of::<ContinuumPoint>() as size_t,
        Some(
            ra_points_cmp
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    return c;
}
#[no_mangle]
pub unsafe extern "C" fn ra_make_array(
    mut hosts: *mut HashTable,
    mut z_fun: *mut zval,
    mut z_dist: *mut zval,
    mut hosts_prev: *mut HashTable,
    mut b_index: zend_bool,
    mut b_pconnect: zend_bool,
    mut retry_interval: ::core::ffi::c_long,
    mut b_lazy_connect: zend_bool,
    mut connect_timeout: ::core::ffi::c_double,
    mut read_timeout: ::core::ffi::c_double,
    mut consistent: zend_bool,
    mut algorithm: *mut zend_string,
    mut user: *mut zend_string,
    mut pass: *mut zend_string,
) -> *mut RedisArray {
    let mut i: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    if php_zend_type_core::ptr_is_absent(hosts.is_null())
        || {
            count = zend_hash_num_elements(hosts) as ::core::ffi::c_int;
            count == 0 as ::core::ffi::c_int
        }
    {
        return ::core::ptr::null_mut::<RedisArray>();
    }
    ra = (if 0 != 0 {
        if ::core::mem::size_of::<RedisArray>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<RedisArray>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<RedisArray>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<RedisArray>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<RedisArray>() as size_t)
    }) as *mut RedisArray;
    (*ra).hosts = _ecalloc(
        count as size_t,
        ::core::mem::size_of::<*mut zend_string>() as size_t,
    ) as *mut *mut zend_string;
    (*ra).redis = _ecalloc(count as size_t, ::core::mem::size_of::<zval>() as size_t)
        as *mut zval;
    (*ra).count = 0 as ::core::ffi::c_int;
    (*ra).z_multi_exec = ::core::ptr::null_mut::<zval>();
    (*ra).index = b_index;
    (*ra).auto_rehash = 0 as ::core::ffi::c_int != 0;
    (*ra).pconnect = b_pconnect;
    (*ra).connect_timeout = connect_timeout;
    (*ra).read_timeout = read_timeout;
    (*ra).continuum = ::core::ptr::null_mut::<Continuum>();
    (*ra).algorithm = ::core::ptr::null_mut::<zend_string>();
    if ra_load_hosts(ra, hosts, user, pass, retry_interval, b_lazy_connect).is_null()
        || php_zend_type_core::value_is_zero((*ra).count)
    {
        i = 0 as ::core::ffi::c_int;
        while i < (*ra).count {
            zval_ptr_dtor_nogc((*ra).redis.offset(i as isize) as *mut zval);
            zend_string_release(*(*ra).hosts.offset(i as isize) as *mut zend_string);
            i += 1;
        }
        _efree((*ra).redis as *mut ::core::ffi::c_void);
        _efree((*ra).hosts as *mut ::core::ffi::c_void);
        _efree(ra as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<RedisArray>();
    }
    (*ra).prev = (if php_zend_type_core::ptr_is_present(hosts_prev.is_null()) {
        ra_make_array(
            hosts_prev,
            z_fun,
            z_dist,
            ::core::ptr::null_mut::<HashTable>(),
            b_index,
            b_pconnect,
            retry_interval,
            b_lazy_connect,
            connect_timeout,
            read_timeout,
            consistent,
            algorithm,
            user,
            pass,
        )
    } else {
        ::core::ptr::null_mut::<RedisArray>()
    }) as *mut RedisArray_;
    ra_init_function_table(ra);
    let mut __z: *mut zval = &raw mut (*ra).z_fun;
    let mut __zv: *mut zval = z_fun;
    if !(zval_get_type(__zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
            let mut _z1: *mut zval = __z;
            let mut _z2: *const zval = __zv;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
        } else {
            let mut _z1_0: *mut zval = __z;
            let mut _z2_0: *const zval = __zv;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
        }
    } else {
        let mut _z1_1: *mut zval = __z;
        let mut _z2_1: *const zval = &raw mut (*(*__zv).value.ref_0).val;
        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
        (*_z1_1).value.counted = _gc_1;
        (*_z1_1).u1.type_info = _t_1;
        if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_1).gc);
        }
        if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
            zval_ptr_dtor(__zv as *mut zval);
        }
    }
    let mut __z_0: *mut zval = &raw mut (*ra).z_dist;
    let mut __zv_0: *mut zval = z_dist;
    if !(zval_get_type(__zv_0) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
            let mut _z1_2: *mut zval = __z_0;
            let mut _z2_2: *const zval = __zv_0;
            let mut _gc_2: *mut zend_refcounted = (*_z2_2).value.counted;
            let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
            (*_z1_2).value.counted = _gc_2;
            (*_z1_2).u1.type_info = _t_2;
            if php_zend_type_core::flags_any_set(_t_2, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc_2).gc);
            }
        } else {
            let mut _z1_3: *mut zval = __z_0;
            let mut _z2_3: *const zval = __zv_0;
            let mut _gc_3: *mut zend_refcounted = (*_z2_3).value.counted;
            let mut _t_3: uint32_t = (*_z2_3).u1.type_info;
            (*_z1_3).value.counted = _gc_3;
            (*_z1_3).u1.type_info = _t_3;
        }
    } else {
        let mut _z1_4: *mut zval = __z_0;
        let mut _z2_4: *const zval = &raw mut (*(*__zv_0).value.ref_0).val;
        let mut _gc_4: *mut zend_refcounted = (*_z2_4).value.counted;
        let mut _t_4: uint32_t = (*_z2_4).u1.type_info;
        (*_z1_4).value.counted = _gc_4;
        (*_z1_4).u1.type_info = _t_4;
        if php_zend_type_core::flags_any_set(_t_4, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_4).gc);
        }
        if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
            zval_ptr_dtor(__zv_0 as *mut zval);
        }
    }
    if php_zend_type_core::ptr_is_present(algorithm.is_null()) {
        (*ra).algorithm = zend_string_copy(algorithm as *mut zend_string)
            as *mut zend_string;
    }
    if consistent {
        (*ra).continuum = ra_make_continuum((*ra).hosts, (*ra).count);
    }
    return ra;
}
unsafe extern "C" fn ra_call_extractor(
    mut ra: *mut RedisArray,
    mut key: *const ::core::ffi::c_char,
    mut key_len: ::core::ffi::c_int,
) -> *mut zend_string {
    let mut out: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_argv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if !zend_is_callable_ex(
        &raw mut (*ra).z_fun,
        ::core::ptr::null_mut::<zend_object>(),
        0 as uint32_t,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<zend_fcall_info_cache>(),
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    ) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_ERROR,
            b"Could not call extractor function\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    z_ret.u1.type_info = IS_NULL as uint32_t;
    let mut __z: *mut zval = &raw mut z_argv;
    let mut __s: *mut zend_string = zend_string_init(
        key,
        key_len as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    _call_user_function_impl(
        ::core::ptr::null_mut::<zval>(),
        &raw mut (*ra).z_fun,
        &raw mut z_ret,
        1 as uint32_t,
        &raw mut z_argv,
        ::core::ptr::null_mut::<HashTable>(),
    );
    if zval_get_type(&raw mut z_ret) as ::core::ffi::c_int == IS_STRING {
        out = zval_get_string(&raw mut z_ret);
    }
    zval_ptr_dtor_nogc(&raw mut z_argv);
    zval_ptr_dtor_nogc(&raw mut z_ret);
    return out;
}
unsafe extern "C" fn ra_extract_key(
    mut ra: *mut RedisArray,
    mut key: *const ::core::ffi::c_char,
    mut key_len: ::core::ffi::c_int,
) -> *mut zend_string {
    let mut start: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if zval_get_type(&raw mut (*ra).z_fun) as ::core::ffi::c_int != IS_NULL {
        return ra_call_extractor(ra, key, key_len)
    } else {
        start = strchr(key, '{' as i32);
        if php_zend_type_core::ptr_is_absent(start.is_null())
            || {
                end = strchr(start.offset(1 as ::core::ffi::c_int as isize), '}' as i32);
                php_zend_type_core::ptr_is_absent(end.is_null())
            }
        {
            return zend_string_init(key, key_len as size_t, 0 as ::core::ffi::c_int != 0)
                as *mut zend_string;
        }
    }
    return zend_string_init(
        start.offset(1 as ::core::ffi::c_int as isize),
        (end.offset_from(start) as ::core::ffi::c_long - 1 as ::core::ffi::c_long)
            as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
}
unsafe extern "C" fn ra_call_distributor(
    mut ra: *mut RedisArray,
    mut key: *const ::core::ffi::c_char,
    mut key_len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_argv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if !zend_is_callable_ex(
        &raw mut (*ra).z_dist,
        ::core::ptr::null_mut::<zend_object>(),
        0 as uint32_t,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<zend_fcall_info_cache>(),
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    ) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_ERROR,
            b"Could not call distributor function\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    z_ret.u1.type_info = IS_NULL as uint32_t;
    let mut __z: *mut zval = &raw mut z_argv;
    let mut __s: *mut zend_string = zend_string_init(
        key,
        key_len as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    _call_user_function_impl(
        ::core::ptr::null_mut::<zval>(),
        &raw mut (*ra).z_dist,
        &raw mut z_ret,
        1 as uint32_t,
        &raw mut z_argv,
        ::core::ptr::null_mut::<HashTable>(),
    );
    ret = (if zval_get_type(&raw mut z_ret) as ::core::ffi::c_int == IS_LONG {
        z_ret.value.lval
    } else {
        -(1 as ::core::ffi::c_int) as zend_long
    }) as ::core::ffi::c_int;
    zval_ptr_dtor_nogc(&raw mut z_argv);
    zval_ptr_dtor_nogc(&raw mut z_ret);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn ra_find_node(
    mut ra: *mut RedisArray,
    mut key: *const ::core::ffi::c_char,
    mut key_len: ::core::ffi::c_int,
    mut out_pos: *mut ::core::ffi::c_int,
) -> *mut zval {
    let mut pos: ::core::ffi::c_int = 0;
    let mut out: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    out = ra_extract_key(ra, key, key_len);
    if php_zend_type_core::ptr_is_absent(out.is_null()) {
        return ::core::ptr::null_mut::<zval>();
    }
    if zval_get_type(&raw mut (*ra).z_dist) as ::core::ffi::c_int == IS_NULL {
        let mut i: ::core::ffi::c_int = 0;
        let mut ret: ::core::ffi::c_ulong = 0xffffffff as ::core::ffi::c_ulong;
        let mut ops: *const php_hash_ops = ::core::ptr::null::<php_hash_ops>();
        if php_zend_type_core::ptr_is_present((*ra).algorithm.is_null())
            && {
                ops = redis_hash_fetch_ops((*ra).algorithm);
                php_zend_type_core::ptr_is_present(ops.is_null())
            }
        {
            let mut ctx_stack: C2RustUnnamed_16 = C2RustUnnamed_16 { align: 0. };
            let mut digest_stack: [::core::ffi::c_uchar; 64] = [0; 64];
            let mut ctx: *mut ::core::ffi::c_void = if (*ops).context_size
                <= ::core::mem::size_of::<C2RustUnnamed_16>() as usize
            {
                &raw mut ctx_stack as *mut ::core::ffi::c_void
            } else if 0 != 0 {
                if (*ops).context_size <= 8 as size_t {
                    _emalloc_8()
                } else if (*ops).context_size <= 16 as size_t {
                    _emalloc_16()
                } else if (*ops).context_size <= 24 as size_t {
                    _emalloc_24()
                } else if (*ops).context_size <= 32 as size_t {
                    _emalloc_32()
                } else if (*ops).context_size <= 40 as size_t {
                    _emalloc_40()
                } else if (*ops).context_size <= 48 as size_t {
                    _emalloc_48()
                } else if (*ops).context_size <= 56 as size_t {
                    _emalloc_56()
                } else if (*ops).context_size <= 64 as size_t {
                    _emalloc_64()
                } else if (*ops).context_size <= 80 as size_t {
                    _emalloc_80()
                } else if (*ops).context_size <= 96 as size_t {
                    _emalloc_96()
                } else if (*ops).context_size <= 112 as size_t {
                    _emalloc_112()
                } else if (*ops).context_size <= 128 as size_t {
                    _emalloc_128()
                } else if (*ops).context_size <= 160 as size_t {
                    _emalloc_160()
                } else if (*ops).context_size <= 192 as size_t {
                    _emalloc_192()
                } else if (*ops).context_size <= 224 as size_t {
                    _emalloc_224()
                } else if (*ops).context_size <= 256 as size_t {
                    _emalloc_256()
                } else if (*ops).context_size <= 320 as size_t {
                    _emalloc_320()
                } else if (*ops).context_size <= 384 as size_t {
                    _emalloc_384()
                } else if (*ops).context_size <= 448 as size_t {
                    _emalloc_448()
                } else if (*ops).context_size <= 512 as size_t {
                    _emalloc_512()
                } else if (*ops).context_size <= 640 as size_t {
                    _emalloc_640()
                } else if (*ops).context_size <= 768 as size_t {
                    _emalloc_768()
                } else if (*ops).context_size <= 896 as size_t {
                    _emalloc_896()
                } else if (*ops).context_size <= 1024 as size_t {
                    _emalloc_1024()
                } else if (*ops).context_size <= 1280 as size_t {
                    _emalloc_1280()
                } else if (*ops).context_size <= 1536 as size_t {
                    _emalloc_1536()
                } else if (*ops).context_size <= 1792 as size_t {
                    _emalloc_1792()
                } else if (*ops).context_size <= 2048 as size_t {
                    _emalloc_2048()
                } else if (*ops).context_size <= 2560 as size_t {
                    _emalloc_2560()
                } else if (*ops).context_size <= 3072 as size_t {
                    _emalloc_3072()
                } else if (*ops).context_size <= ZEND_MM_MAX_LARGE_SIZE {
                    _emalloc_large((*ops).context_size)
                } else {
                    _emalloc_huge((*ops).context_size)
                }
            } else {
                _emalloc((*ops).context_size)
            };
            let mut digest: *mut ::core::ffi::c_uchar = (if (*ops).digest_size
                <= ::core::mem::size_of::<[::core::ffi::c_uchar; 64]>() as usize
            {
                &raw mut digest_stack as *mut ::core::ffi::c_uchar
                    as *mut ::core::ffi::c_void
            } else if 0 != 0 {
                if (*ops).digest_size <= 8 as size_t {
                    _emalloc_8()
                } else if (*ops).digest_size <= 16 as size_t {
                    _emalloc_16()
                } else if (*ops).digest_size <= 24 as size_t {
                    _emalloc_24()
                } else if (*ops).digest_size <= 32 as size_t {
                    _emalloc_32()
                } else if (*ops).digest_size <= 40 as size_t {
                    _emalloc_40()
                } else if (*ops).digest_size <= 48 as size_t {
                    _emalloc_48()
                } else if (*ops).digest_size <= 56 as size_t {
                    _emalloc_56()
                } else if (*ops).digest_size <= 64 as size_t {
                    _emalloc_64()
                } else if (*ops).digest_size <= 80 as size_t {
                    _emalloc_80()
                } else if (*ops).digest_size <= 96 as size_t {
                    _emalloc_96()
                } else if (*ops).digest_size <= 112 as size_t {
                    _emalloc_112()
                } else if (*ops).digest_size <= 128 as size_t {
                    _emalloc_128()
                } else if (*ops).digest_size <= 160 as size_t {
                    _emalloc_160()
                } else if (*ops).digest_size <= 192 as size_t {
                    _emalloc_192()
                } else if (*ops).digest_size <= 224 as size_t {
                    _emalloc_224()
                } else if (*ops).digest_size <= 256 as size_t {
                    _emalloc_256()
                } else if (*ops).digest_size <= 320 as size_t {
                    _emalloc_320()
                } else if (*ops).digest_size <= 384 as size_t {
                    _emalloc_384()
                } else if (*ops).digest_size <= 448 as size_t {
                    _emalloc_448()
                } else if (*ops).digest_size <= 512 as size_t {
                    _emalloc_512()
                } else if (*ops).digest_size <= 640 as size_t {
                    _emalloc_640()
                } else if (*ops).digest_size <= 768 as size_t {
                    _emalloc_768()
                } else if (*ops).digest_size <= 896 as size_t {
                    _emalloc_896()
                } else if (*ops).digest_size <= 1024 as size_t {
                    _emalloc_1024()
                } else if (*ops).digest_size <= 1280 as size_t {
                    _emalloc_1280()
                } else if (*ops).digest_size <= 1536 as size_t {
                    _emalloc_1536()
                } else if (*ops).digest_size <= 1792 as size_t {
                    _emalloc_1792()
                } else if (*ops).digest_size <= 2048 as size_t {
                    _emalloc_2048()
                } else if (*ops).digest_size <= 2560 as size_t {
                    _emalloc_2560()
                } else if (*ops).digest_size <= 3072 as size_t {
                    _emalloc_3072()
                } else if (*ops).digest_size <= ZEND_MM_MAX_LARGE_SIZE {
                    _emalloc_large((*ops).digest_size)
                } else {
                    _emalloc_huge((*ops).digest_size)
                }
            } else {
                _emalloc((*ops).digest_size)
            }) as *mut ::core::ffi::c_uchar;
            (*ops)
                .hash_init
                .expect(
                    "non-null function pointer",
                )(ctx, ::core::ptr::null_mut::<HashTable>());
            (*ops)
                .hash_update
                .expect(
                    "non-null function pointer",
                )(
                ctx,
                &raw mut (*out).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_uchar,
                (*out).len,
            );
            (*ops).hash_final.expect("non-null function pointer")(digest, ctx);
            memcpy(
                &raw mut ret as *mut ::core::ffi::c_void,
                digest as *const ::core::ffi::c_void,
                if (::core::mem::size_of::<::core::ffi::c_ulong>() as usize)
                    < (*ops).digest_size
                {
                    ::core::mem::size_of::<::core::ffi::c_ulong>() as size_t
                } else {
                    (*ops).digest_size
                },
            );
            ret = ret.wrapping_rem(0xffffffff as ::core::ffi::c_ulong);
            if digest != &raw mut digest_stack as *mut ::core::ffi::c_uchar {
                _efree(digest as *mut ::core::ffi::c_void);
            }
            if ctx != &raw mut ctx_stack as *mut ::core::ffi::c_void {
                _efree(ctx);
            }
        } else {
            i = 0 as ::core::ffi::c_int;
            while (i as size_t) < (*out).len {
                ret = ret >> 8 as ::core::ffi::c_int
                    ^ crc32tab[((ret
                        ^ *(&raw mut (*out).val as *mut ::core::ffi::c_char)
                            .offset(i as isize) as ::core::ffi::c_ulong)
                        & 0xff as ::core::ffi::c_ulong) as usize]
                        as ::core::ffi::c_ulong;
                i += 1;
            }
        }
        if php_zend_type_core::ptr_is_present((*ra).continuum.is_null()) {
            let mut left: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut right: ::core::ffi::c_int = (*(*ra).continuum).nb_points
                as ::core::ffi::c_int;
            while left < right {
                i = (left + right) / 2 as ::core::ffi::c_int;
                if ((*(*(*ra).continuum).points.offset(i as isize)).value
                    as ::core::ffi::c_ulong) < ret
                {
                    left = i + 1 as ::core::ffi::c_int;
                } else {
                    right = i;
                }
            }
            if right as size_t == (*(*ra).continuum).nb_points {
                right = 0 as ::core::ffi::c_int;
            }
            pos = (*(*(*ra).continuum).points.offset(right as isize)).index;
        } else {
            pos = (ret ^ 0xffffffff as ::core::ffi::c_ulong)
                .wrapping_mul((*ra).count as ::core::ffi::c_ulong)
                .wrapping_div(0xffffffff as ::core::ffi::c_ulong) as ::core::ffi::c_int;
        }
    } else {
        pos = ra_call_distributor(ra, key, key_len);
        if pos < 0 as ::core::ffi::c_int || pos >= (*ra).count {
            zend_string_release(out as *mut zend_string);
            return ::core::ptr::null_mut::<zval>();
        }
    }
    zend_string_release(out as *mut zend_string);
    if php_zend_type_core::ptr_is_present(out_pos.is_null()) {
        *out_pos = pos;
    }
    return (*ra).redis.offset(pos as isize) as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn ra_find_node_by_name(
    mut ra: *mut RedisArray,
    mut host: *mut zend_string,
) -> *mut zval {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < (*ra).count {
        if zend_string_equals(host, *(*ra).hosts.offset(i as isize)) {
            return (*ra).redis.offset(i as isize) as *mut zval;
        }
        i += 1;
    }
    return ::core::ptr::null_mut::<zval>();
}
#[no_mangle]
pub unsafe extern "C" fn ra_index_multi(
    mut z_redis: *mut zval,
    mut multi_value: ::core::ffi::c_long,
) {
    let mut z_fun_multi: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_args: [zval; 1] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 1];
    let mut __z: *mut zval = &raw mut z_fun_multi;
    let mut __s: *mut zend_string = zend_string_init(
        b"MULTI\0" as *const u8 as *const ::core::ffi::c_char,
        5 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_0: *mut zval = (&raw mut z_args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z_0).value.lval = multi_value as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    _call_user_function_impl(
        z_redis,
        &raw mut z_fun_multi,
        &raw mut z_ret,
        1 as uint32_t,
        &raw mut z_args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor_nogc(&raw mut z_fun_multi);
    zval_ptr_dtor_nogc(&raw mut z_ret);
}
unsafe extern "C" fn ra_index_change_keys(
    mut cmd: *const ::core::ffi::c_char,
    mut z_keys: *mut zval,
    mut z_redis: *mut zval,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut argc: ::core::ffi::c_int = 0;
    let mut z_fun: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_args: *mut zval = ::core::ptr::null_mut::<zval>();
    argc = (1 as uint32_t).wrapping_add(zend_hash_num_elements((*z_keys).value.arr))
        as ::core::ffi::c_int;
    z_args = _ecalloc(argc as size_t, ::core::mem::size_of::<zval>() as size_t)
        as *mut zval;
    let mut _s: *const ::core::ffi::c_char = cmd;
    let mut __z: *mut zval = &raw mut z_fun;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_0: *mut zval = z_args.offset(0 as ::core::ffi::c_int as isize)
        as *mut zval;
    let mut __s_0: *mut zend_string = zend_string_init(
        b"__phpredis_array_index__\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    i = 0 as ::core::ffi::c_int;
    while i < argc - 1 as ::core::ffi::c_int {
        let mut zv: *mut zval = zend_hash_index_find(
            (*z_keys).value.arr,
            i as zend_ulong,
        ) as *mut zval;
        if php_zend_type_core::ptr_is_absent(zv.is_null()) {
            (*z_args.offset((i + 1 as ::core::ffi::c_int) as isize)).u1.type_info = IS_NULL
                as uint32_t;
        } else {
            *z_args.offset((i + 1 as ::core::ffi::c_int) as isize) = *zv;
        }
        i += 1;
    }
    _call_user_function_impl(
        z_redis,
        &raw mut z_fun,
        &raw mut z_ret,
        argc as uint32_t,
        z_args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor_nogc(z_args.offset(0 as ::core::ffi::c_int as isize) as *mut zval);
    zval_ptr_dtor_nogc(&raw mut z_fun);
    zval_ptr_dtor_nogc(&raw mut z_ret);
    _efree(z_args as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn ra_index_del(mut z_keys: *mut zval, mut z_redis: *mut zval) {
    ra_index_change_keys(
        b"SREM\0" as *const u8 as *const ::core::ffi::c_char,
        z_keys,
        z_redis,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ra_index_keys(mut z_pairs: *mut zval, mut z_redis: *mut zval) {
    let mut z_keys: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zkey: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut idx: zend_ulong = 0;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if zend_hash_num_elements((*z_pairs).value.arr) <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(zend_hash_num_elements((*z_pairs).value.arr))
                as *mut zend_array
        }
    } else {
        _zend_new_array(zend_hash_num_elements((*z_pairs).value.arr)) as *mut zend_array
    };
    let mut __z: *mut zval = &raw mut z_keys;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    let mut __ht: *const HashTable = (*z_pairs).value.arr;
    let mut __h: zend_ulong = 0;
    let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut _idx: uint32_t = 0 as uint32_t;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut __z_0: *mut zval = ((*__ht).c2rust_unnamed.arPacked
        as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
    let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
    while php_zend_type_core::value_is_positive(_count) {
        let mut _z: *mut zval = __z_0;
        if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            __z_0 = __z_0.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z_0 as *mut Bucket;
            __z_0 = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                as *mut zval;
            __h = (*_p).h;
            __key = (*_p).key as *mut zend_string;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            idx = __h;
            zkey = __key;
            z_val = _z;
            let mut z_new: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            if php_zend_type_core::ptr_is_present(zkey.is_null()) {
                let mut __z_1: *mut zval = &raw mut z_new;
                let mut __s: *mut zend_string = zend_string_init(
                    &raw mut (*zkey).val as *mut ::core::ffi::c_char,
                    (*zkey).len,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_1).value.str_0 = __s as *mut zend_string;
                (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
            } else {
                let mut __z_2: *mut zval = &raw mut z_new;
                (*__z_2).value.lval = idx as zend_long;
                (*__z_2).u1.type_info = IS_LONG as uint32_t;
            }
            zend_hash_next_index_insert(
                z_keys.value.arr as *mut HashTable,
                &raw mut z_new,
            );
        }
        _count = _count.wrapping_sub(1);
    }
    ra_index_change_keys(
        b"SADD\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut z_keys,
        z_redis,
    );
    zval_ptr_dtor_nogc(&raw mut z_keys);
}
#[no_mangle]
pub unsafe extern "C" fn ra_index_key(
    mut key: *const ::core::ffi::c_char,
    mut key_len: ::core::ffi::c_int,
    mut z_redis: *mut zval,
) {
    let mut z_fun_sadd: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_args: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut __z: *mut zval = &raw mut z_fun_sadd;
    let mut __s: *mut zend_string = zend_string_init(
        b"SADD\0" as *const u8 as *const ::core::ffi::c_char,
        4 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_0: *mut zval = (&raw mut z_args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s_0: *mut zend_string = zend_string_init(
        b"__phpredis_array_index__\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_1: *mut zval = (&raw mut z_args as *mut zval)
        .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s_1: *mut zend_string = zend_string_init(
        key,
        key_len as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_1).value.str_0 = __s_1 as *mut zend_string;
    (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
    _call_user_function_impl(
        z_redis,
        &raw mut z_fun_sadd,
        &raw mut z_ret,
        2 as uint32_t,
        &raw mut z_args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor_nogc(&raw mut z_fun_sadd);
    zval_ptr_dtor_nogc(
        (&raw mut z_args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_nogc(
        (&raw mut z_args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_nogc(&raw mut z_ret);
}
#[no_mangle]
pub unsafe extern "C" fn ra_index_exec(
    mut z_redis: *mut zval,
    mut return_value: *mut zval,
    mut keep_all: ::core::ffi::c_int,
) {
    let mut z_fun_exec: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zp_tmp: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut __z: *mut zval = &raw mut z_fun_exec;
    let mut __s: *mut zend_string = zend_string_init(
        b"EXEC\0" as *const u8 as *const ::core::ffi::c_char,
        4 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    _call_user_function_impl(
        z_redis,
        &raw mut z_fun_exec,
        &raw mut z_ret,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor_nogc(&raw mut z_fun_exec);
    if zval_get_type(&raw mut z_ret) as ::core::ffi::c_int == IS_ARRAY {
        if php_zend_type_core::ptr_is_present(return_value.is_null()) {
            if php_zend_type_core::value_is_nonzero(keep_all) {
                zp_tmp = &raw mut z_ret;
                let mut __z_0: *mut zval = return_value;
                let mut __zv: *mut zval = zp_tmp;
                if !(zval_get_type(__zv) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
                        let mut _z1: *mut zval = __z_0;
                        let mut _z2: *const zval = __zv;
                        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                        let mut _t: uint32_t = (*_z2).u1.type_info;
                        (*_z1).value.counted = _gc;
                        (*_z1).u1.type_info = _t;
                        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                            zend_gc_addref(&raw mut (*_gc).gc);
                        }
                    } else {
                        let mut _z1_0: *mut zval = __z_0;
                        let mut _z2_0: *const zval = __zv;
                        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                        (*_z1_0).value.counted = _gc_0;
                        (*_z1_0).u1.type_info = _t_0;
                    }
                } else {
                    let mut _z1_1: *mut zval = __z_0;
                    let mut _z2_1: *const zval = &raw mut (*(*__zv).value.ref_0).val;
                    let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                    let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                    (*_z1_1).value.counted = _gc_1;
                    (*_z1_1).u1.type_info = _t_1;
                    if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc_1).gc);
                    }
                    if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
                        zval_ptr_dtor(__zv as *mut zval);
                    }
                }
            } else {
                zp_tmp = zend_hash_index_find(z_ret.value.arr, 0 as zend_ulong)
                    as *mut zval;
                if php_zend_type_core::ptr_is_present(zp_tmp.is_null()) {
                    let mut __z_1: *mut zval = return_value;
                    let mut __zv_0: *mut zval = zp_tmp;
                    if !(zval_get_type(__zv_0) as ::core::ffi::c_int
                        == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
                            let mut _z1_2: *mut zval = __z_1;
                            let mut _z2_2: *const zval = __zv_0;
                            let mut _gc_2: *mut zend_refcounted = (*_z2_2).value.counted;
                            let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
                            (*_z1_2).value.counted = _gc_2;
                            (*_z1_2).u1.type_info = _t_2;
                            if php_zend_type_core::flags_any_set(_t_2, Z_TYPE_FLAGS_MASK as uint32_t) {
                                zend_gc_addref(&raw mut (*_gc_2).gc);
                            }
                        } else {
                            let mut _z1_3: *mut zval = __z_1;
                            let mut _z2_3: *const zval = __zv_0;
                            let mut _gc_3: *mut zend_refcounted = (*_z2_3).value.counted;
                            let mut _t_3: uint32_t = (*_z2_3).u1.type_info;
                            (*_z1_3).value.counted = _gc_3;
                            (*_z1_3).u1.type_info = _t_3;
                        }
                    } else {
                        let mut _z1_4: *mut zval = __z_1;
                        let mut _z2_4: *const zval = &raw mut (*(*__zv_0).value.ref_0)
                            .val;
                        let mut _gc_4: *mut zend_refcounted = (*_z2_4).value.counted;
                        let mut _t_4: uint32_t = (*_z2_4).u1.type_info;
                        (*_z1_4).value.counted = _gc_4;
                        (*_z1_4).u1.type_info = _t_4;
                        if php_zend_type_core::flags_any_set(_t_4, Z_TYPE_FLAGS_MASK as uint32_t) {
                            zend_gc_addref(&raw mut (*_gc_4).gc);
                        }
                        if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
                            zval_ptr_dtor(__zv_0 as *mut zval);
                        }
                    }
                }
            }
        }
    }
    zval_ptr_dtor_nogc(&raw mut z_ret);
}
#[no_mangle]
pub unsafe extern "C" fn ra_index_discard(
    mut z_redis: *mut zval,
    mut return_value: *mut zval,
) {
    let mut z_fun_discard: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut z_fun_discard;
    let mut __s: *mut zend_string = zend_string_init(
        b"DISCARD\0" as *const u8 as *const ::core::ffi::c_char,
        7 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    _call_user_function_impl(
        z_redis,
        &raw mut z_fun_discard,
        &raw mut z_ret,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor_nogc(&raw mut z_fun_discard);
    zval_ptr_dtor_nogc(&raw mut z_ret);
}
#[no_mangle]
pub unsafe extern "C" fn ra_index_unwatch(
    mut z_redis: *mut zval,
    mut return_value: *mut zval,
) {
    let mut z_fun_unwatch: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut z_fun_unwatch;
    let mut __s: *mut zend_string = zend_string_init(
        b"UNWATCH\0" as *const u8 as *const ::core::ffi::c_char,
        7 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    _call_user_function_impl(
        z_redis,
        &raw mut z_fun_unwatch,
        &raw mut z_ret,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor_nogc(&raw mut z_fun_unwatch);
    zval_ptr_dtor_nogc(&raw mut z_ret);
}
#[no_mangle]
pub unsafe extern "C" fn ra_is_write_cmd(
    mut ra: *mut RedisArray,
    mut cmd: *const ::core::ffi::c_char,
    mut cmd_len: ::core::ffi::c_int,
) -> zend_bool {
    let mut ret: zend_bool = false;
    let mut i: ::core::ffi::c_int = 0;
    let mut cmd_up: *mut ::core::ffi::c_char = (if 0 != 0 {
        if 1 as ::core::ffi::c_int + cmd_len <= 8 as ::core::ffi::c_int {
            _emalloc_8()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 16 as ::core::ffi::c_int {
            _emalloc_16()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 24 as ::core::ffi::c_int {
            _emalloc_24()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 32 as ::core::ffi::c_int {
            _emalloc_32()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 40 as ::core::ffi::c_int {
            _emalloc_40()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 48 as ::core::ffi::c_int {
            _emalloc_48()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 56 as ::core::ffi::c_int {
            _emalloc_56()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 64 as ::core::ffi::c_int {
            _emalloc_64()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 80 as ::core::ffi::c_int {
            _emalloc_80()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 96 as ::core::ffi::c_int {
            _emalloc_96()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 112 as ::core::ffi::c_int {
            _emalloc_112()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 128 as ::core::ffi::c_int {
            _emalloc_128()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 160 as ::core::ffi::c_int {
            _emalloc_160()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 192 as ::core::ffi::c_int {
            _emalloc_192()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 224 as ::core::ffi::c_int {
            _emalloc_224()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 256 as ::core::ffi::c_int {
            _emalloc_256()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 320 as ::core::ffi::c_int {
            _emalloc_320()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 384 as ::core::ffi::c_int {
            _emalloc_384()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 448 as ::core::ffi::c_int {
            _emalloc_448()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 512 as ::core::ffi::c_int {
            _emalloc_512()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 640 as ::core::ffi::c_int {
            _emalloc_640()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 768 as ::core::ffi::c_int {
            _emalloc_768()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 896 as ::core::ffi::c_int {
            _emalloc_896()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 1024 as ::core::ffi::c_int {
            _emalloc_1024()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 1280 as ::core::ffi::c_int {
            _emalloc_1280()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 1536 as ::core::ffi::c_int {
            _emalloc_1536()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 1792 as ::core::ffi::c_int {
            _emalloc_1792()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 2048 as ::core::ffi::c_int {
            _emalloc_2048()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 2560 as ::core::ffi::c_int {
            _emalloc_2560()
        } else if 1 as ::core::ffi::c_int + cmd_len <= 3072 as ::core::ffi::c_int {
            _emalloc_3072()
        } else if (1 as ::core::ffi::c_int + cmd_len) as size_t <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large((1 as ::core::ffi::c_int + cmd_len) as size_t)
        } else {
            _emalloc_huge((1 as ::core::ffi::c_int + cmd_len) as size_t)
        }
    } else {
        _emalloc((1 as ::core::ffi::c_int + cmd_len) as size_t)
    }) as *mut ::core::ffi::c_char;
    i = 0 as ::core::ffi::c_int;
    while i < cmd_len {
        *cmd_up.offset(i as isize) = ({
            let mut __res: ::core::ffi::c_int = 0;
            if ::core::mem::size_of::<::core::ffi::c_char>() as usize > 1 as usize {
                if 0 != 0 {
                    let mut __c: ::core::ffi::c_int = *cmd.offset(i as isize)
                        as ::core::ffi::c_int;
                    __res = (if __c < -(128 as ::core::ffi::c_int)
                        || __c > 255 as ::core::ffi::c_int
                    {
                        __c as __int32_t
                    } else {
                        *(*__ctype_toupper_loc()).offset(__c as isize)
                    }) as ::core::ffi::c_int;
                } else {
                    __res = toupper(*cmd.offset(i as isize) as ::core::ffi::c_int);
                }
            } else {
                __res = *(*__ctype_toupper_loc())
                    .offset(*cmd.offset(i as isize) as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int;
            }
            __res
        }) as ::core::ffi::c_char;
        i += 1;
    }
    *cmd_up.offset(cmd_len as isize) = 0 as ::core::ffi::c_char;
    ret = zend_hash_str_exists((*ra).pure_cmds, cmd_up, cmd_len as size_t) as zend_bool;
    _efree(cmd_up as *mut ::core::ffi::c_void);
    return !ret;
}
unsafe extern "C" fn ra_get_key_type(
    mut z_redis: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: ::core::ffi::c_int,
    mut z_from: *mut zval,
    mut res: *mut ::core::ffi::c_long,
) -> zend_bool {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut z_fun: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_arg: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_data: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut success: ::core::ffi::c_long = 1 as ::core::ffi::c_long;
    ra_index_multi(z_from, PIPELINE as ::core::ffi::c_long);
    let mut __z: *mut zval = &raw mut z_arg;
    let mut __s: *mut zend_string = zend_string_init(
        key,
        key_len as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    z_ret.u1.type_info = IS_NULL as uint32_t;
    let mut __z_0: *mut zval = &raw mut z_fun;
    let mut __s_0: *mut zend_string = zend_string_init(
        b"TYPE\0" as *const u8 as *const ::core::ffi::c_char,
        4 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    _call_user_function_impl(
        z_redis,
        &raw mut z_fun,
        &raw mut z_ret,
        1 as uint32_t,
        &raw mut z_arg,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor_nogc(&raw mut z_fun);
    zval_ptr_dtor_nogc(&raw mut z_ret);
    z_ret.u1.type_info = IS_NULL as uint32_t;
    let mut __z_1: *mut zval = &raw mut z_fun;
    let mut __s_1: *mut zend_string = zend_string_init(
        b"TTL\0" as *const u8 as *const ::core::ffi::c_char,
        3 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_1).value.str_0 = __s_1 as *mut zend_string;
    (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
    _call_user_function_impl(
        z_redis,
        &raw mut z_fun,
        &raw mut z_ret,
        1 as uint32_t,
        &raw mut z_arg,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor_nogc(&raw mut z_fun);
    zval_ptr_dtor_nogc(&raw mut z_ret);
    ra_index_exec(z_from, &raw mut z_ret, 1 as ::core::ffi::c_int);
    if zval_get_type(&raw mut z_ret) as ::core::ffi::c_int == IS_ARRAY {
        let mut __ht: *const HashTable = z_ret.value.arr;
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
                z_data = _z;
                if php_zend_type_core::ptr_is_absent(z_data.is_null())
                    || zval_get_type(z_data) as ::core::ffi::c_int != IS_LONG
                {
                    success = 0 as ::core::ffi::c_long;
                    break;
                } else {
                    let fresh2 = i;
                    i = i + 1;
                    *res.offset(fresh2 as isize) = (*z_data).value.lval
                        as ::core::ffi::c_long;
                }
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
    }
    zval_ptr_dtor_nogc(&raw mut z_arg);
    zval_ptr_dtor_nogc(&raw mut z_ret);
    return php_zend_type_core::value_is_nonzero(success);
}
unsafe extern "C" fn ra_remove_from_index(
    mut z_redis: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: ::core::ffi::c_int,
) {
    let mut z_fun_srem: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_args: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut __z: *mut zval = &raw mut z_fun_srem;
    let mut __s: *mut zend_string = zend_string_init(
        b"SREM\0" as *const u8 as *const ::core::ffi::c_char,
        4 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_0: *mut zval = (&raw mut z_args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s_0: *mut zend_string = zend_string_init(
        b"__phpredis_array_index__\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_1: *mut zval = (&raw mut z_args as *mut zval)
        .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s_1: *mut zend_string = zend_string_init(
        key,
        key_len as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_1).value.str_0 = __s_1 as *mut zend_string;
    (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
    _call_user_function_impl(
        z_redis,
        &raw mut z_fun_srem,
        &raw mut z_ret,
        2 as uint32_t,
        &raw mut z_args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor_nogc(&raw mut z_fun_srem);
    zval_ptr_dtor_nogc(
        (&raw mut z_args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_nogc(
        (&raw mut z_args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_nogc(&raw mut z_ret);
}
unsafe extern "C" fn ra_del_key(
    mut key: *const ::core::ffi::c_char,
    mut key_len: ::core::ffi::c_int,
    mut z_from: *mut zval,
) -> zend_bool {
    let mut z_fun_del: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_args: [zval; 1] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 1];
    ra_index_multi(z_from, MULTI as ::core::ffi::c_long);
    let mut __z: *mut zval = &raw mut z_fun_del;
    let mut __s: *mut zend_string = zend_string_init(
        b"DEL\0" as *const u8 as *const ::core::ffi::c_char,
        3 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_0: *mut zval = (&raw mut z_args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s_0: *mut zend_string = zend_string_init(
        key,
        key_len as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    _call_user_function_impl(
        z_from,
        &raw mut z_fun_del,
        &raw mut z_ret,
        1 as uint32_t,
        &raw mut z_args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor_nogc(&raw mut z_fun_del);
    zval_ptr_dtor_nogc(
        (&raw mut z_args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_nogc(&raw mut z_ret);
    ra_remove_from_index(z_from, key, key_len);
    ra_index_exec(z_from, ::core::ptr::null_mut::<zval>(), 0 as ::core::ffi::c_int);
    return 1 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn ra_expire_key(
    mut key: *const ::core::ffi::c_char,
    mut key_len: ::core::ffi::c_int,
    mut z_to: *mut zval,
    mut ttl: ::core::ffi::c_long,
) -> zend_bool {
    let mut z_fun_expire: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_args: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    if ttl > 0 as ::core::ffi::c_long {
        let mut __z: *mut zval = &raw mut z_fun_expire;
        let mut __s: *mut zend_string = zend_string_init(
            b"EXPIRE\0" as *const u8 as *const ::core::ffi::c_char,
            6 as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        let mut __z_0: *mut zval = (&raw mut z_args as *mut zval)
            .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
        let mut __s_0: *mut zend_string = zend_string_init(
            key,
            key_len as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        let mut __z_1: *mut zval = (&raw mut z_args as *mut zval)
            .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
        (*__z_1).value.lval = ttl as zend_long;
        (*__z_1).u1.type_info = IS_LONG as uint32_t;
        _call_user_function_impl(
            z_to,
            &raw mut z_fun_expire,
            &raw mut z_ret,
            2 as uint32_t,
            &raw mut z_args as *mut zval,
            ::core::ptr::null_mut::<HashTable>(),
        );
        zval_ptr_dtor_nogc(&raw mut z_fun_expire);
        zval_ptr_dtor_nogc(
            (&raw mut z_args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
                as *mut zval,
        );
        zval_ptr_dtor_nogc(&raw mut z_ret);
    }
    return 1 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn ra_move_zset(
    mut key: *const ::core::ffi::c_char,
    mut key_len: ::core::ffi::c_int,
    mut z_from: *mut zval,
    mut z_to: *mut zval,
    mut ttl: ::core::ffi::c_long,
) -> zend_bool {
    let mut z_fun_zrange: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_fun_zadd: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_ret_dest: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_args: [zval; 4] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 4];
    let mut z_zadd_args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_score_p: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut i: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut h_zset_vals: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut zkey: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut idx: zend_ulong = 0;
    let mut __z: *mut zval = &raw mut z_fun_zrange;
    let mut __s: *mut zend_string = zend_string_init(
        b"ZRANGE\0" as *const u8 as *const ::core::ffi::c_char,
        6 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_0: *mut zval = (&raw mut z_args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s_0: *mut zend_string = zend_string_init(
        key,
        key_len as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_1: *mut zval = (&raw mut z_args as *mut zval)
        .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s_1: *mut zend_string = zend_string_init(
        b"0\0" as *const u8 as *const ::core::ffi::c_char,
        1 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_1).value.str_0 = __s_1 as *mut zend_string;
    (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_2: *mut zval = (&raw mut z_args as *mut zval)
        .offset(2 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s_2: *mut zend_string = zend_string_init(
        b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        2 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_2).value.str_0 = __s_2 as *mut zend_string;
    (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
    z_args[3 as ::core::ffi::c_int as usize].u1.type_info = (if 1 as ::core::ffi::c_int
        != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    _call_user_function_impl(
        z_from,
        &raw mut z_fun_zrange,
        &raw mut z_ret,
        4 as uint32_t,
        &raw mut z_args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor_nogc(&raw mut z_fun_zrange);
    zval_ptr_dtor_nogc(
        (&raw mut z_args as *mut zval).offset(2 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_nogc(
        (&raw mut z_args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_nogc(
        (&raw mut z_args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    if zval_get_type(&raw mut z_ret) as ::core::ffi::c_int != IS_ARRAY {
        zval_ptr_dtor_nogc(&raw mut z_ret);
        return 0 as ::core::ffi::c_int != 0;
    }
    h_zset_vals = z_ret.value.arr as *mut HashTable;
    count = zend_hash_num_elements(h_zset_vals) as ::core::ffi::c_int;
    z_zadd_args = _ecalloc(
        (1 as ::core::ffi::c_int + 2 as ::core::ffi::c_int * count) as size_t,
        ::core::mem::size_of::<zval>() as size_t,
    ) as *mut zval;
    let mut __z_3: *mut zval = z_zadd_args.offset(0 as ::core::ffi::c_int as isize)
        as *mut zval;
    let mut __s_3: *mut zend_string = zend_string_init(
        key,
        key_len as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_3).value.str_0 = __s_3 as *mut zend_string;
    (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
    i = 1 as ::core::ffi::c_int;
    let mut __ht: *const HashTable = h_zset_vals;
    let mut __h: zend_ulong = 0;
    let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut _idx: uint32_t = 0 as uint32_t;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut __z_4: *mut zval = ((*__ht).c2rust_unnamed.arPacked
        as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
    let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
    while php_zend_type_core::value_is_positive(_count) {
        let mut _z: *mut zval = __z_4;
        if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            __z_4 = __z_4.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z_4 as *mut Bucket;
            __z_4 = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                as *mut zval;
            __h = (*_p).h;
            __key = (*_p).key as *mut zend_string;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            idx = __h;
            zkey = __key;
            z_score_p = _z;
            let mut __z_5: *mut zval = z_zadd_args.offset(i as isize) as *mut zval;
            (*__z_5).value.dval = (*z_score_p).value.dval;
            (*__z_5).u1.type_info = IS_DOUBLE as uint32_t;
            if php_zend_type_core::ptr_is_present(zkey.is_null()) {
                let mut __z_6: *mut zval = z_zadd_args
                    .offset((i + 1 as ::core::ffi::c_int) as isize) as *mut zval;
                let mut __s_4: *mut zend_string = zend_string_init(
                    &raw mut (*zkey).val as *mut ::core::ffi::c_char,
                    (*zkey).len,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_6).value.str_0 = __s_4 as *mut zend_string;
                (*__z_6).u1.type_info = IS_STRING_EX as uint32_t;
            } else {
                let mut __z_7: *mut zval = z_zadd_args
                    .offset((i + 1 as ::core::ffi::c_int) as isize) as *mut zval;
                (*__z_7).value.lval = idx as ::core::ffi::c_long as zend_long;
                (*__z_7).u1.type_info = IS_LONG as uint32_t;
            }
            i += 2 as ::core::ffi::c_int;
        }
        _count = _count.wrapping_sub(1);
    }
    let mut __z_8: *mut zval = &raw mut z_fun_zadd;
    let mut __s_5: *mut zend_string = zend_string_init(
        b"ZADD\0" as *const u8 as *const ::core::ffi::c_char,
        4 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_8).value.str_0 = __s_5 as *mut zend_string;
    (*__z_8).u1.type_info = IS_STRING_EX as uint32_t;
    _call_user_function_impl(
        z_to,
        &raw mut z_fun_zadd,
        &raw mut z_ret_dest,
        (1 as ::core::ffi::c_int + 2 as ::core::ffi::c_int * count) as uint32_t,
        z_zadd_args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    ra_expire_key(key, key_len, z_to, ttl);
    zval_ptr_dtor_nogc(&raw mut z_fun_zadd);
    zval_ptr_dtor_nogc(&raw mut z_ret_dest);
    zval_ptr_dtor_nogc(&raw mut z_ret);
    i = 0 as ::core::ffi::c_int;
    while i < 1 as ::core::ffi::c_int + 2 as ::core::ffi::c_int * count {
        zval_ptr_dtor_nogc(z_zadd_args.offset(i as isize) as *mut zval);
        i += 1;
    }
    _efree(z_zadd_args as *mut ::core::ffi::c_void);
    return 1 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn ra_move_string(
    mut key: *const ::core::ffi::c_char,
    mut key_len: ::core::ffi::c_int,
    mut z_from: *mut zval,
    mut z_to: *mut zval,
    mut ttl: ::core::ffi::c_long,
) -> zend_bool {
    let mut z_fun_get: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_fun_set: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_args: [zval; 3] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 3];
    let mut __z: *mut zval = &raw mut z_fun_get;
    let mut __s: *mut zend_string = zend_string_init(
        b"GET\0" as *const u8 as *const ::core::ffi::c_char,
        3 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_0: *mut zval = (&raw mut z_args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s_0: *mut zend_string = zend_string_init(
        key,
        key_len as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    _call_user_function_impl(
        z_from,
        &raw mut z_fun_get,
        &raw mut z_ret,
        1 as uint32_t,
        &raw mut z_args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor_nogc(&raw mut z_fun_get);
    if zval_get_type(&raw mut z_ret) as ::core::ffi::c_int != IS_STRING {
        zval_ptr_dtor_nogc(
            (&raw mut z_args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
                as *mut zval,
        );
        zval_ptr_dtor_nogc(&raw mut z_ret);
        return 0 as ::core::ffi::c_int != 0;
    }
    if ttl > 0 as ::core::ffi::c_long {
        let mut __z_1: *mut zval = &raw mut z_fun_set;
        let mut __s_1: *mut zend_string = zend_string_init(
            b"SETEX\0" as *const u8 as *const ::core::ffi::c_char,
            5 as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_1).value.str_0 = __s_1 as *mut zend_string;
        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        let mut __z_2: *mut zval = (&raw mut z_args as *mut zval)
            .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
        (*__z_2).value.lval = ttl as zend_long;
        (*__z_2).u1.type_info = IS_LONG as uint32_t;
        let mut __z_3: *mut zval = (&raw mut z_args as *mut zval)
            .offset(2 as ::core::ffi::c_int as isize) as *mut zval;
        let mut __s_2: *mut zend_string = zend_string_init(
            &raw mut (*z_ret.value.str_0).val as *mut ::core::ffi::c_char,
            (*z_ret.value.str_0).len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_3).value.str_0 = __s_2 as *mut zend_string;
        (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
        zval_ptr_dtor_nogc(&raw mut z_ret);
        _call_user_function_impl(
            z_to,
            &raw mut z_fun_set,
            &raw mut z_ret,
            3 as uint32_t,
            &raw mut z_args as *mut zval,
            ::core::ptr::null_mut::<HashTable>(),
        );
        zval_ptr_dtor_nogc(
            (&raw mut z_args as *mut zval).offset(2 as ::core::ffi::c_int as isize)
                as *mut zval,
        );
    } else {
        let mut __z_4: *mut zval = &raw mut z_fun_set;
        let mut __s_3: *mut zend_string = zend_string_init(
            b"SET\0" as *const u8 as *const ::core::ffi::c_char,
            3 as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_4).value.str_0 = __s_3 as *mut zend_string;
        (*__z_4).u1.type_info = IS_STRING_EX as uint32_t;
        let mut __z_5: *mut zval = (&raw mut z_args as *mut zval)
            .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
        let mut __s_4: *mut zend_string = zend_string_init(
            &raw mut (*z_ret.value.str_0).val as *mut ::core::ffi::c_char,
            (*z_ret.value.str_0).len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_5).value.str_0 = __s_4 as *mut zend_string;
        (*__z_5).u1.type_info = IS_STRING_EX as uint32_t;
        zval_ptr_dtor_nogc(&raw mut z_ret);
        _call_user_function_impl(
            z_to,
            &raw mut z_fun_set,
            &raw mut z_ret,
            2 as uint32_t,
            &raw mut z_args as *mut zval,
            ::core::ptr::null_mut::<HashTable>(),
        );
        zval_ptr_dtor_nogc(
            (&raw mut z_args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
                as *mut zval,
        );
    }
    zval_ptr_dtor_nogc(&raw mut z_fun_set);
    zval_ptr_dtor_nogc(
        (&raw mut z_args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_nogc(&raw mut z_ret);
    return 1 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn ra_move_hash(
    mut key: *const ::core::ffi::c_char,
    mut key_len: ::core::ffi::c_int,
    mut z_from: *mut zval,
    mut z_to: *mut zval,
    mut ttl: ::core::ffi::c_long,
) -> zend_bool {
    let mut z_fun_hgetall: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_fun_hmset: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_ret_dest: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_args: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut __z: *mut zval = (&raw mut z_args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s: *mut zend_string = zend_string_init(
        key,
        key_len as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_0: *mut zval = &raw mut z_fun_hgetall;
    let mut __s_0: *mut zend_string = zend_string_init(
        b"HGETALL\0" as *const u8 as *const ::core::ffi::c_char,
        7 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    _call_user_function_impl(
        z_from,
        &raw mut z_fun_hgetall,
        (&raw mut z_args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
        1 as uint32_t,
        &raw mut z_args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor_nogc(&raw mut z_fun_hgetall);
    if zval_get_type(
        (&raw mut z_args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    ) as ::core::ffi::c_int != IS_ARRAY
    {
        zval_ptr_dtor_nogc(
            (&raw mut z_args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
                as *mut zval,
        );
        zval_ptr_dtor_nogc(
            (&raw mut z_args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
                as *mut zval,
        );
        return 0 as ::core::ffi::c_int != 0;
    }
    let mut __z_1: *mut zval = &raw mut z_fun_hmset;
    let mut __s_1: *mut zend_string = zend_string_init(
        b"HMSET\0" as *const u8 as *const ::core::ffi::c_char,
        5 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_1).value.str_0 = __s_1 as *mut zend_string;
    (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
    _call_user_function_impl(
        z_to,
        &raw mut z_fun_hmset,
        &raw mut z_ret_dest,
        2 as uint32_t,
        &raw mut z_args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor_nogc(&raw mut z_fun_hmset);
    zval_ptr_dtor_nogc(&raw mut z_ret_dest);
    ra_expire_key(key, key_len, z_to, ttl);
    zval_ptr_dtor_nogc(
        (&raw mut z_args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_nogc(
        (&raw mut z_args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    return 1 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn ra_move_collection(
    mut key: *const ::core::ffi::c_char,
    mut key_len: ::core::ffi::c_int,
    mut z_from: *mut zval,
    mut z_to: *mut zval,
    mut list_count: ::core::ffi::c_int,
    mut cmd_list: *mut *const ::core::ffi::c_char,
    mut add_count: ::core::ffi::c_int,
    mut cmd_add: *mut *const ::core::ffi::c_char,
    mut ttl: ::core::ffi::c_long,
) -> zend_bool {
    let mut z_fun_retrieve: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_fun_sadd: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_retrieve_args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_sadd_args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_data_p: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut count: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut h_set_vals: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut _s: *const ::core::ffi::c_char = *cmd_list
        .offset(0 as ::core::ffi::c_int as isize);
    let mut __z: *mut zval = &raw mut z_fun_retrieve;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    z_retrieve_args = _ecalloc(
        list_count as size_t,
        ::core::mem::size_of::<zval>() as size_t,
    ) as *mut zval;
    let mut __z_0: *mut zval = z_retrieve_args.offset(0 as ::core::ffi::c_int as isize)
        as *mut zval;
    let mut __s_0: *mut zend_string = zend_string_init(
        key,
        key_len as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    i = 1 as ::core::ffi::c_int;
    while i < list_count {
        let mut _s_0: *const ::core::ffi::c_char = *cmd_list.offset(i as isize);
        let mut __z_1: *mut zval = z_retrieve_args.offset(i as isize) as *mut zval;
        let mut __s_1: *mut zend_string = zend_string_init(
            _s_0,
            strlen(_s_0),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_1).value.str_0 = __s_1 as *mut zend_string;
        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        i += 1;
    }
    _call_user_function_impl(
        z_from,
        &raw mut z_fun_retrieve,
        &raw mut z_ret,
        list_count as uint32_t,
        z_retrieve_args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor_nogc(&raw mut z_fun_retrieve);
    i = 0 as ::core::ffi::c_int;
    while i < list_count {
        zval_ptr_dtor_nogc(z_retrieve_args.offset(i as isize) as *mut zval);
        i += 1;
    }
    _efree(z_retrieve_args as *mut ::core::ffi::c_void);
    if zval_get_type(&raw mut z_ret) as ::core::ffi::c_int != IS_ARRAY {
        zval_ptr_dtor_nogc(&raw mut z_ret);
        return 0 as ::core::ffi::c_int != 0;
    }
    h_set_vals = z_ret.value.arr as *mut HashTable;
    count = (1 as uint32_t).wrapping_add(zend_hash_num_elements(h_set_vals))
        as ::core::ffi::c_int;
    let mut _s_1: *const ::core::ffi::c_char = *cmd_add
        .offset(0 as ::core::ffi::c_int as isize);
    let mut __z_2: *mut zval = &raw mut z_fun_sadd;
    let mut __s_2: *mut zend_string = zend_string_init(
        _s_1,
        strlen(_s_1),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_2).value.str_0 = __s_2 as *mut zend_string;
    (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
    z_sadd_args = _ecalloc(count as size_t, ::core::mem::size_of::<zval>() as size_t)
        as *mut zval;
    let mut __z_3: *mut zval = z_sadd_args.offset(0 as ::core::ffi::c_int as isize)
        as *mut zval;
    let mut __s_3: *mut zend_string = zend_string_init(
        key,
        key_len as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_3).value.str_0 = __s_3 as *mut zend_string;
    (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
    i = 1 as ::core::ffi::c_int;
    let mut __ht: *const HashTable = h_set_vals;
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
            z_data_p = _z;
            let mut __z_4: *mut zval = z_sadd_args.offset(i as isize) as *mut zval;
            let mut __zv: *mut zval = z_data_p;
            if !(zval_get_type(__zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
                    let mut _z1: *mut zval = __z_4;
                    let mut _z2: *const zval = __zv;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc).gc);
                    }
                } else {
                    let mut _z1_0: *mut zval = __z_4;
                    let mut _z2_0: *const zval = __zv;
                    let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                    let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                    (*_z1_0).value.counted = _gc_0;
                    (*_z1_0).u1.type_info = _t_0;
                }
            } else {
                let mut _z1_1: *mut zval = __z_4;
                let mut _z2_1: *const zval = &raw mut (*(*__zv).value.ref_0).val;
                let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                (*_z1_1).value.counted = _gc_1;
                (*_z1_1).u1.type_info = _t_1;
                if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc_1).gc);
                }
                if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
                    zval_ptr_dtor(__zv as *mut zval);
                }
            }
            i += 1;
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    zval_ptr_dtor_nogc(&raw mut z_ret);
    _call_user_function_impl(
        z_to,
        &raw mut z_fun_sadd,
        &raw mut z_ret,
        count as uint32_t,
        z_sadd_args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor_nogc(&raw mut z_fun_sadd);
    i = 0 as ::core::ffi::c_int;
    while i < count {
        zval_ptr_dtor_nogc(z_sadd_args.offset(i as isize) as *mut zval);
        i += 1;
    }
    _efree(z_sadd_args as *mut ::core::ffi::c_void);
    zval_ptr_dtor_nogc(&raw mut z_ret);
    ra_expire_key(key, key_len, z_to, ttl);
    return 1 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn ra_move_set(
    mut key: *const ::core::ffi::c_char,
    mut key_len: ::core::ffi::c_int,
    mut z_from: *mut zval,
    mut z_to: *mut zval,
    mut ttl: ::core::ffi::c_long,
) -> zend_bool {
    let mut cmd_list: [*const ::core::ffi::c_char; 1] = [
        b"SMEMBERS\0" as *const u8 as *const ::core::ffi::c_char,
    ];
    let mut cmd_add: [*const ::core::ffi::c_char; 1] = [
        b"SADD\0" as *const u8 as *const ::core::ffi::c_char,
    ];
    return ra_move_collection(
        key,
        key_len,
        z_from,
        z_to,
        1 as ::core::ffi::c_int,
        &raw mut cmd_list as *mut *const ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
        &raw mut cmd_add as *mut *const ::core::ffi::c_char,
        ttl,
    );
}
unsafe extern "C" fn ra_move_list(
    mut key: *const ::core::ffi::c_char,
    mut key_len: ::core::ffi::c_int,
    mut z_from: *mut zval,
    mut z_to: *mut zval,
    mut ttl: ::core::ffi::c_long,
) -> zend_bool {
    let mut cmd_list: [*const ::core::ffi::c_char; 3] = [
        b"LRANGE\0" as *const u8 as *const ::core::ffi::c_char,
        b"0\0" as *const u8 as *const ::core::ffi::c_char,
        b"-1\0" as *const u8 as *const ::core::ffi::c_char,
    ];
    let mut cmd_add: [*const ::core::ffi::c_char; 1] = [
        b"RPUSH\0" as *const u8 as *const ::core::ffi::c_char,
    ];
    return ra_move_collection(
        key,
        key_len,
        z_from,
        z_to,
        3 as ::core::ffi::c_int,
        &raw mut cmd_list as *mut *const ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
        &raw mut cmd_add as *mut *const ::core::ffi::c_char,
        ttl,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ra_move_key(
    mut key: *const ::core::ffi::c_char,
    mut key_len: ::core::ffi::c_int,
    mut z_from: *mut zval,
    mut z_to: *mut zval,
) {
    let mut res: [::core::ffi::c_long; 2] = [
        0 as ::core::ffi::c_int as ::core::ffi::c_long,
        0,
    ];
    let mut type_0: ::core::ffi::c_long = 0;
    let mut ttl: ::core::ffi::c_long = 0;
    let mut success: zend_bool = 0 as ::core::ffi::c_int != 0;
    if ra_get_key_type(
        z_from,
        key,
        key_len,
        z_from,
        &raw mut res as *mut ::core::ffi::c_long,
    ) {
        type_0 = res[0 as ::core::ffi::c_int as usize];
        ttl = res[1 as ::core::ffi::c_int as usize];
        ra_index_multi(z_to, MULTI as ::core::ffi::c_long);
        match type_0 {
            1 => {
                success = ra_move_string(key, key_len, z_from, z_to, ttl);
            }
            2 => {
                success = ra_move_set(key, key_len, z_from, z_to, ttl);
            }
            3 => {
                success = ra_move_list(key, key_len, z_from, z_to, ttl);
            }
            4 => {
                success = ra_move_zset(key, key_len, z_from, z_to, ttl);
            }
            5 => {
                success = ra_move_hash(key, key_len, z_from, z_to, ttl);
            }
            _ => {}
        }
    }
    if success {
        ra_del_key(key, key_len, z_from);
        ra_index_key(key, key_len, z_to);
    }
    ra_index_exec(z_to, ::core::ptr::null_mut::<zval>(), 0 as ::core::ffi::c_int);
}
unsafe extern "C" fn zval_rehash_callback(
    mut z_cb: *mut zend_fcall_info,
    mut z_cb_cache: *mut zend_fcall_info_cache,
    mut hostname: *mut zend_string,
    mut count: ::core::ffi::c_long,
) {
    let mut zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_ret: *mut zval = &raw mut zv;
    (*z_ret).u1.type_info = IS_NULL as uint32_t;
    let mut z_args: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut __z: *mut zval = (&raw mut z_args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s: *mut zend_string = zend_string_init(
        &raw mut (*hostname).val as *mut ::core::ffi::c_char,
        (*hostname).len,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_0: *mut zval = (&raw mut z_args as *mut zval)
        .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z_0).value.lval = count as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    (*z_cb).params = &raw mut z_args as *mut zval;
    (*z_cb).retval = z_ret;
    (*z_cb).param_count = 2 as uint32_t;
    zend_call_function(z_cb, z_cb_cache);
    zval_ptr_dtor_nogc(
        (&raw mut z_args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_nogc(z_ret as *mut zval);
}
unsafe extern "C" fn ra_rehash_server(
    mut ra: *mut RedisArray,
    mut z_redis: *mut zval,
    mut hostname: *mut zend_string,
    mut b_index: zend_bool,
    mut z_cb: *mut zend_fcall_info,
    mut z_cb_cache: *mut zend_fcall_info_cache,
) {
    let mut h_keys: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut count: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    let mut z_fun: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_argv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_ele: *mut zval = ::core::ptr::null_mut::<zval>();
    if b_index {
        let mut _s: *const ::core::ffi::c_char = b"SMEMBERS\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut __z: *mut zval = &raw mut z_fun;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        let mut _s_0: *const ::core::ffi::c_char = b"__phpredis_array_index__\0"
            as *const u8 as *const ::core::ffi::c_char;
        let mut __z_0: *mut zval = &raw mut z_argv;
        let mut __s_0: *mut zend_string = zend_string_init(
            _s_0,
            strlen(_s_0),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        let mut _s_1: *const ::core::ffi::c_char = b"KEYS\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut __z_1: *mut zval = &raw mut z_fun;
        let mut __s_1: *mut zend_string = zend_string_init(
            _s_1,
            strlen(_s_1),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_1).value.str_0 = __s_1 as *mut zend_string;
        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        let mut _s_2: *const ::core::ffi::c_char = b"*\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut __z_2: *mut zval = &raw mut z_argv;
        let mut __s_2: *mut zend_string = zend_string_init(
            _s_2,
            strlen(_s_2),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_2).value.str_0 = __s_2 as *mut zend_string;
        (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
    }
    z_ret.u1.type_info = IS_NULL as uint32_t;
    _call_user_function_impl(
        z_redis,
        &raw mut z_fun,
        &raw mut z_ret,
        1 as uint32_t,
        &raw mut z_argv,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor_nogc(&raw mut z_argv);
    zval_ptr_dtor_nogc(&raw mut z_fun);
    if zval_get_type(&raw mut z_ret) as ::core::ffi::c_int == IS_ARRAY {
        h_keys = z_ret.value.arr as *mut HashTable;
        count = zend_hash_num_elements(h_keys) as ::core::ffi::c_long;
    }
    if php_zend_type_core::value_is_zero(count) {
        zval_ptr_dtor_nogc(&raw mut z_ret);
        return;
    }
    if php_zend_type_core::ptr_is_present(z_cb.is_null()) && php_zend_type_core::ptr_is_present(z_cb_cache.is_null()) {
        zval_rehash_callback(z_cb, z_cb_cache, hostname, count);
    }
    let mut __ht: *const HashTable = h_keys;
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
            z_ele = _z;
            let mut pos: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            if !(zval_get_type(z_ele) as ::core::ffi::c_int != IS_STRING) {
                let mut z_target: *mut zval = ra_find_node(
                    ra,
                    &raw mut (*(*z_ele).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*z_ele).value.str_0).len as ::core::ffi::c_int,
                    &raw mut pos,
                );
                if php_zend_type_core::ptr_is_present(z_target.is_null())
                    && !zend_string_equals(hostname, *(*ra).hosts.offset(pos as isize))
                {
                    ra_move_key(
                        &raw mut (*(*z_ele).value.str_0).val as *mut ::core::ffi::c_char,
                        (*(*z_ele).value.str_0).len as ::core::ffi::c_int,
                        z_redis,
                        z_target,
                    );
                }
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    zval_ptr_dtor_nogc(&raw mut z_ret);
}
#[no_mangle]
pub unsafe extern "C" fn ra_rehash(
    mut ra: *mut RedisArray,
    mut z_cb: *mut zend_fcall_info,
    mut z_cb_cache: *mut zend_fcall_info_cache,
) {
    let mut i: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent((*ra).prev.is_null()) {
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < (*(*ra).prev).count {
        ra_rehash_server(
            ra,
            (*(*ra).prev).redis.offset(i as isize) as *mut zval,
            *(*(*ra).prev).hosts.offset(i as isize),
            (*ra).index,
            z_cb,
            z_cb_cache,
        );
        i += 1;
    }
}
pub const PARSE_STRING: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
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
pub const NULL_1: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
