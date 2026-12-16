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
    fn memmove(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn mempcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn zend_strndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _erealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_calloc(nmemb: size_t, len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_realloc(p: *mut ::core::ffi::c_void, len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_strdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_is_true(op: *const zval) -> bool;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn _php_stream_seek(
        stream: *mut php_stream,
        offset: zend_off_t,
        whence: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_tell(stream: *const php_stream) -> zend_off_t;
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
    fn php_stream_bucket_make_writeable(bucket: *mut php_stream_bucket) -> *mut php_stream_bucket;
    fn _php_stream_filter_alloc(
        fops: *const php_stream_filter_ops,
        abstract_0: *mut ::core::ffi::c_void,
        persistent: uint8_t,
    ) -> *mut php_stream_filter;
    fn php_stream_filter_register_factory(
        filterpattern: *const ::core::ffi::c_char,
        factory: *const php_stream_filter_factory,
    ) -> zend_result;
    fn php_stream_filter_unregister_factory(
        filterpattern: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn php_strtr(
        str: *mut ::core::ffi::c_char,
        len: size_t,
        str_from: *const ::core::ffi::c_char,
        str_to: *const ::core::ffi::c_char,
        trlen: size_t,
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
pub type ssize_t = isize;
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
impl _php_stream {
    pub fn is_persistent(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1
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
pub struct _php_stream_filter_factory {
    pub create_filter: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            *mut zval,
            uint8_t,
        ) -> *mut php_stream_filter,
    >,
}
pub type php_stream_filter_factory = _php_stream_filter_factory;
pub type _php_conv_err_t = ::core::ffi::c_uint;
pub const PHP_CONV_ERR_NOT_FOUND: _php_conv_err_t = 8;
pub const PHP_CONV_ERR_ALLOC: _php_conv_err_t = 7;
pub const PHP_CONV_ERR_MORE: _php_conv_err_t = 6;
pub const PHP_CONV_ERR_EXISTS: _php_conv_err_t = 5;
pub const PHP_CONV_ERR_UNEXPECTED_EOS: _php_conv_err_t = 4;
pub const PHP_CONV_ERR_INVALID_SEQ: _php_conv_err_t = 3;
pub const PHP_CONV_ERR_TOO_BIG: _php_conv_err_t = 2;
pub const PHP_CONV_ERR_UNKNOWN: _php_conv_err_t = 1;
pub const PHP_CONV_ERR_SUCCESS: _php_conv_err_t = 0;
pub type php_conv_err_t = _php_conv_err_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_conv {
    pub convert_op: php_conv_convert_func,
    pub dtor: php_conv_dtor_func,
}
pub type php_conv_dtor_func = Option<unsafe extern "C" fn(*mut php_conv) -> ()>;
pub type php_conv = _php_conv;
pub type php_conv_convert_func = Option<
    unsafe extern "C" fn(
        *mut php_conv,
        *mut *const ::core::ffi::c_char,
        *mut size_t,
        *mut *mut ::core::ffi::c_char,
        *mut size_t,
    ) -> php_conv_err_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_conv_base64_encode {
    pub _super: php_conv,
    pub lbchars: *const ::core::ffi::c_char,
    pub lbchars_len: size_t,
    pub erem_len: size_t,
    pub line_ccnt: ::core::ffi::c_uint,
    pub line_len: ::core::ffi::c_uint,
    pub lbchars_dup: ::core::ffi::c_int,
    pub persistent: bool,
    pub erem: [::core::ffi::c_uchar; 3],
}
pub type php_conv_base64_encode = _php_conv_base64_encode;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_conv_base64_decode {
    pub _super: php_conv,
    pub urem: ::core::ffi::c_uint,
    pub urem_nbits: ::core::ffi::c_uint,
    pub ustat: ::core::ffi::c_uint,
    pub eos: ::core::ffi::c_int,
}
pub type php_conv_base64_decode = _php_conv_base64_decode;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_conv_qprint_encode {
    pub _super: php_conv,
    pub lbchars: *const ::core::ffi::c_char,
    pub lbchars_len: size_t,
    pub opts: ::core::ffi::c_int,
    pub line_ccnt: ::core::ffi::c_uint,
    pub line_len: ::core::ffi::c_uint,
    pub lbchars_dup: ::core::ffi::c_int,
    pub persistent: bool,
    pub lb_ptr: ::core::ffi::c_uint,
    pub lb_cnt: ::core::ffi::c_uint,
}
pub type php_conv_qprint_encode = _php_conv_qprint_encode;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_conv_qprint_decode {
    pub _super: php_conv,
    pub lbchars: *const ::core::ffi::c_char,
    pub lbchars_len: size_t,
    pub scan_stat: ::core::ffi::c_int,
    pub next_char: ::core::ffi::c_uint,
    pub lbchars_dup: ::core::ffi::c_int,
    pub persistent: bool,
    pub lb_ptr: ::core::ffi::c_uint,
    pub lb_cnt: ::core::ffi::c_uint,
}
pub type php_conv_qprint_decode = _php_conv_qprint_decode;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_convert_filter {
    pub cd: *mut php_conv,
    pub persistent: bool,
    pub filtername: *mut ::core::ffi::c_char,
    pub stub: [::core::ffi::c_char; 128],
    pub stub_len: size_t,
}
pub type php_convert_filter = _php_convert_filter;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_consumed_filter_data {
    pub consumed: size_t,
    pub offset: zend_off_t,
    pub persistent: bool,
}
pub type php_consumed_filter_data = _php_consumed_filter_data;
pub type _php_chunked_filter_state = ::core::ffi::c_uint;
pub const CHUNK_ERROR: _php_chunked_filter_state = 9;
pub const CHUNK_TRAILER: _php_chunked_filter_state = 8;
pub const CHUNK_BODY_LF: _php_chunked_filter_state = 7;
pub const CHUNK_BODY_CR: _php_chunked_filter_state = 6;
pub const CHUNK_BODY: _php_chunked_filter_state = 5;
pub const CHUNK_SIZE_LF: _php_chunked_filter_state = 4;
pub const CHUNK_SIZE_CR: _php_chunked_filter_state = 3;
pub const CHUNK_SIZE_EXT: _php_chunked_filter_state = 2;
pub const CHUNK_SIZE: _php_chunked_filter_state = 1;
pub const CHUNK_SIZE_START: _php_chunked_filter_state = 0;
pub type php_chunked_filter_state = _php_chunked_filter_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_chunked_filter_data {
    pub chunk_size: size_t,
    pub state: php_chunked_filter_state,
    pub persistent: bool,
}
pub type php_chunked_filter_data = _php_chunked_filter_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub ops: *const php_stream_filter_ops,
    pub factory: *const php_stream_filter_factory,
}
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_string_release_ex(mut s: *mut zend_string, mut persistent: bool) {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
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
unsafe extern "C" fn zend_mempcpy(
    mut dest: *mut ::core::ffi::c_void,
    mut src: *const ::core::ffi::c_void,
    mut n: size_t,
) -> *mut ::core::ffi::c_void {
    return mempcpy(dest, src, n);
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
unsafe extern "C" fn zval_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *tmp = ::core::ptr::null_mut::<zend_string>();
        return (*op).value.str_0 as *mut zend_string;
    } else {
        *tmp = zval_get_string_func(op);
        return *tmp;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_tmp_string_release(mut tmp: *mut zend_string) {
    if !tmp.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_string_release_ex(tmp as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
}
pub const PSFS_FLAG_FLUSH_CLOSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
static mut rot13_from: [::core::ffi::c_char; 53] = unsafe {
    ::core::mem::transmute::<[u8; 53], [::core::ffi::c_char; 53]>(
        *b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ\0",
    )
};
static mut rot13_to: [::core::ffi::c_char; 53] = unsafe {
    ::core::mem::transmute::<[u8; 53], [::core::ffi::c_char; 53]>(
        *b"nopqrstuvwxyzabcdefghijklmNOPQRSTUVWXYZABCDEFGHIJKLM\0",
    )
};
unsafe extern "C" fn strfilter_rot13_filter(
    mut stream: *mut php_stream,
    mut thisfilter: *mut php_stream_filter,
    mut buckets_in: *mut php_stream_bucket_brigade,
    mut buckets_out: *mut php_stream_bucket_brigade,
    mut bytes_consumed: *mut size_t,
    mut flags: ::core::ffi::c_int,
) -> php_stream_filter_status_t {
    let mut bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<php_stream_bucket>();
    let mut consumed: size_t = 0 as size_t;
    while !(*buckets_in).head.is_null() {
        bucket = php_stream_bucket_make_writeable((*buckets_in).head);
        php_strtr(
            (*bucket).buf,
            (*bucket).buflen,
            &raw const rot13_from as *const ::core::ffi::c_char,
            &raw const rot13_to as *const ::core::ffi::c_char,
            52 as size_t,
        );
        consumed = consumed.wrapping_add((*bucket).buflen);
        php_stream_bucket_append(buckets_out, bucket);
    }
    if !bytes_consumed.is_null() {
        *bytes_consumed = consumed;
    }
    return PSFS_PASS_ON;
}
static mut strfilter_rot13_ops: php_stream_filter_ops = unsafe {
    _php_stream_filter_ops {
        filter: Some(
            strfilter_rot13_filter
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_filter,
                    *mut php_stream_bucket_brigade,
                    *mut php_stream_bucket_brigade,
                    *mut size_t,
                    ::core::ffi::c_int,
                ) -> php_stream_filter_status_t,
        ),
        dtor: None,
        label: b"string.rot13\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
unsafe extern "C" fn strfilter_rot13_create(
    mut filtername: *const ::core::ffi::c_char,
    mut filterparams: *mut zval,
    mut persistent: uint8_t,
) -> *mut php_stream_filter {
    return _php_stream_filter_alloc(
        &raw const strfilter_rot13_ops,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        persistent,
    );
}
static mut strfilter_rot13_factory: php_stream_filter_factory = unsafe {
    _php_stream_filter_factory {
        create_filter: Some(
            strfilter_rot13_create
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    *mut zval,
                    uint8_t,
                ) -> *mut php_stream_filter,
        ),
    }
};
static mut lowercase: [::core::ffi::c_char; 27] = unsafe {
    ::core::mem::transmute::<[u8; 27], [::core::ffi::c_char; 27]>(*b"abcdefghijklmnopqrstuvwxyz\0")
};
static mut uppercase: [::core::ffi::c_char; 27] = unsafe {
    ::core::mem::transmute::<[u8; 27], [::core::ffi::c_char; 27]>(*b"ABCDEFGHIJKLMNOPQRSTUVWXYZ\0")
};
unsafe extern "C" fn strfilter_toupper_filter(
    mut stream: *mut php_stream,
    mut thisfilter: *mut php_stream_filter,
    mut buckets_in: *mut php_stream_bucket_brigade,
    mut buckets_out: *mut php_stream_bucket_brigade,
    mut bytes_consumed: *mut size_t,
    mut flags: ::core::ffi::c_int,
) -> php_stream_filter_status_t {
    let mut bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<php_stream_bucket>();
    let mut consumed: size_t = 0 as size_t;
    while !(*buckets_in).head.is_null() {
        bucket = php_stream_bucket_make_writeable((*buckets_in).head);
        php_strtr(
            (*bucket).buf,
            (*bucket).buflen,
            &raw const lowercase as *const ::core::ffi::c_char,
            &raw const uppercase as *const ::core::ffi::c_char,
            26 as size_t,
        );
        consumed = consumed.wrapping_add((*bucket).buflen);
        php_stream_bucket_append(buckets_out, bucket);
    }
    if !bytes_consumed.is_null() {
        *bytes_consumed = consumed;
    }
    return PSFS_PASS_ON;
}
unsafe extern "C" fn strfilter_tolower_filter(
    mut stream: *mut php_stream,
    mut thisfilter: *mut php_stream_filter,
    mut buckets_in: *mut php_stream_bucket_brigade,
    mut buckets_out: *mut php_stream_bucket_brigade,
    mut bytes_consumed: *mut size_t,
    mut flags: ::core::ffi::c_int,
) -> php_stream_filter_status_t {
    let mut bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<php_stream_bucket>();
    let mut consumed: size_t = 0 as size_t;
    while !(*buckets_in).head.is_null() {
        bucket = php_stream_bucket_make_writeable((*buckets_in).head);
        php_strtr(
            (*bucket).buf,
            (*bucket).buflen,
            &raw const uppercase as *const ::core::ffi::c_char,
            &raw const lowercase as *const ::core::ffi::c_char,
            26 as size_t,
        );
        consumed = consumed.wrapping_add((*bucket).buflen);
        php_stream_bucket_append(buckets_out, bucket);
    }
    if !bytes_consumed.is_null() {
        *bytes_consumed = consumed;
    }
    return PSFS_PASS_ON;
}
static mut strfilter_toupper_ops: php_stream_filter_ops = unsafe {
    _php_stream_filter_ops {
        filter: Some(
            strfilter_toupper_filter
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_filter,
                    *mut php_stream_bucket_brigade,
                    *mut php_stream_bucket_brigade,
                    *mut size_t,
                    ::core::ffi::c_int,
                ) -> php_stream_filter_status_t,
        ),
        dtor: None,
        label: b"string.toupper\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
static mut strfilter_tolower_ops: php_stream_filter_ops = unsafe {
    _php_stream_filter_ops {
        filter: Some(
            strfilter_tolower_filter
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_filter,
                    *mut php_stream_bucket_brigade,
                    *mut php_stream_bucket_brigade,
                    *mut size_t,
                    ::core::ffi::c_int,
                ) -> php_stream_filter_status_t,
        ),
        dtor: None,
        label: b"string.tolower\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
unsafe extern "C" fn strfilter_toupper_create(
    mut filtername: *const ::core::ffi::c_char,
    mut filterparams: *mut zval,
    mut persistent: uint8_t,
) -> *mut php_stream_filter {
    return _php_stream_filter_alloc(
        &raw const strfilter_toupper_ops,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        persistent,
    );
}
unsafe extern "C" fn strfilter_tolower_create(
    mut filtername: *const ::core::ffi::c_char,
    mut filterparams: *mut zval,
    mut persistent: uint8_t,
) -> *mut php_stream_filter {
    return _php_stream_filter_alloc(
        &raw const strfilter_tolower_ops,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        persistent,
    );
}
static mut strfilter_toupper_factory: php_stream_filter_factory = unsafe {
    _php_stream_filter_factory {
        create_filter: Some(
            strfilter_toupper_create
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    *mut zval,
                    uint8_t,
                ) -> *mut php_stream_filter,
        ),
    }
};
static mut strfilter_tolower_factory: php_stream_filter_factory = unsafe {
    _php_stream_filter_factory {
        create_filter: Some(
            strfilter_tolower_create
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    *mut zval,
                    uint8_t,
                ) -> *mut php_stream_filter,
        ),
    }
};
static mut b64_tbl_enc: [::core::ffi::c_uchar; 256] = [
    'A' as i32 as ::core::ffi::c_uchar,
    'B' as i32 as ::core::ffi::c_uchar,
    'C' as i32 as ::core::ffi::c_uchar,
    'D' as i32 as ::core::ffi::c_uchar,
    'E' as i32 as ::core::ffi::c_uchar,
    'F' as i32 as ::core::ffi::c_uchar,
    'G' as i32 as ::core::ffi::c_uchar,
    'H' as i32 as ::core::ffi::c_uchar,
    'I' as i32 as ::core::ffi::c_uchar,
    'J' as i32 as ::core::ffi::c_uchar,
    'K' as i32 as ::core::ffi::c_uchar,
    'L' as i32 as ::core::ffi::c_uchar,
    'M' as i32 as ::core::ffi::c_uchar,
    'N' as i32 as ::core::ffi::c_uchar,
    'O' as i32 as ::core::ffi::c_uchar,
    'P' as i32 as ::core::ffi::c_uchar,
    'Q' as i32 as ::core::ffi::c_uchar,
    'R' as i32 as ::core::ffi::c_uchar,
    'S' as i32 as ::core::ffi::c_uchar,
    'T' as i32 as ::core::ffi::c_uchar,
    'U' as i32 as ::core::ffi::c_uchar,
    'V' as i32 as ::core::ffi::c_uchar,
    'W' as i32 as ::core::ffi::c_uchar,
    'X' as i32 as ::core::ffi::c_uchar,
    'Y' as i32 as ::core::ffi::c_uchar,
    'Z' as i32 as ::core::ffi::c_uchar,
    'a' as i32 as ::core::ffi::c_uchar,
    'b' as i32 as ::core::ffi::c_uchar,
    'c' as i32 as ::core::ffi::c_uchar,
    'd' as i32 as ::core::ffi::c_uchar,
    'e' as i32 as ::core::ffi::c_uchar,
    'f' as i32 as ::core::ffi::c_uchar,
    'g' as i32 as ::core::ffi::c_uchar,
    'h' as i32 as ::core::ffi::c_uchar,
    'i' as i32 as ::core::ffi::c_uchar,
    'j' as i32 as ::core::ffi::c_uchar,
    'k' as i32 as ::core::ffi::c_uchar,
    'l' as i32 as ::core::ffi::c_uchar,
    'm' as i32 as ::core::ffi::c_uchar,
    'n' as i32 as ::core::ffi::c_uchar,
    'o' as i32 as ::core::ffi::c_uchar,
    'p' as i32 as ::core::ffi::c_uchar,
    'q' as i32 as ::core::ffi::c_uchar,
    'r' as i32 as ::core::ffi::c_uchar,
    's' as i32 as ::core::ffi::c_uchar,
    't' as i32 as ::core::ffi::c_uchar,
    'u' as i32 as ::core::ffi::c_uchar,
    'v' as i32 as ::core::ffi::c_uchar,
    'w' as i32 as ::core::ffi::c_uchar,
    'x' as i32 as ::core::ffi::c_uchar,
    'y' as i32 as ::core::ffi::c_uchar,
    'z' as i32 as ::core::ffi::c_uchar,
    '0' as i32 as ::core::ffi::c_uchar,
    '1' as i32 as ::core::ffi::c_uchar,
    '2' as i32 as ::core::ffi::c_uchar,
    '3' as i32 as ::core::ffi::c_uchar,
    '4' as i32 as ::core::ffi::c_uchar,
    '5' as i32 as ::core::ffi::c_uchar,
    '6' as i32 as ::core::ffi::c_uchar,
    '7' as i32 as ::core::ffi::c_uchar,
    '8' as i32 as ::core::ffi::c_uchar,
    '9' as i32 as ::core::ffi::c_uchar,
    '+' as i32 as ::core::ffi::c_uchar,
    '/' as i32 as ::core::ffi::c_uchar,
    'A' as i32 as ::core::ffi::c_uchar,
    'B' as i32 as ::core::ffi::c_uchar,
    'C' as i32 as ::core::ffi::c_uchar,
    'D' as i32 as ::core::ffi::c_uchar,
    'E' as i32 as ::core::ffi::c_uchar,
    'F' as i32 as ::core::ffi::c_uchar,
    'G' as i32 as ::core::ffi::c_uchar,
    'H' as i32 as ::core::ffi::c_uchar,
    'I' as i32 as ::core::ffi::c_uchar,
    'J' as i32 as ::core::ffi::c_uchar,
    'K' as i32 as ::core::ffi::c_uchar,
    'L' as i32 as ::core::ffi::c_uchar,
    'M' as i32 as ::core::ffi::c_uchar,
    'N' as i32 as ::core::ffi::c_uchar,
    'O' as i32 as ::core::ffi::c_uchar,
    'P' as i32 as ::core::ffi::c_uchar,
    'Q' as i32 as ::core::ffi::c_uchar,
    'R' as i32 as ::core::ffi::c_uchar,
    'S' as i32 as ::core::ffi::c_uchar,
    'T' as i32 as ::core::ffi::c_uchar,
    'U' as i32 as ::core::ffi::c_uchar,
    'V' as i32 as ::core::ffi::c_uchar,
    'W' as i32 as ::core::ffi::c_uchar,
    'X' as i32 as ::core::ffi::c_uchar,
    'Y' as i32 as ::core::ffi::c_uchar,
    'Z' as i32 as ::core::ffi::c_uchar,
    'a' as i32 as ::core::ffi::c_uchar,
    'b' as i32 as ::core::ffi::c_uchar,
    'c' as i32 as ::core::ffi::c_uchar,
    'd' as i32 as ::core::ffi::c_uchar,
    'e' as i32 as ::core::ffi::c_uchar,
    'f' as i32 as ::core::ffi::c_uchar,
    'g' as i32 as ::core::ffi::c_uchar,
    'h' as i32 as ::core::ffi::c_uchar,
    'i' as i32 as ::core::ffi::c_uchar,
    'j' as i32 as ::core::ffi::c_uchar,
    'k' as i32 as ::core::ffi::c_uchar,
    'l' as i32 as ::core::ffi::c_uchar,
    'm' as i32 as ::core::ffi::c_uchar,
    'n' as i32 as ::core::ffi::c_uchar,
    'o' as i32 as ::core::ffi::c_uchar,
    'p' as i32 as ::core::ffi::c_uchar,
    'q' as i32 as ::core::ffi::c_uchar,
    'r' as i32 as ::core::ffi::c_uchar,
    's' as i32 as ::core::ffi::c_uchar,
    't' as i32 as ::core::ffi::c_uchar,
    'u' as i32 as ::core::ffi::c_uchar,
    'v' as i32 as ::core::ffi::c_uchar,
    'w' as i32 as ::core::ffi::c_uchar,
    'x' as i32 as ::core::ffi::c_uchar,
    'y' as i32 as ::core::ffi::c_uchar,
    'z' as i32 as ::core::ffi::c_uchar,
    '0' as i32 as ::core::ffi::c_uchar,
    '1' as i32 as ::core::ffi::c_uchar,
    '2' as i32 as ::core::ffi::c_uchar,
    '3' as i32 as ::core::ffi::c_uchar,
    '4' as i32 as ::core::ffi::c_uchar,
    '5' as i32 as ::core::ffi::c_uchar,
    '6' as i32 as ::core::ffi::c_uchar,
    '7' as i32 as ::core::ffi::c_uchar,
    '8' as i32 as ::core::ffi::c_uchar,
    '9' as i32 as ::core::ffi::c_uchar,
    '+' as i32 as ::core::ffi::c_uchar,
    '/' as i32 as ::core::ffi::c_uchar,
    'A' as i32 as ::core::ffi::c_uchar,
    'B' as i32 as ::core::ffi::c_uchar,
    'C' as i32 as ::core::ffi::c_uchar,
    'D' as i32 as ::core::ffi::c_uchar,
    'E' as i32 as ::core::ffi::c_uchar,
    'F' as i32 as ::core::ffi::c_uchar,
    'G' as i32 as ::core::ffi::c_uchar,
    'H' as i32 as ::core::ffi::c_uchar,
    'I' as i32 as ::core::ffi::c_uchar,
    'J' as i32 as ::core::ffi::c_uchar,
    'K' as i32 as ::core::ffi::c_uchar,
    'L' as i32 as ::core::ffi::c_uchar,
    'M' as i32 as ::core::ffi::c_uchar,
    'N' as i32 as ::core::ffi::c_uchar,
    'O' as i32 as ::core::ffi::c_uchar,
    'P' as i32 as ::core::ffi::c_uchar,
    'Q' as i32 as ::core::ffi::c_uchar,
    'R' as i32 as ::core::ffi::c_uchar,
    'S' as i32 as ::core::ffi::c_uchar,
    'T' as i32 as ::core::ffi::c_uchar,
    'U' as i32 as ::core::ffi::c_uchar,
    'V' as i32 as ::core::ffi::c_uchar,
    'W' as i32 as ::core::ffi::c_uchar,
    'X' as i32 as ::core::ffi::c_uchar,
    'Y' as i32 as ::core::ffi::c_uchar,
    'Z' as i32 as ::core::ffi::c_uchar,
    'a' as i32 as ::core::ffi::c_uchar,
    'b' as i32 as ::core::ffi::c_uchar,
    'c' as i32 as ::core::ffi::c_uchar,
    'd' as i32 as ::core::ffi::c_uchar,
    'e' as i32 as ::core::ffi::c_uchar,
    'f' as i32 as ::core::ffi::c_uchar,
    'g' as i32 as ::core::ffi::c_uchar,
    'h' as i32 as ::core::ffi::c_uchar,
    'i' as i32 as ::core::ffi::c_uchar,
    'j' as i32 as ::core::ffi::c_uchar,
    'k' as i32 as ::core::ffi::c_uchar,
    'l' as i32 as ::core::ffi::c_uchar,
    'm' as i32 as ::core::ffi::c_uchar,
    'n' as i32 as ::core::ffi::c_uchar,
    'o' as i32 as ::core::ffi::c_uchar,
    'p' as i32 as ::core::ffi::c_uchar,
    'q' as i32 as ::core::ffi::c_uchar,
    'r' as i32 as ::core::ffi::c_uchar,
    's' as i32 as ::core::ffi::c_uchar,
    't' as i32 as ::core::ffi::c_uchar,
    'u' as i32 as ::core::ffi::c_uchar,
    'v' as i32 as ::core::ffi::c_uchar,
    'w' as i32 as ::core::ffi::c_uchar,
    'x' as i32 as ::core::ffi::c_uchar,
    'y' as i32 as ::core::ffi::c_uchar,
    'z' as i32 as ::core::ffi::c_uchar,
    '0' as i32 as ::core::ffi::c_uchar,
    '1' as i32 as ::core::ffi::c_uchar,
    '2' as i32 as ::core::ffi::c_uchar,
    '3' as i32 as ::core::ffi::c_uchar,
    '4' as i32 as ::core::ffi::c_uchar,
    '5' as i32 as ::core::ffi::c_uchar,
    '6' as i32 as ::core::ffi::c_uchar,
    '7' as i32 as ::core::ffi::c_uchar,
    '8' as i32 as ::core::ffi::c_uchar,
    '9' as i32 as ::core::ffi::c_uchar,
    '+' as i32 as ::core::ffi::c_uchar,
    '/' as i32 as ::core::ffi::c_uchar,
    'A' as i32 as ::core::ffi::c_uchar,
    'B' as i32 as ::core::ffi::c_uchar,
    'C' as i32 as ::core::ffi::c_uchar,
    'D' as i32 as ::core::ffi::c_uchar,
    'E' as i32 as ::core::ffi::c_uchar,
    'F' as i32 as ::core::ffi::c_uchar,
    'G' as i32 as ::core::ffi::c_uchar,
    'H' as i32 as ::core::ffi::c_uchar,
    'I' as i32 as ::core::ffi::c_uchar,
    'J' as i32 as ::core::ffi::c_uchar,
    'K' as i32 as ::core::ffi::c_uchar,
    'L' as i32 as ::core::ffi::c_uchar,
    'M' as i32 as ::core::ffi::c_uchar,
    'N' as i32 as ::core::ffi::c_uchar,
    'O' as i32 as ::core::ffi::c_uchar,
    'P' as i32 as ::core::ffi::c_uchar,
    'Q' as i32 as ::core::ffi::c_uchar,
    'R' as i32 as ::core::ffi::c_uchar,
    'S' as i32 as ::core::ffi::c_uchar,
    'T' as i32 as ::core::ffi::c_uchar,
    'U' as i32 as ::core::ffi::c_uchar,
    'V' as i32 as ::core::ffi::c_uchar,
    'W' as i32 as ::core::ffi::c_uchar,
    'X' as i32 as ::core::ffi::c_uchar,
    'Y' as i32 as ::core::ffi::c_uchar,
    'Z' as i32 as ::core::ffi::c_uchar,
    'a' as i32 as ::core::ffi::c_uchar,
    'b' as i32 as ::core::ffi::c_uchar,
    'c' as i32 as ::core::ffi::c_uchar,
    'd' as i32 as ::core::ffi::c_uchar,
    'e' as i32 as ::core::ffi::c_uchar,
    'f' as i32 as ::core::ffi::c_uchar,
    'g' as i32 as ::core::ffi::c_uchar,
    'h' as i32 as ::core::ffi::c_uchar,
    'i' as i32 as ::core::ffi::c_uchar,
    'j' as i32 as ::core::ffi::c_uchar,
    'k' as i32 as ::core::ffi::c_uchar,
    'l' as i32 as ::core::ffi::c_uchar,
    'm' as i32 as ::core::ffi::c_uchar,
    'n' as i32 as ::core::ffi::c_uchar,
    'o' as i32 as ::core::ffi::c_uchar,
    'p' as i32 as ::core::ffi::c_uchar,
    'q' as i32 as ::core::ffi::c_uchar,
    'r' as i32 as ::core::ffi::c_uchar,
    's' as i32 as ::core::ffi::c_uchar,
    't' as i32 as ::core::ffi::c_uchar,
    'u' as i32 as ::core::ffi::c_uchar,
    'v' as i32 as ::core::ffi::c_uchar,
    'w' as i32 as ::core::ffi::c_uchar,
    'x' as i32 as ::core::ffi::c_uchar,
    'y' as i32 as ::core::ffi::c_uchar,
    'z' as i32 as ::core::ffi::c_uchar,
    '0' as i32 as ::core::ffi::c_uchar,
    '1' as i32 as ::core::ffi::c_uchar,
    '2' as i32 as ::core::ffi::c_uchar,
    '3' as i32 as ::core::ffi::c_uchar,
    '4' as i32 as ::core::ffi::c_uchar,
    '5' as i32 as ::core::ffi::c_uchar,
    '6' as i32 as ::core::ffi::c_uchar,
    '7' as i32 as ::core::ffi::c_uchar,
    '8' as i32 as ::core::ffi::c_uchar,
    '9' as i32 as ::core::ffi::c_uchar,
    '+' as i32 as ::core::ffi::c_uchar,
    '/' as i32 as ::core::ffi::c_uchar,
];
unsafe extern "C" fn php_conv_base64_encode_ctor(
    mut inst: *mut php_conv_base64_encode,
    mut line_len: ::core::ffi::c_uint,
    mut lbchars: *const ::core::ffi::c_char,
    mut lbchars_len: size_t,
    mut lbchars_dup: ::core::ffi::c_int,
    mut persistent: bool,
) -> php_conv_err_t {
    (*inst)._super.convert_op = ::core::mem::transmute::<
        Option<
            unsafe extern "C" fn(
                *mut php_conv_base64_encode,
                *mut *const ::core::ffi::c_char,
                *mut size_t,
                *mut *mut ::core::ffi::c_char,
                *mut size_t,
            ) -> php_conv_err_t,
        >,
        php_conv_convert_func,
    >(Some(
        php_conv_base64_encode_convert
            as unsafe extern "C" fn(
                *mut php_conv_base64_encode,
                *mut *const ::core::ffi::c_char,
                *mut size_t,
                *mut *mut ::core::ffi::c_char,
                *mut size_t,
            ) -> php_conv_err_t,
    ));
    (*inst)._super.dtor = ::core::mem::transmute::<
        Option<unsafe extern "C" fn(*mut php_conv_base64_encode) -> ()>,
        php_conv_dtor_func,
    >(Some(
        php_conv_base64_encode_dtor as unsafe extern "C" fn(*mut php_conv_base64_encode) -> (),
    ));
    (*inst).erem_len = 0 as size_t;
    (*inst).line_ccnt = line_len;
    (*inst).line_len = line_len;
    if !lbchars.is_null() {
        (*inst).lbchars = if lbchars_dup != 0 {
            (if persistent as ::core::ffi::c_int != 0 {
                zend_strndup(lbchars, lbchars_len)
            } else {
                _estrndup(lbchars, lbchars_len)
            }) as *const ::core::ffi::c_char
        } else {
            lbchars
        };
        (*inst).lbchars_len = lbchars_len;
    } else {
        (*inst).lbchars = ::core::ptr::null::<::core::ffi::c_char>();
    }
    (*inst).lbchars_dup = lbchars_dup;
    (*inst).persistent = persistent;
    return PHP_CONV_ERR_SUCCESS;
}
unsafe extern "C" fn php_conv_base64_encode_dtor(mut inst: *mut php_conv_base64_encode) {
    if (*inst).lbchars_dup != 0 && !(*inst).lbchars.is_null() {
        if (*inst).persistent as ::core::ffi::c_int != 0 {
            free((*inst).lbchars as *mut ::core::ffi::c_void);
        } else {
            _efree((*inst).lbchars as *mut ::core::ffi::c_void);
        };
    }
}
unsafe extern "C" fn php_conv_base64_encode_flush(
    mut inst: *mut php_conv_base64_encode,
    mut in_pp: *mut *const ::core::ffi::c_char,
    mut in_left_p: *mut size_t,
    mut out_pp: *mut *mut ::core::ffi::c_char,
    mut out_left_p: *mut size_t,
) -> php_conv_err_t {
    let mut err: php_conv_err_t = PHP_CONV_ERR_SUCCESS;
    let mut pd: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut ocnt: size_t = 0;
    let mut line_ccnt: ::core::ffi::c_uint = 0;
    pd = *out_pp as *mut ::core::ffi::c_uchar;
    ocnt = *out_left_p;
    line_ccnt = (*inst).line_ccnt;
    match (*inst).erem_len {
        0 => {}
        1 => {
            if line_ccnt < 4 as ::core::ffi::c_uint && !(*inst).lbchars.is_null() {
                if ocnt < (*inst).lbchars_len {
                    return PHP_CONV_ERR_TOO_BIG;
                }
                memcpy(
                    pd as *mut ::core::ffi::c_void,
                    (*inst).lbchars as *const ::core::ffi::c_void,
                    (*inst).lbchars_len,
                );
                pd = pd.offset((*inst).lbchars_len as isize);
                ocnt = ocnt.wrapping_sub((*inst).lbchars_len);
                line_ccnt = (*inst).line_len;
            }
            if ocnt < 4 as size_t {
                ::core::ptr::write_volatile(&mut err as *mut php_conv_err_t, PHP_CONV_ERR_TOO_BIG);
            } else {
                let fresh14 = pd;
                pd = pd.offset(1);
                *fresh14 = b64_tbl_enc[((*inst).erem[0 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int
                    >> 2 as ::core::ffi::c_int) as usize];
                let fresh15 = pd;
                pd = pd.offset(1);
                *fresh15 = b64_tbl_enc[(((*inst).erem[0 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int)
                    << 4 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize];
                let fresh16 = pd;
                pd = pd.offset(1);
                *fresh16 = '=' as i32 as ::core::ffi::c_uchar;
                let fresh17 = pd;
                pd = pd.offset(1);
                *fresh17 = '=' as i32 as ::core::ffi::c_uchar;
                (*inst).erem_len = 0 as size_t;
                ocnt = ocnt.wrapping_sub(4 as size_t);
                line_ccnt = line_ccnt.wrapping_sub(4 as ::core::ffi::c_uint);
            }
        }
        2 => {
            if line_ccnt < 4 as ::core::ffi::c_uint && !(*inst).lbchars.is_null() {
                if ocnt < (*inst).lbchars_len {
                    return PHP_CONV_ERR_TOO_BIG;
                }
                pd = zend_mempcpy(
                    pd as *mut ::core::ffi::c_void,
                    (*inst).lbchars as *const ::core::ffi::c_void,
                    (*inst).lbchars_len,
                ) as *mut ::core::ffi::c_uchar;
                ocnt = ocnt.wrapping_sub((*inst).lbchars_len);
                line_ccnt = (*inst).line_len;
            }
            if ocnt < 4 as size_t {
                ::core::ptr::write_volatile(&mut err as *mut php_conv_err_t, PHP_CONV_ERR_TOO_BIG);
            } else {
                let fresh18 = pd;
                pd = pd.offset(1);
                *fresh18 = b64_tbl_enc[((*inst).erem[0 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int
                    >> 2 as ::core::ffi::c_int) as usize];
                let fresh19 = pd;
                pd = pd.offset(1);
                *fresh19 = b64_tbl_enc[((((*inst).erem[0 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int)
                    << 4 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar
                    as ::core::ffi::c_int
                    | (*inst).erem[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                        >> 4 as ::core::ffi::c_int)
                    as usize];
                let fresh20 = pd;
                pd = pd.offset(1);
                *fresh20 = b64_tbl_enc[(((*inst).erem[1 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int)
                    << 2 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize];
                let fresh21 = pd;
                pd = pd.offset(1);
                *fresh21 = '=' as i32 as ::core::ffi::c_uchar;
                (*inst).erem_len = 0 as size_t;
                ocnt = ocnt.wrapping_sub(4 as size_t);
                line_ccnt = line_ccnt.wrapping_sub(4 as ::core::ffi::c_uint);
            }
        }
        _ => {
            ::core::ptr::write_volatile(&mut err as *mut php_conv_err_t, PHP_CONV_ERR_UNKNOWN);
        }
    }
    *out_pp = pd as *mut ::core::ffi::c_char;
    *out_left_p = ocnt;
    (*inst).line_ccnt = line_ccnt;
    return err;
}
unsafe extern "C" fn php_conv_base64_encode_convert(
    mut inst: *mut php_conv_base64_encode,
    mut in_pp: *mut *const ::core::ffi::c_char,
    mut in_left_p: *mut size_t,
    mut out_pp: *mut *mut ::core::ffi::c_char,
    mut out_left_p: *mut size_t,
) -> php_conv_err_t {
    let mut current_block: u64;
    let mut err: php_conv_err_t = PHP_CONV_ERR_SUCCESS;
    let mut ocnt: size_t = 0;
    let mut icnt: size_t = 0;
    let mut ps: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut pd: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut line_ccnt: ::core::ffi::c_uint = 0;
    if in_pp.is_null() || in_left_p.is_null() {
        return php_conv_base64_encode_flush(inst, in_pp, in_left_p, out_pp, out_left_p);
    }
    pd = *out_pp as *mut ::core::ffi::c_uchar;
    ocnt = *out_left_p;
    ps = *in_pp as *mut ::core::ffi::c_uchar;
    icnt = *in_left_p;
    line_ccnt = (*inst).line_ccnt;
    match (*inst).erem_len {
        1 => {
            if icnt >= 2 as size_t {
                if line_ccnt < 4 as ::core::ffi::c_uint && !(*inst).lbchars.is_null() {
                    if ocnt < (*inst).lbchars_len {
                        return PHP_CONV_ERR_TOO_BIG;
                    }
                    pd = zend_mempcpy(
                        pd as *mut ::core::ffi::c_void,
                        (*inst).lbchars as *const ::core::ffi::c_void,
                        (*inst).lbchars_len,
                    ) as *mut ::core::ffi::c_uchar;
                    ocnt = ocnt.wrapping_sub((*inst).lbchars_len);
                    line_ccnt = (*inst).line_len;
                }
                if ocnt < 4 as size_t {
                    ::core::ptr::write_volatile(
                        &mut err as *mut php_conv_err_t,
                        PHP_CONV_ERR_TOO_BIG,
                    );
                    current_block = 9292522210249741146;
                } else {
                    let fresh0 = pd;
                    pd = pd.offset(1);
                    *fresh0 = b64_tbl_enc[((*inst).erem[0 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_int
                        >> 2 as ::core::ffi::c_int)
                        as usize];
                    let fresh1 = pd;
                    pd = pd.offset(1);
                    *fresh1 = b64_tbl_enc[((((*inst).erem[0 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_int)
                        << 4 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar
                        as ::core::ffi::c_int
                        | *ps.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                            >> 4 as ::core::ffi::c_int)
                        as usize];
                    let fresh2 = pd;
                    pd = pd.offset(1);
                    *fresh2 = b64_tbl_enc[(((*ps.offset(0 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int)
                        << 2 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar
                        as ::core::ffi::c_int
                        | *ps.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                            >> 6 as ::core::ffi::c_int)
                        as usize];
                    let fresh3 = pd;
                    pd = pd.offset(1);
                    *fresh3 = b64_tbl_enc[*ps.offset(1 as ::core::ffi::c_int as isize) as usize];
                    ocnt = ocnt.wrapping_sub(4 as size_t);
                    ps = ps.offset(2 as ::core::ffi::c_int as isize);
                    icnt = icnt.wrapping_sub(2 as size_t);
                    (*inst).erem_len = 0 as size_t;
                    line_ccnt = line_ccnt.wrapping_sub(4 as ::core::ffi::c_uint);
                    current_block = 4090602189656566074;
                }
            } else {
                current_block = 4090602189656566074;
            }
        }
        2 => {
            if icnt >= 1 as size_t {
                if (*inst).line_ccnt < 4 as ::core::ffi::c_uint && !(*inst).lbchars.is_null() {
                    if ocnt < (*inst).lbchars_len {
                        return PHP_CONV_ERR_TOO_BIG;
                    }
                    pd = zend_mempcpy(
                        pd as *mut ::core::ffi::c_void,
                        (*inst).lbchars as *const ::core::ffi::c_void,
                        (*inst).lbchars_len,
                    ) as *mut ::core::ffi::c_uchar;
                    ocnt = ocnt.wrapping_sub((*inst).lbchars_len);
                    line_ccnt = (*inst).line_len;
                }
                if ocnt < 4 as size_t {
                    ::core::ptr::write_volatile(
                        &mut err as *mut php_conv_err_t,
                        PHP_CONV_ERR_TOO_BIG,
                    );
                    current_block = 9292522210249741146;
                } else {
                    let fresh4 = pd;
                    pd = pd.offset(1);
                    *fresh4 = b64_tbl_enc[((*inst).erem[0 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_int
                        >> 2 as ::core::ffi::c_int)
                        as usize];
                    let fresh5 = pd;
                    pd = pd.offset(1);
                    *fresh5 = b64_tbl_enc[((((*inst).erem[0 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_int)
                        << 4 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar
                        as ::core::ffi::c_int
                        | (*inst).erem[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                            >> 4 as ::core::ffi::c_int)
                        as usize];
                    let fresh6 = pd;
                    pd = pd.offset(1);
                    *fresh6 = b64_tbl_enc[((((*inst).erem[1 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_int)
                        << 2 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar
                        as ::core::ffi::c_int
                        | *ps.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                            >> 6 as ::core::ffi::c_int)
                        as usize];
                    let fresh7 = pd;
                    pd = pd.offset(1);
                    *fresh7 = b64_tbl_enc[*ps.offset(0 as ::core::ffi::c_int as isize) as usize];
                    ocnt = ocnt.wrapping_sub(4 as size_t);
                    ps = ps.offset(1 as ::core::ffi::c_int as isize);
                    icnt = icnt.wrapping_sub(1 as size_t);
                    (*inst).erem_len = 0 as size_t;
                    line_ccnt = line_ccnt.wrapping_sub(4 as ::core::ffi::c_uint);
                    current_block = 4090602189656566074;
                }
            } else {
                current_block = 4090602189656566074;
            }
        }
        _ => {
            current_block = 4090602189656566074;
        }
    }
    loop {
        match current_block {
            9292522210249741146 => {
                *in_pp = ps as *const ::core::ffi::c_char;
                break;
            }
            _ => {
                if icnt >= 3 as size_t {
                    if line_ccnt < 4 as ::core::ffi::c_uint && !(*inst).lbchars.is_null() {
                        if ocnt < (*inst).lbchars_len {
                            ::core::ptr::write_volatile(
                                &mut err as *mut php_conv_err_t,
                                PHP_CONV_ERR_TOO_BIG,
                            );
                            current_block = 9292522210249741146;
                            continue;
                        } else {
                            pd = zend_mempcpy(
                                pd as *mut ::core::ffi::c_void,
                                (*inst).lbchars as *const ::core::ffi::c_void,
                                (*inst).lbchars_len,
                            ) as *mut ::core::ffi::c_uchar;
                            ocnt = ocnt.wrapping_sub((*inst).lbchars_len);
                            line_ccnt = (*inst).line_len;
                        }
                    }
                    if ocnt < 4 as size_t {
                        ::core::ptr::write_volatile(
                            &mut err as *mut php_conv_err_t,
                            PHP_CONV_ERR_TOO_BIG,
                        );
                        current_block = 9292522210249741146;
                    } else {
                        let fresh8 = pd;
                        pd = pd.offset(1);
                        *fresh8 = b64_tbl_enc[(*ps.offset(0 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int
                            >> 2 as ::core::ffi::c_int)
                            as usize];
                        let fresh9 = pd;
                        pd = pd.offset(1);
                        *fresh9 = b64_tbl_enc[(((*ps.offset(0 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int)
                            << 4 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar
                            as ::core::ffi::c_int
                            | *ps.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                                >> 4 as ::core::ffi::c_int)
                            as usize];
                        let fresh10 = pd;
                        pd = pd.offset(1);
                        *fresh10 = b64_tbl_enc[(((*ps.offset(1 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int)
                            << 2 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar
                            as ::core::ffi::c_int
                            | *ps.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                                >> 6 as ::core::ffi::c_int)
                            as usize];
                        let fresh11 = pd;
                        pd = pd.offset(1);
                        *fresh11 =
                            b64_tbl_enc[*ps.offset(2 as ::core::ffi::c_int as isize) as usize];
                        ps = ps.offset(3 as ::core::ffi::c_int as isize);
                        icnt = icnt.wrapping_sub(3 as size_t);
                        ocnt = ocnt.wrapping_sub(4 as size_t);
                        line_ccnt = line_ccnt.wrapping_sub(4 as ::core::ffi::c_uint);
                        current_block = 4090602189656566074;
                    }
                } else {
                    while icnt > 0 as size_t {
                        let fresh12 = ps;
                        ps = ps.offset(1);
                        let fresh13 = (*inst).erem_len;
                        (*inst).erem_len = (*inst).erem_len.wrapping_add(1);
                        (*inst).erem[fresh13 as usize] = *fresh12;
                        icnt = icnt.wrapping_sub(1);
                    }
                    current_block = 9292522210249741146;
                }
            }
        }
    }
    *in_left_p = icnt;
    *out_pp = pd as *mut ::core::ffi::c_char;
    *out_left_p = ocnt;
    (*inst).line_ccnt = line_ccnt;
    return err;
}
static mut b64_tbl_dec: [::core::ffi::c_uint; 256] = [
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    62 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    63 as ::core::ffi::c_int as ::core::ffi::c_uint,
    52 as ::core::ffi::c_int as ::core::ffi::c_uint,
    53 as ::core::ffi::c_int as ::core::ffi::c_uint,
    54 as ::core::ffi::c_int as ::core::ffi::c_uint,
    55 as ::core::ffi::c_int as ::core::ffi::c_uint,
    56 as ::core::ffi::c_int as ::core::ffi::c_uint,
    57 as ::core::ffi::c_int as ::core::ffi::c_uint,
    58 as ::core::ffi::c_int as ::core::ffi::c_uint,
    59 as ::core::ffi::c_int as ::core::ffi::c_uint,
    60 as ::core::ffi::c_int as ::core::ffi::c_uint,
    61 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    128 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    2 as ::core::ffi::c_int as ::core::ffi::c_uint,
    3 as ::core::ffi::c_int as ::core::ffi::c_uint,
    4 as ::core::ffi::c_int as ::core::ffi::c_uint,
    5 as ::core::ffi::c_int as ::core::ffi::c_uint,
    6 as ::core::ffi::c_int as ::core::ffi::c_uint,
    7 as ::core::ffi::c_int as ::core::ffi::c_uint,
    8 as ::core::ffi::c_int as ::core::ffi::c_uint,
    9 as ::core::ffi::c_int as ::core::ffi::c_uint,
    10 as ::core::ffi::c_int as ::core::ffi::c_uint,
    11 as ::core::ffi::c_int as ::core::ffi::c_uint,
    12 as ::core::ffi::c_int as ::core::ffi::c_uint,
    13 as ::core::ffi::c_int as ::core::ffi::c_uint,
    14 as ::core::ffi::c_int as ::core::ffi::c_uint,
    15 as ::core::ffi::c_int as ::core::ffi::c_uint,
    16 as ::core::ffi::c_int as ::core::ffi::c_uint,
    17 as ::core::ffi::c_int as ::core::ffi::c_uint,
    18 as ::core::ffi::c_int as ::core::ffi::c_uint,
    19 as ::core::ffi::c_int as ::core::ffi::c_uint,
    20 as ::core::ffi::c_int as ::core::ffi::c_uint,
    21 as ::core::ffi::c_int as ::core::ffi::c_uint,
    22 as ::core::ffi::c_int as ::core::ffi::c_uint,
    23 as ::core::ffi::c_int as ::core::ffi::c_uint,
    24 as ::core::ffi::c_int as ::core::ffi::c_uint,
    25 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    26 as ::core::ffi::c_int as ::core::ffi::c_uint,
    27 as ::core::ffi::c_int as ::core::ffi::c_uint,
    28 as ::core::ffi::c_int as ::core::ffi::c_uint,
    29 as ::core::ffi::c_int as ::core::ffi::c_uint,
    30 as ::core::ffi::c_int as ::core::ffi::c_uint,
    31 as ::core::ffi::c_int as ::core::ffi::c_uint,
    32 as ::core::ffi::c_int as ::core::ffi::c_uint,
    33 as ::core::ffi::c_int as ::core::ffi::c_uint,
    34 as ::core::ffi::c_int as ::core::ffi::c_uint,
    35 as ::core::ffi::c_int as ::core::ffi::c_uint,
    36 as ::core::ffi::c_int as ::core::ffi::c_uint,
    37 as ::core::ffi::c_int as ::core::ffi::c_uint,
    38 as ::core::ffi::c_int as ::core::ffi::c_uint,
    39 as ::core::ffi::c_int as ::core::ffi::c_uint,
    40 as ::core::ffi::c_int as ::core::ffi::c_uint,
    41 as ::core::ffi::c_int as ::core::ffi::c_uint,
    42 as ::core::ffi::c_int as ::core::ffi::c_uint,
    43 as ::core::ffi::c_int as ::core::ffi::c_uint,
    44 as ::core::ffi::c_int as ::core::ffi::c_uint,
    45 as ::core::ffi::c_int as ::core::ffi::c_uint,
    46 as ::core::ffi::c_int as ::core::ffi::c_uint,
    47 as ::core::ffi::c_int as ::core::ffi::c_uint,
    48 as ::core::ffi::c_int as ::core::ffi::c_uint,
    49 as ::core::ffi::c_int as ::core::ffi::c_uint,
    50 as ::core::ffi::c_int as ::core::ffi::c_uint,
    51 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
    64 as ::core::ffi::c_int as ::core::ffi::c_uint,
];
unsafe extern "C" fn php_conv_base64_decode_ctor(mut inst: *mut php_conv_base64_decode) {
    (*inst)._super.convert_op = ::core::mem::transmute::<
        Option<
            unsafe extern "C" fn(
                *mut php_conv_base64_decode,
                *mut *const ::core::ffi::c_char,
                *mut size_t,
                *mut *mut ::core::ffi::c_char,
                *mut size_t,
            ) -> php_conv_err_t,
        >,
        php_conv_convert_func,
    >(Some(
        php_conv_base64_decode_convert
            as unsafe extern "C" fn(
                *mut php_conv_base64_decode,
                *mut *const ::core::ffi::c_char,
                *mut size_t,
                *mut *mut ::core::ffi::c_char,
                *mut size_t,
            ) -> php_conv_err_t,
    ));
    (*inst)._super.dtor = ::core::mem::transmute::<
        Option<unsafe extern "C" fn(*mut php_conv_base64_decode) -> ()>,
        php_conv_dtor_func,
    >(Some(
        php_conv_base64_decode_dtor as unsafe extern "C" fn(*mut php_conv_base64_decode) -> (),
    ));
    (*inst).urem = 0 as ::core::ffi::c_uint;
    (*inst).urem_nbits = 0 as ::core::ffi::c_uint;
    (*inst).ustat = 0 as ::core::ffi::c_uint;
    (*inst).eos = 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_conv_base64_decode_dtor(mut inst: *mut php_conv_base64_decode) {}
unsafe extern "C" fn php_conv_base64_decode_convert(
    mut inst: *mut php_conv_base64_decode,
    mut in_pp: *mut *const ::core::ffi::c_char,
    mut in_left_p: *mut size_t,
    mut out_pp: *mut *mut ::core::ffi::c_char,
    mut out_left_p: *mut size_t,
) -> php_conv_err_t {
    let mut err: php_conv_err_t = PHP_CONV_ERR_SUCCESS;
    let mut urem: ::core::ffi::c_uint = 0;
    let mut urem_nbits: ::core::ffi::c_uint = 0;
    let mut pack: ::core::ffi::c_uint = 0;
    let mut pack_bcnt: ::core::ffi::c_uint = 0;
    let mut ps: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut pd: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut icnt: size_t = 0;
    let mut ocnt: size_t = 0;
    let mut ustat: ::core::ffi::c_uint = 0;
    static mut nbitsof_pack: ::core::ffi::c_uint = 8 as ::core::ffi::c_uint;
    if in_pp.is_null() || in_left_p.is_null() {
        if (*inst).eos != 0 || (*inst).urem_nbits == 0 as ::core::ffi::c_uint {
            return PHP_CONV_ERR_SUCCESS;
        }
        return PHP_CONV_ERR_UNEXPECTED_EOS;
    }
    err = PHP_CONV_ERR_SUCCESS;
    ps = *in_pp as *mut ::core::ffi::c_uchar;
    pd = *out_pp as *mut ::core::ffi::c_uchar;
    icnt = *in_left_p;
    ocnt = *out_left_p;
    urem = (*inst).urem;
    urem_nbits = (*inst).urem_nbits;
    ustat = (*inst).ustat;
    pack = 0 as ::core::ffi::c_uint;
    pack_bcnt = nbitsof_pack;
    loop {
        if pack_bcnt >= urem_nbits {
            pack_bcnt = pack_bcnt.wrapping_sub(urem_nbits);
            pack |= urem << pack_bcnt;
            urem_nbits = 0 as ::core::ffi::c_uint;
        } else {
            urem_nbits = urem_nbits.wrapping_sub(pack_bcnt);
            pack |= urem >> urem_nbits;
            urem &= (0xffff as ::core::ffi::c_int
                >> (16 as ::core::ffi::c_uint).wrapping_sub(urem_nbits))
                as ::core::ffi::c_uint;
            pack_bcnt = 0 as ::core::ffi::c_uint;
        }
        if pack_bcnt > 0 as ::core::ffi::c_uint {
            let mut i: ::core::ffi::c_uint = 0;
            if icnt < 1 as size_t {
                break;
            }
            let fresh22 = ps;
            ps = ps.offset(1);
            i = b64_tbl_dec[*fresh22 as ::core::ffi::c_uint as usize];
            icnt = icnt.wrapping_sub(1);
            ustat |= i & 0x80 as ::core::ffi::c_uint;
            if i & 0xc0 as ::core::ffi::c_uint == 0 {
                if ustat != 0 {
                    err = PHP_CONV_ERR_INVALID_SEQ;
                    break;
                } else if 6 as ::core::ffi::c_uint <= pack_bcnt {
                    pack_bcnt = pack_bcnt.wrapping_sub(6 as ::core::ffi::c_uint);
                    pack |= i << pack_bcnt;
                    urem = 0 as ::core::ffi::c_uint;
                } else {
                    urem_nbits = (6 as ::core::ffi::c_uint).wrapping_sub(pack_bcnt);
                    pack |= i >> urem_nbits;
                    urem = i
                        & (0xffff as ::core::ffi::c_int
                            >> (16 as ::core::ffi::c_uint).wrapping_sub(urem_nbits))
                            as ::core::ffi::c_uint;
                    pack_bcnt = 0 as ::core::ffi::c_uint;
                }
            } else if ustat != 0 {
                if pack_bcnt == 8 as ::core::ffi::c_uint || pack_bcnt == 2 as ::core::ffi::c_uint {
                    err = PHP_CONV_ERR_INVALID_SEQ;
                    break;
                } else {
                    (*inst).eos = 1 as ::core::ffi::c_int;
                }
            }
        }
        if !(pack_bcnt | ustat == 0 as ::core::ffi::c_uint) {
            continue;
        }
        if ocnt < 1 as size_t {
            err = PHP_CONV_ERR_TOO_BIG;
            break;
        } else {
            let fresh23 = pd;
            pd = pd.offset(1);
            *fresh23 = pack as ::core::ffi::c_uchar;
            ocnt = ocnt.wrapping_sub(1);
            pack = 0 as ::core::ffi::c_uint;
            pack_bcnt = nbitsof_pack;
        }
    }
    if urem_nbits >= pack_bcnt {
        urem |= pack << urem_nbits.wrapping_sub(pack_bcnt);
        urem_nbits = urem_nbits.wrapping_add(nbitsof_pack.wrapping_sub(pack_bcnt));
    } else {
        urem |= pack >> pack_bcnt.wrapping_sub(urem_nbits);
        urem_nbits = urem_nbits.wrapping_add(nbitsof_pack.wrapping_sub(pack_bcnt));
    }
    (*inst).urem = urem;
    (*inst).urem_nbits = urem_nbits;
    (*inst).ustat = ustat;
    *in_pp = ps as *const ::core::ffi::c_char;
    *in_left_p = icnt;
    *out_pp = pd as *mut ::core::ffi::c_char;
    *out_left_p = ocnt;
    return err;
}
pub const PHP_CONV_QPRINT_OPT_BINARY: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PHP_CONV_QPRINT_OPT_FORCE_ENCODE_FIRST: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
unsafe extern "C" fn php_conv_qprint_encode_dtor(mut inst: *mut php_conv_qprint_encode) {
    if (*inst).lbchars_dup != 0 && !(*inst).lbchars.is_null() {
        if (*inst).persistent as ::core::ffi::c_int != 0 {
            free((*inst).lbchars as *mut ::core::ffi::c_void);
        } else {
            _efree((*inst).lbchars as *mut ::core::ffi::c_void);
        };
    }
}
unsafe extern "C" fn php_conv_qprint_encode_convert(
    mut inst: *mut php_conv_qprint_encode,
    mut in_pp: *mut *const ::core::ffi::c_char,
    mut in_left_p: *mut size_t,
    mut out_pp: *mut *mut ::core::ffi::c_char,
    mut out_left_p: *mut size_t,
) -> php_conv_err_t {
    let mut err: php_conv_err_t = PHP_CONV_ERR_SUCCESS;
    let mut ps: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut pd: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut icnt: size_t = 0;
    let mut ocnt: size_t = 0;
    let mut c: ::core::ffi::c_uint = 0;
    let mut line_ccnt: ::core::ffi::c_uint = 0;
    let mut lb_ptr: ::core::ffi::c_uint = 0;
    let mut lb_cnt: ::core::ffi::c_uint = 0;
    let mut trail_ws: ::core::ffi::c_uint = 0;
    let mut opts: ::core::ffi::c_int = 0;
    static mut qp_digits: [::core::ffi::c_char; 17] = unsafe {
        ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"0123456789ABCDEF\0")
    };
    line_ccnt = (*inst).line_ccnt;
    opts = (*inst).opts;
    lb_ptr = (*inst).lb_ptr;
    lb_cnt = (*inst).lb_cnt;
    if in_pp.is_null() || in_left_p.is_null() {
        return PHP_CONV_ERR_SUCCESS;
    }
    ps = *in_pp as *mut ::core::ffi::c_uchar;
    icnt = *in_left_p;
    pd = *out_pp as *mut ::core::ffi::c_uchar;
    ocnt = *out_left_p;
    trail_ws = 0 as ::core::ffi::c_uint;
    loop {
        if opts & PHP_CONV_QPRINT_OPT_BINARY == 0
            && !(*inst).lbchars.is_null()
            && (*inst).lbchars_len > 0 as size_t
        {
            if icnt > 0 as size_t
                && *ps as ::core::ffi::c_int
                    == *(*inst).lbchars.offset(lb_cnt as isize) as ::core::ffi::c_int
            {
                lb_cnt = lb_cnt.wrapping_add(1);
                if lb_cnt as size_t >= (*inst).lbchars_len {
                    let mut i: ::core::ffi::c_uint = 0;
                    if ocnt < lb_cnt as size_t {
                        lb_cnt = lb_cnt.wrapping_sub(1);
                        err = PHP_CONV_ERR_TOO_BIG;
                        break;
                    } else {
                        i = 0 as ::core::ffi::c_uint;
                        while i < lb_cnt {
                            let fresh24 = pd;
                            pd = pd.offset(1);
                            *fresh24 = *(*inst).lbchars.offset(i as isize) as ::core::ffi::c_uchar;
                            ocnt = ocnt.wrapping_sub(1);
                            i = i.wrapping_add(1);
                        }
                        line_ccnt = (*inst).line_len;
                        lb_cnt = 0 as ::core::ffi::c_uint;
                        lb_ptr = lb_cnt;
                    }
                }
                ps = ps.offset(1);
                icnt = icnt.wrapping_sub(1);
                continue;
            }
        }
        if lb_ptr >= lb_cnt && icnt == 0 as size_t {
            break;
        }
        c = (if lb_ptr < lb_cnt {
            *(*inst).lbchars.offset(lb_ptr as isize) as ::core::ffi::c_int
        } else {
            *ps as ::core::ffi::c_int
        }) as ::core::ffi::c_uint;
        if opts & PHP_CONV_QPRINT_OPT_BINARY == 0
            && trail_ws == 0 as ::core::ffi::c_uint
            && (c == '\t' as i32 as ::core::ffi::c_uint || c == ' ' as i32 as ::core::ffi::c_uint)
        {
            if line_ccnt < 2 as ::core::ffi::c_uint && !(*inst).lbchars.is_null() {
                if ocnt < (*inst).lbchars_len.wrapping_add(1 as size_t) {
                    err = PHP_CONV_ERR_TOO_BIG;
                    break;
                } else {
                    let fresh25 = pd;
                    pd = pd.offset(1);
                    *fresh25 = '=' as i32 as ::core::ffi::c_uchar;
                    ocnt = ocnt.wrapping_sub(1);
                    line_ccnt = line_ccnt.wrapping_sub(1);
                    pd = zend_mempcpy(
                        pd as *mut ::core::ffi::c_void,
                        (*inst).lbchars as *const ::core::ffi::c_void,
                        (*inst).lbchars_len,
                    ) as *mut ::core::ffi::c_uchar;
                    ocnt = ocnt.wrapping_sub((*inst).lbchars_len);
                    line_ccnt = (*inst).line_len;
                }
            } else if ocnt < 1 as size_t {
                err = PHP_CONV_ERR_TOO_BIG;
                break;
            } else {
                if !(*inst).lbchars.is_null() {
                    let mut ps2: *mut ::core::ffi::c_uchar =
                        ::core::ptr::null_mut::<::core::ffi::c_uchar>();
                    let mut lb_cnt2: ::core::ffi::c_uint = 0;
                    let mut j: size_t = 0;
                    lb_cnt2 = 0 as ::core::ffi::c_uint;
                    ps2 = ps;
                    trail_ws = 1 as ::core::ffi::c_uint;
                    j = icnt.wrapping_sub(1 as size_t);
                    while j > 0 as size_t {
                        if *ps2 as ::core::ffi::c_int
                            == *(*inst).lbchars.offset(lb_cnt2 as isize) as ::core::ffi::c_int
                        {
                            lb_cnt2 = lb_cnt2.wrapping_add(1);
                            if lb_cnt2 as size_t >= (*inst).lbchars_len {
                                break;
                            }
                        } else if lb_cnt2 != 0 as ::core::ffi::c_uint
                            || *ps2 as ::core::ffi::c_int != '\t' as i32
                                && *ps2 as ::core::ffi::c_int != ' ' as i32
                        {
                            trail_ws = 0 as ::core::ffi::c_uint;
                            break;
                        } else {
                            trail_ws = trail_ws.wrapping_add(1);
                        }
                        j = j.wrapping_sub(1);
                        ps2 = ps2.offset(1);
                    }
                }
                if trail_ws == 0 as ::core::ffi::c_uint {
                    let fresh26 = pd;
                    pd = pd.offset(1);
                    *fresh26 = c as ::core::ffi::c_uchar;
                    ocnt = ocnt.wrapping_sub(1);
                    line_ccnt = line_ccnt.wrapping_sub(1);
                    if lb_ptr < lb_cnt {
                        lb_ptr = lb_ptr.wrapping_add(1);
                    } else {
                        lb_ptr = 0 as ::core::ffi::c_uint;
                        lb_cnt = lb_ptr;
                        icnt = icnt.wrapping_sub(1);
                        ps = ps.offset(1);
                    }
                }
            }
        } else if (opts & PHP_CONV_QPRINT_OPT_FORCE_ENCODE_FIRST == 0
            || line_ccnt < (*inst).line_len)
            && (c >= 33 as ::core::ffi::c_uint && c <= 60 as ::core::ffi::c_uint
                || c >= 62 as ::core::ffi::c_uint && c <= 126 as ::core::ffi::c_uint)
        {
            if line_ccnt < 2 as ::core::ffi::c_uint && !(*inst).lbchars.is_null() {
                if ocnt < (*inst).lbchars_len.wrapping_add(1 as size_t) {
                    err = PHP_CONV_ERR_TOO_BIG;
                    break;
                } else {
                    let fresh27 = pd;
                    pd = pd.offset(1);
                    *fresh27 = '=' as i32 as ::core::ffi::c_uchar;
                    ocnt = ocnt.wrapping_sub(1);
                    line_ccnt = line_ccnt.wrapping_sub(1);
                    pd = zend_mempcpy(
                        pd as *mut ::core::ffi::c_void,
                        (*inst).lbchars as *const ::core::ffi::c_void,
                        (*inst).lbchars_len,
                    ) as *mut ::core::ffi::c_uchar;
                    ocnt = ocnt.wrapping_sub((*inst).lbchars_len);
                    line_ccnt = (*inst).line_len;
                }
            }
            if ocnt < 1 as size_t {
                err = PHP_CONV_ERR_TOO_BIG;
                break;
            } else {
                let fresh28 = pd;
                pd = pd.offset(1);
                *fresh28 = c as ::core::ffi::c_uchar;
                ocnt = ocnt.wrapping_sub(1);
                line_ccnt = line_ccnt.wrapping_sub(1);
                if lb_ptr < lb_cnt {
                    lb_ptr = lb_ptr.wrapping_add(1);
                } else {
                    lb_ptr = 0 as ::core::ffi::c_uint;
                    lb_cnt = lb_ptr;
                    icnt = icnt.wrapping_sub(1);
                    ps = ps.offset(1);
                }
            }
        } else {
            if line_ccnt < 4 as ::core::ffi::c_uint && !(*inst).lbchars.is_null() {
                if ocnt < (*inst).lbchars_len.wrapping_add(1 as size_t) {
                    err = PHP_CONV_ERR_TOO_BIG;
                    break;
                } else {
                    let fresh29 = pd;
                    pd = pd.offset(1);
                    *fresh29 = '=' as i32 as ::core::ffi::c_uchar;
                    ocnt = ocnt.wrapping_sub(1);
                    line_ccnt = line_ccnt.wrapping_sub(1);
                    pd = zend_mempcpy(
                        pd as *mut ::core::ffi::c_void,
                        (*inst).lbchars as *const ::core::ffi::c_void,
                        (*inst).lbchars_len,
                    ) as *mut ::core::ffi::c_uchar;
                    ocnt = ocnt.wrapping_sub((*inst).lbchars_len);
                    line_ccnt = (*inst).line_len;
                }
            }
            if ocnt < 3 as size_t {
                err = PHP_CONV_ERR_TOO_BIG;
                break;
            } else {
                let fresh30 = pd;
                pd = pd.offset(1);
                *fresh30 = '=' as i32 as ::core::ffi::c_uchar;
                let fresh31 = pd;
                pd = pd.offset(1);
                *fresh31 =
                    qp_digits[(c >> 4 as ::core::ffi::c_int) as usize] as ::core::ffi::c_uchar;
                let fresh32 = pd;
                pd = pd.offset(1);
                *fresh32 =
                    qp_digits[(c & 0xf as ::core::ffi::c_uint) as usize] as ::core::ffi::c_uchar;
                ocnt = ocnt.wrapping_sub(3 as size_t);
                line_ccnt = line_ccnt.wrapping_sub(3 as ::core::ffi::c_uint);
                if trail_ws > 0 as ::core::ffi::c_uint {
                    trail_ws = trail_ws.wrapping_sub(1);
                }
                if lb_ptr < lb_cnt {
                    lb_ptr = lb_ptr.wrapping_add(1);
                } else {
                    lb_ptr = 0 as ::core::ffi::c_uint;
                    lb_cnt = lb_ptr;
                    icnt = icnt.wrapping_sub(1);
                    ps = ps.offset(1);
                }
            }
        }
    }
    *in_pp = ps as *const ::core::ffi::c_char;
    *in_left_p = icnt;
    *out_pp = pd as *mut ::core::ffi::c_char;
    *out_left_p = ocnt;
    (*inst).line_ccnt = line_ccnt;
    (*inst).lb_ptr = lb_ptr;
    (*inst).lb_cnt = lb_cnt;
    return err;
}
unsafe extern "C" fn php_conv_qprint_encode_ctor(
    mut inst: *mut php_conv_qprint_encode,
    mut line_len: ::core::ffi::c_uint,
    mut lbchars: *const ::core::ffi::c_char,
    mut lbchars_len: size_t,
    mut lbchars_dup: ::core::ffi::c_int,
    mut opts: ::core::ffi::c_int,
    mut persistent: bool,
) -> php_conv_err_t {
    if line_len < 4 as ::core::ffi::c_uint && !lbchars.is_null() {
        return PHP_CONV_ERR_TOO_BIG;
    }
    (*inst)._super.convert_op = ::core::mem::transmute::<
        Option<
            unsafe extern "C" fn(
                *mut php_conv_qprint_encode,
                *mut *const ::core::ffi::c_char,
                *mut size_t,
                *mut *mut ::core::ffi::c_char,
                *mut size_t,
            ) -> php_conv_err_t,
        >,
        php_conv_convert_func,
    >(Some(
        php_conv_qprint_encode_convert
            as unsafe extern "C" fn(
                *mut php_conv_qprint_encode,
                *mut *const ::core::ffi::c_char,
                *mut size_t,
                *mut *mut ::core::ffi::c_char,
                *mut size_t,
            ) -> php_conv_err_t,
    ));
    (*inst)._super.dtor = ::core::mem::transmute::<
        Option<unsafe extern "C" fn(*mut php_conv_qprint_encode) -> ()>,
        php_conv_dtor_func,
    >(Some(
        php_conv_qprint_encode_dtor as unsafe extern "C" fn(*mut php_conv_qprint_encode) -> (),
    ));
    (*inst).line_ccnt = line_len;
    (*inst).line_len = line_len;
    if !lbchars.is_null() {
        (*inst).lbchars = if lbchars_dup != 0 {
            (if persistent as ::core::ffi::c_int != 0 {
                zend_strndup(lbchars, lbchars_len)
            } else {
                _estrndup(lbchars, lbchars_len)
            }) as *const ::core::ffi::c_char
        } else {
            lbchars
        };
        (*inst).lbchars_len = lbchars_len;
    } else {
        (*inst).lbchars = ::core::ptr::null::<::core::ffi::c_char>();
    }
    (*inst).lbchars_dup = lbchars_dup;
    (*inst).persistent = persistent;
    (*inst).opts = opts;
    (*inst).lb_ptr = 0 as ::core::ffi::c_uint;
    (*inst).lb_cnt = (*inst).lb_ptr;
    return PHP_CONV_ERR_SUCCESS;
}
unsafe extern "C" fn php_conv_qprint_decode_dtor(mut inst: *mut php_conv_qprint_decode) {
    if (*inst).lbchars_dup != 0 && !(*inst).lbchars.is_null() {
        if (*inst).persistent as ::core::ffi::c_int != 0 {
            free((*inst).lbchars as *mut ::core::ffi::c_void);
        } else {
            _efree((*inst).lbchars as *mut ::core::ffi::c_void);
        };
    }
}
unsafe extern "C" fn php_conv_qprint_decode_convert(
    mut inst: *mut php_conv_qprint_decode,
    mut in_pp: *mut *const ::core::ffi::c_char,
    mut in_left_p: *mut size_t,
    mut out_pp: *mut *mut ::core::ffi::c_char,
    mut out_left_p: *mut size_t,
) -> php_conv_err_t {
    let mut current_block: u64;
    let mut err: php_conv_err_t = PHP_CONV_ERR_SUCCESS;
    let mut icnt: size_t = 0;
    let mut ocnt: size_t = 0;
    let mut ps: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut pd: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut scan_stat: ::core::ffi::c_uint = 0;
    let mut next_char: ::core::ffi::c_uint = 0;
    let mut lb_ptr: ::core::ffi::c_uint = 0;
    let mut lb_cnt: ::core::ffi::c_uint = 0;
    lb_ptr = (*inst).lb_ptr;
    lb_cnt = (*inst).lb_cnt;
    if in_pp.is_null() || in_left_p.is_null() {
        if (*inst).scan_stat != 0 as ::core::ffi::c_int {
            return PHP_CONV_ERR_UNEXPECTED_EOS;
        }
        return PHP_CONV_ERR_SUCCESS;
    }
    ps = *in_pp as *mut ::core::ffi::c_uchar;
    icnt = *in_left_p;
    pd = *out_pp as *mut ::core::ffi::c_uchar;
    ocnt = *out_left_p;
    scan_stat = (*inst).scan_stat as ::core::ffi::c_uint;
    next_char = (*inst).next_char;
    loop {
        match scan_stat {
            0 => {
                if icnt == 0 as size_t {
                    break;
                }
                if *ps as ::core::ffi::c_int == '=' as i32 {
                    scan_stat = 1 as ::core::ffi::c_uint;
                } else if ocnt < 1 as size_t {
                    err = PHP_CONV_ERR_TOO_BIG;
                    break;
                } else {
                    let fresh33 = pd;
                    pd = pd.offset(1);
                    *fresh33 = *ps;
                    ocnt = ocnt.wrapping_sub(1);
                }
                ps = ps.offset(1);
                icnt = icnt.wrapping_sub(1);
                continue;
            }
            1 => {
                if icnt == 0 as size_t {
                    break;
                }
                if *ps as ::core::ffi::c_int == ' ' as i32
                    || *ps as ::core::ffi::c_int == '\t' as i32
                {
                    scan_stat = 4 as ::core::ffi::c_uint;
                    ps = ps.offset(1);
                    icnt = icnt.wrapping_sub(1);
                    continue;
                } else if (*inst).lbchars.is_null()
                    && lb_cnt == 0 as ::core::ffi::c_uint
                    && *ps as ::core::ffi::c_int == '\r' as i32
                {
                    lb_cnt = lb_cnt.wrapping_add(1);
                    scan_stat = 5 as ::core::ffi::c_uint;
                    ps = ps.offset(1);
                    icnt = icnt.wrapping_sub(1);
                    continue;
                } else if (*inst).lbchars.is_null()
                    && lb_cnt == 0 as ::core::ffi::c_uint
                    && *ps as ::core::ffi::c_int == '\n' as i32
                {
                    lb_ptr = 0 as ::core::ffi::c_uint;
                    lb_cnt = lb_ptr;
                    scan_stat = 0 as ::core::ffi::c_uint;
                    ps = ps.offset(1);
                    icnt = icnt.wrapping_sub(1);
                    continue;
                } else if (lb_cnt as size_t) < (*inst).lbchars_len
                    && *ps as ::core::ffi::c_int
                        == *(*inst).lbchars.offset(lb_cnt as isize) as ::core::ffi::c_uchar
                            as ::core::ffi::c_int
                {
                    lb_cnt = lb_cnt.wrapping_add(1);
                    scan_stat = 5 as ::core::ffi::c_uint;
                    ps = ps.offset(1);
                    icnt = icnt.wrapping_sub(1);
                    continue;
                }
                current_block = 7659304154607701039;
            }
            2 => {
                current_block = 7659304154607701039;
            }
            3 => {
                current_block = 1345366029464561491;
            }
            4 => {
                if icnt == 0 as size_t {
                    break;
                }
                if (lb_cnt as size_t) < (*inst).lbchars_len
                    && *ps as ::core::ffi::c_int
                        == *(*inst).lbchars.offset(lb_cnt as isize) as ::core::ffi::c_uchar
                            as ::core::ffi::c_int
                {
                    lb_cnt = lb_cnt.wrapping_add(1);
                    scan_stat = 5 as ::core::ffi::c_uint;
                } else if *ps as ::core::ffi::c_int != '\t' as i32
                    && *ps as ::core::ffi::c_int != ' ' as i32
                {
                    err = PHP_CONV_ERR_INVALID_SEQ;
                    break;
                }
                ps = ps.offset(1);
                icnt = icnt.wrapping_sub(1);
                continue;
            }
            5 => {
                if icnt == 0 as size_t {
                    break;
                }
                if (*inst).lbchars.is_null()
                    && lb_cnt == 1 as ::core::ffi::c_uint
                    && *ps as ::core::ffi::c_int == '\n' as i32
                {
                    lb_ptr = 0 as ::core::ffi::c_uint;
                    lb_cnt = lb_ptr;
                    scan_stat = 0 as ::core::ffi::c_uint;
                    ps = ps.offset(1);
                    icnt = icnt.wrapping_sub(1);
                } else if (*inst).lbchars.is_null() && lb_cnt > 0 as ::core::ffi::c_uint {
                    lb_ptr = 0 as ::core::ffi::c_uint;
                    lb_cnt = lb_ptr;
                    scan_stat = 0 as ::core::ffi::c_uint;
                } else if lb_cnt as size_t >= (*inst).lbchars_len {
                    lb_ptr = 0 as ::core::ffi::c_uint;
                    lb_cnt = lb_ptr;
                    scan_stat = 0 as ::core::ffi::c_uint;
                } else if *ps as ::core::ffi::c_int
                    == *(*inst).lbchars.offset(lb_cnt as isize) as ::core::ffi::c_uchar
                        as ::core::ffi::c_int
                {
                    lb_cnt = lb_cnt.wrapping_add(1);
                    ps = ps.offset(1);
                    icnt = icnt.wrapping_sub(1);
                } else {
                    scan_stat = 6 as ::core::ffi::c_uint;
                }
                continue;
            }
            6 => {
                if lb_ptr < lb_cnt {
                    if ocnt < 1 as size_t {
                        err = PHP_CONV_ERR_TOO_BIG;
                        break;
                    } else {
                        let fresh35 = lb_ptr;
                        lb_ptr = lb_ptr.wrapping_add(1);
                        let fresh36 = pd;
                        pd = pd.offset(1);
                        *fresh36 =
                            *(*inst).lbchars.offset(fresh35 as isize) as ::core::ffi::c_uchar;
                        ocnt = ocnt.wrapping_sub(1);
                        continue;
                    }
                } else {
                    scan_stat = 0 as ::core::ffi::c_uint;
                    lb_ptr = 0 as ::core::ffi::c_uint;
                    lb_cnt = lb_ptr;
                    continue;
                }
            }
            _ => {
                continue;
            }
        }
        match current_block {
            7659304154607701039 => {
                if icnt == 0 as size_t {
                    break;
                }
                if *(*__ctype_b_loc()).offset(*ps as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISxdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    == 0
                {
                    err = PHP_CONV_ERR_INVALID_SEQ;
                    break;
                } else {
                    next_char = next_char << 4 as ::core::ffi::c_int
                        | (if *ps as ::core::ffi::c_int >= 'a' as i32 {
                            *ps as ::core::ffi::c_int - 0x57 as ::core::ffi::c_int
                        } else {
                            (if *ps as ::core::ffi::c_int >= 'A' as i32 {
                                *ps as ::core::ffi::c_int - 0x37 as ::core::ffi::c_int
                            } else {
                                *ps as ::core::ffi::c_int - 0x30 as ::core::ffi::c_int
                            })
                        }) as ::core::ffi::c_uint;
                    scan_stat = scan_stat.wrapping_add(1);
                    ps = ps.offset(1);
                    icnt = icnt.wrapping_sub(1);
                    if scan_stat != 3 as ::core::ffi::c_uint {
                        continue;
                    }
                }
            }
            _ => {}
        }
        if ocnt < 1 as size_t {
            err = PHP_CONV_ERR_TOO_BIG;
            break;
        } else {
            let fresh34 = pd;
            pd = pd.offset(1);
            *fresh34 = next_char as ::core::ffi::c_uchar;
            ocnt = ocnt.wrapping_sub(1);
            scan_stat = 0 as ::core::ffi::c_uint;
        }
    }
    *in_pp = ps as *const ::core::ffi::c_char;
    *in_left_p = icnt;
    *out_pp = pd as *mut ::core::ffi::c_char;
    *out_left_p = ocnt;
    (*inst).scan_stat = scan_stat as ::core::ffi::c_int;
    (*inst).lb_ptr = lb_ptr;
    (*inst).lb_cnt = lb_cnt;
    (*inst).next_char = next_char;
    return err;
}
unsafe extern "C" fn php_conv_qprint_decode_ctor(
    mut inst: *mut php_conv_qprint_decode,
    mut lbchars: *const ::core::ffi::c_char,
    mut lbchars_len: size_t,
    mut lbchars_dup: ::core::ffi::c_int,
    mut persistent: bool,
) -> php_conv_err_t {
    (*inst)._super.convert_op = ::core::mem::transmute::<
        Option<
            unsafe extern "C" fn(
                *mut php_conv_qprint_decode,
                *mut *const ::core::ffi::c_char,
                *mut size_t,
                *mut *mut ::core::ffi::c_char,
                *mut size_t,
            ) -> php_conv_err_t,
        >,
        php_conv_convert_func,
    >(Some(
        php_conv_qprint_decode_convert
            as unsafe extern "C" fn(
                *mut php_conv_qprint_decode,
                *mut *const ::core::ffi::c_char,
                *mut size_t,
                *mut *mut ::core::ffi::c_char,
                *mut size_t,
            ) -> php_conv_err_t,
    ));
    (*inst)._super.dtor = ::core::mem::transmute::<
        Option<unsafe extern "C" fn(*mut php_conv_qprint_decode) -> ()>,
        php_conv_dtor_func,
    >(Some(
        php_conv_qprint_decode_dtor as unsafe extern "C" fn(*mut php_conv_qprint_decode) -> (),
    ));
    (*inst).scan_stat = 0 as ::core::ffi::c_int;
    (*inst).next_char = 0 as ::core::ffi::c_uint;
    (*inst).lb_cnt = 0 as ::core::ffi::c_uint;
    (*inst).lb_ptr = (*inst).lb_cnt;
    if !lbchars.is_null() {
        (*inst).lbchars = if lbchars_dup != 0 {
            (if persistent as ::core::ffi::c_int != 0 {
                zend_strndup(lbchars, lbchars_len)
            } else {
                _estrndup(lbchars, lbchars_len)
            }) as *const ::core::ffi::c_char
        } else {
            lbchars
        };
        (*inst).lbchars_len = lbchars_len;
    } else {
        (*inst).lbchars = ::core::ptr::null::<::core::ffi::c_char>();
        (*inst).lbchars_len = 0 as size_t;
    }
    (*inst).lbchars_dup = lbchars_dup;
    (*inst).persistent = persistent;
    return PHP_CONV_ERR_SUCCESS;
}
pub const PHP_CONV_BASE64_ENCODE: ::core::ffi::c_int = 1;
pub const PHP_CONV_BASE64_DECODE: ::core::ffi::c_int = 2;
pub const PHP_CONV_QPRINT_ENCODE: ::core::ffi::c_int = 3;
pub const PHP_CONV_QPRINT_DECODE: ::core::ffi::c_int = 4;
unsafe extern "C" fn php_conv_get_string_prop_ex(
    mut ht: *const HashTable,
    mut pretval: *mut *mut ::core::ffi::c_char,
    mut pretval_len: *mut size_t,
    mut field_name: *mut ::core::ffi::c_char,
    mut field_name_len: size_t,
    mut persistent: bool,
) -> php_conv_err_t {
    let mut tmpval: *mut zval = ::core::ptr::null_mut::<zval>();
    *pretval = ::core::ptr::null_mut::<::core::ffi::c_char>();
    *pretval_len = 0 as size_t;
    tmpval = zend_hash_str_find(
        ht as *mut HashTable,
        field_name,
        field_name_len.wrapping_sub(1 as size_t),
    ) as *mut zval;
    if !tmpval.is_null() {
        let mut tmp: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut str: *mut zend_string = zval_get_tmp_string(tmpval as *mut zval, &raw mut tmp);
        *pretval = (if persistent as ::core::ffi::c_int != 0 {
            __zend_malloc((*str).len.wrapping_add(1 as size_t))
        } else if 0 != 0 {
            if (*str).len.wrapping_add(1 as size_t) <= 8 as size_t {
                _emalloc_8()
            } else if (*str).len.wrapping_add(1 as size_t) <= 16 as size_t {
                _emalloc_16()
            } else if (*str).len.wrapping_add(1 as size_t) <= 24 as size_t {
                _emalloc_24()
            } else if (*str).len.wrapping_add(1 as size_t) <= 32 as size_t {
                _emalloc_32()
            } else if (*str).len.wrapping_add(1 as size_t) <= 40 as size_t {
                _emalloc_40()
            } else if (*str).len.wrapping_add(1 as size_t) <= 48 as size_t {
                _emalloc_48()
            } else if (*str).len.wrapping_add(1 as size_t) <= 56 as size_t {
                _emalloc_56()
            } else if (*str).len.wrapping_add(1 as size_t) <= 64 as size_t {
                _emalloc_64()
            } else if (*str).len.wrapping_add(1 as size_t) <= 80 as size_t {
                _emalloc_80()
            } else if (*str).len.wrapping_add(1 as size_t) <= 96 as size_t {
                _emalloc_96()
            } else if (*str).len.wrapping_add(1 as size_t) <= 112 as size_t {
                _emalloc_112()
            } else if (*str).len.wrapping_add(1 as size_t) <= 128 as size_t {
                _emalloc_128()
            } else if (*str).len.wrapping_add(1 as size_t) <= 160 as size_t {
                _emalloc_160()
            } else if (*str).len.wrapping_add(1 as size_t) <= 192 as size_t {
                _emalloc_192()
            } else if (*str).len.wrapping_add(1 as size_t) <= 224 as size_t {
                _emalloc_224()
            } else if (*str).len.wrapping_add(1 as size_t) <= 256 as size_t {
                _emalloc_256()
            } else if (*str).len.wrapping_add(1 as size_t) <= 320 as size_t {
                _emalloc_320()
            } else if (*str).len.wrapping_add(1 as size_t) <= 384 as size_t {
                _emalloc_384()
            } else if (*str).len.wrapping_add(1 as size_t) <= 448 as size_t {
                _emalloc_448()
            } else if (*str).len.wrapping_add(1 as size_t) <= 512 as size_t {
                _emalloc_512()
            } else if (*str).len.wrapping_add(1 as size_t) <= 640 as size_t {
                _emalloc_640()
            } else if (*str).len.wrapping_add(1 as size_t) <= 768 as size_t {
                _emalloc_768()
            } else if (*str).len.wrapping_add(1 as size_t) <= 896 as size_t {
                _emalloc_896()
            } else if (*str).len.wrapping_add(1 as size_t) <= 1024 as size_t {
                _emalloc_1024()
            } else if (*str).len.wrapping_add(1 as size_t) <= 1280 as size_t {
                _emalloc_1280()
            } else if (*str).len.wrapping_add(1 as size_t) <= 1536 as size_t {
                _emalloc_1536()
            } else if (*str).len.wrapping_add(1 as size_t) <= 1792 as size_t {
                _emalloc_1792()
            } else if (*str).len.wrapping_add(1 as size_t) <= 2048 as size_t {
                _emalloc_2048()
            } else if (*str).len.wrapping_add(1 as size_t) <= 2560 as size_t {
                _emalloc_2560()
            } else if (*str).len.wrapping_add(1 as size_t) <= 3072 as size_t {
                _emalloc_3072()
            } else if (*str).len.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large((*str).len.wrapping_add(1 as size_t))
            } else {
                _emalloc_huge((*str).len.wrapping_add(1 as size_t))
            }
        } else {
            _emalloc((*str).len.wrapping_add(1 as size_t))
        }) as *mut ::core::ffi::c_char;
        *pretval_len = (*str).len;
        memcpy(
            *pretval as *mut ::core::ffi::c_void,
            &raw mut (*str).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            (*str).len.wrapping_add(1 as size_t),
        );
        zend_tmp_string_release(tmp);
    } else {
        return PHP_CONV_ERR_NOT_FOUND;
    }
    return PHP_CONV_ERR_SUCCESS;
}
unsafe extern "C" fn php_conv_get_ulong_prop_ex(
    mut ht: *const HashTable,
    mut pretval: *mut zend_ulong,
    mut field_name: *mut ::core::ffi::c_char,
    mut field_name_len: size_t,
) -> php_conv_err_t {
    let mut tmpval: *mut zval = zend_hash_str_find(
        ht as *mut HashTable,
        field_name,
        field_name_len.wrapping_sub(1 as size_t),
    ) as *mut zval;
    if !tmpval.is_null() {
        let mut lval: zend_long = zval_get_long(tmpval);
        if lval < 0 as zend_long {
            *pretval = 0 as zend_ulong;
        } else {
            *pretval = lval as zend_ulong;
        }
        return PHP_CONV_ERR_SUCCESS;
    } else {
        *pretval = 0 as zend_ulong;
        return PHP_CONV_ERR_NOT_FOUND;
    };
}
unsafe extern "C" fn php_conv_get_bool_prop_ex(
    mut ht: *const HashTable,
    mut pretval: *mut bool,
    mut field_name: *mut ::core::ffi::c_char,
    mut field_name_len: size_t,
) -> php_conv_err_t {
    let mut tmpval: *mut zval = zend_hash_str_find(
        ht as *mut HashTable,
        field_name,
        field_name_len.wrapping_sub(1 as size_t),
    ) as *mut zval;
    if !tmpval.is_null() {
        *pretval = zend_is_true(tmpval);
        return PHP_CONV_ERR_SUCCESS;
    } else {
        *pretval = false_0 != 0;
        return PHP_CONV_ERR_NOT_FOUND;
    };
}
unsafe extern "C" fn php_conv_get_uint_prop_ex(
    mut ht: *const HashTable,
    mut pretval: *mut ::core::ffi::c_uint,
    mut field_name: *mut ::core::ffi::c_char,
    mut field_name_len: size_t,
) -> php_conv_err_t {
    let mut l: zend_ulong = 0;
    let mut err: php_conv_err_t = PHP_CONV_ERR_SUCCESS;
    *pretval = 0 as ::core::ffi::c_uint;
    err = php_conv_get_ulong_prop_ex(ht, &raw mut l, field_name, field_name_len);
    if err as ::core::ffi::c_uint
        == PHP_CONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        *pretval = l as ::core::ffi::c_uint;
    }
    return err;
}
unsafe extern "C" fn php_conv_open(
    mut conv_mode: ::core::ffi::c_int,
    mut options: *const HashTable,
    mut persistent: bool,
) -> *mut php_conv {
    let mut current_block: u64;
    let mut retval: *mut php_conv = ::core::ptr::null_mut::<php_conv>();
    match conv_mode {
        PHP_CONV_BASE64_ENCODE => {
            let mut line_len: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
            let mut lbchars: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut lbchars_len: size_t = 0;
            if !options.is_null() {
                php_conv_get_string_prop_ex(
                    options,
                    &raw mut lbchars,
                    &raw mut lbchars_len,
                    b"line-break-chars\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t,
                    0 as ::core::ffi::c_int != 0,
                );
                php_conv_get_uint_prop_ex(
                    options,
                    &raw mut line_len,
                    b"line-length\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t,
                );
                if line_len < 4 as ::core::ffi::c_uint {
                    if !lbchars.is_null() {
                        if 0 as ::core::ffi::c_int != 0 {
                            free(lbchars as *mut ::core::ffi::c_void);
                        } else {
                            _efree(lbchars as *mut ::core::ffi::c_void);
                        };
                    }
                    lbchars = ::core::ptr::null_mut::<::core::ffi::c_char>();
                } else if lbchars.is_null() {
                    lbchars = if 0 as ::core::ffi::c_int != 0 {
                        __zend_strdup(b"\r\n\0" as *const u8 as *const ::core::ffi::c_char)
                    } else {
                        _estrdup(b"\r\n\0" as *const u8 as *const ::core::ffi::c_char)
                    };
                    lbchars_len = 2 as size_t;
                }
            }
            retval = (if persistent as ::core::ffi::c_int != 0 {
                __zend_malloc(::core::mem::size_of::<php_conv_base64_encode>() as size_t)
            } else if 0 != 0 {
                if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<php_conv_base64_encode>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<php_conv_base64_encode>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<php_conv_base64_encode>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<php_conv_base64_encode>() as size_t)
            }) as *mut php_conv;
            if !lbchars.is_null() {
                if php_conv_base64_encode_ctor(
                    retval as *mut php_conv_base64_encode,
                    line_len,
                    lbchars,
                    lbchars_len,
                    1 as ::core::ffi::c_int,
                    persistent,
                ) as ::core::ffi::c_uint
                    != PHP_CONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    if 0 as ::core::ffi::c_int != 0 {
                        free(lbchars as *mut ::core::ffi::c_void);
                    } else {
                        _efree(lbchars as *mut ::core::ffi::c_void);
                    };
                    current_block = 11524705177476607894;
                } else {
                    if 0 as ::core::ffi::c_int != 0 {
                        free(lbchars as *mut ::core::ffi::c_void);
                    } else {
                        _efree(lbchars as *mut ::core::ffi::c_void);
                    };
                    current_block = 1623252117315916725;
                }
            } else if php_conv_base64_encode_ctor(
                retval as *mut php_conv_base64_encode,
                0 as ::core::ffi::c_uint,
                ::core::ptr::null::<::core::ffi::c_char>(),
                0 as size_t,
                0 as ::core::ffi::c_int,
                persistent,
            ) as ::core::ffi::c_uint
                != PHP_CONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                current_block = 11524705177476607894;
            } else {
                current_block = 1623252117315916725;
            }
        }
        PHP_CONV_BASE64_DECODE => {
            retval = (if persistent as ::core::ffi::c_int != 0 {
                __zend_malloc(::core::mem::size_of::<php_conv_base64_decode>() as size_t)
            } else if 0 != 0 {
                if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<php_conv_base64_decode>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<php_conv_base64_decode>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<php_conv_base64_decode>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<php_conv_base64_decode>() as size_t)
            }) as *mut php_conv;
            php_conv_base64_decode_ctor(retval as *mut php_conv_base64_decode);
            current_block = 1623252117315916725;
        }
        PHP_CONV_QPRINT_ENCODE => {
            let mut line_len_0: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
            let mut lbchars_0: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut lbchars_len_0: size_t = 0;
            let mut opts: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            if !options.is_null() {
                let mut opt_binary: bool = false_0 != 0;
                let mut opt_force_encode_first: bool = false_0 != 0;
                php_conv_get_string_prop_ex(
                    options,
                    &raw mut lbchars_0,
                    &raw mut lbchars_len_0,
                    b"line-break-chars\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t,
                    0 as ::core::ffi::c_int != 0,
                );
                php_conv_get_uint_prop_ex(
                    options,
                    &raw mut line_len_0,
                    b"line-length\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t,
                );
                php_conv_get_bool_prop_ex(
                    options,
                    &raw mut opt_binary,
                    b"binary\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                );
                php_conv_get_bool_prop_ex(
                    options,
                    &raw mut opt_force_encode_first,
                    b"force-encode-first\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t,
                );
                if line_len_0 < 4 as ::core::ffi::c_uint {
                    if !lbchars_0.is_null() {
                        if 0 as ::core::ffi::c_int != 0 {
                            free(lbchars_0 as *mut ::core::ffi::c_void);
                        } else {
                            _efree(lbchars_0 as *mut ::core::ffi::c_void);
                        };
                    }
                    lbchars_0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
                } else if lbchars_0.is_null() {
                    lbchars_0 = if 0 as ::core::ffi::c_int != 0 {
                        __zend_strdup(b"\r\n\0" as *const u8 as *const ::core::ffi::c_char)
                    } else {
                        _estrdup(b"\r\n\0" as *const u8 as *const ::core::ffi::c_char)
                    };
                    lbchars_len_0 = 2 as size_t;
                }
                opts |= if opt_binary as ::core::ffi::c_int != 0 {
                    PHP_CONV_QPRINT_OPT_BINARY
                } else {
                    0 as ::core::ffi::c_int
                };
                opts |= if opt_force_encode_first as ::core::ffi::c_int != 0 {
                    PHP_CONV_QPRINT_OPT_FORCE_ENCODE_FIRST
                } else {
                    0 as ::core::ffi::c_int
                };
            }
            retval = (if persistent as ::core::ffi::c_int != 0 {
                __zend_malloc(::core::mem::size_of::<php_conv_qprint_encode>() as size_t)
            } else if 0 != 0 {
                if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<php_conv_qprint_encode>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<php_conv_qprint_encode>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<php_conv_qprint_encode>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<php_conv_qprint_encode>() as size_t)
            }) as *mut php_conv;
            if !lbchars_0.is_null() {
                if php_conv_qprint_encode_ctor(
                    retval as *mut php_conv_qprint_encode,
                    line_len_0,
                    lbchars_0,
                    lbchars_len_0,
                    1 as ::core::ffi::c_int,
                    opts,
                    persistent,
                ) as ::core::ffi::c_uint
                    != PHP_CONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    if 0 as ::core::ffi::c_int != 0 {
                        free(lbchars_0 as *mut ::core::ffi::c_void);
                    } else {
                        _efree(lbchars_0 as *mut ::core::ffi::c_void);
                    };
                    current_block = 11524705177476607894;
                } else {
                    if 0 as ::core::ffi::c_int != 0 {
                        free(lbchars_0 as *mut ::core::ffi::c_void);
                    } else {
                        _efree(lbchars_0 as *mut ::core::ffi::c_void);
                    };
                    current_block = 1623252117315916725;
                }
            } else if php_conv_qprint_encode_ctor(
                retval as *mut php_conv_qprint_encode,
                0 as ::core::ffi::c_uint,
                ::core::ptr::null::<::core::ffi::c_char>(),
                0 as size_t,
                0 as ::core::ffi::c_int,
                opts,
                persistent,
            ) as ::core::ffi::c_uint
                != PHP_CONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                current_block = 11524705177476607894;
            } else {
                current_block = 1623252117315916725;
            }
        }
        PHP_CONV_QPRINT_DECODE => {
            let mut lbchars_1: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut lbchars_len_1: size_t = 0;
            if !options.is_null() {
                php_conv_get_string_prop_ex(
                    options,
                    &raw mut lbchars_1,
                    &raw mut lbchars_len_1,
                    b"line-break-chars\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t,
                    0 as ::core::ffi::c_int != 0,
                );
            }
            retval = (if persistent as ::core::ffi::c_int != 0 {
                __zend_malloc(::core::mem::size_of::<php_conv_qprint_decode>() as size_t)
            } else if 0 != 0 {
                if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<php_conv_qprint_decode>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<php_conv_qprint_decode>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<php_conv_qprint_decode>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<php_conv_qprint_decode>() as size_t)
            }) as *mut php_conv;
            if !lbchars_1.is_null() {
                if php_conv_qprint_decode_ctor(
                    retval as *mut php_conv_qprint_decode,
                    lbchars_1,
                    lbchars_len_1,
                    1 as ::core::ffi::c_int,
                    persistent,
                ) as ::core::ffi::c_uint
                    != PHP_CONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    if 0 as ::core::ffi::c_int != 0 {
                        free(lbchars_1 as *mut ::core::ffi::c_void);
                    } else {
                        _efree(lbchars_1 as *mut ::core::ffi::c_void);
                    };
                    current_block = 11524705177476607894;
                } else {
                    if 0 as ::core::ffi::c_int != 0 {
                        free(lbchars_1 as *mut ::core::ffi::c_void);
                    } else {
                        _efree(lbchars_1 as *mut ::core::ffi::c_void);
                    };
                    current_block = 1623252117315916725;
                }
            } else if php_conv_qprint_decode_ctor(
                retval as *mut php_conv_qprint_decode,
                ::core::ptr::null::<::core::ffi::c_char>(),
                0 as size_t,
                0 as ::core::ffi::c_int,
                persistent,
            ) as ::core::ffi::c_uint
                != PHP_CONV_ERR_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                current_block = 11524705177476607894;
            } else {
                current_block = 1623252117315916725;
            }
        }
        _ => {
            retval = ::core::ptr::null_mut::<php_conv>();
            current_block = 1623252117315916725;
        }
    }
    match current_block {
        1623252117315916725 => return retval,
        _ => {
            if !retval.is_null() {
                if persistent as ::core::ffi::c_int != 0 {
                    free(retval as *mut ::core::ffi::c_void);
                } else {
                    _efree(retval as *mut ::core::ffi::c_void);
                };
            }
            return ::core::ptr::null_mut::<php_conv>();
        }
    };
}
unsafe extern "C" fn php_convert_filter_ctor(
    mut inst: *mut php_convert_filter,
    mut conv_mode: ::core::ffi::c_int,
    mut conv_opts: *mut HashTable,
    mut filtername: *const ::core::ffi::c_char,
    mut persistent: bool,
) -> zend_result {
    (*inst).persistent = persistent;
    (*inst).filtername = if persistent as ::core::ffi::c_int != 0 {
        __zend_strdup(filtername)
    } else {
        _estrdup(filtername)
    };
    (*inst).stub_len = 0 as size_t;
    (*inst).cd = php_conv_open(conv_mode, conv_opts, persistent);
    if (*inst).cd.is_null() {
        if !(*inst).filtername.is_null() {
            if persistent as ::core::ffi::c_int != 0 {
                free((*inst).filtername as *mut ::core::ffi::c_void);
            } else {
                _efree((*inst).filtername as *mut ::core::ffi::c_void);
            };
        }
        return FAILURE;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_convert_filter_dtor(mut inst: *mut php_convert_filter) {
    if !(*inst).cd.is_null() {
        (*(*inst).cd).dtor.expect("non-null function pointer")((*inst).cd);
        if (*inst).persistent as ::core::ffi::c_int != 0 {
            free((*inst).cd as *mut ::core::ffi::c_void);
        } else {
            _efree((*inst).cd as *mut ::core::ffi::c_void);
        };
    }
    if !(*inst).filtername.is_null() {
        if (*inst).persistent as ::core::ffi::c_int != 0 {
            free((*inst).filtername as *mut ::core::ffi::c_void);
        } else {
            _efree((*inst).filtername as *mut ::core::ffi::c_void);
        };
    }
}
unsafe extern "C" fn strfilter_convert_append_bucket(
    mut inst: *mut php_convert_filter,
    mut stream: *mut php_stream,
    mut filter: *mut php_stream_filter,
    mut buckets_out: *mut php_stream_bucket_brigade,
    mut ps: *const ::core::ffi::c_char,
    mut buf_len: size_t,
    mut consumed: *mut size_t,
    mut persistent: bool,
) -> zend_result {
    let mut current_block: u64;
    let mut err: php_conv_err_t = PHP_CONV_ERR_SUCCESS;
    let mut new_bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<php_stream_bucket>();
    let mut out_buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut out_buf_size: size_t = 0;
    let mut pd: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut pt: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut ocnt: size_t = 0;
    let mut icnt: size_t = 0;
    let mut tcnt: size_t = 0;
    let mut initial_out_buf_size: size_t = 0;
    if ps.is_null() {
        initial_out_buf_size = 64 as size_t;
        icnt = 1 as size_t;
    } else {
        initial_out_buf_size = buf_len;
        icnt = buf_len;
    }
    ocnt = initial_out_buf_size;
    out_buf_size = ocnt;
    out_buf = (if persistent as ::core::ffi::c_int != 0 {
        __zend_malloc(out_buf_size)
    } else if 0 != 0 {
        if out_buf_size <= 8 as size_t {
            _emalloc_8()
        } else if out_buf_size <= 16 as size_t {
            _emalloc_16()
        } else if out_buf_size <= 24 as size_t {
            _emalloc_24()
        } else if out_buf_size <= 32 as size_t {
            _emalloc_32()
        } else if out_buf_size <= 40 as size_t {
            _emalloc_40()
        } else if out_buf_size <= 48 as size_t {
            _emalloc_48()
        } else if out_buf_size <= 56 as size_t {
            _emalloc_56()
        } else if out_buf_size <= 64 as size_t {
            _emalloc_64()
        } else if out_buf_size <= 80 as size_t {
            _emalloc_80()
        } else if out_buf_size <= 96 as size_t {
            _emalloc_96()
        } else if out_buf_size <= 112 as size_t {
            _emalloc_112()
        } else if out_buf_size <= 128 as size_t {
            _emalloc_128()
        } else if out_buf_size <= 160 as size_t {
            _emalloc_160()
        } else if out_buf_size <= 192 as size_t {
            _emalloc_192()
        } else if out_buf_size <= 224 as size_t {
            _emalloc_224()
        } else if out_buf_size <= 256 as size_t {
            _emalloc_256()
        } else if out_buf_size <= 320 as size_t {
            _emalloc_320()
        } else if out_buf_size <= 384 as size_t {
            _emalloc_384()
        } else if out_buf_size <= 448 as size_t {
            _emalloc_448()
        } else if out_buf_size <= 512 as size_t {
            _emalloc_512()
        } else if out_buf_size <= 640 as size_t {
            _emalloc_640()
        } else if out_buf_size <= 768 as size_t {
            _emalloc_768()
        } else if out_buf_size <= 896 as size_t {
            _emalloc_896()
        } else if out_buf_size <= 1024 as size_t {
            _emalloc_1024()
        } else if out_buf_size <= 1280 as size_t {
            _emalloc_1280()
        } else if out_buf_size <= 1536 as size_t {
            _emalloc_1536()
        } else if out_buf_size <= 1792 as size_t {
            _emalloc_1792()
        } else if out_buf_size <= 2048 as size_t {
            _emalloc_2048()
        } else if out_buf_size <= 2560 as size_t {
            _emalloc_2560()
        } else if out_buf_size <= 3072 as size_t {
            _emalloc_3072()
        } else if out_buf_size <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(out_buf_size)
        } else {
            _emalloc_huge(out_buf_size)
        }
    } else {
        _emalloc(out_buf_size)
    }) as *mut ::core::ffi::c_char;
    pd = out_buf;
    if (*inst).stub_len > 0 as size_t {
        pt = &raw mut (*inst).stub as *mut ::core::ffi::c_char;
        tcnt = (*inst).stub_len;
        loop {
            if !(tcnt > 0 as size_t) {
                current_block = 572715077006366937;
                break;
            }
            err = (*(*inst).cd).convert_op.expect("non-null function pointer")(
                (*inst).cd,
                &raw mut pt,
                &raw mut tcnt,
                &raw mut pd,
                &raw mut ocnt,
            );
            match err as ::core::ffi::c_uint {
                3 => {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Stream filter (%s): invalid byte sequence\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*inst).filtername,
                    );
                    current_block = 8649408649419721157;
                    break;
                }
                6 => {
                    if ps.is_null() {
                        continue;
                    }
                    if icnt > 0 as size_t {
                        if (*inst).stub_len
                            >= ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as usize
                        {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Stream filter (%s): insufficient buffer\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                (*inst).filtername,
                            );
                            current_block = 8649408649419721157;
                            break;
                        } else {
                            let fresh37 = ps;
                            ps = ps.offset(1);
                            let fresh38 = (*inst).stub_len;
                            (*inst).stub_len = (*inst).stub_len.wrapping_add(1);
                            (*inst).stub[fresh38 as usize] = *fresh37;
                            icnt = icnt.wrapping_sub(1);
                            pt = &raw mut (*inst).stub as *mut ::core::ffi::c_char;
                            tcnt = (*inst).stub_len;
                        }
                    } else {
                        tcnt = 0 as size_t;
                    }
                }
                4 => {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Stream filter (%s): unexpected end of stream\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*inst).filtername,
                    );
                    current_block = 8649408649419721157;
                    break;
                }
                2 => {
                    let mut new_out_buf: *mut ::core::ffi::c_char =
                        ::core::ptr::null_mut::<::core::ffi::c_char>();
                    let mut new_out_buf_size: size_t = 0;
                    new_out_buf_size = out_buf_size << 1 as ::core::ffi::c_int;
                    if new_out_buf_size < out_buf_size {
                        new_bucket = php_stream_bucket_new(
                            stream,
                            out_buf,
                            out_buf_size.wrapping_sub(ocnt),
                            1 as uint8_t,
                            persistent as uint8_t,
                        );
                        if new_bucket.is_null() {
                            current_block = 8649408649419721157;
                            break;
                        }
                        php_stream_bucket_append(buckets_out, new_bucket);
                        ocnt = initial_out_buf_size;
                        out_buf_size = ocnt;
                        out_buf = (if persistent as ::core::ffi::c_int != 0 {
                            __zend_malloc(out_buf_size)
                        } else if 0 != 0 {
                            if out_buf_size <= 8 as size_t {
                                _emalloc_8()
                            } else if out_buf_size <= 16 as size_t {
                                _emalloc_16()
                            } else if out_buf_size <= 24 as size_t {
                                _emalloc_24()
                            } else if out_buf_size <= 32 as size_t {
                                _emalloc_32()
                            } else if out_buf_size <= 40 as size_t {
                                _emalloc_40()
                            } else if out_buf_size <= 48 as size_t {
                                _emalloc_48()
                            } else if out_buf_size <= 56 as size_t {
                                _emalloc_56()
                            } else if out_buf_size <= 64 as size_t {
                                _emalloc_64()
                            } else if out_buf_size <= 80 as size_t {
                                _emalloc_80()
                            } else if out_buf_size <= 96 as size_t {
                                _emalloc_96()
                            } else if out_buf_size <= 112 as size_t {
                                _emalloc_112()
                            } else if out_buf_size <= 128 as size_t {
                                _emalloc_128()
                            } else if out_buf_size <= 160 as size_t {
                                _emalloc_160()
                            } else if out_buf_size <= 192 as size_t {
                                _emalloc_192()
                            } else if out_buf_size <= 224 as size_t {
                                _emalloc_224()
                            } else if out_buf_size <= 256 as size_t {
                                _emalloc_256()
                            } else if out_buf_size <= 320 as size_t {
                                _emalloc_320()
                            } else if out_buf_size <= 384 as size_t {
                                _emalloc_384()
                            } else if out_buf_size <= 448 as size_t {
                                _emalloc_448()
                            } else if out_buf_size <= 512 as size_t {
                                _emalloc_512()
                            } else if out_buf_size <= 640 as size_t {
                                _emalloc_640()
                            } else if out_buf_size <= 768 as size_t {
                                _emalloc_768()
                            } else if out_buf_size <= 896 as size_t {
                                _emalloc_896()
                            } else if out_buf_size <= 1024 as size_t {
                                _emalloc_1024()
                            } else if out_buf_size <= 1280 as size_t {
                                _emalloc_1280()
                            } else if out_buf_size <= 1536 as size_t {
                                _emalloc_1536()
                            } else if out_buf_size <= 1792 as size_t {
                                _emalloc_1792()
                            } else if out_buf_size <= 2048 as size_t {
                                _emalloc_2048()
                            } else if out_buf_size <= 2560 as size_t {
                                _emalloc_2560()
                            } else if out_buf_size <= 3072 as size_t {
                                _emalloc_3072()
                            } else if out_buf_size <= ZEND_MM_MAX_LARGE_SIZE {
                                _emalloc_large(out_buf_size)
                            } else {
                                _emalloc_huge(out_buf_size)
                            }
                        } else {
                            _emalloc(out_buf_size)
                        }) as *mut ::core::ffi::c_char;
                        pd = out_buf;
                    } else {
                        new_out_buf = (if persistent as ::core::ffi::c_int != 0 {
                            __zend_realloc(out_buf as *mut ::core::ffi::c_void, new_out_buf_size)
                        } else {
                            _erealloc(out_buf as *mut ::core::ffi::c_void, new_out_buf_size)
                        }) as *mut ::core::ffi::c_char;
                        pd = new_out_buf
                            .offset(pd.offset_from(out_buf) as ::core::ffi::c_long as isize);
                        ocnt = ocnt.wrapping_add(new_out_buf_size.wrapping_sub(out_buf_size));
                        out_buf = new_out_buf;
                        out_buf_size = new_out_buf_size;
                    }
                }
                1 => {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Stream filter (%s): unknown error\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*inst).filtername,
                    );
                    current_block = 8649408649419721157;
                    break;
                }
                _ => {}
            }
        }
        match current_block {
            8649408649419721157 => {}
            _ => {
                memmove(
                    &raw mut (*inst).stub as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                    pt as *const ::core::ffi::c_void,
                    tcnt,
                );
                (*inst).stub_len = tcnt;
                current_block = 12997042908615822766;
            }
        }
    } else {
        current_block = 12997042908615822766;
    }
    loop {
        match current_block {
            8649408649419721157 => {
                if persistent as ::core::ffi::c_int != 0 {
                    free(out_buf as *mut ::core::ffi::c_void);
                } else {
                    _efree(out_buf as *mut ::core::ffi::c_void);
                };
                return FAILURE;
            }
            _ => {
                if icnt > 0 as size_t {
                    err = (if ps.is_null() {
                        (*(*inst).cd).convert_op.expect("non-null function pointer")(
                            (*inst).cd,
                            ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
                            ::core::ptr::null_mut::<size_t>(),
                            &raw mut pd,
                            &raw mut ocnt,
                        ) as ::core::ffi::c_uint
                    } else {
                        (*(*inst).cd).convert_op.expect("non-null function pointer")(
                            (*inst).cd,
                            &raw mut ps,
                            &raw mut icnt,
                            &raw mut pd,
                            &raw mut ocnt,
                        ) as ::core::ffi::c_uint
                    }) as php_conv_err_t;
                    match err as ::core::ffi::c_uint {
                        3 => {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Stream filter (%s): invalid byte sequence\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                (*inst).filtername,
                            );
                            current_block = 8649408649419721157;
                        }
                        6 => {
                            if !ps.is_null() {
                                if icnt
                                    > ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as usize
                                {
                                    php_error_docref(
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                        E_WARNING,
                                        b"Stream filter (%s): insufficient buffer\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        (*inst).filtername,
                                    );
                                    current_block = 8649408649419721157;
                                } else {
                                    memcpy(
                                        &raw mut (*inst).stub as *mut ::core::ffi::c_char
                                            as *mut ::core::ffi::c_void,
                                        ps as *const ::core::ffi::c_void,
                                        icnt,
                                    );
                                    (*inst).stub_len = icnt;
                                    ps = ps.offset(icnt as isize);
                                    icnt = 0 as size_t;
                                    current_block = 12997042908615822766;
                                }
                            } else {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"Stream filter (%s): unexpected octet values\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*inst).filtername,
                                );
                                current_block = 8649408649419721157;
                            }
                        }
                        2 => {
                            let mut new_out_buf_0: *mut ::core::ffi::c_char =
                                ::core::ptr::null_mut::<::core::ffi::c_char>();
                            let mut new_out_buf_size_0: size_t = 0;
                            new_out_buf_size_0 = out_buf_size << 1 as ::core::ffi::c_int;
                            if new_out_buf_size_0 < out_buf_size {
                                new_bucket = php_stream_bucket_new(
                                    stream,
                                    out_buf,
                                    out_buf_size.wrapping_sub(ocnt),
                                    1 as uint8_t,
                                    persistent as uint8_t,
                                );
                                if new_bucket.is_null() {
                                    current_block = 8649408649419721157;
                                    continue;
                                }
                                php_stream_bucket_append(buckets_out, new_bucket);
                                ocnt = initial_out_buf_size;
                                out_buf_size = ocnt;
                                out_buf = (if persistent as ::core::ffi::c_int != 0 {
                                    __zend_malloc(out_buf_size)
                                } else if 0 != 0 {
                                    if out_buf_size <= 8 as size_t {
                                        _emalloc_8()
                                    } else if out_buf_size <= 16 as size_t {
                                        _emalloc_16()
                                    } else if out_buf_size <= 24 as size_t {
                                        _emalloc_24()
                                    } else if out_buf_size <= 32 as size_t {
                                        _emalloc_32()
                                    } else if out_buf_size <= 40 as size_t {
                                        _emalloc_40()
                                    } else if out_buf_size <= 48 as size_t {
                                        _emalloc_48()
                                    } else if out_buf_size <= 56 as size_t {
                                        _emalloc_56()
                                    } else if out_buf_size <= 64 as size_t {
                                        _emalloc_64()
                                    } else if out_buf_size <= 80 as size_t {
                                        _emalloc_80()
                                    } else if out_buf_size <= 96 as size_t {
                                        _emalloc_96()
                                    } else if out_buf_size <= 112 as size_t {
                                        _emalloc_112()
                                    } else if out_buf_size <= 128 as size_t {
                                        _emalloc_128()
                                    } else if out_buf_size <= 160 as size_t {
                                        _emalloc_160()
                                    } else if out_buf_size <= 192 as size_t {
                                        _emalloc_192()
                                    } else if out_buf_size <= 224 as size_t {
                                        _emalloc_224()
                                    } else if out_buf_size <= 256 as size_t {
                                        _emalloc_256()
                                    } else if out_buf_size <= 320 as size_t {
                                        _emalloc_320()
                                    } else if out_buf_size <= 384 as size_t {
                                        _emalloc_384()
                                    } else if out_buf_size <= 448 as size_t {
                                        _emalloc_448()
                                    } else if out_buf_size <= 512 as size_t {
                                        _emalloc_512()
                                    } else if out_buf_size <= 640 as size_t {
                                        _emalloc_640()
                                    } else if out_buf_size <= 768 as size_t {
                                        _emalloc_768()
                                    } else if out_buf_size <= 896 as size_t {
                                        _emalloc_896()
                                    } else if out_buf_size <= 1024 as size_t {
                                        _emalloc_1024()
                                    } else if out_buf_size <= 1280 as size_t {
                                        _emalloc_1280()
                                    } else if out_buf_size <= 1536 as size_t {
                                        _emalloc_1536()
                                    } else if out_buf_size <= 1792 as size_t {
                                        _emalloc_1792()
                                    } else if out_buf_size <= 2048 as size_t {
                                        _emalloc_2048()
                                    } else if out_buf_size <= 2560 as size_t {
                                        _emalloc_2560()
                                    } else if out_buf_size <= 3072 as size_t {
                                        _emalloc_3072()
                                    } else if out_buf_size <= ZEND_MM_MAX_LARGE_SIZE {
                                        _emalloc_large(out_buf_size)
                                    } else {
                                        _emalloc_huge(out_buf_size)
                                    }
                                } else {
                                    _emalloc(out_buf_size)
                                })
                                    as *mut ::core::ffi::c_char;
                                pd = out_buf;
                                current_block = 12997042908615822766;
                            } else {
                                new_out_buf_0 = (if persistent as ::core::ffi::c_int != 0 {
                                    __zend_realloc(
                                        out_buf as *mut ::core::ffi::c_void,
                                        new_out_buf_size_0,
                                    )
                                } else {
                                    _erealloc(
                                        out_buf as *mut ::core::ffi::c_void,
                                        new_out_buf_size_0,
                                    )
                                })
                                    as *mut ::core::ffi::c_char;
                                pd =
                                    new_out_buf_0.offset(pd.offset_from(out_buf)
                                        as ::core::ffi::c_long
                                        as isize);
                                ocnt = ocnt
                                    .wrapping_add(new_out_buf_size_0.wrapping_sub(out_buf_size));
                                out_buf = new_out_buf_0;
                                out_buf_size = new_out_buf_size_0;
                                current_block = 12997042908615822766;
                            }
                        }
                        1 => {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Stream filter (%s): unknown error\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                (*inst).filtername,
                            );
                            current_block = 8649408649419721157;
                        }
                        _ => {
                            if ps.is_null() {
                                icnt = 0 as size_t;
                            }
                            current_block = 12997042908615822766;
                        }
                    }
                } else if out_buf_size > ocnt {
                    new_bucket = php_stream_bucket_new(
                        stream,
                        out_buf,
                        out_buf_size.wrapping_sub(ocnt),
                        1 as uint8_t,
                        persistent as uint8_t,
                    );
                    if new_bucket.is_null() {
                        current_block = 8649408649419721157;
                        continue;
                    }
                    php_stream_bucket_append(buckets_out, new_bucket);
                    break;
                } else {
                    if persistent as ::core::ffi::c_int != 0 {
                        free(out_buf as *mut ::core::ffi::c_void);
                    } else {
                        _efree(out_buf as *mut ::core::ffi::c_void);
                    };
                    break;
                }
            }
        }
    }
    *consumed = (*consumed).wrapping_add(buf_len.wrapping_sub(icnt));
    return SUCCESS;
}
unsafe extern "C" fn strfilter_convert_filter(
    mut stream: *mut php_stream,
    mut thisfilter: *mut php_stream_filter,
    mut buckets_in: *mut php_stream_bucket_brigade,
    mut buckets_out: *mut php_stream_bucket_brigade,
    mut bytes_consumed: *mut size_t,
    mut flags: ::core::ffi::c_int,
) -> php_stream_filter_status_t {
    let mut current_block: u64;
    let mut bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<php_stream_bucket>();
    let mut consumed: size_t = 0 as size_t;
    let mut inst: *mut php_convert_filter =
        (*thisfilter).abstract_0.value.ptr as *mut php_convert_filter;
    loop {
        if (*buckets_in).head.is_null() {
            current_block = 6873731126896040597;
            break;
        }
        bucket = (*buckets_in).head;
        php_stream_bucket_unlink(bucket);
        if strfilter_convert_append_bucket(
            inst,
            stream,
            thisfilter,
            buckets_out,
            (*bucket).buf,
            (*bucket).buflen,
            &raw mut consumed,
            (*stream).is_persistent() != 0,
        ) as ::core::ffi::c_int
            != SUCCESS as ::core::ffi::c_int
        {
            current_block = 4461958150327041177;
            break;
        }
        php_stream_bucket_delref(bucket);
    }
    match current_block {
        6873731126896040597 => {
            if flags & PSFS_FLAG_FLUSH_CLOSE != 0 {
                if strfilter_convert_append_bucket(
                    inst,
                    stream,
                    thisfilter,
                    buckets_out,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    0 as size_t,
                    &raw mut consumed,
                    (*stream).is_persistent() != 0,
                ) as ::core::ffi::c_int
                    != SUCCESS as ::core::ffi::c_int
                {
                    current_block = 4461958150327041177;
                } else {
                    current_block = 8515828400728868193;
                }
            } else {
                current_block = 8515828400728868193;
            }
            match current_block {
                4461958150327041177 => {}
                _ => {
                    if !bytes_consumed.is_null() {
                        *bytes_consumed = consumed;
                    }
                    return PSFS_PASS_ON;
                }
            }
        }
        _ => {}
    }
    if !bucket.is_null() {
        php_stream_bucket_delref(bucket);
    }
    return PSFS_ERR_FATAL;
}
unsafe extern "C" fn strfilter_convert_dtor(mut thisfilter: *mut php_stream_filter) {
    php_convert_filter_dtor((*thisfilter).abstract_0.value.ptr as *mut php_convert_filter);
    if (*((*thisfilter).abstract_0.value.ptr as *mut php_convert_filter)).persistent
        as ::core::ffi::c_int
        != 0
    {
        free((*thisfilter).abstract_0.value.ptr);
    } else {
        _efree((*thisfilter).abstract_0.value.ptr);
    };
}
static mut strfilter_convert_ops: php_stream_filter_ops = unsafe {
    _php_stream_filter_ops {
        filter: Some(
            strfilter_convert_filter
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_filter,
                    *mut php_stream_bucket_brigade,
                    *mut php_stream_bucket_brigade,
                    *mut size_t,
                    ::core::ffi::c_int,
                ) -> php_stream_filter_status_t,
        ),
        dtor: Some(strfilter_convert_dtor as unsafe extern "C" fn(*mut php_stream_filter) -> ()),
        label: b"convert.*\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
unsafe extern "C" fn strfilter_convert_create(
    mut filtername: *const ::core::ffi::c_char,
    mut filterparams: *mut zval,
    mut persistent: uint8_t,
) -> *mut php_stream_filter {
    let mut inst: *mut php_convert_filter = ::core::ptr::null_mut::<php_convert_filter>();
    let mut dot: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut conv_mode: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if !filterparams.is_null() && zval_get_type(filterparams) as ::core::ffi::c_int != IS_ARRAY {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Stream filter (%s): invalid filter parameter\0" as *const u8
                as *const ::core::ffi::c_char,
            filtername,
        );
        return ::core::ptr::null_mut::<php_stream_filter>();
    }
    dot = strchr(filtername, '.' as i32);
    if dot.is_null() {
        return ::core::ptr::null_mut::<php_stream_filter>();
    }
    dot = dot.offset(1);
    inst = (if persistent as ::core::ffi::c_int != 0 {
        __zend_malloc(::core::mem::size_of::<php_convert_filter>() as size_t)
    } else if 0 != 0 {
        if ::core::mem::size_of::<php_convert_filter>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_convert_filter>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<php_convert_filter>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<php_convert_filter>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<php_convert_filter>() as size_t)
    }) as *mut php_convert_filter;
    if strcasecmp(
        dot,
        b"base64-encode\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        conv_mode = PHP_CONV_BASE64_ENCODE;
    } else if strcasecmp(
        dot,
        b"base64-decode\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        conv_mode = PHP_CONV_BASE64_DECODE;
    } else if strcasecmp(
        dot,
        b"quoted-printable-encode\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        conv_mode = PHP_CONV_QPRINT_ENCODE;
    } else if strcasecmp(
        dot,
        b"quoted-printable-decode\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        conv_mode = PHP_CONV_QPRINT_DECODE;
    }
    if php_convert_filter_ctor(
        inst,
        conv_mode,
        (if !filterparams.is_null() {
            (*filterparams).value.arr as *mut HashTable
        } else {
            ::core::ptr::null_mut::<HashTable>()
        }),
        filtername,
        persistent != 0,
    ) as ::core::ffi::c_int
        != SUCCESS as ::core::ffi::c_int
    {
        if persistent as ::core::ffi::c_int != 0 {
            free(inst as *mut ::core::ffi::c_void);
        } else {
            _efree(inst as *mut ::core::ffi::c_void);
        };
        return ::core::ptr::null_mut::<php_stream_filter>();
    }
    return _php_stream_filter_alloc(
        &raw const strfilter_convert_ops,
        inst as *mut ::core::ffi::c_void,
        persistent,
    );
}
static mut strfilter_convert_factory: php_stream_filter_factory = unsafe {
    _php_stream_filter_factory {
        create_filter: Some(
            strfilter_convert_create
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    *mut zval,
                    uint8_t,
                ) -> *mut php_stream_filter,
        ),
    }
};
unsafe extern "C" fn consumed_filter_filter(
    mut stream: *mut php_stream,
    mut thisfilter: *mut php_stream_filter,
    mut buckets_in: *mut php_stream_bucket_brigade,
    mut buckets_out: *mut php_stream_bucket_brigade,
    mut bytes_consumed: *mut size_t,
    mut flags: ::core::ffi::c_int,
) -> php_stream_filter_status_t {
    let mut data: *mut php_consumed_filter_data =
        (*thisfilter).abstract_0.value.ptr as *mut php_consumed_filter_data;
    let mut bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<php_stream_bucket>();
    let mut consumed: size_t = 0 as size_t;
    if (*data).offset == !(0 as ::core::ffi::c_int) as zend_off_t {
        (*data).offset = _php_stream_tell(stream);
    }
    loop {
        bucket = (*buckets_in).head;
        if bucket.is_null() {
            break;
        }
        php_stream_bucket_unlink(bucket);
        consumed = consumed.wrapping_add((*bucket).buflen);
        php_stream_bucket_append(buckets_out, bucket);
    }
    if !bytes_consumed.is_null() {
        *bytes_consumed = consumed;
    }
    /* C's consumed_filter_filter has no FLUSH_CLOSE handling. The seek
     * that used to be here rewound the stream on flush-close and
     * invalidated the read buffer (_php_stream_seek zeroes
     * readpos/writepos), so data already filtered into the buffer was
     * lost (and re-read) — GH-25959, R214. Deleted to match C. */
    (*data).consumed = (*data).consumed.wrapping_add(consumed);
    return PSFS_PASS_ON;
}
unsafe extern "C" fn consumed_filter_dtor(mut thisfilter: *mut php_stream_filter) {
    if !thisfilter.is_null() && !(*thisfilter).abstract_0.value.ptr.is_null() {
        let mut data: *mut php_consumed_filter_data =
            (*thisfilter).abstract_0.value.ptr as *mut php_consumed_filter_data;
        if (*data).persistent as ::core::ffi::c_int != 0 {
            free(data as *mut ::core::ffi::c_void);
        } else {
            _efree(data as *mut ::core::ffi::c_void);
        };
    }
}
static mut consumed_filter_ops: php_stream_filter_ops = unsafe {
    _php_stream_filter_ops {
        filter: Some(
            consumed_filter_filter
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_filter,
                    *mut php_stream_bucket_brigade,
                    *mut php_stream_bucket_brigade,
                    *mut size_t,
                    ::core::ffi::c_int,
                ) -> php_stream_filter_status_t,
        ),
        dtor: Some(consumed_filter_dtor as unsafe extern "C" fn(*mut php_stream_filter) -> ()),
        label: b"consumed\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
unsafe extern "C" fn consumed_filter_create(
    mut filtername: *const ::core::ffi::c_char,
    mut filterparams: *mut zval,
    mut persistent: uint8_t,
) -> *mut php_stream_filter {
    let mut fops: *const php_stream_filter_ops = ::core::ptr::null::<php_stream_filter_ops>();
    let mut data: *mut php_consumed_filter_data =
        ::core::ptr::null_mut::<php_consumed_filter_data>();
    if strcasecmp(
        filtername,
        b"consumed\0" as *const u8 as *const ::core::ffi::c_char,
    ) != 0
    {
        return ::core::ptr::null_mut::<php_stream_filter>();
    }
    data = (if persistent as ::core::ffi::c_int != 0 {
        __zend_calloc(
            1 as size_t,
            ::core::mem::size_of::<php_consumed_filter_data>() as size_t,
        )
    } else {
        _ecalloc(
            1 as size_t,
            ::core::mem::size_of::<php_consumed_filter_data>() as size_t,
        )
    }) as *mut php_consumed_filter_data;
    (*data).persistent = persistent != 0;
    (*data).consumed = 0 as size_t;
    (*data).offset = !(0 as ::core::ffi::c_int) as zend_off_t;
    fops = &raw const consumed_filter_ops;
    return _php_stream_filter_alloc(fops, data as *mut ::core::ffi::c_void, persistent);
}
static mut consumed_filter_factory: php_stream_filter_factory = unsafe {
    _php_stream_filter_factory {
        create_filter: Some(
            consumed_filter_create
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    *mut zval,
                    uint8_t,
                ) -> *mut php_stream_filter,
        ),
    }
};
unsafe extern "C" fn php_dechunk(
    mut buf: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut data: *mut php_chunked_filter_data,
) -> size_t {
    let mut p: *mut ::core::ffi::c_char = buf;
    let mut end: *mut ::core::ffi::c_char = p.offset(len as isize);
    let mut out: *mut ::core::ffi::c_char = buf;
    let mut out_len: size_t = 0 as size_t;
    let mut current_block_77: u64;
    while p < end {
        match (*data).state as ::core::ffi::c_uint {
            0 => {
                (*data).chunk_size = 0 as size_t;
                current_block_77 = 18225901892108085967;
            }
            1 => {
                current_block_77 = 18225901892108085967;
            }
            2 => {
                current_block_77 = 9153634321214439463;
            }
            3 => {
                current_block_77 = 1048448898367188509;
            }
            4 => {
                current_block_77 = 7490445756743273663;
            }
            5 => {
                current_block_77 = 13011266421489435916;
            }
            6 => {
                current_block_77 = 680680043247192402;
            }
            7 => {
                current_block_77 = 5899192740476271531;
            }
            8 => {
                p = end;
                continue;
            }
            9 => {
                if p != out {
                    memmove(
                        out as *mut ::core::ffi::c_void,
                        p as *const ::core::ffi::c_void,
                        end.offset_from(p) as ::core::ffi::c_long as size_t,
                    );
                }
                out_len = out_len.wrapping_add(end.offset_from(p) as ::core::ffi::c_long as size_t);
                return out_len;
            }
            _ => {
                continue;
            }
        }
        match current_block_77 {
            18225901892108085967 => {
                while p < end {
                    let mut digit: size_t = 0;
                    if *p as ::core::ffi::c_int >= '0' as i32
                        && *p as ::core::ffi::c_int <= '9' as i32
                    {
                        digit = (*p as ::core::ffi::c_int - '0' as i32) as size_t;
                    } else if *p as ::core::ffi::c_int >= 'A' as i32
                        && *p as ::core::ffi::c_int <= 'F' as i32
                    {
                        digit = (*p as ::core::ffi::c_int - 'A' as i32 + 10 as ::core::ffi::c_int)
                            as size_t;
                    } else if *p as ::core::ffi::c_int >= 'a' as i32
                        && *p as ::core::ffi::c_int <= 'f' as i32
                    {
                        digit = (*p as ::core::ffi::c_int - 'a' as i32 + 10 as ::core::ffi::c_int)
                            as size_t;
                    } else if (*data).state as ::core::ffi::c_uint
                        == CHUNK_SIZE_START as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        (*data).state = CHUNK_ERROR;
                        break;
                    } else {
                        (*data).state = CHUNK_SIZE_EXT;
                        break;
                    }
                    if (*data).chunk_size > (SIZE_MAX as size_t).wrapping_div(16 as size_t) {
                        (*data).state = CHUNK_ERROR;
                        break;
                    } else {
                        (*data).chunk_size = (*data)
                            .chunk_size
                            .wrapping_mul(16 as size_t)
                            .wrapping_add(digit);
                        (*data).state = CHUNK_SIZE;
                        p = p.offset(1);
                    }
                }
                if (*data).state as ::core::ffi::c_uint
                    == CHUNK_ERROR as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    continue;
                }
                if p == end {
                    return out_len;
                }
                current_block_77 = 9153634321214439463;
            }
            _ => {}
        }
        match current_block_77 {
            9153634321214439463 => {
                while p < end
                    && *p as ::core::ffi::c_int != '\r' as i32
                    && *p as ::core::ffi::c_int != '\n' as i32
                {
                    p = p.offset(1);
                }
                if p == end {
                    return out_len;
                }
                current_block_77 = 1048448898367188509;
            }
            _ => {}
        }
        match current_block_77 {
            1048448898367188509 => {
                if *p as ::core::ffi::c_int == '\r' as i32 {
                    p = p.offset(1);
                    if p == end {
                        (*data).state = CHUNK_SIZE_LF;
                        return out_len;
                    }
                }
                current_block_77 = 7490445756743273663;
            }
            _ => {}
        }
        match current_block_77 {
            7490445756743273663 => {
                if *p as ::core::ffi::c_int == '\n' as i32 {
                    p = p.offset(1);
                    if (*data).chunk_size == 0 as size_t {
                        (*data).state = CHUNK_TRAILER;
                        continue;
                    } else if p == end {
                        (*data).state = CHUNK_BODY;
                        return out_len;
                    }
                } else {
                    (*data).state = CHUNK_ERROR;
                    continue;
                }
                current_block_77 = 13011266421489435916;
            }
            _ => {}
        }
        match current_block_77 {
            13011266421489435916 => {
                if end.offset_from(p) as ::core::ffi::c_long as size_t >= (*data).chunk_size {
                    if p != out {
                        memmove(
                            out as *mut ::core::ffi::c_void,
                            p as *const ::core::ffi::c_void,
                            (*data).chunk_size,
                        );
                    }
                    out = out.offset((*data).chunk_size as isize);
                    out_len = out_len.wrapping_add((*data).chunk_size);
                    p = p.offset((*data).chunk_size as isize);
                    if p == end {
                        (*data).state = CHUNK_BODY_CR;
                        return out_len;
                    }
                } else {
                    if p != out {
                        memmove(
                            out as *mut ::core::ffi::c_void,
                            p as *const ::core::ffi::c_void,
                            end.offset_from(p) as ::core::ffi::c_long as size_t,
                        );
                    }
                    (*data).chunk_size = (*data)
                        .chunk_size
                        .wrapping_sub(end.offset_from(p) as ::core::ffi::c_long as size_t);
                    (*data).state = CHUNK_BODY;
                    out_len =
                        out_len.wrapping_add(end.offset_from(p) as ::core::ffi::c_long as size_t);
                    return out_len;
                }
                current_block_77 = 680680043247192402;
            }
            _ => {}
        }
        match current_block_77 {
            680680043247192402 => {
                if *p as ::core::ffi::c_int == '\r' as i32 {
                    p = p.offset(1);
                    if p == end {
                        (*data).state = CHUNK_BODY_LF;
                        return out_len;
                    }
                }
            }
            _ => {}
        }
        if *p as ::core::ffi::c_int == '\n' as i32 {
            p = p.offset(1);
            (*data).state = CHUNK_SIZE_START;
        } else {
            (*data).state = CHUNK_ERROR;
        }
    }
    return out_len;
}
unsafe extern "C" fn php_chunked_filter(
    mut stream: *mut php_stream,
    mut thisfilter: *mut php_stream_filter,
    mut buckets_in: *mut php_stream_bucket_brigade,
    mut buckets_out: *mut php_stream_bucket_brigade,
    mut bytes_consumed: *mut size_t,
    mut flags: ::core::ffi::c_int,
) -> php_stream_filter_status_t {
    let mut bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<php_stream_bucket>();
    let mut consumed: size_t = 0 as size_t;
    let mut data: *mut php_chunked_filter_data =
        (*thisfilter).abstract_0.value.ptr as *mut php_chunked_filter_data;
    while !(*buckets_in).head.is_null() {
        bucket = php_stream_bucket_make_writeable((*buckets_in).head);
        consumed = consumed.wrapping_add((*bucket).buflen);
        (*bucket).buflen = php_dechunk((*bucket).buf, (*bucket).buflen, data);
        php_stream_bucket_append(buckets_out, bucket);
    }
    if !bytes_consumed.is_null() {
        *bytes_consumed = consumed;
    }
    return PSFS_PASS_ON;
}
unsafe extern "C" fn php_chunked_dtor(mut thisfilter: *mut php_stream_filter) {
    if !thisfilter.is_null() && !(*thisfilter).abstract_0.value.ptr.is_null() {
        let mut data: *mut php_chunked_filter_data =
            (*thisfilter).abstract_0.value.ptr as *mut php_chunked_filter_data;
        if (*data).persistent as ::core::ffi::c_int != 0 {
            free(data as *mut ::core::ffi::c_void);
        } else {
            _efree(data as *mut ::core::ffi::c_void);
        };
    }
}
static mut chunked_filter_ops: php_stream_filter_ops = unsafe {
    _php_stream_filter_ops {
        filter: Some(
            php_chunked_filter
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_filter,
                    *mut php_stream_bucket_brigade,
                    *mut php_stream_bucket_brigade,
                    *mut size_t,
                    ::core::ffi::c_int,
                ) -> php_stream_filter_status_t,
        ),
        dtor: Some(php_chunked_dtor as unsafe extern "C" fn(*mut php_stream_filter) -> ()),
        label: b"dechunk\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
unsafe extern "C" fn chunked_filter_create(
    mut filtername: *const ::core::ffi::c_char,
    mut filterparams: *mut zval,
    mut persistent: uint8_t,
) -> *mut php_stream_filter {
    let mut fops: *const php_stream_filter_ops = ::core::ptr::null::<php_stream_filter_ops>();
    let mut data: *mut php_chunked_filter_data = ::core::ptr::null_mut::<php_chunked_filter_data>();
    if strcasecmp(
        filtername,
        b"dechunk\0" as *const u8 as *const ::core::ffi::c_char,
    ) != 0
    {
        return ::core::ptr::null_mut::<php_stream_filter>();
    }
    data = (if persistent as ::core::ffi::c_int != 0 {
        __zend_calloc(
            1 as size_t,
            ::core::mem::size_of::<php_chunked_filter_data>() as size_t,
        )
    } else {
        _ecalloc(
            1 as size_t,
            ::core::mem::size_of::<php_chunked_filter_data>() as size_t,
        )
    }) as *mut php_chunked_filter_data;
    (*data).state = CHUNK_SIZE_START;
    (*data).chunk_size = 0 as size_t;
    (*data).persistent = persistent != 0;
    fops = &raw const chunked_filter_ops;
    return _php_stream_filter_alloc(fops, data as *mut ::core::ffi::c_void, persistent);
}
static mut chunked_filter_factory: php_stream_filter_factory = unsafe {
    _php_stream_filter_factory {
        create_filter: Some(
            chunked_filter_create
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    *mut zval,
                    uint8_t,
                ) -> *mut php_stream_filter,
        ),
    }
};
static mut standard_filters: [C2RustUnnamed_16; 7] = unsafe {
    [
        C2RustUnnamed_16 {
            ops: &raw const strfilter_rot13_ops,
            factory: &raw const strfilter_rot13_factory,
        },
        C2RustUnnamed_16 {
            ops: &raw const strfilter_toupper_ops,
            factory: &raw const strfilter_toupper_factory,
        },
        C2RustUnnamed_16 {
            ops: &raw const strfilter_tolower_ops,
            factory: &raw const strfilter_tolower_factory,
        },
        C2RustUnnamed_16 {
            ops: &raw const strfilter_convert_ops,
            factory: &raw const strfilter_convert_factory,
        },
        C2RustUnnamed_16 {
            ops: &raw const consumed_filter_ops,
            factory: &raw const consumed_filter_factory,
        },
        C2RustUnnamed_16 {
            ops: &raw const chunked_filter_ops,
            factory: &raw const chunked_filter_factory,
        },
        C2RustUnnamed_16 {
            ops: ::core::ptr::null::<php_stream_filter_ops>(),
            factory: ::core::ptr::null::<php_stream_filter_factory>(),
        },
    ]
};
#[no_mangle]
pub unsafe extern "C" fn zm_startup_standard_filters(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while !standard_filters[i as usize].ops.is_null() {
        if FAILURE as ::core::ffi::c_int
            == php_stream_filter_register_factory(
                (*standard_filters[i as usize].ops).label,
                standard_filters[i as usize].factory,
            ) as ::core::ffi::c_int
        {
            return FAILURE;
        }
        i += 1;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_shutdown_standard_filters(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while !standard_filters[i as usize].ops.is_null() {
        php_stream_filter_unregister_factory((*standard_filters[i as usize].ops).label);
        i += 1;
    }
    return SUCCESS;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
