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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_zval_value_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_is_callable_ex(
        callable: *mut zval,
        object: *mut zend_object,
        check_flags: uint32_t,
        callable_name: *mut *mut zend_string,
        fcc: *mut zend_fcall_info_cache,
        error: *mut *mut ::core::ffi::c_char,
    ) -> bool;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn add_index_long(arg: *mut zval, index: zend_ulong, n: zend_long);
    fn add_property_null_ex(arg: *mut zval, key: *const ::core::ffi::c_char, key_len: size_t);
    fn add_property_resource_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        r: *mut zend_resource,
    );
    fn zend_call_known_function(
        fn_0: *mut zend_function,
        object: *mut zend_object,
        called_scope: *mut zend_class_entry,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    );
    fn zend_call_method_if_exists(
        object: *mut zend_object,
        method_name: *mut zend_string,
        retval: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
    ) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn convert_to_long(op: *mut zval);
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn _try_convert_to_string(op: *mut zval) -> bool;
    fn zend_is_true(op: *const zval) -> bool;
    static mut executor_globals: zend_executor_globals;
    fn zend_register_list_destructors_ex(
        ld: rsrc_dtor_func_t,
        pld: rsrc_dtor_func_t,
        type_name: *const ::core::ffi::c_char,
        module_number: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_list_delete(res: *mut zend_resource) -> zend_result;
    fn zend_register_resource(
        rsrc_pointer: *mut ::core::ffi::c_void,
        rsrc_type: ::core::ffi::c_int,
    ) -> *mut zend_resource;
    fn zend_fetch_resource2_ex(
        res: *mut zval,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
        resource_type2: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn zend_register_long_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        lval: zend_long,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn php_file_le_stream() -> ::core::ffi::c_int;
    fn php_file_le_pstream() -> ::core::ffi::c_int;
    fn _php_stream_alloc(
        ops: *const php_stream_ops,
        abstract_0: *mut ::core::ffi::c_void,
        persistent_id: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> *mut php_stream;
    fn _php_stream_cast(
        stream: *mut php_stream,
        castas: ::core::ffi::c_int,
        ret: *mut *mut ::core::ffi::c_void,
        show_err: ::core::ffi::c_int,
    ) -> zend_result;
    fn php_register_url_stream_wrapper_volatile(
        protocol: *mut zend_string,
        wrapper: *mut php_stream_wrapper,
    ) -> zend_result;
    fn php_unregister_url_stream_wrapper_volatile(protocol: *mut zend_string) -> zend_result;
    fn php_stream_wrapper_log_error(
        wrapper: *const php_stream_wrapper,
        options: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn _php_stream_get_url_stream_wrappers_hash() -> *mut HashTable;
    fn php_stream_get_url_stream_wrappers_hash_global() -> *mut HashTable;
    static mut core_globals: _php_core_globals;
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
pub type ptrdiff_t = isize;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_constant {
    pub value: zval,
    pub name: *mut zend_string,
    pub filename: *mut zend_string,
    pub attributes: *mut HashTable,
}
pub type zend_constant = _zend_constant;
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

// Hand-written bitfield accessor (round 8): the c2rust-bitfields
// derive was dropped (the crate is not a dependency). Bit layout
// mirrors main/php_streams.h; the storage field holds the u16
// little-endian.
impl _php_stream {
    pub fn set_eof(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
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
pub struct _php_stream_dirent {
    pub d_name: [::core::ffi::c_char; 4096],
    pub d_type: ::core::ffi::c_uchar,
}
pub type php_stream_dirent = _php_stream_dirent;
pub type php_userstream_data_t = _php_userstream_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_userstream_data {
    pub wrapper: *mut php_user_stream_wrapper,
    pub object: zval,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_user_stream_wrapper {
    pub wrapper: php_stream_wrapper,
    pub protoname: *mut ::core::ffi::c_char,
    pub ce: *mut zend_class_entry,
    pub resource: *mut zend_resource,
}
pub const DT_UNKNOWN: C2RustUnnamed_15 = 0;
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
pub struct utimbuf {
    pub actime: __time_t,
    pub modtime: __time_t,
}
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const DT_WHT: C2RustUnnamed_15 = 14;
pub const DT_SOCK: C2RustUnnamed_15 = 12;
pub const DT_LNK: C2RustUnnamed_15 = 10;
pub const DT_REG: C2RustUnnamed_15 = 8;
pub const DT_BLK: C2RustUnnamed_15 = 6;
pub const DT_DIR: C2RustUnnamed_15 = 4;
pub const DT_CHR: C2RustUnnamed_15 = 2;
pub const DT_FIFO: C2RustUnnamed_15 = 1;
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
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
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
pub const GC_REFERENCE: ::core::ffi::c_int = IS_REFERENCE | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_REFERENCE_EX: ::core::ffi::c_int = IS_REFERENCE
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
pub const ZEND_ACC_EXPLICIT_ABSTRACT_CLASS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const ZEND_ACC_INTERFACE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_TRAIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_IMPLICIT_ABSTRACT_CLASS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const IS_CALLABLE_SUPPRESS_DEPRECATIONS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn add_property_null(mut arg: *mut zval, mut key: *const ::core::ffi::c_char) {
    add_property_null_ex(arg, key, strlen(key));
}
#[inline(always)]
unsafe extern "C" fn add_property_resource(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut r: *mut zend_resource,
) {
    add_property_resource_ex(arg, key, strlen(key), r);
}
#[inline(always)]
unsafe extern "C" fn zend_call_known_instance_method(
    mut fn_0: *mut zend_function,
    mut object: *mut zend_object,
    mut retval_ptr: *mut zval,
    mut param_count: uint32_t,
    mut params: *mut zval,
) {
    zend_call_known_function(
        fn_0,
        object,
        (*object).ce as *mut zend_class_entry,
        retval_ptr,
        param_count,
        params,
        ::core::ptr::null_mut::<HashTable>(),
    );
}
#[inline(always)]
unsafe extern "C" fn zend_call_known_instance_method_with_0_params(
    mut fn_0: *mut zend_function,
    mut object: *mut zend_object,
    mut retval_ptr: *mut zval,
) {
    zend_call_known_instance_method(
        fn_0,
        object,
        retval_ptr,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
    );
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
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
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
unsafe extern "C" fn zend_hash_exists(mut ht: *const HashTable, mut key: *mut zend_string) -> bool {
    return !zend_hash_find(ht, key).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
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
unsafe extern "C" fn try_convert_to_string(mut op: *mut zval) -> bool {
    if zval_get_type(op) as ::core::ffi::c_int == IS_STRING {
        return 1 as ::core::ffi::c_int != 0;
    }
    return _try_convert_to_string(op);
}
pub const PHP_STREAM_FLAG_NO_SEEK: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_NO_FCLOSE: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_BLOCKING: ::core::ffi::c_int = 1;
pub const PHP_STREAM_OPTION_READ_BUFFER: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_WRITE_BUFFER: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_READ_TIMEOUT: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_LOCKING: ::core::ffi::c_int = 6;
pub const PHP_STREAM_OPTION_TRUNCATE_API: ::core::ffi::c_int = 10;
pub const PHP_STREAM_TRUNCATE_SUPPORTED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_CHECK_LIVENESS: ::core::ffi::c_int = 12;
pub const PHP_STREAM_OPTION_RETURN_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_RETURN_ERR: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const PHP_STREAM_OPTION_RETURN_NOTIMPL: ::core::ffi::c_int = -(2 as ::core::ffi::c_int);
pub const PHP_STREAM_AS_FD_FOR_SELECT: ::core::ffi::c_int = 3;
pub const STREAM_OPEN_FOR_INCLUDE: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const PHP_STREAM_IS_URL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_META_TOUCH: ::core::ffi::c_int = 1;
pub const PHP_STREAM_META_OWNER_NAME: ::core::ffi::c_int = 2;
pub const PHP_STREAM_META_OWNER: ::core::ffi::c_int = 3;
pub const PHP_STREAM_META_GROUP_NAME: ::core::ffi::c_int = 4;
pub const PHP_STREAM_META_GROUP: ::core::ffi::c_int = 5;
pub const PHP_STREAM_META_ACCESS: ::core::ffi::c_int = 6;
static mut le_protocols: ::core::ffi::c_int = 0;
static mut user_stream_wops: php_stream_wrapper_ops = unsafe {
    _php_stream_wrapper_ops {
        stream_opener: Some(
            user_wrapper_opener
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut *mut zend_string,
                    *mut php_stream_context,
                ) -> *mut php_stream,
        ),
        stream_closer: Some(
            user_wrapper_close
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *mut php_stream,
                ) -> ::core::ffi::c_int,
        ),
        stream_stat: None,
        url_stat: Some(
            user_wrapper_stat_url
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut php_stream_statbuf,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
        dir_opener: Some(
            user_wrapper_opendir
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut *mut zend_string,
                    *mut php_stream_context,
                ) -> *mut php_stream,
        ),
        label: b"user-space\0" as *const u8 as *const ::core::ffi::c_char,
        unlink: Some(
            user_wrapper_unlink
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
        rename: Some(
            user_wrapper_rename
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
        stream_mkdir: Some(
            user_wrapper_mkdir
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
        stream_rmdir: Some(
            user_wrapper_rmdir
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
        stream_metadata: Some(
            user_wrapper_metadata
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_void,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
    }
};
unsafe extern "C" fn stream_wrapper_dtor(mut rsrc: *mut zend_resource) {
    let mut uwrap: *mut php_user_stream_wrapper = (*rsrc).ptr as *mut php_user_stream_wrapper;
    _efree((*uwrap).protoname as *mut ::core::ffi::c_void);
    _efree(uwrap as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zm_startup_user_streams(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    le_protocols = zend_register_list_destructors_ex(
        Some(stream_wrapper_dtor as unsafe extern "C" fn(*mut zend_resource) -> ()),
        None,
        b"stream factory\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    if le_protocols == FAILURE as ::core::ffi::c_int {
        return FAILURE;
    }
    register_userspace_symbols(module_number);
    return SUCCESS;
}
unsafe extern "C" fn user_stream_create_object(
    mut uwrap: *mut php_user_stream_wrapper,
    mut context: *mut php_stream_context,
    mut object: *mut zval,
) {
    if (*(*uwrap).ce).ce_flags
        & (ZEND_ACC_INTERFACE
            | ZEND_ACC_TRAIT
            | ZEND_ACC_IMPLICIT_ABSTRACT_CLASS
            | ZEND_ACC_EXPLICIT_ABSTRACT_CLASS) as uint32_t
        != 0
    {
        (*object).u1.type_info = IS_UNDEF as uint32_t;
        return;
    }
    if object_init_ex(object, (*uwrap).ce) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
        (*object).u1.type_info = IS_UNDEF as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(context.is_null()) {
        zend_gc_addref(&raw mut (*(*context).res).gc);
        add_property_resource(
            object,
            b"context\0" as *const u8 as *const ::core::ffi::c_char,
            (*context).res,
        );
    } else {
        add_property_null(
            object,
            b"context\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        zval_ptr_dtor(object as *mut zval);
        (*object).u1.type_info = IS_UNDEF as uint32_t;
        return;
    }
    if !(*(*uwrap).ce).constructor.is_null() {
        zend_call_known_instance_method_with_0_params(
            (*(*uwrap).ce).constructor as *mut zend_function,
            (*object).value.obj as *mut zend_object,
            ::core::ptr::null_mut::<zval>(),
        );
    }
}
unsafe extern "C" fn user_wrapper_opener(
    mut wrapper: *mut php_stream_wrapper,
    mut filename: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut opened_path: *mut *mut zend_string,
    mut context: *mut php_stream_context,
) -> *mut php_stream {
    let mut func_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut call_result: zend_result = SUCCESS;
    let mut uwrap: *mut php_user_stream_wrapper =
        (*wrapper).abstract_0 as *mut php_user_stream_wrapper;
    let mut us: *mut php_userstream_data_t = ::core::ptr::null_mut::<php_userstream_data_t>();
    let mut zretval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut args: [zval; 4] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 4];
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut old_in_user_include: bool = false;
    if php_zend_type_core::ptr_is_present(file_globals.user_stream_current_filename.is_null())
        && strcmp(filename, file_globals.user_stream_current_filename) == 0 as ::core::ffi::c_int
    {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"infinite recursion prevented\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<php_stream>();
    }
    file_globals.user_stream_current_filename = filename;
    old_in_user_include = core_globals.in_user_include;
    if (*uwrap).wrapper.is_url == 0 as ::core::ffi::c_int
        && php_zend_type_core::flags_any_set(options, STREAM_OPEN_FOR_INCLUDE)
        && !core_globals.allow_url_include
    {
        core_globals.in_user_include = 1 as ::core::ffi::c_int != 0;
    }
    us = (if 0 != 0 {
        if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<php_userstream_data_t>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<php_userstream_data_t>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<php_userstream_data_t>() as size_t)
    }) as *mut php_userstream_data_t;
    (*us).wrapper = uwrap;
    zend_gc_addref(&raw mut (*(*(*us).wrapper).resource).gc);
    user_stream_create_object(uwrap, context, &raw mut (*us).object);
    if !(zval_get_type(&raw mut (*us).object) as ::core::ffi::c_int == IS_UNDEF) {
        let mut _s: *const ::core::ffi::c_char = filename;
        let mut __z: *mut zval =
            (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval;
        let mut __s: *mut zend_string =
            zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        let mut _s_0: *const ::core::ffi::c_char = mode;
        let mut __z_0: *mut zval =
            (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval;
        let mut __s_0: *mut zend_string =
            zend_string_init(_s_0, strlen(_s_0), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        let mut __z_1: *mut zval =
            (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize) as *mut zval;
        (*__z_1).value.lval = options as zend_long;
        (*__z_1).u1.type_info = IS_LONG as uint32_t;
        let mut _ref: *mut zend_reference = (if 0 != 0 {
            if ::core::mem::size_of::<zend_reference>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<zend_reference>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(::core::mem::size_of::<zend_reference>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<zend_reference>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<zend_reference>() as size_t)
        }) as *mut zend_reference;
        zend_gc_set_refcount(&raw mut (*_ref).gc, 1 as uint32_t);
        (*_ref).gc.u.type_info = GC_REFERENCE as uint32_t;
        let mut _z1: *mut zval = &raw mut (*_ref).val;
        let mut _z2: *const zval = &raw mut executor_globals.uninitialized_zval;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        (*_ref).sources.ptr = ::core::ptr::null_mut::<_zend_property_info>();
        args[3 as ::core::ffi::c_int as usize].value.ref_0 = _ref;
        args[3 as ::core::ffi::c_int as usize].u1.type_info = IS_REFERENCE_EX as uint32_t;
        func_name = zend_string_init(
            b"stream_open\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"stream_open\0" as *const u8 as *const ::core::ffi::c_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        call_result = zend_call_method_if_exists(
            (*us).object.value.obj as *mut zend_object,
            func_name,
            &raw mut zretval,
            4 as uint32_t,
            &raw mut args as *mut zval,
        );
        zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
        zval_ptr_dtor(
            (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval,
        );
        zval_ptr_dtor(
            (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval,
        );
        if (call_result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"\"%s::stream_open\" is not implemented\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*(*(*us).wrapper).ce).name).val as *mut ::core::ffi::c_char,
            );
            zval_ptr_dtor(
                (&raw mut args as *mut zval).offset(3 as ::core::ffi::c_int as isize) as *mut zval,
            );
        } else if (php_zend_type_core::value_is_zero(zval_get_type(&raw mut zretval) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zval_ptr_dtor(
                (&raw mut args as *mut zval).offset(3 as ::core::ffi::c_int as isize) as *mut zval,
            );
        } else {
            if zend_is_true(&raw mut zretval) {
                stream = _php_stream_alloc(
                    &raw const php_stream_userspace_ops,
                    us as *mut ::core::ffi::c_void,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    mode,
                );
                if zval_get_type(
                    (&raw mut args as *mut zval).offset(3 as ::core::ffi::c_int as isize)
                        as *mut zval,
                ) as ::core::ffi::c_int
                    == IS_REFERENCE
                    && zval_get_type(
                        &raw mut (*(*(&raw mut args as *mut zval)
                            .offset(3 as ::core::ffi::c_int as isize))
                        .value
                        .ref_0)
                            .val,
                    ) as ::core::ffi::c_int
                        == IS_STRING
                    && php_zend_type_core::ptr_is_present(opened_path.is_null())
                {
                    *opened_path = zend_string_copy(
                        (*args[3 as ::core::ffi::c_int as usize].value.ref_0)
                            .val
                            .value
                            .str_0 as *mut zend_string,
                    ) as *mut zend_string;
                }
                let mut _z1_0: *mut zval = &raw mut (*stream).wrapperdata;
                let mut _z2_0: *const zval = &raw mut (*us).object;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if php_zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc_0).gc);
                }
            } else {
                php_stream_wrapper_log_error(
                    wrapper,
                    options,
                    b"\"%s::stream_open\" call failed\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*(*(*us).wrapper).ce).name).val as *mut ::core::ffi::c_char,
                );
            }
            zval_ptr_dtor(&raw mut zretval);
            zval_ptr_dtor(
                (&raw mut args as *mut zval).offset(3 as ::core::ffi::c_int as isize) as *mut zval,
            );
        }
    }
    file_globals.user_stream_current_filename = ::core::ptr::null::<::core::ffi::c_char>();
    core_globals.in_user_include = old_in_user_include;
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        zval_ptr_dtor(&raw mut (*us).object);
        zend_list_delete((*(*us).wrapper).resource);
        _efree(us as *mut ::core::ffi::c_void);
    }
    return stream;
}
unsafe extern "C" fn user_wrapper_close(
    mut wrapper: *mut php_stream_wrapper,
    mut stream: *mut php_stream,
) -> ::core::ffi::c_int {
    let mut uwrap: *mut php_user_stream_wrapper =
        (*wrapper).abstract_0 as *mut php_user_stream_wrapper;
    zend_list_delete((*uwrap).resource);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn user_wrapper_opendir(
    mut wrapper: *mut php_stream_wrapper,
    mut filename: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut opened_path: *mut *mut zend_string,
    mut context: *mut php_stream_context,
) -> *mut php_stream {
    let mut func_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut call_result: zend_result = SUCCESS;
    let mut uwrap: *mut php_user_stream_wrapper =
        (*wrapper).abstract_0 as *mut php_user_stream_wrapper;
    let mut us: *mut php_userstream_data_t = ::core::ptr::null_mut::<php_userstream_data_t>();
    let mut zretval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut args: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    if php_zend_type_core::ptr_is_present(file_globals.user_stream_current_filename.is_null())
        && strcmp(filename, file_globals.user_stream_current_filename) == 0 as ::core::ffi::c_int
    {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"infinite recursion prevented\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<php_stream>();
    }
    file_globals.user_stream_current_filename = filename;
    us = (if 0 != 0 {
        if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_userstream_data_t>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<php_userstream_data_t>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<php_userstream_data_t>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<php_userstream_data_t>() as size_t)
    }) as *mut php_userstream_data_t;
    (*us).wrapper = uwrap;
    zend_gc_addref(&raw mut (*(*(*us).wrapper).resource).gc);
    user_stream_create_object(uwrap, context, &raw mut (*us).object);
    if !(zval_get_type(&raw mut (*us).object) as ::core::ffi::c_int == IS_UNDEF) {
        let mut _s: *const ::core::ffi::c_char = filename;
        let mut __z: *mut zval =
            (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval;
        let mut __s: *mut zend_string =
            zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        let mut __z_0: *mut zval =
            (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval;
        (*__z_0).value.lval = options as zend_long;
        (*__z_0).u1.type_info = IS_LONG as uint32_t;
        func_name = zend_string_init(
            b"dir_opendir\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"dir_opendir\0" as *const u8 as *const ::core::ffi::c_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        call_result = zend_call_method_if_exists(
            (*us).object.value.obj as *mut zend_object,
            func_name,
            &raw mut zretval,
            2 as uint32_t,
            &raw mut args as *mut zval,
        );
        zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
        zval_ptr_dtor(
            (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval,
        );
        if (call_result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"\"%s::dir_opendir\" is not implemented\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*(*(*us).wrapper).ce).name).val as *mut ::core::ffi::c_char,
            );
        } else if !((zval_get_type(&raw mut zretval) as ::core::ffi::c_int
            == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0)
        {
            if zend_is_true(&raw mut zretval) {
                stream = _php_stream_alloc(
                    &raw const php_stream_userspace_dir_ops,
                    us as *mut ::core::ffi::c_void,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    mode,
                );
                let mut _z1: *mut zval = &raw mut (*stream).wrapperdata;
                let mut _z2: *const zval = &raw mut (*us).object;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc).gc);
                }
            } else {
                php_stream_wrapper_log_error(
                    wrapper,
                    options,
                    b"\"%s::dir_opendir\" call failed\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*(*(*us).wrapper).ce).name).val as *mut ::core::ffi::c_char,
                );
            }
            zval_ptr_dtor(&raw mut zretval);
        }
    }
    file_globals.user_stream_current_filename = ::core::ptr::null::<::core::ffi::c_char>();
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        zval_ptr_dtor(&raw mut (*us).object);
        zend_list_delete((*(*us).wrapper).resource);
        _efree(us as *mut ::core::ffi::c_void);
    }
    return stream;
}
#[no_mangle]
pub unsafe extern "C" fn zif_stream_wrapper_register(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut protocol: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut uwrap: *mut php_user_stream_wrapper =
        ::core::ptr::null_mut::<php_user_stream_wrapper>();
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut rsrc: *mut zend_resource = ::core::ptr::null_mut::<zend_resource>();
    let mut flags: zend_long = 0 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"SC|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut protocol,
        &raw mut ce,
        &raw mut flags,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    uwrap = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<php_user_stream_wrapper>() as size_t,
    ) as *mut php_user_stream_wrapper;
    (*uwrap).ce = ce;
    (*uwrap).protoname = _estrndup(
        &raw mut (*protocol).val as *mut ::core::ffi::c_char,
        (*protocol).len,
    );
    (*uwrap).wrapper.wops = &raw const user_stream_wops;
    (*uwrap).wrapper.abstract_0 = uwrap as *mut ::core::ffi::c_void;
    (*uwrap).wrapper.is_url =
        (php_zend_type_core::flags_any_set(flags, PHP_STREAM_IS_URL as zend_long)) as ::core::ffi::c_int;
    rsrc = zend_register_resource(uwrap as *mut ::core::ffi::c_void, le_protocols);
    if php_register_url_stream_wrapper_volatile(protocol, &raw mut (*uwrap).wrapper)
        as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
    {
        (*uwrap).resource = rsrc;
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    if zend_hash_exists(
        _php_stream_get_url_stream_wrappers_hash(),
        protocol as *mut zend_string,
    ) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Protocol %s:// is already defined.\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*protocol).val as *mut ::core::ffi::c_char,
        );
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid protocol scheme specified. Unable to register wrapper class %s to %s://\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*uwrap).ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*protocol).val as *mut ::core::ffi::c_char,
        );
    }
    zend_list_delete(rsrc);
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_stream_wrapper_unregister(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut protocol: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut protocol,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut wrapper: *mut php_stream_wrapper = zend_hash_find_ptr(
        _php_stream_get_url_stream_wrappers_hash(),
        protocol as *mut zend_string,
    ) as *mut php_stream_wrapper;
    if php_unregister_url_stream_wrapper_volatile(protocol) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to unregister protocol %s://\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*protocol).val as *mut ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if (*wrapper).wops == &raw const user_stream_wops {
        let mut uwrap: *mut php_user_stream_wrapper = wrapper as *mut php_user_stream_wrapper;
        zend_list_delete((*uwrap).resource);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_stream_wrapper_restore(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut protocol: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut wrapper: *mut php_stream_wrapper = ::core::ptr::null_mut::<php_stream_wrapper>();
    let mut global_wrapper_hash: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut wrapper_hash: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut protocol,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    global_wrapper_hash = php_stream_get_url_stream_wrappers_hash_global();
    wrapper = zend_hash_find_ptr(global_wrapper_hash, protocol as *mut zend_string)
        as *mut php_stream_wrapper;
    if php_zend_type_core::ptr_is_absent(wrapper.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s:// never existed, nothing to restore\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*protocol).val as *mut ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    wrapper_hash = _php_stream_get_url_stream_wrappers_hash();
    if wrapper_hash == global_wrapper_hash
        || zend_hash_find_ptr(wrapper_hash, protocol as *mut zend_string)
            == wrapper as *mut ::core::ffi::c_void
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_NOTICE,
            b"%s:// was never changed, nothing to restore\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*protocol).val as *mut ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    php_unregister_url_stream_wrapper_volatile(protocol);
    if php_register_url_stream_wrapper_volatile(protocol, wrapper) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to restore original %s:// wrapper\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*protocol).val as *mut ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn php_userstreamop_write(
    mut stream: *mut php_stream,
    mut buf: *const ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut us: *mut php_userstream_data_t = (*stream).abstract_0 as *mut php_userstream_data_t;
    let mut args: [zval; 1] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 1];
    let mut didwrite: ssize_t = 0;
    let mut __z: *mut zval =
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s: *mut zend_string = zend_string_init(
        buf as *mut ::core::ffi::c_char,
        count,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    let mut orig_no_fclose: uint32_t = (*stream).flags & PHP_STREAM_FLAG_NO_FCLOSE as uint32_t;
    (*stream).flags |= PHP_STREAM_FLAG_NO_FCLOSE as uint32_t;
    let mut func_name: *mut zend_string = zend_string_init(
        b"stream_write\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"stream_write\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut call_result: zend_result = zend_call_method_if_exists(
        (*us).object.value.obj as *mut zend_object,
        func_name,
        &raw mut retval,
        1 as uint32_t,
        &raw mut args as *mut zval,
    );
    zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
    zval_ptr_dtor(
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval,
    );
    if (call_result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s::stream_write is not implemented!\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*us).wrapper).ce).name).val as *mut ::core::ffi::c_char,
        );
    }
    (*stream).flags &= !PHP_STREAM_FLAG_NO_FCLOSE as uint32_t;
    (*stream).flags |= orig_no_fclose;
    if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF {
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_FALSE {
        didwrite = -(1 as ::core::ffi::c_int) as ssize_t;
    } else {
        convert_to_long(&raw mut retval);
        didwrite = retval.value.lval as ssize_t;
    }
    if php_zend_type_core::value_is_positive(didwrite) && didwrite as size_t > count {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s::stream_write wrote %ld bytes more data than requested (%ld written, %ld max)\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*us).wrapper).ce).name).val as *mut ::core::ffi::c_char,
            (didwrite as size_t).wrapping_sub(count) as zend_long,
            didwrite as zend_long,
            count as zend_long,
        );
        didwrite = count as ssize_t;
    }
    zval_ptr_dtor(&raw mut retval);
    return didwrite;
}
unsafe extern "C" fn php_userstreamop_read(
    mut stream: *mut php_stream,
    mut buf: *mut ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut args: [zval; 1] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 1];
    let mut didread: size_t = 0 as size_t;
    let mut us: *mut php_userstream_data_t = (*stream).abstract_0 as *mut php_userstream_data_t;
    let mut orig_no_fclose: uint32_t = (*stream).flags & PHP_STREAM_FLAG_NO_FCLOSE as uint32_t;
    (*stream).flags |= PHP_STREAM_FLAG_NO_FCLOSE as uint32_t;
    let mut __z: *mut zval =
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z).value.lval = count as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    let mut func_name: *mut zend_string = zend_string_init(
        b"stream_read\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"stream_read\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut call_result: zend_result = zend_call_method_if_exists(
        (*us).object.value.obj as *mut zend_object,
        func_name,
        &raw mut retval,
        1 as uint32_t,
        &raw mut args as *mut zval,
    );
    zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
    if !((php_zend_type_core::value_is_zero(zval_get_type(&raw mut retval) as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0)
    {
        if (call_result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s::stream_read is not implemented!\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*(*us).wrapper).ce).name).val as *mut ::core::ffi::c_char,
            );
        } else if !(zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_FALSE) {
            if !try_convert_to_string(&raw mut retval) {
                zval_ptr_dtor(&raw mut retval);
            } else {
                didread = (*retval.value.str_0).len;
                if php_zend_type_core::value_is_positive(didread) {
                    if didread > count {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"%s::stream_read - read %ld bytes more data than requested (%ld read, %ld max) - excess data will be lost\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut (*(*(*(*us).wrapper).ce).name).val
                                as *mut ::core::ffi::c_char,
                            didread.wrapping_sub(count) as zend_long,
                            didread as zend_long,
                            count as zend_long,
                        );
                        didread = count;
                    }
                    memcpy(
                        buf as *mut ::core::ffi::c_void,
                        &raw mut (*retval.value.str_0).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        didread,
                    );
                }
                zval_ptr_dtor(&raw mut retval);
                retval.u1.type_info = IS_UNDEF as uint32_t;
                func_name = zend_string_init(
                    b"stream_eof\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"stream_eof\0" as *const u8 as *const ::core::ffi::c_char),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                call_result = zend_call_method_if_exists(
                    (*us).object.value.obj as *mut zend_object,
                    func_name,
                    &raw mut retval,
                    0 as uint32_t,
                    ::core::ptr::null_mut::<zval>(),
                );
                zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
                if (call_result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"%s::stream_eof is not implemented! Assuming EOF\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*(*(*(*us).wrapper).ce).name).val as *mut ::core::ffi::c_char,
                    );
                    (*stream).set_eof(1 as uint16_t as uint16_t);
                } else if (zval_get_type(&raw mut retval) as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    (*stream).set_eof(1 as uint16_t as uint16_t);
                } else {
                    if zend_is_true(&raw mut retval) {
                        (*stream).set_eof(1 as uint16_t as uint16_t);
                    }
                    zval_ptr_dtor(&raw mut retval);
                    (*stream).flags &= !PHP_STREAM_FLAG_NO_FCLOSE as uint32_t;
                    (*stream).flags |= orig_no_fclose;
                    return didread as ssize_t;
                }
            }
        }
    }
    (*stream).flags &= !PHP_STREAM_FLAG_NO_FCLOSE as uint32_t;
    (*stream).flags |= orig_no_fclose;
    return -(1 as ::core::ffi::c_int) as ssize_t;
}
unsafe extern "C" fn php_userstreamop_close(
    mut stream: *mut php_stream,
    mut close_handle: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut us: *mut php_userstream_data_t = (*stream).abstract_0 as *mut php_userstream_data_t;
    let mut func_name: *mut zend_string = zend_string_init(
        b"stream_close\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"stream_close\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_call_method_if_exists(
        (*us).object.value.obj as *mut zend_object,
        func_name,
        &raw mut retval,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
    );
    zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
    zval_ptr_dtor(&raw mut retval);
    zval_ptr_dtor(&raw mut (*us).object);
    (*us).object.u1.type_info = IS_UNDEF as uint32_t;
    _efree(us as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_userstreamop_flush(mut stream: *mut php_stream) -> ::core::ffi::c_int {
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut us: *mut php_userstream_data_t = (*stream).abstract_0 as *mut php_userstream_data_t;
    let mut orig_no_fclose: uint32_t = (*stream).flags & PHP_STREAM_FLAG_NO_FCLOSE as uint32_t;
    (*stream).flags |= PHP_STREAM_FLAG_NO_FCLOSE as uint32_t;
    let mut func_name: *mut zend_string = zend_string_init(
        b"stream_flush\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"stream_flush\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut call_result: zend_result = zend_call_method_if_exists(
        (*us).object.value.obj as *mut zend_object,
        func_name,
        &raw mut retval,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
    );
    zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
    (*stream).flags &= !PHP_STREAM_FLAG_NO_FCLOSE as uint32_t;
    (*stream).flags |= orig_no_fclose;
    let mut ret: ::core::ffi::c_int = if call_result as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
        && zval_get_type(&raw mut retval) as ::core::ffi::c_int != IS_UNDEF
        && php_zend_type_core::value_is_nonzero(zend_is_true(&raw mut retval) as ::core::ffi::c_int)
    {
        0 as ::core::ffi::c_int
    } else {
        -(1 as ::core::ffi::c_int)
    };
    zval_ptr_dtor(&raw mut retval);
    return ret;
}
unsafe extern "C" fn php_userstreamop_seek(
    mut stream: *mut php_stream,
    mut offset: zend_off_t,
    mut whence: ::core::ffi::c_int,
    mut newoffs: *mut zend_off_t,
) -> ::core::ffi::c_int {
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut ret: ::core::ffi::c_int = 0;
    let mut us: *mut php_userstream_data_t = (*stream).abstract_0 as *mut php_userstream_data_t;
    let mut args: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut __z: *mut zval =
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z).value.lval = offset as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    let mut __z_0: *mut zval =
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z_0).value.lval = whence as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    let mut orig_no_fclose: uint32_t = (*stream).flags & PHP_STREAM_FLAG_NO_FCLOSE as uint32_t;
    (*stream).flags |= PHP_STREAM_FLAG_NO_FCLOSE as uint32_t;
    let mut func_name: *mut zend_string = zend_string_init(
        b"stream_seek\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"stream_seek\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut call_result: zend_result = zend_call_method_if_exists(
        (*us).object.value.obj as *mut zend_object,
        func_name,
        &raw mut retval,
        2 as uint32_t,
        &raw mut args as *mut zval,
    );
    zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
    if call_result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
        (*stream).flags |= PHP_STREAM_FLAG_NO_SEEK as uint32_t;
        zval_ptr_dtor(&raw mut retval);
        ret = -(1 as ::core::ffi::c_int);
    } else {
        if call_result as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
            && zval_get_type(&raw mut retval) as ::core::ffi::c_int != IS_UNDEF
            && php_zend_type_core::value_is_nonzero(zend_is_true(&raw mut retval) as ::core::ffi::c_int)
        {
            ret = 0 as ::core::ffi::c_int;
        } else {
            ret = -(1 as ::core::ffi::c_int);
        }
        zval_ptr_dtor(&raw mut retval);
        retval.u1.type_info = IS_UNDEF as uint32_t;
        if !(php_zend_type_core::value_is_nonzero(ret)) {
            func_name = zend_string_init(
                b"stream_tell\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"stream_tell\0" as *const u8 as *const ::core::ffi::c_char),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            call_result = zend_call_method_if_exists(
                (*us).object.value.obj as *mut zend_object,
                func_name,
                &raw mut retval,
                0 as uint32_t,
                ::core::ptr::null_mut::<zval>(),
            );
            zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
            if call_result as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
                && zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_LONG
            {
                *newoffs = retval.value.lval as zend_off_t;
                ret = 0 as ::core::ffi::c_int;
            } else if (call_result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"%s::stream_tell is not implemented!\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*(*(*us).wrapper).ce).name).val as *mut ::core::ffi::c_char,
                );
                ret = -(1 as ::core::ffi::c_int);
            } else {
                ret = -(1 as ::core::ffi::c_int);
            }
            zval_ptr_dtor(&raw mut retval);
        }
    }
    (*stream).flags &= !PHP_STREAM_FLAG_NO_FCLOSE as uint32_t;
    (*stream).flags |= orig_no_fclose;
    return ret;
}
unsafe extern "C" fn statbuf_from_array(
    mut array: *const HashTable,
    mut ssb: *mut php_stream_statbuf,
) {
    let mut elem: *mut zval = ::core::ptr::null_mut::<zval>();
    memset(
        ssb as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stream_statbuf>() as size_t,
    );
    elem = zend_hash_str_find(
        array,
        b"dev\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(elem.is_null()) {
        (*ssb).sb.st_dev = zval_get_long(elem) as __dev_t;
    }
    elem = zend_hash_str_find(
        array,
        b"ino\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(elem.is_null()) {
        (*ssb).sb.st_ino = zval_get_long(elem) as __ino_t;
    }
    elem = zend_hash_str_find(
        array,
        b"mode\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(elem.is_null()) {
        (*ssb).sb.st_mode = zval_get_long(elem) as __mode_t;
    }
    elem = zend_hash_str_find(
        array,
        b"nlink\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(elem.is_null()) {
        (*ssb).sb.st_nlink = zval_get_long(elem) as __nlink_t;
    }
    elem = zend_hash_str_find(
        array,
        b"uid\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(elem.is_null()) {
        (*ssb).sb.st_uid = zval_get_long(elem) as __uid_t;
    }
    elem = zend_hash_str_find(
        array,
        b"gid\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(elem.is_null()) {
        (*ssb).sb.st_gid = zval_get_long(elem) as __gid_t;
    }
    elem = zend_hash_str_find(
        array,
        b"rdev\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(elem.is_null()) {
        (*ssb).sb.st_rdev = zval_get_long(elem) as __dev_t;
    }
    elem = zend_hash_str_find(
        array,
        b"size\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(elem.is_null()) {
        (*ssb).sb.st_size = zval_get_long(elem) as __off_t;
    }
    elem = zend_hash_str_find(
        array,
        b"atime\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(elem.is_null()) {
        (*ssb).sb.st_atim.tv_sec = zval_get_long(elem) as __time_t;
    }
    elem = zend_hash_str_find(
        array,
        b"mtime\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(elem.is_null()) {
        (*ssb).sb.st_mtim.tv_sec = zval_get_long(elem) as __time_t;
    }
    elem = zend_hash_str_find(
        array,
        b"ctime\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(elem.is_null()) {
        (*ssb).sb.st_ctim.tv_sec = zval_get_long(elem) as __time_t;
    }
    elem = zend_hash_str_find(
        array,
        b"blksize\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(elem.is_null()) {
        (*ssb).sb.st_blksize = zval_get_long(elem) as __blksize_t;
    }
    elem = zend_hash_str_find(
        array,
        b"blocks\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(elem.is_null()) {
        (*ssb).sb.st_blocks = zval_get_long(elem) as __blkcnt_t;
    }
}
unsafe extern "C" fn php_userstreamop_stat(
    mut stream: *mut php_stream,
    mut ssb: *mut php_stream_statbuf,
) -> ::core::ffi::c_int {
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut us: *mut php_userstream_data_t = (*stream).abstract_0 as *mut php_userstream_data_t;
    let mut ret: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut func_name: *mut zend_string = zend_string_init(
        b"stream_stat\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"stream_stat\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut call_result: zend_result = zend_call_method_if_exists(
        (*us).object.value.obj as *mut zend_object,
        func_name,
        &raw mut retval,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
    );
    zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
    if (call_result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s::stream_stat is not implemented!\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*us).wrapper).ce).name).val as *mut ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if (php_zend_type_core::value_is_zero(zval_get_type(&raw mut retval) as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if (zval_get_type(&raw mut retval) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        statbuf_from_array(retval.value.arr, ssb);
        ret = 0 as ::core::ffi::c_int;
    }
    zval_ptr_dtor(&raw mut retval);
    return ret;
}
unsafe extern "C" fn user_stream_set_check_liveliness(
    mut us: *const php_userstream_data_t,
) -> ::core::ffi::c_int {
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut func_name: *mut zend_string = zend_string_init(
        b"stream_eof\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"stream_eof\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut call_result: zend_result = zend_call_method_if_exists(
        (*us).object.value.obj as *mut zend_object,
        func_name,
        &raw mut retval,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
    );
    zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
    if (call_result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s::stream_eof is not implemented! Assuming EOF\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*us).wrapper).ce).name).val as *mut ::core::ffi::c_char,
        );
        return PHP_STREAM_OPTION_RETURN_ERR;
    }
    if (php_zend_type_core::value_is_zero(zval_get_type(&raw mut retval) as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return PHP_STREAM_OPTION_RETURN_ERR;
    }
    if (zval_get_type(&raw mut retval) as ::core::ffi::c_int == 2 as ::core::ffi::c_int
        || zval_get_type(&raw mut retval) as ::core::ffi::c_int == 3 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_TRUE {
            PHP_STREAM_OPTION_RETURN_ERR
        } else {
            PHP_STREAM_OPTION_RETURN_OK
        };
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s::stream_eof value must be of type bool, %s given\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*us).wrapper).ce).name).val as *mut ::core::ffi::c_char,
            zend_zval_value_name(&raw mut retval),
        );
        zval_ptr_dtor(&raw mut retval);
        return PHP_STREAM_OPTION_RETURN_ERR;
    };
}
unsafe extern "C" fn user_stream_set_locking(
    mut us: *const php_userstream_data_t,
    mut value: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zlock: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut lock: zend_long = 0 as zend_long;
    if php_zend_type_core::flags_any_set(value, LOCK_NB) {
        lock |= PHP_LOCK_NB as zend_long;
    }
    match value & !LOCK_NB {
        LOCK_SH => {
            lock |= PHP_LOCK_SH as zend_long;
        }
        LOCK_EX => {
            lock |= PHP_LOCK_EX as zend_long;
        }
        LOCK_UN => {
            lock |= PHP_LOCK_UN as zend_long;
        }
        _ => {}
    }
    let mut __z: *mut zval = &raw mut zlock;
    (*__z).value.lval = lock;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    let mut func_name: *mut zend_string = zend_string_init(
        b"stream_lock\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"stream_lock\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut call_result: zend_result = zend_call_method_if_exists(
        (*us).object.value.obj as *mut zend_object,
        func_name,
        &raw mut retval,
        1 as uint32_t,
        &raw mut zlock,
    );
    zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
    if (call_result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        if value == 0 as ::core::ffi::c_int {
            return PHP_STREAM_OPTION_RETURN_OK;
        }
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s::stream_lock is not implemented!\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*us).wrapper).ce).name).val as *mut ::core::ffi::c_char,
        );
        return PHP_STREAM_OPTION_RETURN_ERR;
    }
    if (php_zend_type_core::value_is_zero(zval_get_type(&raw mut retval) as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return PHP_STREAM_OPTION_RETURN_ERR;
    }
    if (zval_get_type(&raw mut retval) as ::core::ffi::c_int == 2 as ::core::ffi::c_int
        || zval_get_type(&raw mut retval) as ::core::ffi::c_int == 3 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return (zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_FALSE)
            as ::core::ffi::c_int;
    }
    zval_ptr_dtor(&raw mut retval);
    return PHP_STREAM_OPTION_RETURN_NOTIMPL;
}
unsafe extern "C" fn user_stream_set_truncation(
    mut us: *const php_userstream_data_t,
    mut value: ::core::ffi::c_int,
    mut ptrparam: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut func_name: *mut zend_string = zend_string_init(
        b"stream_truncate\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"stream_truncate\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    if value == PHP_STREAM_TRUNCATE_SUPPORTED {
        let mut zstr: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __z: *mut zval = &raw mut zstr;
        let mut __s: *mut zend_string = func_name;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info =
            (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        let mut is_callable: bool = zend_is_callable_ex(
            &raw mut zstr,
            (*us).object.value.obj as *mut zend_object,
            IS_CALLABLE_SUPPRESS_DEPRECATIONS as uint32_t,
            ::core::ptr::null_mut::<*mut zend_string>(),
            ::core::ptr::null_mut::<zend_fcall_info_cache>(),
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        );
        zval_ptr_dtor(&raw mut zstr);
        return if php_zend_type_core::value_is_nonzero(is_callable as ::core::ffi::c_int) {
            PHP_STREAM_OPTION_RETURN_OK
        } else {
            PHP_STREAM_OPTION_RETURN_ERR
        };
    }
    let mut new_size: ptrdiff_t = *(ptrparam as *mut ptrdiff_t);
    if (php_zend_type_core::value_is_negative(new_size)
        || new_size > 9223372036854775807 as ::core::ffi::c_long as ptrdiff_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
        return PHP_STREAM_OPTION_RETURN_ERR;
    }
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut size: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_0: *mut zval = &raw mut size;
    (*__z_0).value.lval = new_size as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    let mut call_result: zend_result = zend_call_method_if_exists(
        (*us).object.value.obj as *mut zend_object,
        func_name,
        &raw mut retval,
        1 as uint32_t,
        &raw mut size,
    );
    zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
    if (call_result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s::stream_truncate is not implemented!\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*us).wrapper).ce).name).val as *mut ::core::ffi::c_char,
        );
        return PHP_STREAM_OPTION_RETURN_ERR;
    }
    if (php_zend_type_core::value_is_zero(zval_get_type(&raw mut retval) as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return PHP_STREAM_OPTION_RETURN_ERR;
    }
    if (zval_get_type(&raw mut retval) as ::core::ffi::c_int == 2 as ::core::ffi::c_int
        || zval_get_type(&raw mut retval) as ::core::ffi::c_int == 3 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_TRUE {
            PHP_STREAM_OPTION_RETURN_OK
        } else {
            PHP_STREAM_OPTION_RETURN_ERR
        };
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s::stream_truncate value must be of type bool, %s given\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*us).wrapper).ce).name).val as *mut ::core::ffi::c_char,
            zend_zval_value_name(&raw mut retval),
        );
        zval_ptr_dtor(&raw mut retval);
        return PHP_STREAM_OPTION_RETURN_ERR;
    };
}
unsafe extern "C" fn user_stream_set_option(
    mut us: *const php_userstream_data_t,
    mut option: ::core::ffi::c_int,
    mut value: ::core::ffi::c_int,
    mut ptrparam: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut args: [zval; 3] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 3];
    let mut __z: *mut zval =
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z).value.lval = option as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    let mut __z_0: *mut zval =
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z_0).value.lval = value as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    args[2 as ::core::ffi::c_int as usize].u1.type_info = IS_NULL as uint32_t;
    if option == PHP_STREAM_OPTION_READ_TIMEOUT {
        let mut tv: timeval = *(ptrparam as *mut timeval);
        let mut __z_1: *mut zval =
            (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval;
        (*__z_1).value.lval = tv.tv_sec as zend_long;
        (*__z_1).u1.type_info = IS_LONG as uint32_t;
        let mut __z_2: *mut zval =
            (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize) as *mut zval;
        (*__z_2).value.lval = tv.tv_usec as zend_long;
        (*__z_2).u1.type_info = IS_LONG as uint32_t;
    } else if option == PHP_STREAM_OPTION_READ_BUFFER || option == PHP_STREAM_OPTION_WRITE_BUFFER {
        if php_zend_type_core::ptr_is_present(ptrparam.is_null()) {
            let mut __z_3: *mut zval =
                (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize) as *mut zval;
            (*__z_3).value.lval = *(ptrparam as *mut ::core::ffi::c_long) as zend_long;
            (*__z_3).u1.type_info = IS_LONG as uint32_t;
        } else {
            let mut __z_4: *mut zval =
                (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize) as *mut zval;
            (*__z_4).value.lval = 8192 as zend_long;
            (*__z_4).u1.type_info = IS_LONG as uint32_t;
        }
    }
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut func_name: *mut zend_string = zend_string_init(
        b"stream_set_option\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"stream_set_option\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut call_result: zend_result = zend_call_method_if_exists(
        (*us).object.value.obj as *mut zend_object,
        func_name,
        &raw mut retval,
        3 as uint32_t,
        &raw mut args as *mut zval,
    );
    zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
    if (call_result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s::stream_set_option is not implemented!\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*us).wrapper).ce).name).val as *mut ::core::ffi::c_char,
        );
        return PHP_STREAM_OPTION_RETURN_ERR;
    }
    if (php_zend_type_core::value_is_zero(zval_get_type(&raw mut retval) as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return PHP_STREAM_OPTION_RETURN_ERR;
    }
    let mut ret: ::core::ffi::c_int = 0;
    if zend_is_true(&raw mut retval) {
        ret = PHP_STREAM_OPTION_RETURN_OK;
    } else {
        ret = PHP_STREAM_OPTION_RETURN_ERR;
    }
    zval_ptr_dtor(&raw mut retval);
    return ret;
}
unsafe extern "C" fn php_userstreamop_set_option(
    mut stream: *mut php_stream,
    mut option: ::core::ffi::c_int,
    mut value: ::core::ffi::c_int,
    mut ptrparam: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut us: *mut php_userstream_data_t = (*stream).abstract_0 as *mut php_userstream_data_t;
    match option {
        PHP_STREAM_OPTION_CHECK_LIVENESS => return user_stream_set_check_liveliness(us),
        PHP_STREAM_OPTION_LOCKING => return user_stream_set_locking(us, value),
        PHP_STREAM_OPTION_TRUNCATE_API => {
            return user_stream_set_truncation(us, value, ptrparam);
        }
        PHP_STREAM_OPTION_READ_BUFFER
        | PHP_STREAM_OPTION_WRITE_BUFFER
        | PHP_STREAM_OPTION_READ_TIMEOUT
        | PHP_STREAM_OPTION_BLOCKING => {
            return user_stream_set_option(us, option, value, ptrparam);
        }
        _ => return PHP_STREAM_OPTION_RETURN_NOTIMPL,
    };
}
unsafe extern "C" fn user_wrapper_unlink(
    mut wrapper: *mut php_stream_wrapper,
    mut url: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut uwrap: *mut php_user_stream_wrapper =
        (*wrapper).abstract_0 as *mut php_user_stream_wrapper;
    let mut zretval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut args: [zval; 1] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 1];
    let mut object: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    user_stream_create_object(uwrap, context, &raw mut object);
    if zval_get_type(&raw mut object) as ::core::ffi::c_int == IS_UNDEF {
        return ret;
    }
    let mut _s: *const ::core::ffi::c_char = url;
    let mut __z: *mut zval =
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    let mut func_name: *mut zend_string = zend_string_init(
        b"unlink\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"unlink\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut call_result: zend_result = zend_call_method_if_exists(
        object.value.obj as *mut zend_object,
        func_name,
        &raw mut zretval,
        1 as uint32_t,
        &raw mut args as *mut zval,
    );
    zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
    zval_ptr_dtor(
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval,
    );
    zval_ptr_dtor(&raw mut object);
    if (call_result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s::unlink is not implemented!\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*uwrap).ce).name).val as *mut ::core::ffi::c_char,
        );
    } else if zval_get_type(&raw mut zretval) as ::core::ffi::c_int == IS_FALSE
        || zval_get_type(&raw mut zretval) as ::core::ffi::c_int == IS_TRUE
    {
        ret = (zval_get_type(&raw mut zretval) as ::core::ffi::c_int == IS_TRUE)
            as ::core::ffi::c_int;
    }
    zval_ptr_dtor(&raw mut zretval);
    return ret;
}
unsafe extern "C" fn user_wrapper_rename(
    mut wrapper: *mut php_stream_wrapper,
    mut url_from: *const ::core::ffi::c_char,
    mut url_to: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut uwrap: *mut php_user_stream_wrapper =
        (*wrapper).abstract_0 as *mut php_user_stream_wrapper;
    let mut zretval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut args: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut object: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    user_stream_create_object(uwrap, context, &raw mut object);
    if zval_get_type(&raw mut object) as ::core::ffi::c_int == IS_UNDEF {
        return ret;
    }
    let mut _s: *const ::core::ffi::c_char = url_from;
    let mut __z: *mut zval =
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    let mut _s_0: *const ::core::ffi::c_char = url_to;
    let mut __z_0: *mut zval =
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s_0: *mut zend_string =
        zend_string_init(_s_0, strlen(_s_0), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    let mut func_name: *mut zend_string = zend_string_init(
        b"rename\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"rename\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut call_result: zend_result = zend_call_method_if_exists(
        object.value.obj as *mut zend_object,
        func_name,
        &raw mut zretval,
        2 as uint32_t,
        &raw mut args as *mut zval,
    );
    zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
    zval_ptr_dtor(
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval,
    );
    zval_ptr_dtor(
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval,
    );
    zval_ptr_dtor(&raw mut object);
    if (call_result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s::rename is not implemented!\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*uwrap).ce).name).val as *mut ::core::ffi::c_char,
        );
    } else if zval_get_type(&raw mut zretval) as ::core::ffi::c_int == IS_FALSE
        || zval_get_type(&raw mut zretval) as ::core::ffi::c_int == IS_TRUE
    {
        ret = (zval_get_type(&raw mut zretval) as ::core::ffi::c_int == IS_TRUE)
            as ::core::ffi::c_int;
    }
    zval_ptr_dtor(&raw mut zretval);
    return ret;
}
unsafe extern "C" fn user_wrapper_mkdir(
    mut wrapper: *mut php_stream_wrapper,
    mut url: *const ::core::ffi::c_char,
    mut mode: ::core::ffi::c_int,
    mut options: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut uwrap: *mut php_user_stream_wrapper =
        (*wrapper).abstract_0 as *mut php_user_stream_wrapper;
    let mut zretval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut args: [zval; 3] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 3];
    let mut object: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    user_stream_create_object(uwrap, context, &raw mut object);
    if zval_get_type(&raw mut object) as ::core::ffi::c_int == IS_UNDEF {
        return ret;
    }
    let mut _s: *const ::core::ffi::c_char = url;
    let mut __z: *mut zval =
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_0: *mut zval =
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z_0).value.lval = mode as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    let mut __z_1: *mut zval =
        (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z_1).value.lval = options as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
    let mut func_name: *mut zend_string = zend_string_init(
        b"mkdir\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"mkdir\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut call_result: zend_result = zend_call_method_if_exists(
        object.value.obj as *mut zend_object,
        func_name,
        &raw mut zretval,
        3 as uint32_t,
        &raw mut args as *mut zval,
    );
    zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
    zval_ptr_dtor(
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval,
    );
    zval_ptr_dtor(&raw mut object);
    if (call_result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s::mkdir is not implemented!\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*uwrap).ce).name).val as *mut ::core::ffi::c_char,
        );
    } else if zval_get_type(&raw mut zretval) as ::core::ffi::c_int == IS_FALSE
        || zval_get_type(&raw mut zretval) as ::core::ffi::c_int == IS_TRUE
    {
        ret = (zval_get_type(&raw mut zretval) as ::core::ffi::c_int == IS_TRUE)
            as ::core::ffi::c_int;
    }
    zval_ptr_dtor(&raw mut zretval);
    return ret;
}
unsafe extern "C" fn user_wrapper_rmdir(
    mut wrapper: *mut php_stream_wrapper,
    mut url: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut uwrap: *mut php_user_stream_wrapper =
        (*wrapper).abstract_0 as *mut php_user_stream_wrapper;
    let mut zretval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut args: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut object: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    user_stream_create_object(uwrap, context, &raw mut object);
    if zval_get_type(&raw mut object) as ::core::ffi::c_int == IS_UNDEF {
        return ret;
    }
    let mut _s: *const ::core::ffi::c_char = url;
    let mut __z: *mut zval =
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_0: *mut zval =
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z_0).value.lval = options as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    let mut func_name: *mut zend_string = zend_string_init(
        b"rmdir\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"rmdir\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut call_result: zend_result = zend_call_method_if_exists(
        object.value.obj as *mut zend_object,
        func_name,
        &raw mut zretval,
        2 as uint32_t,
        &raw mut args as *mut zval,
    );
    zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
    zval_ptr_dtor(
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval,
    );
    zval_ptr_dtor(&raw mut object);
    if (call_result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s::rmdir is not implemented!\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*uwrap).ce).name).val as *mut ::core::ffi::c_char,
        );
    } else if zval_get_type(&raw mut zretval) as ::core::ffi::c_int == IS_FALSE
        || zval_get_type(&raw mut zretval) as ::core::ffi::c_int == IS_TRUE
    {
        ret = (zval_get_type(&raw mut zretval) as ::core::ffi::c_int == IS_TRUE)
            as ::core::ffi::c_int;
    }
    zval_ptr_dtor(&raw mut zretval);
    return ret;
}
unsafe extern "C" fn user_wrapper_metadata(
    mut wrapper: *mut php_stream_wrapper,
    mut url: *const ::core::ffi::c_char,
    mut option: ::core::ffi::c_int,
    mut value: *mut ::core::ffi::c_void,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut uwrap: *mut php_user_stream_wrapper =
        (*wrapper).abstract_0 as *mut php_user_stream_wrapper;
    let mut zretval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut args: [zval; 3] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 3];
    let mut object: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    match option {
        PHP_STREAM_META_TOUCH => {
            let mut __arr: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z: *mut zval =
                (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize) as *mut zval;
            (*__z).value.arr = __arr as *mut zend_array;
            (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
            if php_zend_type_core::ptr_is_present(value.is_null()) {
                let mut newtime: *mut utimbuf = value as *mut utimbuf;
                add_index_long(
                    (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize)
                        as *mut zval,
                    0 as zend_ulong,
                    (*newtime).modtime as zend_long,
                );
                add_index_long(
                    (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize)
                        as *mut zval,
                    1 as zend_ulong,
                    (*newtime).actime as zend_long,
                );
            }
        }
        PHP_STREAM_META_GROUP | PHP_STREAM_META_OWNER | PHP_STREAM_META_ACCESS => {
            let mut __z_0: *mut zval =
                (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize) as *mut zval;
            (*__z_0).value.lval = *(value as *mut ::core::ffi::c_long) as zend_long;
            (*__z_0).u1.type_info = IS_LONG as uint32_t;
        }
        PHP_STREAM_META_GROUP_NAME | PHP_STREAM_META_OWNER_NAME => {
            let mut _s: *const ::core::ffi::c_char = value as *const ::core::ffi::c_char;
            let mut __z_1: *mut zval =
                (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize) as *mut zval;
            let mut __s: *mut zend_string =
                zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
            (*__z_1).value.str_0 = __s as *mut zend_string;
            (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        }
        _ => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Unknown option %d for stream_metadata\0" as *const u8
                    as *const ::core::ffi::c_char,
                option,
            );
            return ret;
        }
    }
    user_stream_create_object(uwrap, context, &raw mut object);
    if zval_get_type(&raw mut object) as ::core::ffi::c_int == IS_UNDEF {
        zval_ptr_dtor(
            (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize) as *mut zval,
        );
        return ret;
    }
    let mut _s_0: *const ::core::ffi::c_char = url;
    let mut __z_2: *mut zval =
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s_0: *mut zend_string =
        zend_string_init(_s_0, strlen(_s_0), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z_2).value.str_0 = __s_0 as *mut zend_string;
    (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_3: *mut zval =
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z_3).value.lval = option as zend_long;
    (*__z_3).u1.type_info = IS_LONG as uint32_t;
    let mut func_name: *mut zend_string = zend_string_init(
        b"stream_metadata\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"stream_metadata\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut call_result: zend_result = zend_call_method_if_exists(
        object.value.obj as *mut zend_object,
        func_name,
        &raw mut zretval,
        3 as uint32_t,
        &raw mut args as *mut zval,
    );
    zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
    zval_ptr_dtor(
        (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize) as *mut zval,
    );
    zval_ptr_dtor(
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval,
    );
    zval_ptr_dtor(&raw mut object);
    if (call_result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s::stream_metadata is not implemented!\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*uwrap).ce).name).val as *mut ::core::ffi::c_char,
        );
    } else if zval_get_type(&raw mut zretval) as ::core::ffi::c_int == IS_FALSE
        || zval_get_type(&raw mut zretval) as ::core::ffi::c_int == IS_TRUE
    {
        ret = (zval_get_type(&raw mut zretval) as ::core::ffi::c_int == IS_TRUE)
            as ::core::ffi::c_int;
    }
    zval_ptr_dtor(&raw mut zretval);
    return ret;
}
unsafe extern "C" fn user_wrapper_stat_url(
    mut wrapper: *mut php_stream_wrapper,
    mut url: *const ::core::ffi::c_char,
    mut flags: ::core::ffi::c_int,
    mut ssb: *mut php_stream_statbuf,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut uwrap: *mut php_user_stream_wrapper =
        (*wrapper).abstract_0 as *mut php_user_stream_wrapper;
    let mut zretval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut args: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut object: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut ret: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    user_stream_create_object(uwrap, context, &raw mut object);
    if zval_get_type(&raw mut object) as ::core::ffi::c_int == IS_UNDEF {
        return -(1 as ::core::ffi::c_int);
    }
    let mut _s: *const ::core::ffi::c_char = url;
    let mut __z: *mut zval =
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_0: *mut zval =
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z_0).value.lval = flags as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    let mut func_name: *mut zend_string = zend_string_init(
        b"url_stat\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"url_stat\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut call_result: zend_result = zend_call_method_if_exists(
        object.value.obj as *mut zend_object,
        func_name,
        &raw mut zretval,
        2 as uint32_t,
        &raw mut args as *mut zval,
    );
    zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
    zval_ptr_dtor(
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval,
    );
    zval_ptr_dtor(&raw mut object);
    if (call_result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s::url_stat is not implemented!\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*uwrap).ce).name).val as *mut ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if (php_zend_type_core::value_is_zero(zval_get_type(&raw mut zretval) as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if (zval_get_type(&raw mut zretval) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        statbuf_from_array(zretval.value.arr, ssb);
        ret = 0 as ::core::ffi::c_int;
    }
    zval_ptr_dtor(&raw mut zretval);
    return ret;
}
unsafe extern "C" fn php_userstreamop_readdir(
    mut stream: *mut php_stream,
    mut buf: *mut ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut didread: size_t = 0 as size_t;
    let mut us: *mut php_userstream_data_t = (*stream).abstract_0 as *mut php_userstream_data_t;
    let mut ent: *mut php_stream_dirent = buf as *mut php_stream_dirent;
    if count != ::core::mem::size_of::<php_stream_dirent>() as usize {
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    let mut func_name: *mut zend_string = zend_string_init(
        b"dir_readdir\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"dir_readdir\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut call_result: zend_result = zend_call_method_if_exists(
        (*us).object.value.obj as *mut zend_object,
        func_name,
        &raw mut retval,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
    );
    zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
    if (call_result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s::dir_readdir is not implemented!\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*us).wrapper).ce).name).val as *mut ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    if (php_zend_type_core::value_is_zero(zval_get_type(&raw mut retval) as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    if zval_get_type(&raw mut retval) as ::core::ffi::c_int != IS_FALSE
        && zval_get_type(&raw mut retval) as ::core::ffi::c_int != IS_TRUE
    {
        if !try_convert_to_string(&raw mut retval) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zval_ptr_dtor(&raw mut retval);
            return -(1 as ::core::ffi::c_int) as ssize_t;
        }
        let mut php_str_len: size_t = 0;
        if (*retval.value.str_0).len
            >= ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as usize
        {
            php_str_len = (::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as usize)
                .wrapping_sub(1 as usize) as size_t;
        } else {
            php_str_len = (*retval.value.str_0).len;
        }
        memcpy(
            &raw mut (*ent).d_name as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            &raw mut (*retval.value.str_0).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            php_str_len,
        );
        (*ent).d_name[php_str_len as usize] = '\0' as i32 as ::core::ffi::c_char;
        (*ent).d_type = DT_UNKNOWN as ::core::ffi::c_int as ::core::ffi::c_uchar;
        didread = ::core::mem::size_of::<php_stream_dirent>() as usize as size_t;
    }
    zval_ptr_dtor(&raw mut retval);
    return didread as ssize_t;
}
unsafe extern "C" fn php_userstreamop_closedir(
    mut stream: *mut php_stream,
    mut close_handle: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut us: *mut php_userstream_data_t = (*stream).abstract_0 as *mut php_userstream_data_t;
    let mut func_name: *mut zend_string = zend_string_init(
        b"dir_closedir\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"dir_closedir\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_call_method_if_exists(
        (*us).object.value.obj as *mut zend_object,
        func_name,
        &raw mut retval,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
    );
    zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
    zval_ptr_dtor(&raw mut retval);
    zval_ptr_dtor(&raw mut (*us).object);
    (*us).object.u1.type_info = IS_UNDEF as uint32_t;
    _efree(us as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_userstreamop_rewinddir(
    mut stream: *mut php_stream,
    mut offset: zend_off_t,
    mut whence: ::core::ffi::c_int,
    mut newoffs: *mut zend_off_t,
) -> ::core::ffi::c_int {
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut us: *mut php_userstream_data_t = (*stream).abstract_0 as *mut php_userstream_data_t;
    let mut func_name: *mut zend_string = zend_string_init(
        b"dir_rewinddir\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"dir_rewinddir\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_call_method_if_exists(
        (*us).object.value.obj as *mut zend_object,
        func_name,
        &raw mut retval,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
    );
    zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
    zval_ptr_dtor(&raw mut retval);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_userstreamop_cast(
    mut stream: *mut php_stream,
    mut castas: ::core::ffi::c_int,
    mut retptr: *mut *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut us: *mut php_userstream_data_t = (*stream).abstract_0 as *mut php_userstream_data_t;
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut args: [zval; 1] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 1];
    let mut intstream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut ret: ::core::ffi::c_int = FAILURE as ::core::ffi::c_int;
    let mut report_errors: bool = php_zend_type_core::ptr_is_present(retptr.is_null());
    match castas {
        PHP_STREAM_AS_FD_FOR_SELECT => {
            let mut __z: *mut zval =
                (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval;
            (*__z).value.lval = 3 as zend_long;
            (*__z).u1.type_info = IS_LONG as uint32_t;
        }
        _ => {
            let mut __z_0: *mut zval =
                (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval;
            (*__z_0).value.lval = 0 as zend_long;
            (*__z_0).u1.type_info = IS_LONG as uint32_t;
        }
    }
    let mut orig_no_fclose: uint32_t = (*stream).flags & PHP_STREAM_FLAG_NO_FCLOSE as uint32_t;
    (*stream).flags |= PHP_STREAM_FLAG_NO_FCLOSE as uint32_t;
    let mut func_name: *mut zend_string = zend_string_init(
        b"stream_cast\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"stream_cast\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut call_result: zend_result = zend_call_method_if_exists(
        (*us).object.value.obj as *mut zend_object,
        func_name,
        &raw mut retval,
        1 as uint32_t,
        &raw mut args as *mut zval,
    );
    zend_string_release_ex(func_name as *mut zend_string, false_0 != 0);
    if (call_result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        if report_errors {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s::stream_cast is not implemented!\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*(*us).wrapper).ce).name).val as *mut ::core::ffi::c_char,
            );
        }
    } else {
        if zend_is_true(&raw mut retval) {
            intstream = zend_fetch_resource2_ex(
                &raw mut retval,
                b"stream\0" as *const u8 as *const ::core::ffi::c_char,
                php_file_le_stream(),
                php_file_le_pstream(),
            ) as *mut php_stream;
            if php_zend_type_core::ptr_is_absent(intstream.is_null()) {
                if report_errors {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"%s::stream_cast must return a stream resource\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*(*(*(*us).wrapper).ce).name).val as *mut ::core::ffi::c_char,
                    );
                }
            } else if intstream == stream {
                if report_errors {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"%s::stream_cast must not return itself\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*(*(*(*us).wrapper).ce).name).val as *mut ::core::ffi::c_char,
                    );
                }
                intstream = ::core::ptr::null_mut::<php_stream>();
            } else {
                ret = _php_stream_cast(intstream, castas, retptr, 1 as ::core::ffi::c_int)
                    as ::core::ffi::c_int;
            }
        }
        zval_ptr_dtor(&raw mut retval);
    }
    (*stream).flags &= !PHP_STREAM_FLAG_NO_FCLOSE as uint32_t;
    (*stream).flags |= orig_no_fclose;
    return ret;
}
#[no_mangle]
pub static mut php_stream_userspace_ops: php_stream_ops = unsafe {
    _php_stream_ops {
        write: Some(
            php_userstreamop_write
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        read: Some(
            php_userstreamop_read
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        close: Some(
            php_userstreamop_close
                as unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
        ),
        flush: Some(
            php_userstreamop_flush as unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int,
        ),
        label: b"user-space\0" as *const u8 as *const ::core::ffi::c_char,
        seek: Some(
            php_userstreamop_seek
                as unsafe extern "C" fn(
                    *mut php_stream,
                    zend_off_t,
                    ::core::ffi::c_int,
                    *mut zend_off_t,
                ) -> ::core::ffi::c_int,
        ),
        cast: Some(
            php_userstreamop_cast
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                    *mut *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        stat: Some(
            php_userstreamop_stat
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_statbuf,
                ) -> ::core::ffi::c_int,
        ),
        set_option: Some(
            php_userstreamop_set_option
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    }
};
#[no_mangle]
pub static mut php_stream_userspace_dir_ops: php_stream_ops = unsafe {
    _php_stream_ops {
        write: None,
        read: Some(
            php_userstreamop_readdir
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        close: Some(
            php_userstreamop_closedir
                as unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
        ),
        flush: None,
        label: b"user-space-dir\0" as *const u8 as *const ::core::ffi::c_char,
        seek: Some(
            php_userstreamop_rewinddir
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
pub const LOCK_SH: ::core::ffi::c_int = 1;
pub const LOCK_EX: ::core::ffi::c_int = 2;
pub const LOCK_UN: ::core::ffi::c_int = 8;
pub const LOCK_NB: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const PHP_LOCK_SH: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_LOCK_EX: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_LOCK_UN: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const PHP_LOCK_NB: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
unsafe extern "C" fn register_userspace_symbols(mut module_number: ::core::ffi::c_int) {
    zend_register_long_constant(
        b"STREAM_USE_PATH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t).wrapping_sub(1 as size_t),
        0x1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_IGNORE_URL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t).wrapping_sub(1 as size_t),
        0x2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_REPORT_ERRORS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t).wrapping_sub(1 as size_t),
        0x8 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_MUST_SEEK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t).wrapping_sub(1 as size_t),
        0x10 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_URL_STAT_LINK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t).wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_URL_STAT_QUIET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t).wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_MKDIR_RECURSIVE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t).wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_IS_URL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t).wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_OPTION_BLOCKING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t).wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_OPTION_READ_TIMEOUT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t).wrapping_sub(1 as size_t),
        4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_OPTION_READ_BUFFER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t).wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_OPTION_WRITE_BUFFER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t).wrapping_sub(1 as size_t),
        3 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_BUFFER_NONE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t).wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_BUFFER_LINE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t).wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_BUFFER_FULL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t).wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CAST_AS_STREAM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t).wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CAST_FOR_SELECT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t).wrapping_sub(1 as size_t),
        3 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_META_TOUCH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t).wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_META_OWNER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t).wrapping_sub(1 as size_t),
        3 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_META_OWNER_NAME\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t).wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_META_GROUP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t).wrapping_sub(1 as size_t),
        5 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_META_GROUP_NAME\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t).wrapping_sub(1 as size_t),
        4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_META_ACCESS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t).wrapping_sub(1 as size_t),
        6 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
