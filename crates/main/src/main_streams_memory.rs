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
    fn strpbrk(
        __s: *const ::core::ffi::c_char,
        __accept: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn add_assoc_bool_ex(arg: *mut zval, key: *const ::core::ffi::c_char, key_len: size_t, b: bool);
    fn add_assoc_stringl_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
        length: size_t,
    );
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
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
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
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
    fn zend_hash_copy(
        target: *mut HashTable,
        source: *const HashTable,
        pCopyConstructor: copy_ctor_func_t,
    );
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_add_ref(p: *mut zval);
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn _php_stream_alloc(
        ops: *const php_stream_ops,
        abstract_0: *mut ::core::ffi::c_void,
        persistent_id: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> *mut php_stream;
    fn php_stream_encloses(
        enclosing: *mut php_stream,
        enclosed: *mut php_stream,
    ) -> *mut php_stream;
    fn _php_stream_free_enclosed(
        stream_enclosed: *mut php_stream,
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
    fn _php_stream_stat(
        stream: *mut php_stream,
        ssb: *mut php_stream_statbuf,
    ) -> ::core::ffi::c_int;
    fn _php_stream_set_option(
        stream: *mut php_stream,
        option: ::core::ffi::c_int,
        value: ::core::ffi::c_int,
        ptrparam: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn _php_stream_cast(
        stream: *mut php_stream,
        castas: ::core::ffi::c_int,
        ret: *mut *mut ::core::ffi::c_void,
        show_err: ::core::ffi::c_int,
    ) -> zend_result;
    fn php_stream_wrapper_log_error(
        wrapper: *const php_stream_wrapper,
        options: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    static mut php_stream_stdio_ops: php_stream_ops;
    fn _php_stream_fopen_tmpfile(dummy: ::core::ffi::c_int) -> *mut php_stream;
    fn _php_stream_fopen_temporary_file(
        dir: *const ::core::ffi::c_char,
        pfx: *const ::core::ffi::c_char,
        opened_path: *mut *mut zend_string,
    ) -> *mut php_stream;
    fn php_url_decode(str: *mut ::core::ffi::c_char, len: size_t) -> size_t;
    fn php_base64_decode_ex(_: *const ::core::ffi::c_uchar, _: size_t, _: bool)
        -> *mut zend_string;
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
pub type ssize_t = isize;
pub type time_t = __time_t;
pub type int64_t = __int64_t;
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
pub type copy_ctor_func_t = Option<unsafe extern "C" fn(*mut zval) -> ()>;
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

// Hand-written bitfield accessors (round 8): the c2rust-bitfields
// derive was dropped (the crate is not a dependency). Bit layout
// mirrors main/php_streams.h; the storage field holds the u16
// little-endian.
impl _php_stream {
    pub fn eof(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 3) & 1
    }
    pub fn set_eof(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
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
pub struct php_stream_memory_data {
    pub data: *mut zend_string,
    pub fpos: size_t,
    pub mode: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_stream_temp_data {
    pub innerstream: *mut php_stream,
    pub smax: size_t,
    pub mode: ::core::ffi::c_int,
    pub meta: zval,
    pub tmpdir: *mut ::core::ffi::c_char,
}
pub const SEEK_SET: ::core::ffi::c_int = 0;
pub const SEEK_CUR: ::core::ffi::c_int = 1;
pub const SEEK_END: ::core::ffi::c_int = 2;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn add_assoc_bool(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut b: bool,
) {
    add_assoc_bool_ex(arg, key, strlen(key), b);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_stringl(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    add_assoc_stringl_ex(arg, key, strlen(key), str, length);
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
unsafe extern "C" fn zend_string_separate(
    mut s: *mut zend_string,
    mut persistent: bool,
) -> *mut zend_string {
    if php_zend_type_core::flags_any_set(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        || zend_gc_refcount(&raw mut (*s).gc) > 1 as uint32_t
    {
        if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            zend_gc_delref(&raw mut (*s).gc);
        }
        return zend_string_init(
            &raw mut (*s).val as *mut ::core::ffi::c_char,
            (*s).len,
            persistent,
        );
    }
    zend_string_forget_hash_val(s);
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
pub const S_IFREG: ::core::ffi::c_int = __S_IFREG;
pub const PHP_STREAM_FLAG_NO_BUFFER: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_TRUNCATE_API: ::core::ffi::c_int = 10;
pub const PHP_STREAM_TRUNCATE_SUPPORTED: ::core::ffi::c_int = 0;
pub const PHP_STREAM_TRUNCATE_SET_SIZE: ::core::ffi::c_int = 1;
pub const PHP_STREAM_OPTION_META_DATA_API: ::core::ffi::c_int = 11;
pub const PHP_STREAM_OPTION_RETURN_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_RETURN_ERR: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const PHP_STREAM_OPTION_RETURN_NOTIMPL: ::core::ffi::c_int = -(2 as ::core::ffi::c_int);
pub const PHP_STREAM_AS_STDIO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn php_stream_memory_write(
    mut stream: *mut php_stream,
    mut buf: *const ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut ms: *mut php_stream_memory_data = (*stream).abstract_0 as *mut php_stream_memory_data;
    if php_zend_type_core::flags_any_set((*ms).mode, TEMP_STREAM_READONLY) {
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    let mut data_len: size_t = (*(*ms).data).len;
    if php_zend_type_core::flags_any_set((*ms).mode, TEMP_STREAM_APPEND) {
        (*ms).fpos = data_len;
    }
    if (*ms).fpos.wrapping_add(count) > data_len {
        let mut grown: *mut zend_string = zend_string_frealloc(
            (*ms).data as *mut zend_string,
            (*ms).fpos.wrapping_add(count),
            0 as ::core::ffi::c_int != 0,
            true_0 != 0,
        ) as *mut zend_string;
        if php_zend_type_core::ptr_is_absent(grown.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return -(1 as ::core::ffi::c_int) as ssize_t;
        }
        (*ms).data = grown;
        if (*ms).fpos > data_len {
            memset(
                (&raw mut (*(*ms).data).val as *mut ::core::ffi::c_char).offset(data_len as isize)
                    as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                (*ms).fpos.wrapping_sub(data_len),
            );
        }
    } else {
        (*ms).data =
            zend_string_separate((*ms).data as *mut zend_string, 0 as ::core::ffi::c_int != 0)
                as *mut zend_string;
    }
    if php_zend_type_core::value_is_nonzero(count) {
        memcpy(
            (&raw mut (*(*ms).data).val as *mut ::core::ffi::c_char).offset((*ms).fpos as isize)
                as *mut ::core::ffi::c_void,
            buf as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            count,
        );
        *(&raw mut (*(*ms).data).val as *mut ::core::ffi::c_char)
            .offset((*(*ms).data).len as isize) = '\0' as i32 as ::core::ffi::c_char;
        (*ms).fpos = (*ms).fpos.wrapping_add(count);
    }
    return count as ssize_t;
}
unsafe extern "C" fn php_stream_memory_read(
    mut stream: *mut php_stream,
    mut buf: *mut ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut ms: *mut php_stream_memory_data = (*stream).abstract_0 as *mut php_stream_memory_data;
    if (*ms).fpos >= (*(*ms).data).len {
        (*stream).set_eof(1 as uint16_t as uint16_t);
        count = 0 as size_t;
    } else {
        if (*ms).fpos.wrapping_add(count) > (*(*ms).data).len {
            count = (*(*ms).data).len.wrapping_sub((*ms).fpos);
        }
        if php_zend_type_core::value_is_nonzero(count) {
            memcpy(
                buf as *mut ::core::ffi::c_void,
                (&raw mut (*(*ms).data).val as *mut ::core::ffi::c_char).offset((*ms).fpos as isize)
                    as *const ::core::ffi::c_void,
                count,
            );
            (*ms).fpos = (*ms).fpos.wrapping_add(count);
        }
    }
    return count as ssize_t;
}
unsafe extern "C" fn php_stream_memory_close(
    mut stream: *mut php_stream,
    mut close_handle: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ms: *mut php_stream_memory_data = (*stream).abstract_0 as *mut php_stream_memory_data;
    zend_string_release((*ms).data as *mut zend_string);
    _efree(ms as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_stream_memory_flush(mut stream: *mut php_stream) -> ::core::ffi::c_int {
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_stream_memory_seek(
    mut stream: *mut php_stream,
    mut offset: zend_off_t,
    mut whence: ::core::ffi::c_int,
    mut newoffs: *mut zend_off_t,
) -> ::core::ffi::c_int {
    let mut ms: *mut php_stream_memory_data = (*stream).abstract_0 as *mut php_stream_memory_data;
    match whence {
        SEEK_CUR => {
            if php_zend_type_core::value_is_negative(offset) {
                if (*ms).fpos < -offset as size_t {
                    (*ms).fpos = 0 as size_t;
                    *newoffs = -(1 as ::core::ffi::c_int) as zend_off_t;
                    return -(1 as ::core::ffi::c_int);
                } else {
                    (*ms).fpos = (*ms).fpos.wrapping_add(offset as size_t);
                    *newoffs = (*ms).fpos as zend_off_t;
                    (*stream).set_eof(0 as uint16_t as uint16_t);
                    (*stream).set_fatal_error(0 as uint16_t as uint16_t);
                    return 0 as ::core::ffi::c_int;
                }
            } else {
                (*stream).set_eof(0 as uint16_t as uint16_t);
                (*stream).set_fatal_error(0 as uint16_t as uint16_t);
                (*ms).fpos = (*ms).fpos.wrapping_add(offset as size_t);
                *newoffs = (*ms).fpos as zend_off_t;
                return 0 as ::core::ffi::c_int;
            }
        }
        SEEK_SET => {
            if php_zend_type_core::value_is_negative(offset) {
                (*ms).fpos = 0 as size_t;
                *newoffs = -(1 as ::core::ffi::c_int) as zend_off_t;
                return -(1 as ::core::ffi::c_int);
            } else {
                (*ms).fpos = offset as size_t;
                *newoffs = (*ms).fpos as zend_off_t;
                (*stream).set_eof(0 as uint16_t as uint16_t);
                (*stream).set_fatal_error(0 as uint16_t as uint16_t);
                return 0 as ::core::ffi::c_int;
            }
        }
        SEEK_END => {
            if php_zend_type_core::value_is_positive(offset) {
                (*ms).fpos = (*(*ms).data).len.wrapping_add(offset as size_t);
                *newoffs = (*ms).fpos as zend_off_t;
                (*stream).set_eof(0 as uint16_t as uint16_t);
                (*stream).set_fatal_error(0 as uint16_t as uint16_t);
                return 0 as ::core::ffi::c_int;
            } else if (*(*ms).data).len < -offset as size_t {
                (*ms).fpos = 0 as size_t;
                *newoffs = -(1 as ::core::ffi::c_int) as zend_off_t;
                return -(1 as ::core::ffi::c_int);
            } else {
                (*ms).fpos = (*(*ms).data).len.wrapping_add(offset as size_t);
                *newoffs = (*ms).fpos as zend_off_t;
                (*stream).set_eof(0 as uint16_t as uint16_t);
                (*stream).set_fatal_error(0 as uint16_t as uint16_t);
                return 0 as ::core::ffi::c_int;
            }
        }
        _ => {
            *newoffs = (*ms).fpos as zend_off_t;
            return -(1 as ::core::ffi::c_int);
        }
    };
}
unsafe extern "C" fn php_stream_memory_cast(
    mut stream: *mut php_stream,
    mut castas: ::core::ffi::c_int,
    mut ret: *mut *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    return FAILURE as ::core::ffi::c_int;
}
unsafe extern "C" fn php_stream_memory_stat(
    mut stream: *mut php_stream,
    mut ssb: *mut php_stream_statbuf,
) -> ::core::ffi::c_int {
    let mut timestamp: time_t = 0 as time_t;
    let mut ms: *mut php_stream_memory_data = (*stream).abstract_0 as *mut php_stream_memory_data;
    memset(
        ssb as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stream_statbuf>() as size_t,
    );
    (*ssb).sb.st_mode = (if php_zend_type_core::flags_any_set((*ms).mode, TEMP_STREAM_READONLY) {
        0o444 as ::core::ffi::c_int
    } else {
        0o666 as ::core::ffi::c_int
    }) as __mode_t;
    (*ssb).sb.st_size = (*(*ms).data).len as __off_t;
    (*ssb).sb.st_mode |= S_IFREG as __mode_t;
    (*ssb).sb.st_mtim.tv_sec = timestamp as __time_t;
    (*ssb).sb.st_atim.tv_sec = timestamp as __time_t;
    (*ssb).sb.st_ctim.tv_sec = timestamp as __time_t;
    (*ssb).sb.st_nlink = 1 as __nlink_t;
    (*ssb).sb.st_rdev = -(1 as ::core::ffi::c_int) as __dev_t;
    (*ssb).sb.st_dev = 0xc as __dev_t;
    (*ssb).sb.st_ino = 0 as __ino_t;
    (*ssb).sb.st_blksize = -(1 as ::core::ffi::c_int) as __blksize_t;
    (*ssb).sb.st_blocks = -(1 as ::core::ffi::c_int) as __blkcnt_t;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_stream_memory_set_option(
    mut stream: *mut php_stream,
    mut option: ::core::ffi::c_int,
    mut value: ::core::ffi::c_int,
    mut ptrparam: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut ms: *mut php_stream_memory_data = (*stream).abstract_0 as *mut php_stream_memory_data;
    let mut newsize: size_t = 0;
    match option {
        PHP_STREAM_OPTION_TRUNCATE_API => match value {
            PHP_STREAM_TRUNCATE_SUPPORTED => return PHP_STREAM_OPTION_RETURN_OK,
            PHP_STREAM_TRUNCATE_SET_SIZE => {
                if php_zend_type_core::flags_any_set((*ms).mode, TEMP_STREAM_READONLY) {
                    return PHP_STREAM_OPTION_RETURN_ERR;
                }
                newsize = *(ptrparam as *mut size_t);
                if newsize <= (*(*ms).data).len {
                    let mut new_data: *mut zend_string = zend_string_ftruncate(
                        (*ms).data as *mut zend_string,
                        newsize,
                        0 as ::core::ffi::c_int != 0,
                        true_0 != 0,
                    ) as *mut zend_string;
                    if php_zend_type_core::ptr_is_absent(new_data.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        return PHP_STREAM_OPTION_RETURN_ERR;
                    }
                    (*ms).data = new_data;
                    if newsize < (*ms).fpos {
                        (*ms).fpos = newsize;
                    }
                } else {
                    let mut old_size: size_t = (*(*ms).data).len;
                    let mut new_data_0: *mut zend_string = zend_string_frealloc(
                        (*ms).data as *mut zend_string,
                        newsize,
                        0 as ::core::ffi::c_int != 0,
                        true_0 != 0,
                    )
                        as *mut zend_string;
                    if php_zend_type_core::ptr_is_absent(new_data_0.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        return PHP_STREAM_OPTION_RETURN_ERR;
                    }
                    (*ms).data = new_data_0;
                    memset(
                        (&raw mut (*(*ms).data).val as *mut ::core::ffi::c_char)
                            .offset(old_size as isize)
                            as *mut ::core::ffi::c_void,
                        0 as ::core::ffi::c_int,
                        newsize.wrapping_sub(old_size),
                    );
                }
                *(&raw mut (*(*ms).data).val as *mut ::core::ffi::c_char)
                    .offset((*(*ms).data).len as isize) = '\0' as i32 as ::core::ffi::c_char;
                return PHP_STREAM_OPTION_RETURN_OK;
            }
            _ => {}
        },
        _ => {}
    }
    return PHP_STREAM_OPTION_RETURN_NOTIMPL;
}
#[no_mangle]
pub static mut php_stream_memory_ops: php_stream_ops = unsafe {
    _php_stream_ops {
        write: Some(
            php_stream_memory_write
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        read: Some(
            php_stream_memory_read
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        close: Some(
            php_stream_memory_close
                as unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
        ),
        flush: Some(
            php_stream_memory_flush as unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int,
        ),
        label: b"MEMORY\0" as *const u8 as *const ::core::ffi::c_char,
        seek: Some(
            php_stream_memory_seek
                as unsafe extern "C" fn(
                    *mut php_stream,
                    zend_off_t,
                    ::core::ffi::c_int,
                    *mut zend_off_t,
                ) -> ::core::ffi::c_int,
        ),
        cast: Some(
            php_stream_memory_cast
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                    *mut *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        stat: Some(
            php_stream_memory_stat
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_statbuf,
                ) -> ::core::ffi::c_int,
        ),
        set_option: Some(
            php_stream_memory_set_option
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
pub unsafe extern "C" fn php_stream_mode_from_str(
    mut mode: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if !strpbrk(mode, b"a\0" as *const u8 as *const ::core::ffi::c_char).is_null() {
        return TEMP_STREAM_APPEND;
    } else if !strpbrk(mode, b"w+\0" as *const u8 as *const ::core::ffi::c_char).is_null() {
        return TEMP_STREAM_DEFAULT;
    }
    return TEMP_STREAM_READONLY;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_mode_to_str(
    mut mode: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    if mode == TEMP_STREAM_READONLY {
        return b"rb\0" as *const u8 as *const ::core::ffi::c_char;
    } else if mode == TEMP_STREAM_APPEND {
        return b"a+b\0" as *const u8 as *const ::core::ffi::c_char;
    }
    return b"w+b\0" as *const u8 as *const ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_memory_create(
    mut mode: ::core::ffi::c_int,
) -> *mut php_stream {
    let mut self_0: *mut php_stream_memory_data = ::core::ptr::null_mut::<php_stream_memory_data>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    self_0 = (if 0 != 0 {
        if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_stream_memory_data>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<php_stream_memory_data>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<php_stream_memory_data>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<php_stream_memory_data>() as size_t)
    }) as *mut php_stream_memory_data;
    (*self_0).data = zend_empty_string as *mut zend_string;
    (*self_0).fpos = 0 as size_t;
    (*self_0).mode = mode;
    stream = _php_stream_alloc(
        &raw const php_stream_memory_ops,
        self_0 as *mut ::core::ffi::c_void,
        ::core::ptr::null::<::core::ffi::c_char>(),
        _php_stream_mode_to_str(mode),
    );
    (*stream).flags |= PHP_STREAM_FLAG_NO_BUFFER as uint32_t;
    return stream;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_memory_open(
    mut mode: ::core::ffi::c_int,
    mut buf: *mut zend_string,
) -> *mut php_stream {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut ms: *mut php_stream_memory_data = ::core::ptr::null_mut::<php_stream_memory_data>();
    stream = _php_stream_memory_create(mode);
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        ms = (*stream).abstract_0 as *mut php_stream_memory_data;
        (*ms).data = zend_string_copy(buf as *mut zend_string) as *mut zend_string;
    }
    return stream;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_memory_get_buffer(
    mut stream: *mut php_stream,
) -> *mut zend_string {
    let mut ms: *mut php_stream_memory_data = (*stream).abstract_0 as *mut php_stream_memory_data;
    return (*ms).data;
}
unsafe extern "C" fn php_stream_temp_write(
    mut stream: *mut php_stream,
    mut buf: *const ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut ts: *mut php_stream_temp_data = (*stream).abstract_0 as *mut php_stream_temp_data;
    if php_zend_type_core::ptr_is_absent((*ts).innerstream.is_null()) {
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    if (*(*ts).innerstream).ops == &raw const php_stream_memory_ops {
        let mut pos: zend_off_t = _php_stream_tell((*ts).innerstream);
        if (pos as size_t).wrapping_add(count) >= (*ts).smax {
            let mut membuf: *mut zend_string = _php_stream_memory_get_buffer((*ts).innerstream);
            let mut file: *mut php_stream = _php_stream_fopen_temporary_file(
                (*ts).tmpdir,
                b"php\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null_mut::<*mut zend_string>(),
            );
            if php_zend_type_core::ptr_is_absent(file.is_null()) {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Unable to create temporary file, Check permissions in temporary files directory.\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return 0 as ssize_t;
            }
            _php_stream_write(
                file,
                &raw mut (*membuf).val as *mut ::core::ffi::c_char,
                (*membuf).len,
            );
            _php_stream_free_enclosed(
                (*ts).innerstream,
                1 as ::core::ffi::c_int | 2 as ::core::ffi::c_int,
            );
            (*ts).innerstream = file;
            php_stream_encloses(stream, (*ts).innerstream);
            _php_stream_seek((*ts).innerstream, pos, 0 as ::core::ffi::c_int);
        }
    }
    return _php_stream_write((*ts).innerstream, buf, count);
}
unsafe extern "C" fn php_stream_temp_read(
    mut stream: *mut php_stream,
    mut buf: *mut ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut ts: *mut php_stream_temp_data = (*stream).abstract_0 as *mut php_stream_temp_data;
    let mut got: size_t = 0;
    if php_zend_type_core::ptr_is_absent((*ts).innerstream.is_null()) {
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    got = _php_stream_read((*ts).innerstream, buf, count) as size_t;
    (*stream).set_eof((*(*ts).innerstream).eof() as uint16_t);
    return got as ssize_t;
}
unsafe extern "C" fn php_stream_temp_close(
    mut stream: *mut php_stream,
    mut close_handle: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ts: *mut php_stream_temp_data = (*stream).abstract_0 as *mut php_stream_temp_data;
    let mut ret: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_present((*ts).innerstream.is_null()) {
        ret = _php_stream_free_enclosed(
            (*ts).innerstream,
            1 as ::core::ffi::c_int
                | 2 as ::core::ffi::c_int
                | (if php_zend_type_core::value_is_nonzero(close_handle) {
                    0 as ::core::ffi::c_int
                } else {
                    4 as ::core::ffi::c_int
                }),
        );
    } else {
        ret = 0 as ::core::ffi::c_int;
    }
    zval_ptr_dtor(&raw mut (*ts).meta);
    if php_zend_type_core::ptr_is_present((*ts).tmpdir.is_null()) {
        _efree((*ts).tmpdir as *mut ::core::ffi::c_void);
    }
    _efree(ts as *mut ::core::ffi::c_void);
    return ret;
}
unsafe extern "C" fn php_stream_temp_flush(mut stream: *mut php_stream) -> ::core::ffi::c_int {
    let mut ts: *mut php_stream_temp_data = (*stream).abstract_0 as *mut php_stream_temp_data;
    return if php_zend_type_core::ptr_is_present((*ts).innerstream.is_null()) {
        _php_stream_flush((*ts).innerstream, 0 as ::core::ffi::c_int)
    } else {
        -(1 as ::core::ffi::c_int)
    };
}
unsafe extern "C" fn php_stream_temp_seek(
    mut stream: *mut php_stream,
    mut offset: zend_off_t,
    mut whence: ::core::ffi::c_int,
    mut newoffs: *mut zend_off_t,
) -> ::core::ffi::c_int {
    let mut ts: *mut php_stream_temp_data = (*stream).abstract_0 as *mut php_stream_temp_data;
    let mut ret: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent((*ts).innerstream.is_null()) {
        *newoffs = -(1 as ::core::ffi::c_int) as zend_off_t;
        return -(1 as ::core::ffi::c_int);
    }
    ret = _php_stream_seek((*ts).innerstream, offset, whence);
    *newoffs = _php_stream_tell((*ts).innerstream);
    (*stream).set_eof((*(*ts).innerstream).eof() as uint16_t);
    return ret;
}
unsafe extern "C" fn php_stream_temp_cast(
    mut stream: *mut php_stream,
    mut castas: ::core::ffi::c_int,
    mut ret: *mut *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut ts: *mut php_stream_temp_data = (*stream).abstract_0 as *mut php_stream_temp_data;
    let mut file: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut membuf: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut pos: zend_off_t = 0;
    if php_zend_type_core::ptr_is_absent((*ts).innerstream.is_null()) {
        return FAILURE as ::core::ffi::c_int;
    }
    if (*(*ts).innerstream).ops == &raw mut php_stream_stdio_ops as *const php_stream_ops {
        return _php_stream_cast((*ts).innerstream, castas, ret, 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_absent(ret.is_null()) && castas == PHP_STREAM_AS_STDIO {
        return SUCCESS as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_absent(ret.is_null()) {
        return FAILURE as ::core::ffi::c_int;
    }
    file = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent(file.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to create temporary file.\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    membuf = _php_stream_memory_get_buffer((*ts).innerstream);
    _php_stream_write(
        file,
        &raw mut (*membuf).val as *mut ::core::ffi::c_char,
        (*membuf).len,
    );
    pos = _php_stream_tell((*ts).innerstream);
    _php_stream_free_enclosed(
        (*ts).innerstream,
        1 as ::core::ffi::c_int | 2 as ::core::ffi::c_int,
    );
    (*ts).innerstream = file;
    php_stream_encloses(stream, (*ts).innerstream);
    _php_stream_seek((*ts).innerstream, pos, 0 as ::core::ffi::c_int);
    return _php_stream_cast((*ts).innerstream, castas, ret, 1 as ::core::ffi::c_int)
        as ::core::ffi::c_int;
}
unsafe extern "C" fn php_stream_temp_stat(
    mut stream: *mut php_stream,
    mut ssb: *mut php_stream_statbuf,
) -> ::core::ffi::c_int {
    let mut ts: *mut php_stream_temp_data = (*stream).abstract_0 as *mut php_stream_temp_data;
    if php_zend_type_core::ptr_is_absent(ts.is_null()) || php_zend_type_core::ptr_is_absent((*ts).innerstream.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    return _php_stream_stat((*ts).innerstream, ssb);
}
unsafe extern "C" fn php_stream_temp_set_option(
    mut stream: *mut php_stream,
    mut option: ::core::ffi::c_int,
    mut value: ::core::ffi::c_int,
    mut ptrparam: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut ts: *mut php_stream_temp_data = (*stream).abstract_0 as *mut php_stream_temp_data;
    match option {
        PHP_STREAM_OPTION_META_DATA_API => {
            if zval_get_type(&raw mut (*ts).meta) as ::core::ffi::c_int != IS_UNDEF {
                zend_hash_copy(
                    (*(ptrparam as *mut zval)).value.arr as *mut HashTable,
                    (*ts).meta.value.arr,
                    Some(zval_add_ref as unsafe extern "C" fn(*mut zval) -> ()),
                );
            }
            return PHP_STREAM_OPTION_RETURN_OK;
        }
        _ => {
            if php_zend_type_core::ptr_is_present((*ts).innerstream.is_null()) {
                return _php_stream_set_option((*ts).innerstream, option, value, ptrparam);
            }
            return PHP_STREAM_OPTION_RETURN_NOTIMPL;
        }
    };
}
#[no_mangle]
pub static mut php_stream_temp_ops: php_stream_ops = unsafe {
    _php_stream_ops {
        write: Some(
            php_stream_temp_write
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        read: Some(
            php_stream_temp_read
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        close: Some(
            php_stream_temp_close
                as unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
        ),
        flush: Some(
            php_stream_temp_flush as unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int,
        ),
        label: b"TEMP\0" as *const u8 as *const ::core::ffi::c_char,
        seek: Some(
            php_stream_temp_seek
                as unsafe extern "C" fn(
                    *mut php_stream,
                    zend_off_t,
                    ::core::ffi::c_int,
                    *mut zend_off_t,
                ) -> ::core::ffi::c_int,
        ),
        cast: Some(
            php_stream_temp_cast
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                    *mut *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        stat: Some(
            php_stream_temp_stat
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_statbuf,
                ) -> ::core::ffi::c_int,
        ),
        set_option: Some(
            php_stream_temp_set_option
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
pub unsafe extern "C" fn _php_stream_temp_create_ex(
    mut mode: ::core::ffi::c_int,
    mut max_memory_usage: size_t,
    mut tmpdir: *const ::core::ffi::c_char,
) -> *mut php_stream {
    let mut self_0: *mut php_stream_temp_data = ::core::ptr::null_mut::<php_stream_temp_data>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    self_0 = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<php_stream_temp_data>() as size_t,
    ) as *mut php_stream_temp_data;
    (*self_0).smax = max_memory_usage;
    (*self_0).mode = mode;
    (*self_0).meta.u1.type_info = IS_UNDEF as uint32_t;
    if php_zend_type_core::ptr_is_present(tmpdir.is_null()) {
        (*self_0).tmpdir = _estrdup(tmpdir);
    }
    stream = _php_stream_alloc(
        &raw const php_stream_temp_ops,
        self_0 as *mut ::core::ffi::c_void,
        ::core::ptr::null::<::core::ffi::c_char>(),
        _php_stream_mode_to_str(mode),
    );
    (*stream).flags |= PHP_STREAM_FLAG_NO_BUFFER as uint32_t;
    (*self_0).innerstream = _php_stream_memory_create(mode);
    php_stream_encloses(stream, (*self_0).innerstream);
    return stream;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_temp_create(
    mut mode: ::core::ffi::c_int,
    mut max_memory_usage: size_t,
) -> *mut php_stream {
    return _php_stream_temp_create_ex(
        mode,
        max_memory_usage,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_temp_open(
    mut mode: ::core::ffi::c_int,
    mut max_memory_usage: size_t,
    mut buf: *const ::core::ffi::c_char,
    mut length: size_t,
) -> *mut php_stream {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut ts: *mut php_stream_temp_data = ::core::ptr::null_mut::<php_stream_temp_data>();
    let mut newoffs: zend_off_t = 0;
    stream = _php_stream_temp_create(mode, max_memory_usage);
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        if php_zend_type_core::value_is_nonzero(length) {
            php_stream_temp_write(stream, buf, length);
            php_stream_temp_seek(stream, 0 as zend_off_t, SEEK_SET, &raw mut newoffs);
        }
        ts = (*stream).abstract_0 as *mut php_stream_temp_data;
        (*ts).mode = mode;
    }
    return stream;
}
#[no_mangle]
pub static mut php_stream_rfc2397_ops: php_stream_ops = unsafe {
    _php_stream_ops {
        write: None,
        read: Some(
            php_stream_temp_read
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        close: Some(
            php_stream_temp_close
                as unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
        ),
        flush: Some(
            php_stream_temp_flush as unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int,
        ),
        label: b"RFC2397\0" as *const u8 as *const ::core::ffi::c_char,
        seek: Some(
            php_stream_temp_seek
                as unsafe extern "C" fn(
                    *mut php_stream,
                    zend_off_t,
                    ::core::ffi::c_int,
                    *mut zend_off_t,
                ) -> ::core::ffi::c_int,
        ),
        cast: Some(
            php_stream_temp_cast
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                    *mut *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        stat: Some(
            php_stream_temp_stat
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_statbuf,
                ) -> ::core::ffi::c_int,
        ),
        set_option: Some(
            php_stream_temp_set_option
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    }
};
unsafe extern "C" fn php_stream_url_wrap_rfc2397(
    mut wrapper: *mut php_stream_wrapper,
    mut path: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut opened_path: *mut *mut zend_string,
    mut context: *mut php_stream_context,
) -> *mut php_stream {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut ts: *mut php_stream_temp_data = ::core::ptr::null_mut::<php_stream_temp_data>();
    let mut comma: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut semi: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut sep: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut mlen: size_t = 0;
    let mut dlen: size_t = 0;
    let mut plen: size_t = 0;
    let mut vlen: size_t = 0;
    let mut ilen: size_t = 0;
    let mut newoffs: zend_off_t = 0;
    let mut meta: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut base64: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut base64_comma: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    meta.u1.type_info = IS_NULL as uint32_t;
    if memcmp(
        path as *const ::core::ffi::c_void,
        b"data:\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        5 as size_t,
    ) != 0
    {
        return ::core::ptr::null_mut::<php_stream>();
    }
    path = path.offset(5 as ::core::ffi::c_int as isize);
    dlen = strlen(path);
    if dlen >= 2 as size_t
        && *path.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32
        && *path.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32
    {
        dlen = dlen.wrapping_sub(2 as size_t);
        path = path.offset(2 as ::core::ffi::c_int as isize);
    }
    comma =
        memchr(path as *const ::core::ffi::c_void, ',' as i32, dlen) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(comma.is_null()) {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"rfc2397: no comma in URL\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<php_stream>();
    }
    if comma != path as *mut ::core::ffi::c_char {
        mlen = comma.offset_from(path) as ::core::ffi::c_long as size_t;
        dlen = dlen.wrapping_sub(mlen);
        semi = memchr(path as *const ::core::ffi::c_void, ';' as i32, mlen)
            as *const ::core::ffi::c_char;
        sep = memchr(path as *const ::core::ffi::c_void, '/' as i32, mlen)
            as *const ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(semi.is_null()) && php_zend_type_core::ptr_is_absent(sep.is_null()) {
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"rfc2397: illegal media type\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<php_stream>();
        }
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z: *mut zval = &raw mut meta;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        if php_zend_type_core::ptr_is_absent(semi.is_null()) {
            add_assoc_stringl(
                &raw mut meta,
                b"mediatype\0" as *const u8 as *const ::core::ffi::c_char,
                path as *mut ::core::ffi::c_char,
                mlen,
            );
            mlen = 0 as size_t;
        } else if php_zend_type_core::ptr_is_present(sep.is_null()) && sep < semi {
            plen = semi.offset_from(path) as ::core::ffi::c_long as size_t;
            add_assoc_stringl(
                &raw mut meta,
                b"mediatype\0" as *const u8 as *const ::core::ffi::c_char,
                path as *mut ::core::ffi::c_char,
                plen,
            );
            mlen = mlen.wrapping_sub(plen);
            path = path.offset(plen as isize);
        } else if semi != path
            || mlen
                != (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                    .wrapping_sub(1 as usize)
            || memcmp(
                path as *const ::core::ffi::c_void,
                b";base64\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) != 0
        {
            zval_ptr_dtor(&raw mut meta);
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"rfc2397: illegal media type\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<php_stream>();
        }
        while php_zend_type_core::ptr_is_present(semi.is_null()) && semi == path {
            path = path.offset(1);
            mlen = mlen.wrapping_sub(1);
            sep = memchr(path as *const ::core::ffi::c_void, '=' as i32, mlen)
                as *const ::core::ffi::c_char;
            semi = memchr(path as *const ::core::ffi::c_void, ';' as i32, mlen)
                as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_absent(sep.is_null()) || php_zend_type_core::ptr_is_present(semi.is_null()) && semi < sep {
                if mlen
                    != (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                        .wrapping_sub(1 as usize)
                    || memcmp(
                        path as *const ::core::ffi::c_void,
                        b"base64\0" as *const u8 as *const ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) != 0
                {
                    zval_ptr_dtor(&raw mut meta);
                    php_stream_wrapper_log_error(
                        wrapper,
                        options,
                        b"rfc2397: illegal parameter\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    return ::core::ptr::null_mut::<php_stream>();
                }
                base64 = 1 as ::core::ffi::c_int;
                mlen = (mlen as ::core::ffi::c_ulong).wrapping_sub(
                    (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_ulong,
                ) as size_t as size_t;
                path = path.offset(
                    (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                        .wrapping_sub(1 as usize) as isize,
                );
                break;
            } else {
                plen = sep.offset_from(path) as ::core::ffi::c_long as size_t;
                vlen = (if php_zend_type_core::ptr_is_present(semi.is_null()) {
                    semi.offset_from(sep) as ::core::ffi::c_long as size_t
                } else {
                    mlen.wrapping_sub(plen)
                })
                .wrapping_sub(1 as size_t);
                if plen
                    != (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                        .wrapping_sub(1 as usize)
                    || memcmp(
                        path as *const ::core::ffi::c_void,
                        b"mediatype\0" as *const u8 as *const ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) != 0
                {
                    add_assoc_stringl_ex(
                        &raw mut meta,
                        path,
                        plen,
                        sep.offset(1 as ::core::ffi::c_int as isize),
                        vlen,
                    );
                }
                plen = plen.wrapping_add(vlen.wrapping_add(1 as size_t));
                mlen = mlen.wrapping_sub(plen);
                path = path.offset(plen as isize);
            }
        }
        if php_zend_type_core::value_is_nonzero(mlen) {
            zval_ptr_dtor(&raw mut meta);
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"rfc2397: illegal URL\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<php_stream>();
        }
    } else {
        let mut __arr_0: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_0: *mut zval = &raw mut meta;
        (*__z_0).value.arr = __arr_0 as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
    }
    add_assoc_bool(
        &raw mut meta,
        b"base64\0" as *const u8 as *const ::core::ffi::c_char,
        php_zend_type_core::value_is_nonzero(base64),
    );
    comma = comma.offset(1);
    dlen = dlen.wrapping_sub(1);
    if php_zend_type_core::value_is_nonzero(base64) {
        base64_comma = php_base64_decode_ex(
            comma as *const ::core::ffi::c_uchar,
            dlen,
            1 as ::core::ffi::c_int != 0,
        );
        if php_zend_type_core::ptr_is_absent(base64_comma.is_null()) {
            zval_ptr_dtor(&raw mut meta);
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"rfc2397: unable to decode\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<php_stream>();
        }
        comma = &raw mut (*base64_comma).val as *mut ::core::ffi::c_char;
        ilen = (*base64_comma).len;
    } else {
        comma = _estrndup(comma, dlen);
        dlen = php_url_decode(comma, dlen);
        ilen = dlen;
    }
    stream = _php_stream_temp_create(
        0 as ::core::ffi::c_int,
        !(0 as ::core::ffi::c_uint) as size_t,
    );
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        php_stream_temp_write(stream, comma, ilen);
        php_stream_temp_seek(stream, 0 as zend_off_t, SEEK_SET, &raw mut newoffs);
        vlen = strlen(mode);
        if vlen >= ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize {
            vlen = (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as size_t;
        }
        memcpy(
            &raw mut (*stream).mode as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            mode as *const ::core::ffi::c_void,
            vlen,
        );
        (*stream).mode[vlen as usize] = '\0' as i32 as ::core::ffi::c_char;
        (*stream).ops = &raw const php_stream_rfc2397_ops;
        ts = (*stream).abstract_0 as *mut php_stream_temp_data;
        (*ts).mode = if *mode.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 'r' as i32
            && *mode.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != '+' as i32
        {
            TEMP_STREAM_READONLY
        } else {
            0 as ::core::ffi::c_int
        };
        let mut _z1: *mut zval = &raw mut (*ts).meta;
        let mut _z2: *const zval = &raw mut meta;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    }
    if php_zend_type_core::ptr_is_present(base64_comma.is_null()) {
        zend_string_free(base64_comma as *mut zend_string);
    } else {
        _efree(comma as *mut ::core::ffi::c_void);
    }
    return stream;
}
#[no_mangle]
pub static mut php_stream_rfc2397_wops: php_stream_wrapper_ops = unsafe {
    _php_stream_wrapper_ops {
        stream_opener: Some(
            php_stream_url_wrap_rfc2397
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
        url_stat: None,
        dir_opener: None,
        label: b"RFC2397\0" as *const u8 as *const ::core::ffi::c_char,
        unlink: None,
        rename: None,
        stream_mkdir: None,
        stream_rmdir: None,
        stream_metadata: None,
    }
};
#[no_mangle]
pub static mut php_stream_rfc2397_wrapper: php_stream_wrapper = unsafe {
    _php_stream_wrapper {
        wops: &raw const php_stream_rfc2397_wops,
        abstract_0: NULL_0,
        is_url: 1 as ::core::ffi::c_int,
    }
};
pub const TEMP_STREAM_DEFAULT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const TEMP_STREAM_READONLY: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const TEMP_STREAM_APPEND: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __S_IFREG: ::core::ffi::c_int = 0o100000 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
