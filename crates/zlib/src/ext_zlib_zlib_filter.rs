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
pub struct _zend_strtod_bigint {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber_context {
    _private: [u8; 0],
}
#[repr(C)]
pub struct internal_state {
    _private: [u8; 0],
}
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_calloc(nmemb: size_t, len: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    static mut executor_globals: zend_executor_globals;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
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
    fn php_stream_bucket_make_writeable(
        bucket: *mut php_stream_bucket,
    ) -> *mut php_stream_bucket;
    fn _php_stream_filter_alloc(
        fops: *const php_stream_filter_ops,
        abstract_0: *mut ::core::ffi::c_void,
        persistent: uint8_t,
    ) -> *mut php_stream_filter;
    fn deflate(strm: z_streamp, flush: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn deflateEnd(strm: z_streamp) -> ::core::ffi::c_int;
    fn deflateInit2_(
        strm: z_streamp,
        level: ::core::ffi::c_int,
        method: ::core::ffi::c_int,
        windowBits: ::core::ffi::c_int,
        memLevel: ::core::ffi::c_int,
        strategy: ::core::ffi::c_int,
        version: *const ::core::ffi::c_char,
        stream_size: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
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
// Hand-written bitfield accessors (round 488): c2rust-bitfields derive dropped, layout mirrors C.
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
pub type Byte = ::core::ffi::c_uchar;
pub type uInt = ::core::ffi::c_uint;
pub type uLong = ::core::ffi::c_ulong;
pub type Bytef = Byte;
pub type voidpf = *mut ::core::ffi::c_void;
pub type alloc_func = Option<unsafe extern "C" fn(voidpf, uInt, uInt) -> voidpf>;
pub type free_func = Option<unsafe extern "C" fn(voidpf, voidpf) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct z_stream_s {
    pub next_in: *mut Bytef,
    pub avail_in: uInt,
    pub total_in: uLong,
    pub next_out: *mut Bytef,
    pub avail_out: uInt,
    pub total_out: uLong,
    pub msg: *mut ::core::ffi::c_char,
    pub state: *mut internal_state,
    pub zalloc: alloc_func,
    pub zfree: free_func,
    pub opaque: voidpf,
    pub data_type: ::core::ffi::c_int,
    pub adler: uLong,
    pub reserved: uLong,
}
pub type z_stream = z_stream_s;
pub type z_streamp = *mut z_stream;
pub type php_zlib_filter_data = _php_zlib_filter_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_zlib_filter_data {
    pub strm: z_stream,
    inflate_stream: ::core::mem::MaybeUninit<zlib_rs::c_api::z_stream>,
    pub inbuf: *mut ::core::ffi::c_uchar,
    pub inbuf_len: size_t,
    pub outbuf: *mut ::core::ffi::c_uchar,
    pub outbuf_len: size_t,
    pub persistent: ::core::ffi::c_int,
    pub finished: bool,
}
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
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
unsafe extern "C" fn zval_get_long(mut op: *const zval) -> zend_long {
    return if (zval_get_type(op) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*op).value.lval
    } else {
        zval_get_long_func(op, false_0 != 0)
    };
}
pub const PSFS_FLAG_FLUSH_INC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PSFS_FLAG_FLUSH_CLOSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const MAX_MEM_LEVEL: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const MAX_WBITS: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
pub const ZLIB_VERSION: [::core::ffi::c_char; 4] = unsafe {
    ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"1.3\0")
};
pub const Z_NO_FLUSH: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const Z_SYNC_FLUSH: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const Z_FULL_FLUSH: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const Z_FINISH: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const Z_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const Z_STREAM_END: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const Z_DATA_ERROR: ::core::ffi::c_int = -(3 as ::core::ffi::c_int);
pub const Z_BUF_ERROR: ::core::ffi::c_int = -(5 as ::core::ffi::c_int);
pub const Z_DEFAULT_COMPRESSION: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const Z_TEXT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const Z_ASCII: ::core::ffi::c_int = Z_TEXT;
unsafe extern "C" fn php_zlib_alloc(
    mut opaque: voidpf,
    mut items: uInt,
    mut size: uInt,
) -> voidpf {
    return if (*(opaque as *mut php_zlib_filter_data)).persistent != 0 {
        _safe_malloc(items as size_t, size as size_t, 0 as size_t)
    } else {
        _safe_emalloc(items as size_t, size as size_t, 0 as size_t)
    };
}
unsafe extern "C" fn php_zlib_free(mut opaque: voidpf, mut address: voidpf) {
    if (*(opaque as *mut php_zlib_filter_data)).persistent != 0 {
        free(address);
    } else {
        _efree(address);
    };
}
// The filter owns the stream until its destructor; bucket pointers stay live
// for the duration of each call into the decoder.
unsafe fn run_inflate_filter(
    stream: *mut zlib_rs::c_api::z_stream,
    flush: zlib_rs::InflateFlush,
) -> ::core::ffi::c_int {
    match unsafe { zlib_rs::inflate::InflateStream::from_stream_mut(stream) } {
        Some(state) => (unsafe { zlib_rs::inflate::inflate(state, flush) }) as ::core::ffi::c_int,
        None => zlib_rs::ReturnCode::StreamError as ::core::ffi::c_int,
    }
}
unsafe extern "C" fn php_zlib_inflate_filter(
    mut stream: *mut php_stream,
    mut thisfilter: *mut php_stream_filter,
    mut buckets_in: *mut php_stream_bucket_brigade,
    mut buckets_out: *mut php_stream_bucket_brigade,
    mut bytes_consumed: *mut size_t,
    mut flags: ::core::ffi::c_int,
) -> php_stream_filter_status_t {
    let mut data: *mut php_zlib_filter_data = ::core::ptr::null_mut::<
        php_zlib_filter_data,
    >();
    let mut bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<
        php_stream_bucket,
    >();
    let mut consumed: size_t = 0 as size_t;
    let mut status: ::core::ffi::c_int = 0;
    let mut exit_status: php_stream_filter_status_t = PSFS_FEED_ME;
    if php_zend_type_core::ptr_is_absent(thisfilter.is_null()) || php_zend_type_core::ptr_is_absent((*thisfilter).abstract_0.value.ptr.is_null()) {
        return PSFS_ERR_FATAL;
    }
    data = (*thisfilter).abstract_0.value.ptr as *mut php_zlib_filter_data;
    let decoder = (*data).inflate_stream.as_mut_ptr();
    while php_zend_type_core::ptr_is_present((*buckets_in).head.is_null()) {
        let mut bin: size_t = 0 as size_t;
        let mut desired: size_t = 0;
        bucket = php_stream_bucket_make_writeable((*buckets_in).head);
        while bin < (*bucket).buflen as ::core::ffi::c_uint as size_t
            && !(*data).finished
        {
            if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                break;
            }
            desired = (*bucket).buflen.wrapping_sub(bin);
            if desired > (*data).inbuf_len {
                desired = (*data).inbuf_len;
            }
            memcpy(
                (*decoder).next_in as *mut ::core::ffi::c_void,
                (*bucket).buf.offset(bin as isize) as *const ::core::ffi::c_void,
                desired,
            );
            (*decoder).avail_in = desired as uInt;
            let flush = if php_zend_type_core::flags_any_set(flags, PSFS_FLAG_FLUSH_CLOSE) {
                zlib_rs::InflateFlush::Finish
            } else {
                zlib_rs::InflateFlush::SyncFlush
            };
            status = run_inflate_filter(decoder, flush);
            if status == Z_STREAM_END {
                zlib_rs::inflate::end(&mut (*data).inflate_stream);
                (*data).finished = '\u{1}' as i32 != 0;
                exit_status = PSFS_PASS_ON;
            } else if status != Z_OK && status != Z_BUF_ERROR {
                php_stream_bucket_delref(bucket);
                (*decoder).next_in = (*data).inbuf as *mut Bytef;
                (*decoder).avail_in = 0 as uInt;
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_NOTICE,
                    b"zlib: %s\0" as *const u8 as *const ::core::ffi::c_char,
                    zlib_rs::ReturnCode::from(status).error_message(),
                );
                return PSFS_ERR_FATAL;
            }
            desired = desired.wrapping_sub((*decoder).avail_in as size_t);
            (*decoder).next_in = (*data).inbuf as *mut Bytef;
            (*decoder).avail_in = 0 as uInt;
            bin = bin.wrapping_add(desired);
            if ((*decoder).avail_out as size_t) < (*data).outbuf_len {
                let mut out_bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<
                    php_stream_bucket,
                >();
                let mut bucketlen: size_t = (*data)
                    .outbuf_len
                    .wrapping_sub((*decoder).avail_out as size_t);
                out_bucket = php_stream_bucket_new(
                    stream,
                    _estrndup((*data).outbuf as *mut ::core::ffi::c_char, bucketlen),
                    bucketlen,
                    1 as uint8_t,
                    0 as uint8_t,
                );
                php_stream_bucket_append(buckets_out, out_bucket);
                (*decoder).avail_out = (*data).outbuf_len as uInt;
                (*decoder).next_out = (*data).outbuf as *mut Bytef;
                exit_status = PSFS_PASS_ON;
            }
        }
        consumed = consumed.wrapping_add((*bucket).buflen);
        php_stream_bucket_delref(bucket);
    }
    if !(*data).finished && php_zend_type_core::flags_any_set(flags, PSFS_FLAG_FLUSH_CLOSE) {
        status = Z_OK;
        while status == Z_OK
            && (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int as ::core::ffi::c_long == 0
        {
            status = run_inflate_filter(decoder, zlib_rs::InflateFlush::Finish);
            if ((*decoder).avail_out as size_t) < (*data).outbuf_len {
                let mut bucketlen_0: size_t = (*data)
                    .outbuf_len
                    .wrapping_sub((*decoder).avail_out as size_t);
                bucket = php_stream_bucket_new(
                    stream,
                    _estrndup((*data).outbuf as *mut ::core::ffi::c_char, bucketlen_0),
                    bucketlen_0,
                    1 as uint8_t,
                    0 as uint8_t,
                );
                php_stream_bucket_append(buckets_out, bucket);
                (*decoder).avail_out = (*data).outbuf_len as uInt;
                (*decoder).next_out = (*data).outbuf as *mut Bytef;
                exit_status = PSFS_PASS_ON;
            }
        }
    }
    if php_zend_type_core::ptr_is_present(bytes_consumed.is_null()) {
        *bytes_consumed = consumed;
    }
    return exit_status;
}
unsafe extern "C" fn php_zlib_inflate_dtor(mut thisfilter: *mut php_stream_filter) {
    if php_zend_type_core::ptr_is_present(thisfilter.is_null()) && php_zend_type_core::ptr_is_present((*thisfilter).abstract_0.value.ptr.is_null()) {
        let mut data: *mut php_zlib_filter_data = (*thisfilter).abstract_0.value.ptr
            as *mut php_zlib_filter_data;
        if !(*data).finished {
            zlib_rs::inflate::end(&mut (*data).inflate_stream);
        }
        if php_zend_type_core::value_is_nonzero((*data).persistent) {
            free((*data).inbuf as *mut ::core::ffi::c_void);
        } else {
            _efree((*data).inbuf as *mut ::core::ffi::c_void);
        };
        if php_zend_type_core::value_is_nonzero((*data).persistent) {
            free((*data).outbuf as *mut ::core::ffi::c_void);
        } else {
            _efree((*data).outbuf as *mut ::core::ffi::c_void);
        };
        if php_zend_type_core::value_is_nonzero((*data).persistent) {
            free(data as *mut ::core::ffi::c_void);
        } else {
            _efree(data as *mut ::core::ffi::c_void);
        };
    }
}
static mut php_zlib_inflate_ops: php_stream_filter_ops = unsafe {
    _php_stream_filter_ops {
        filter: Some(
            php_zlib_inflate_filter
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_filter,
                    *mut php_stream_bucket_brigade,
                    *mut php_stream_bucket_brigade,
                    *mut size_t,
                    ::core::ffi::c_int,
                ) -> php_stream_filter_status_t,
        ),
        dtor: Some(
            php_zlib_inflate_dtor as unsafe extern "C" fn(*mut php_stream_filter) -> (),
        ),
        label: b"zlib.inflate\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
unsafe extern "C" fn php_zlib_deflate_filter(
    mut stream: *mut php_stream,
    mut thisfilter: *mut php_stream_filter,
    mut buckets_in: *mut php_stream_bucket_brigade,
    mut buckets_out: *mut php_stream_bucket_brigade,
    mut bytes_consumed: *mut size_t,
    mut flags: ::core::ffi::c_int,
) -> php_stream_filter_status_t {
    let mut data: *mut php_zlib_filter_data = ::core::ptr::null_mut::<
        php_zlib_filter_data,
    >();
    let mut bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<
        php_stream_bucket,
    >();
    let mut consumed: size_t = 0 as size_t;
    let mut status: ::core::ffi::c_int = 0;
    let mut exit_status: php_stream_filter_status_t = PSFS_FEED_ME;
    if php_zend_type_core::ptr_is_absent(thisfilter.is_null()) || php_zend_type_core::ptr_is_absent((*thisfilter).abstract_0.value.ptr.is_null()) {
        return PSFS_ERR_FATAL;
    }
    data = (*thisfilter).abstract_0.value.ptr as *mut php_zlib_filter_data;
    while php_zend_type_core::ptr_is_present((*buckets_in).head.is_null()) {
        let mut bin: size_t = 0 as size_t;
        let mut desired: size_t = 0;
        bucket = (*buckets_in).head;
        bucket = php_stream_bucket_make_writeable(bucket);
        while bin < (*bucket).buflen as ::core::ffi::c_uint as size_t {
            let mut flush_mode: ::core::ffi::c_int = 0;
            desired = (*bucket).buflen.wrapping_sub(bin);
            if desired > (*data).inbuf_len {
                desired = (*data).inbuf_len;
            }
            memcpy(
                (*data).strm.next_in as *mut ::core::ffi::c_void,
                (*bucket).buf.offset(bin as isize) as *const ::core::ffi::c_void,
                desired,
            );
            (*data).strm.avail_in = desired as uInt;
            flush_mode = if php_zend_type_core::flags_any_set(flags, PSFS_FLAG_FLUSH_CLOSE) {
                Z_FULL_FLUSH
            } else if php_zend_type_core::flags_any_set(flags, PSFS_FLAG_FLUSH_INC) {
                Z_SYNC_FLUSH
            } else {
                Z_NO_FLUSH
            };
            (*data).finished = flush_mode != Z_NO_FLUSH;
            status = deflate(&raw mut (*data).strm, flush_mode);
            if status != Z_OK {
                php_stream_bucket_delref(bucket);
                return PSFS_ERR_FATAL;
            }
            desired = desired.wrapping_sub((*data).strm.avail_in as size_t);
            (*data).strm.next_in = (*data).inbuf as *mut Bytef;
            (*data).strm.avail_in = 0 as uInt;
            bin = bin.wrapping_add(desired);
            if ((*data).strm.avail_out as size_t) < (*data).outbuf_len {
                let mut out_bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<
                    php_stream_bucket,
                >();
                let mut bucketlen: size_t = (*data)
                    .outbuf_len
                    .wrapping_sub((*data).strm.avail_out as size_t);
                out_bucket = php_stream_bucket_new(
                    stream,
                    _estrndup((*data).outbuf as *mut ::core::ffi::c_char, bucketlen),
                    bucketlen,
                    1 as uint8_t,
                    0 as uint8_t,
                );
                php_stream_bucket_append(buckets_out, out_bucket);
                (*data).strm.avail_out = (*data).outbuf_len as uInt;
                (*data).strm.next_out = (*data).outbuf as *mut Bytef;
                exit_status = PSFS_PASS_ON;
            }
        }
        consumed = consumed.wrapping_add((*bucket).buflen);
        php_stream_bucket_delref(bucket);
    }
    if php_zend_type_core::flags_any_set(flags, PSFS_FLAG_FLUSH_CLOSE)
        || php_zend_type_core::flags_any_set(flags, PSFS_FLAG_FLUSH_INC) && !(*data).finished
    {
        status = Z_OK;
        while status == Z_OK {
            status = deflate(
                &raw mut (*data).strm,
                if php_zend_type_core::flags_any_set(flags, PSFS_FLAG_FLUSH_CLOSE) { Z_FINISH } else { Z_SYNC_FLUSH },
            );
            (*data).finished = 1 as ::core::ffi::c_int != 0;
            if ((*data).strm.avail_out as size_t) < (*data).outbuf_len {
                let mut bucketlen_0: size_t = (*data)
                    .outbuf_len
                    .wrapping_sub((*data).strm.avail_out as size_t);
                bucket = php_stream_bucket_new(
                    stream,
                    _estrndup((*data).outbuf as *mut ::core::ffi::c_char, bucketlen_0),
                    bucketlen_0,
                    1 as uint8_t,
                    0 as uint8_t,
                );
                php_stream_bucket_append(buckets_out, bucket);
                (*data).strm.avail_out = (*data).outbuf_len as uInt;
                (*data).strm.next_out = (*data).outbuf as *mut Bytef;
                exit_status = PSFS_PASS_ON;
            }
        }
    }
    if php_zend_type_core::ptr_is_present(bytes_consumed.is_null()) {
        *bytes_consumed = consumed;
    }
    return exit_status;
}
unsafe extern "C" fn php_zlib_deflate_dtor(mut thisfilter: *mut php_stream_filter) {
    if php_zend_type_core::ptr_is_present(thisfilter.is_null()) && php_zend_type_core::ptr_is_present((*thisfilter).abstract_0.value.ptr.is_null()) {
        let mut data: *mut php_zlib_filter_data = (*thisfilter).abstract_0.value.ptr
            as *mut php_zlib_filter_data;
        deflateEnd(&raw mut (*data).strm);
        if php_zend_type_core::value_is_nonzero((*data).persistent) {
            free((*data).inbuf as *mut ::core::ffi::c_void);
        } else {
            _efree((*data).inbuf as *mut ::core::ffi::c_void);
        };
        if php_zend_type_core::value_is_nonzero((*data).persistent) {
            free((*data).outbuf as *mut ::core::ffi::c_void);
        } else {
            _efree((*data).outbuf as *mut ::core::ffi::c_void);
        };
        if php_zend_type_core::value_is_nonzero((*data).persistent) {
            free(data as *mut ::core::ffi::c_void);
        } else {
            _efree(data as *mut ::core::ffi::c_void);
        };
    }
}
static mut php_zlib_deflate_ops: php_stream_filter_ops = unsafe {
    _php_stream_filter_ops {
        filter: Some(
            php_zlib_deflate_filter
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_filter,
                    *mut php_stream_bucket_brigade,
                    *mut php_stream_bucket_brigade,
                    *mut size_t,
                    ::core::ffi::c_int,
                ) -> php_stream_filter_status_t,
        ),
        dtor: Some(
            php_zlib_deflate_dtor as unsafe extern "C" fn(*mut php_stream_filter) -> (),
        ),
        label: b"zlib.deflate\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
unsafe extern "C" fn php_zlib_filter_create(
    mut filtername: *const ::core::ffi::c_char,
    mut filterparams: *mut zval,
    mut persistent: uint8_t,
) -> *mut php_stream_filter {
    let mut fops: *const php_stream_filter_ops = ::core::ptr::null::<
        php_stream_filter_ops,
    >();
    let mut data: *mut php_zlib_filter_data = ::core::ptr::null_mut::<
        php_zlib_filter_data,
    >();
    let mut status: ::core::ffi::c_int = 0;
    data = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_calloc(
            1 as size_t,
            ::core::mem::size_of::<php_zlib_filter_data>() as size_t,
        )
    } else {
        _ecalloc(1 as size_t, ::core::mem::size_of::<php_zlib_filter_data>() as size_t)
    }) as *mut php_zlib_filter_data;
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed allocating %zd bytes\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::mem::size_of::<php_zlib_filter_data>(),
        );
        return ::core::ptr::null_mut::<php_stream_filter>();
    }
    (*data).strm.opaque = data as voidpf;
    (*data).strm.zalloc = ::core::mem::transmute::<
        Option<unsafe extern "C" fn(voidpf, uInt, uInt) -> voidpf>,
        alloc_func,
    >(Some(php_zlib_alloc as unsafe extern "C" fn(voidpf, uInt, uInt) -> voidpf));
    (*data).strm.zfree = ::core::mem::transmute::<
        Option<unsafe extern "C" fn(voidpf, voidpf) -> ()>,
        free_func,
    >(Some(php_zlib_free as unsafe extern "C" fn(voidpf, voidpf) -> ()));
    (*data).inbuf_len = 0x8000 as size_t;
    (*data).outbuf_len = (*data).inbuf_len;
    (*data).strm.avail_out = (*data).outbuf_len as uInt;
    (*data).inbuf = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc((*data).inbuf_len)
    } else if 0 != 0 {
        if (*data).inbuf_len <= 8 as size_t {
            _emalloc_8()
        } else if (*data).inbuf_len <= 16 as size_t {
            _emalloc_16()
        } else if (*data).inbuf_len <= 24 as size_t {
            _emalloc_24()
        } else if (*data).inbuf_len <= 32 as size_t {
            _emalloc_32()
        } else if (*data).inbuf_len <= 40 as size_t {
            _emalloc_40()
        } else if (*data).inbuf_len <= 48 as size_t {
            _emalloc_48()
        } else if (*data).inbuf_len <= 56 as size_t {
            _emalloc_56()
        } else if (*data).inbuf_len <= 64 as size_t {
            _emalloc_64()
        } else if (*data).inbuf_len <= 80 as size_t {
            _emalloc_80()
        } else if (*data).inbuf_len <= 96 as size_t {
            _emalloc_96()
        } else if (*data).inbuf_len <= 112 as size_t {
            _emalloc_112()
        } else if (*data).inbuf_len <= 128 as size_t {
            _emalloc_128()
        } else if (*data).inbuf_len <= 160 as size_t {
            _emalloc_160()
        } else if (*data).inbuf_len <= 192 as size_t {
            _emalloc_192()
        } else if (*data).inbuf_len <= 224 as size_t {
            _emalloc_224()
        } else if (*data).inbuf_len <= 256 as size_t {
            _emalloc_256()
        } else if (*data).inbuf_len <= 320 as size_t {
            _emalloc_320()
        } else if (*data).inbuf_len <= 384 as size_t {
            _emalloc_384()
        } else if (*data).inbuf_len <= 448 as size_t {
            _emalloc_448()
        } else if (*data).inbuf_len <= 512 as size_t {
            _emalloc_512()
        } else if (*data).inbuf_len <= 640 as size_t {
            _emalloc_640()
        } else if (*data).inbuf_len <= 768 as size_t {
            _emalloc_768()
        } else if (*data).inbuf_len <= 896 as size_t {
            _emalloc_896()
        } else if (*data).inbuf_len <= 1024 as size_t {
            _emalloc_1024()
        } else if (*data).inbuf_len <= 1280 as size_t {
            _emalloc_1280()
        } else if (*data).inbuf_len <= 1536 as size_t {
            _emalloc_1536()
        } else if (*data).inbuf_len <= 1792 as size_t {
            _emalloc_1792()
        } else if (*data).inbuf_len <= 2048 as size_t {
            _emalloc_2048()
        } else if (*data).inbuf_len <= 2560 as size_t {
            _emalloc_2560()
        } else if (*data).inbuf_len <= 3072 as size_t {
            _emalloc_3072()
        } else if (*data).inbuf_len <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large((*data).inbuf_len)
        } else {
            _emalloc_huge((*data).inbuf_len)
        }
    } else {
        _emalloc((*data).inbuf_len)
    }) as *mut Bytef as *mut ::core::ffi::c_uchar;
    (*data).strm.next_in = (*data).inbuf as *mut Bytef;
    if php_zend_type_core::ptr_is_absent((*data).inbuf.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed allocating %zd bytes\0" as *const u8 as *const ::core::ffi::c_char,
            (*data).inbuf_len,
        );
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free(data as *mut ::core::ffi::c_void);
        } else {
            _efree(data as *mut ::core::ffi::c_void);
        };
        return ::core::ptr::null_mut::<php_stream_filter>();
    }
    (*data).strm.avail_in = 0 as uInt;
    (*data).outbuf = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc((*data).outbuf_len)
    } else if 0 != 0 {
        if (*data).outbuf_len <= 8 as size_t {
            _emalloc_8()
        } else if (*data).outbuf_len <= 16 as size_t {
            _emalloc_16()
        } else if (*data).outbuf_len <= 24 as size_t {
            _emalloc_24()
        } else if (*data).outbuf_len <= 32 as size_t {
            _emalloc_32()
        } else if (*data).outbuf_len <= 40 as size_t {
            _emalloc_40()
        } else if (*data).outbuf_len <= 48 as size_t {
            _emalloc_48()
        } else if (*data).outbuf_len <= 56 as size_t {
            _emalloc_56()
        } else if (*data).outbuf_len <= 64 as size_t {
            _emalloc_64()
        } else if (*data).outbuf_len <= 80 as size_t {
            _emalloc_80()
        } else if (*data).outbuf_len <= 96 as size_t {
            _emalloc_96()
        } else if (*data).outbuf_len <= 112 as size_t {
            _emalloc_112()
        } else if (*data).outbuf_len <= 128 as size_t {
            _emalloc_128()
        } else if (*data).outbuf_len <= 160 as size_t {
            _emalloc_160()
        } else if (*data).outbuf_len <= 192 as size_t {
            _emalloc_192()
        } else if (*data).outbuf_len <= 224 as size_t {
            _emalloc_224()
        } else if (*data).outbuf_len <= 256 as size_t {
            _emalloc_256()
        } else if (*data).outbuf_len <= 320 as size_t {
            _emalloc_320()
        } else if (*data).outbuf_len <= 384 as size_t {
            _emalloc_384()
        } else if (*data).outbuf_len <= 448 as size_t {
            _emalloc_448()
        } else if (*data).outbuf_len <= 512 as size_t {
            _emalloc_512()
        } else if (*data).outbuf_len <= 640 as size_t {
            _emalloc_640()
        } else if (*data).outbuf_len <= 768 as size_t {
            _emalloc_768()
        } else if (*data).outbuf_len <= 896 as size_t {
            _emalloc_896()
        } else if (*data).outbuf_len <= 1024 as size_t {
            _emalloc_1024()
        } else if (*data).outbuf_len <= 1280 as size_t {
            _emalloc_1280()
        } else if (*data).outbuf_len <= 1536 as size_t {
            _emalloc_1536()
        } else if (*data).outbuf_len <= 1792 as size_t {
            _emalloc_1792()
        } else if (*data).outbuf_len <= 2048 as size_t {
            _emalloc_2048()
        } else if (*data).outbuf_len <= 2560 as size_t {
            _emalloc_2560()
        } else if (*data).outbuf_len <= 3072 as size_t {
            _emalloc_3072()
        } else if (*data).outbuf_len <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large((*data).outbuf_len)
        } else {
            _emalloc_huge((*data).outbuf_len)
        }
    } else {
        _emalloc((*data).outbuf_len)
    }) as *mut Bytef as *mut ::core::ffi::c_uchar;
    (*data).strm.next_out = (*data).outbuf as *mut Bytef;
    if php_zend_type_core::ptr_is_absent((*data).outbuf.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed allocating %zd bytes\0" as *const u8 as *const ::core::ffi::c_char,
            (*data).outbuf_len,
        );
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*data).inbuf as *mut ::core::ffi::c_void);
        } else {
            _efree((*data).inbuf as *mut ::core::ffi::c_void);
        };
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free(data as *mut ::core::ffi::c_void);
        } else {
            _efree(data as *mut ::core::ffi::c_void);
        };
        return ::core::ptr::null_mut::<php_stream_filter>();
    }
    (*data).strm.data_type = Z_ASCII;
    if strcasecmp(
        filtername,
        b"zlib.inflate\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        let mut windowBits: ::core::ffi::c_int = -MAX_WBITS;
        if php_zend_type_core::ptr_is_present(filterparams.is_null()) {
            let mut tmpzval: *mut zval = ::core::ptr::null_mut::<zval>();
            if (zval_get_type(filterparams) as ::core::ffi::c_int == IS_ARRAY
                || zval_get_type(filterparams) as ::core::ffi::c_int == IS_OBJECT)
                && {
                    tmpzval = zend_hash_str_find_ind(
                        (if zval_get_type(filterparams) as ::core::ffi::c_int == IS_ARRAY
                        {
                            (*filterparams).value.arr as *mut _zend_array
                        } else {
                            (if zval_get_type(filterparams) as ::core::ffi::c_int
                                == IS_OBJECT
                            {
                                (*(*(*filterparams).value.obj).handlers)
                                    .get_properties
                                    .expect(
                                        "non-null function pointer",
                                    )((*filterparams).value.obj as *mut zend_object)
                                    as *mut _zend_array
                            } else {
                                ::core::ptr::null_mut::<_zend_array>()
                            })
                        }),
                        b"window\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    php_zend_type_core::ptr_is_present(tmpzval.is_null())
                }
            {
                let mut tmp: zend_long = zval_get_long(tmpzval);
                if tmp < -MAX_WBITS as zend_long
                    || tmp > (MAX_WBITS + 32 as ::core::ffi::c_int) as zend_long
                {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Invalid parameter given for window size (%ld)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        tmp,
                    );
                } else {
                    windowBits = tmp as ::core::ffi::c_int;
                }
            }
        }
        (*data).finished = '\0' as i32 != 0;
        (*data).persistent = persistent.into();
        let decoder = (*data).inflate_stream.write(zlib_rs::c_api::z_stream {
            next_in: (*data).inbuf,
            next_out: (*data).outbuf,
            avail_out: (*data).outbuf_len as uInt,
            data_type: Z_ASCII,
            opaque: data.cast(),
            zalloc: Some(php_zlib_alloc),
            zfree: Some(php_zlib_free),
            ..zlib_rs::c_api::z_stream::default()
        });
        status = zlib_rs::inflate::init(decoder, zlib_rs::InflateConfig {
            window_bits: windowBits,
        }) as ::core::ffi::c_int;
        fops = &raw const php_zlib_inflate_ops;
    } else if strcasecmp(
        filtername,
        b"zlib.deflate\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        let mut level: ::core::ffi::c_int = Z_DEFAULT_COMPRESSION;
        let mut windowBits_0: ::core::ffi::c_int = -MAX_WBITS;
        let mut memLevel: ::core::ffi::c_int = MAX_MEM_LEVEL;
        if php_zend_type_core::ptr_is_present(filterparams.is_null()) {
            let mut tmpzval_0: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut tmp_0: zend_long = 0;
            let mut current_block_60: u64;
            match zval_get_type(filterparams) as ::core::ffi::c_int {
                IS_ARRAY | IS_OBJECT => {
                    let mut ht: *mut HashTable = if zval_get_type(filterparams)
                        as ::core::ffi::c_int == IS_ARRAY
                    {
                        (*filterparams).value.arr as *mut HashTable
                    } else if zval_get_type(filterparams) as ::core::ffi::c_int
                        == IS_OBJECT
                    {
                        (*(*(*filterparams).value.obj).handlers)
                            .get_properties
                            .expect(
                                "non-null function pointer",
                            )((*filterparams).value.obj as *mut zend_object)
                    } else {
                        ::core::ptr::null_mut::<HashTable>()
                    };
                    tmpzval_0 = zend_hash_str_find_ind(
                        ht,
                        b"memory\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(tmpzval_0.is_null()) {
                        tmp_0 = zval_get_long(tmpzval_0);
                        if tmp_0 < 1 as zend_long || tmp_0 > MAX_MEM_LEVEL as zend_long {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Invalid parameter given for memory level (%ld)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                tmp_0,
                            );
                        } else {
                            memLevel = tmp_0 as ::core::ffi::c_int;
                        }
                    }
                    tmpzval_0 = zend_hash_str_find_ind(
                        ht,
                        b"window\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(tmpzval_0.is_null()) {
                        tmp_0 = zval_get_long(tmpzval_0);
                        if tmp_0 < -MAX_WBITS as zend_long
                            || tmp_0
                                > (MAX_WBITS + 16 as ::core::ffi::c_int) as zend_long
                        {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Invalid parameter given for window size (%ld)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                tmp_0,
                            );
                        } else {
                            windowBits_0 = tmp_0 as ::core::ffi::c_int;
                        }
                    }
                    tmpzval_0 = zend_hash_str_find_ind(
                        ht,
                        b"level\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(tmpzval_0.is_null()) {
                        tmp_0 = zval_get_long(tmpzval_0);
                        current_block_60 = 12153676801065683938;
                    } else {
                        current_block_60 = 8545136480011357681;
                    }
                }
                IS_STRING | IS_DOUBLE | IS_LONG => {
                    tmp_0 = zval_get_long(filterparams);
                    current_block_60 = 12153676801065683938;
                }
                _ => {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Invalid filter parameter, ignored\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    current_block_60 = 8545136480011357681;
                }
            }
            match current_block_60 {
                12153676801065683938 => {
                    if tmp_0 < -(1 as ::core::ffi::c_int) as zend_long
                        || tmp_0 > 9 as zend_long
                    {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Invalid compression level specified. (%ld)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            tmp_0,
                        );
                    } else {
                        level = tmp_0 as ::core::ffi::c_int;
                    }
                }
                _ => {}
            }
        }
        status = deflateInit2_(
            &raw mut (*data).strm,
            level,
            8 as ::core::ffi::c_int,
            windowBits_0,
            memLevel,
            0 as ::core::ffi::c_int,
            ZLIB_VERSION.as_ptr(),
            ::core::mem::size_of::<z_stream>() as ::core::ffi::c_int,
        );
        (*data).finished = 1 as ::core::ffi::c_int != 0;
        fops = &raw const php_zlib_deflate_ops;
    } else {
        status = Z_DATA_ERROR;
    }
    if status != Z_OK {
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*data).strm.next_in as *mut ::core::ffi::c_void);
        } else {
            _efree((*data).strm.next_in as *mut ::core::ffi::c_void);
        };
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*data).strm.next_out as *mut ::core::ffi::c_void);
        } else {
            _efree((*data).strm.next_out as *mut ::core::ffi::c_void);
        };
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free(data as *mut ::core::ffi::c_void);
        } else {
            _efree(data as *mut ::core::ffi::c_void);
        };
        return ::core::ptr::null_mut::<php_stream_filter>();
    }
    return _php_stream_filter_alloc(fops, data as *mut ::core::ffi::c_void, persistent);
}
#[no_mangle]
pub static mut php_zlib_filter_factory: php_stream_filter_factory = unsafe {
    _php_stream_filter_factory {
        create_filter: Some(
            php_zlib_filter_create
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    *mut zval,
                    uint8_t,
                ) -> *mut php_stream_filter,
        ),
    }
};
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
