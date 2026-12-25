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
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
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
    fn _php_stream_printf(
        stream: *mut php_stream,
        fmt: *const ::core::ffi::c_char,
        ...
    ) -> ssize_t;
    fn _php_stream_flush(
        stream: *mut php_stream,
        closing: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_get_line(
        stream: *mut php_stream,
        buf: *mut ::core::ffi::c_char,
        maxlen: size_t,
        returned_len: *mut size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _php_stream_set_option(
        stream: *mut php_stream,
        option: ::core::ffi::c_int,
        value: ::core::ffi::c_int,
        ptrparam: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn _php_stream_truncate_set_size(
        stream: *mut php_stream,
        newsize: size_t,
    ) -> ::core::ffi::c_int;
    fn _php_stream_copy_to_stream_ex(
        src: *mut php_stream,
        dest: *mut php_stream,
        maxlen: size_t,
        len: *mut size_t,
    ) -> zend_result;
    fn _php_stream_temp_create(
        mode: ::core::ffi::c_int,
        max_memory_usage: size_t,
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
// Hand-written bitfield accessors (round 534, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
pub struct key_type {
    pub group: *mut ::core::ffi::c_char,
    pub name: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct val_type {
    pub value: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct line_type {
    pub key: key_type,
    pub val: val_type,
    pub pos: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct inifile {
    pub lockfn: *mut ::core::ffi::c_char,
    pub lockfd: ::core::ffi::c_int,
    pub fp: *mut php_stream,
    pub readonly: ::core::ffi::c_int,
    pub curr: line_type,
    pub next: line_type,
}
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int = PHP_STREAM_FREE_CALL_DTOR
    | PHP_STREAM_FREE_RELEASE_STREAM;
pub const PHP_STREAM_OPTION_TRUNCATE_API: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const PHP_STREAM_TRUNCATE_SUPPORTED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_RETURN_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn inifile_version() -> *const ::core::ffi::c_char {
    return b"1.0, $Id: 4dc687ea6681ffc42006a5fa64ac97f828c52ce1 $\0" as *const u8
        as *const ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn inifile_key_free(mut key: *mut key_type) {
    if php_zend_type_core::ptr_is_present((*key).group.is_null()) {
        _efree((*key).group as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*key).name.is_null()) {
        _efree((*key).name as *mut ::core::ffi::c_void);
    }
    memset(
        key as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<key_type>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn inifile_val_free(mut val: *mut val_type) {
    if php_zend_type_core::ptr_is_present((*val).value.is_null()) {
        _efree((*val).value as *mut ::core::ffi::c_void);
    }
    memset(
        val as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<val_type>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn inifile_line_free(mut ln: *mut line_type) {
    inifile_key_free(&raw mut (*ln).key);
    inifile_val_free(&raw mut (*ln).val);
    (*ln).pos = 0 as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn inifile_alloc(
    mut fp: *mut php_stream,
    mut readonly: ::core::ffi::c_int,
    mut persistent: ::core::ffi::c_int,
) -> *mut inifile {
    let mut dba: *mut inifile = ::core::ptr::null_mut::<inifile>();
    if php_zend_type_core::value_is_zero(readonly) {
        if if _php_stream_set_option(
            fp,
            PHP_STREAM_OPTION_TRUNCATE_API,
            PHP_STREAM_TRUNCATE_SUPPORTED,
            NULL,
        ) == PHP_STREAM_OPTION_RETURN_OK
        {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        } == 0
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Can't truncate this stream\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<inifile>();
        }
    }
    dba = (if php_zend_type_core::value_is_nonzero(persistent) {
        __zend_malloc(::core::mem::size_of::<inifile>() as size_t)
    } else if 0 != 0 {
        if ::core::mem::size_of::<inifile>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<inifile>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<inifile>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<inifile>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<inifile>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<inifile>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<inifile>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<inifile>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<inifile>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<inifile>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<inifile>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<inifile>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<inifile>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<inifile>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<inifile>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<inifile>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<inifile>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<inifile>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<inifile>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<inifile>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<inifile>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<inifile>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<inifile>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<inifile>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<inifile>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<inifile>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<inifile>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<inifile>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<inifile>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<inifile>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<inifile>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<inifile>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<inifile>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<inifile>() as size_t)
    }) as *mut inifile;
    memset(
        dba as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<inifile>() as size_t,
    );
    (*dba).fp = fp;
    (*dba).readonly = readonly;
    return dba;
}
#[no_mangle]
pub unsafe extern "C" fn inifile_free(
    mut dba: *mut inifile,
    mut persistent: ::core::ffi::c_int,
) {
    if php_zend_type_core::ptr_is_present(dba.is_null()) {
        inifile_line_free(&raw mut (*dba).curr);
        inifile_line_free(&raw mut (*dba).next);
        if php_zend_type_core::value_is_nonzero(persistent) {
            free(dba as *mut ::core::ffi::c_void);
        } else {
            _efree(dba as *mut ::core::ffi::c_void);
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn inifile_key_split(
    mut group_name: *const ::core::ffi::c_char,
) -> key_type {
    let mut key: key_type = key_type {
        group: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    if *group_name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '[' as i32
        && {
            name = strchr(group_name, ']' as i32);
            php_zend_type_core::ptr_is_present(name.is_null())
        }
    {
        key.group = _estrndup(
            group_name.offset(1 as ::core::ffi::c_int as isize),
            name.offset_from(group_name.offset(1 as ::core::ffi::c_int as isize))
                as ::core::ffi::c_long as size_t,
        );
        key.name = _estrdup(name.offset(1 as ::core::ffi::c_int as isize));
    } else {
        key.group = _estrdup(b"\0" as *const u8 as *const ::core::ffi::c_char);
        key.name = _estrdup(group_name);
    }
    return key;
}
#[no_mangle]
pub unsafe extern "C" fn inifile_key_string(
    mut key: *const key_type,
) -> *mut ::core::ffi::c_char {
    if php_zend_type_core::ptr_is_present((*key).group.is_null()) && *(*key).group as ::core::ffi::c_int != 0 {
        let mut result: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        zend_spprintf(
            &raw mut result,
            0 as size_t,
            b"[%s]%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*key).group,
            if php_zend_type_core::ptr_is_present((*key).name.is_null()) {
                (*key).name as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
        return result;
    } else if php_zend_type_core::ptr_is_present((*key).name.is_null()) {
        return _estrdup((*key).name)
    } else {
        return ::core::ptr::null_mut::<::core::ffi::c_char>()
    };
}
unsafe extern "C" fn etrim(
    mut str: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut val: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut l: size_t = 0;
    if php_zend_type_core::ptr_is_absent(str.is_null()) {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    val = str as *mut ::core::ffi::c_char;
    while php_zend_type_core::value_is_nonzero(*val as ::core::ffi::c_int)
        && !strchr(
                b" \t\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                *val as ::core::ffi::c_int,
            )
            .is_null()
    {
        val = val.offset(1);
    }
    l = strlen(val);
    while php_zend_type_core::value_is_nonzero(l)
        && !strchr(
                b" \t\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                *val.offset(l.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int,
            )
            .is_null()
    {
        l = l.wrapping_sub(1);
    }
    return _estrndup(val, l);
}
unsafe extern "C" fn inifile_read(
    mut dba: *mut inifile,
    mut ln: *mut line_type,
) -> ::core::ffi::c_int {
    let mut fline: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pos: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    inifile_val_free(&raw mut (*ln).val);
    loop {
        fline = _php_stream_get_line(
            (*dba).fp,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            0 as size_t,
            ::core::ptr::null_mut::<size_t>(),
        );
        if php_zend_type_core::ptr_is_absent(fline.is_null()) {
            break;
        }
        if php_zend_type_core::ptr_is_absent(fline.is_null()) {
            continue;
        }
        if *fline.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '[' as i32
        {
            pos = strchr(fline.offset(1 as ::core::ffi::c_int as isize), ']' as i32);
            if php_zend_type_core::ptr_is_present(pos.is_null()) {
                *pos = '\0' as i32 as ::core::ffi::c_char;
                inifile_key_free(&raw mut (*ln).key);
                (*ln).key.group = etrim(fline.offset(1 as ::core::ffi::c_int as isize));
                (*ln).key.name = _estrdup(
                    b"\0" as *const u8 as *const ::core::ffi::c_char,
                );
                (*ln).pos = _php_stream_tell((*dba).fp) as size_t;
                _efree(fline as *mut ::core::ffi::c_void);
                return 1 as ::core::ffi::c_int;
            } else {
                _efree(fline as *mut ::core::ffi::c_void);
            }
        } else {
            pos = strchr(fline, '=' as i32);
            if php_zend_type_core::ptr_is_present(pos.is_null()) {
                *pos = '\0' as i32 as ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_absent((*ln).key.group.is_null()) {
                    (*ln).key.group = _estrdup(
                        b"\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                if php_zend_type_core::ptr_is_present((*ln).key.name.is_null()) {
                    _efree((*ln).key.name as *mut ::core::ffi::c_void);
                }
                (*ln).key.name = etrim(fline);
                (*ln).val.value = etrim(pos.offset(1 as ::core::ffi::c_int as isize));
                (*ln).pos = _php_stream_tell((*dba).fp) as size_t;
                _efree(fline as *mut ::core::ffi::c_void);
                return 1 as ::core::ffi::c_int;
            } else {
                _efree(fline as *mut ::core::ffi::c_void);
            }
        }
    }
    inifile_line_free(ln);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn inifile_key_cmp(
    mut k1: *const key_type,
    mut k2: *const key_type,
) -> ::core::ffi::c_int {
    if strcasecmp((*k1).group, (*k2).group) == 0 {
        if strcasecmp((*k1).name, (*k2).name) == 0 {
            return 0 as ::core::ffi::c_int
        } else {
            return 1 as ::core::ffi::c_int
        }
    } else {
        return 2 as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn inifile_fetch(
    mut dba: *mut inifile,
    mut key: *const key_type,
    mut skip: ::core::ffi::c_int,
) -> val_type {
    let mut ln: line_type = line_type {
        key: key_type {
            group: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        },
        val: val_type {
            value: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        },
        pos: 0 as size_t,
    };
    let mut val: val_type = val_type {
        value: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    let mut res: ::core::ffi::c_int = 0;
    let mut grp_eq: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if skip == -(1 as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present((*dba).next.key.group.is_null())
        && php_zend_type_core::ptr_is_present((*dba).next.key.name.is_null())
        && inifile_key_cmp(&raw mut (*dba).next.key, key) == 0
    {
        _php_stream_seek(
            (*dba).fp,
            (*dba).next.pos as zend_off_t,
            0 as ::core::ffi::c_int,
        );
        ln.key.group = _estrdup((*dba).next.key.group);
    } else {
        _php_stream_seek((*dba).fp, 0 as zend_off_t, SEEK_SET);
        inifile_line_free(&raw mut (*dba).next);
    }
    if skip == -(1 as ::core::ffi::c_int) {
        skip = 0 as ::core::ffi::c_int;
    }
    while inifile_read(dba, &raw mut ln) != 0 {
        res = inifile_key_cmp(&raw mut ln.key, key);
        if php_zend_type_core::value_is_zero(res) {
            if php_zend_type_core::value_is_zero(skip) {
                val.value = _estrdup(
                    if php_zend_type_core::ptr_is_present(ln.val.value.is_null()) {
                        ln.val.value as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
                inifile_line_free(&raw mut (*dba).next);
                (*dba).next = ln;
                (*dba).next.pos = _php_stream_tell((*dba).fp) as size_t;
                return val;
            }
            skip -= 1;
        } else if res == 1 as ::core::ffi::c_int {
            grp_eq = 1 as ::core::ffi::c_int;
        } else if php_zend_type_core::value_is_nonzero(grp_eq) {
            break;
        }
    }
    inifile_line_free(&raw mut ln);
    (*dba).next.pos = _php_stream_tell((*dba).fp) as size_t;
    return ln.val;
}
#[no_mangle]
pub unsafe extern "C" fn inifile_firstkey(mut dba: *mut inifile) -> ::core::ffi::c_int {
    inifile_line_free(&raw mut (*dba).curr);
    (*dba).curr.pos = 0 as size_t;
    return inifile_nextkey(dba);
}
#[no_mangle]
pub unsafe extern "C" fn inifile_nextkey(mut dba: *mut inifile) -> ::core::ffi::c_int {
    let mut ln: line_type = line_type {
        key: key_type {
            group: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        },
        val: val_type {
            value: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        },
        pos: 0 as size_t,
    };
    _php_stream_seek((*dba).fp, (*dba).curr.pos as zend_off_t, 0 as ::core::ffi::c_int);
    ln.key.group = _estrdup(
        if php_zend_type_core::ptr_is_present((*dba).curr.key.group.is_null()) {
            (*dba).curr.key.group as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    inifile_read(dba, &raw mut ln);
    inifile_line_free(&raw mut (*dba).curr);
    (*dba).curr = ln;
    return (php_zend_type_core::ptr_is_present(ln.key.group.is_null()) || php_zend_type_core::ptr_is_present(ln.key.name.is_null())) as ::core::ffi::c_int;
}
unsafe extern "C" fn inifile_truncate(
    mut dba: *mut inifile,
    mut size: size_t,
) -> ::core::ffi::c_int {
    let mut res: ::core::ffi::c_int = 0;
    res = _php_stream_truncate_set_size((*dba).fp, size);
    if res != 0 as ::core::ffi::c_int {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Error in ftruncate: %d\0" as *const u8 as *const ::core::ffi::c_char,
            res,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    _php_stream_seek((*dba).fp, size as zend_off_t, 0 as ::core::ffi::c_int);
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn inifile_find_group(
    mut dba: *mut inifile,
    mut key: *const key_type,
    mut pos_grp_start: *mut size_t,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = FAILURE as ::core::ffi::c_int;
    _php_stream_flush((*dba).fp, 0 as ::core::ffi::c_int);
    _php_stream_seek((*dba).fp, 0 as zend_off_t, 0 as ::core::ffi::c_int);
    inifile_line_free(&raw mut (*dba).curr);
    inifile_line_free(&raw mut (*dba).next);
    if php_zend_type_core::ptr_is_present((*key).group.is_null()) && strlen((*key).group) != 0 {
        let mut res: ::core::ffi::c_int = 0;
        let mut ln: line_type = line_type {
            key: key_type {
                group: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            },
            val: val_type {
                value: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            },
            pos: 0 as size_t,
        };
        res = 1 as ::core::ffi::c_int;
        while inifile_read(dba, &raw mut ln) != 0 {
            res = inifile_key_cmp(&raw mut ln.key, key);
            if res < 2 as ::core::ffi::c_int {
                ret = SUCCESS as ::core::ffi::c_int;
                break;
            } else {
                *pos_grp_start = _php_stream_tell((*dba).fp) as size_t;
            }
        }
        inifile_line_free(&raw mut ln);
    } else {
        *pos_grp_start = 0 as size_t;
        ret = SUCCESS as ::core::ffi::c_int;
    }
    if ret == FAILURE as ::core::ffi::c_int {
        *pos_grp_start = _php_stream_tell((*dba).fp) as size_t;
    }
    return ret;
}
unsafe extern "C" fn inifile_next_group(
    mut dba: *mut inifile,
    mut key: *const key_type,
    mut pos_grp_start: *mut size_t,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = FAILURE as ::core::ffi::c_int;
    let mut ln: line_type = line_type {
        key: key_type {
            group: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        },
        val: val_type {
            value: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        },
        pos: 0 as size_t,
    };
    *pos_grp_start = _php_stream_tell((*dba).fp) as size_t;
    ln.key.group = _estrdup((*key).group);
    while inifile_read(dba, &raw mut ln) != 0 {
        if inifile_key_cmp(&raw mut ln.key, key) == 2 as ::core::ffi::c_int {
            ret = SUCCESS as ::core::ffi::c_int;
            break;
        } else {
            *pos_grp_start = _php_stream_tell((*dba).fp) as size_t;
        }
    }
    inifile_line_free(&raw mut ln);
    return ret;
}
unsafe extern "C" fn inifile_copy_to(
    mut dba: *mut inifile,
    mut pos_start: size_t,
    mut pos_end: size_t,
    mut ini_copy: *mut *mut inifile,
) -> ::core::ffi::c_int {
    let mut fp: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    if pos_start == pos_end {
        *ini_copy = ::core::ptr::null_mut::<inifile>();
        return SUCCESS as ::core::ffi::c_int;
    }
    fp = _php_stream_temp_create(
        0 as ::core::ffi::c_int,
        (64 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t,
    );
    if php_zend_type_core::ptr_is_absent(fp.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Could not create temporary stream\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        *ini_copy = ::core::ptr::null_mut::<inifile>();
        return FAILURE as ::core::ffi::c_int;
    }
    *ini_copy = inifile_alloc(fp, 1 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent((*ini_copy).is_null()) {
        return FAILURE as ::core::ffi::c_int;
    }
    _php_stream_seek((*dba).fp, pos_start as zend_off_t, 0 as ::core::ffi::c_int);
    if SUCCESS as ::core::ffi::c_int
        != _php_stream_copy_to_stream_ex(
            (*dba).fp,
            fp,
            pos_end.wrapping_sub(pos_start),
            ::core::ptr::null_mut::<size_t>(),
        ) as ::core::ffi::c_int
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Could not copy group [%zu - %zu] to temporary stream\0" as *const u8
                as *const ::core::ffi::c_char,
            pos_start,
            pos_end,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn inifile_filter(
    mut dba: *mut inifile,
    mut from: *mut inifile,
    mut key: *const key_type,
    mut found: *mut bool,
) -> ::core::ffi::c_int {
    let mut pos_start: size_t = 0 as size_t;
    let mut pos_next: size_t = 0 as size_t;
    let mut pos_curr: size_t = 0;
    let mut ret: ::core::ffi::c_int = SUCCESS as ::core::ffi::c_int;
    let mut ln: line_type = line_type {
        key: key_type {
            group: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        },
        val: val_type {
            value: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        },
        pos: 0 as size_t,
    };
    _php_stream_seek((*from).fp, 0 as zend_off_t, 0 as ::core::ffi::c_int);
    _php_stream_seek((*dba).fp, 0 as zend_off_t, 2 as ::core::ffi::c_int);
    while inifile_read(from, &raw mut ln) != 0 {
        match inifile_key_cmp(&raw mut ln.key, key) {
            0 => {
                if php_zend_type_core::ptr_is_present(found.is_null()) {
                    *found = 1 as ::core::ffi::c_int != 0;
                }
                pos_curr = _php_stream_tell((*from).fp) as size_t;
                if pos_start != pos_next {
                    _php_stream_seek(
                        (*from).fp,
                        pos_start as zend_off_t,
                        0 as ::core::ffi::c_int,
                    );
                    if SUCCESS as ::core::ffi::c_int
                        != _php_stream_copy_to_stream_ex(
                            (*from).fp,
                            (*dba).fp,
                            pos_next.wrapping_sub(pos_start),
                            ::core::ptr::null_mut::<size_t>(),
                        ) as ::core::ffi::c_int
                    {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Could not copy [%zu - %zu] from temporary stream\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            pos_next,
                            pos_start,
                        );
                        ret = FAILURE as ::core::ffi::c_int;
                    }
                    _php_stream_seek(
                        (*from).fp,
                        pos_curr as zend_off_t,
                        0 as ::core::ffi::c_int,
                    );
                }
                pos_start = pos_curr;
                pos_next = pos_start;
            }
            1 => {
                pos_next = _php_stream_tell((*from).fp) as size_t;
            }
            2 | _ => {}
        }
    }
    if pos_start != pos_next {
        _php_stream_seek((*from).fp, pos_start as zend_off_t, 0 as ::core::ffi::c_int);
        if SUCCESS as ::core::ffi::c_int
            != _php_stream_copy_to_stream_ex(
                (*from).fp,
                (*dba).fp,
                pos_next.wrapping_sub(pos_start),
                ::core::ptr::null_mut::<size_t>(),
            ) as ::core::ffi::c_int
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Could not copy [%zu - %zu] from temporary stream\0" as *const u8
                    as *const ::core::ffi::c_char,
                pos_next,
                pos_start,
            );
            ret = FAILURE as ::core::ffi::c_int;
        }
    }
    inifile_line_free(&raw mut ln);
    return ret;
}
unsafe extern "C" fn inifile_delete_replace_append(
    mut dba: *mut inifile,
    mut key: *const key_type,
    mut value: *const val_type,
    mut append: ::core::ffi::c_int,
    mut found: *mut bool,
) -> ::core::ffi::c_int {
    let mut pos_grp_start: size_t = 0 as size_t;
    let mut pos_grp_next: size_t = 0;
    let mut ini_tmp: *mut inifile = ::core::ptr::null_mut::<inifile>();
    let mut fp_tmp: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut ret: ::core::ffi::c_int = 0;
    inifile_find_group(dba, key, &raw mut pos_grp_start);
    inifile_next_group(dba, key, &raw mut pos_grp_next);
    if php_zend_type_core::value_is_nonzero(append) {
        ret = SUCCESS as ::core::ffi::c_int;
    } else {
        ret = inifile_copy_to(dba, pos_grp_start, pos_grp_next, &raw mut ini_tmp);
    }
    if ret == SUCCESS as ::core::ffi::c_int {
        fp_tmp = _php_stream_temp_create(
            0 as ::core::ffi::c_int,
            (64 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t,
        );
        if php_zend_type_core::ptr_is_absent(fp_tmp.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Could not create temporary stream\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            ret = FAILURE as ::core::ffi::c_int;
        } else {
            _php_stream_seek((*dba).fp, 0 as zend_off_t, 2 as ::core::ffi::c_int);
            if pos_grp_next != _php_stream_tell((*dba).fp) as size_t {
                _php_stream_seek(
                    (*dba).fp,
                    pos_grp_next as zend_off_t,
                    0 as ::core::ffi::c_int,
                );
                if SUCCESS as ::core::ffi::c_int
                    != _php_stream_copy_to_stream_ex(
                        (*dba).fp,
                        fp_tmp,
                        -(1 as ::core::ffi::c_int) as size_t,
                        ::core::ptr::null_mut::<size_t>(),
                    ) as ::core::ffi::c_int
                {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Could not copy remainder to temporary stream\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    ret = FAILURE as ::core::ffi::c_int;
                }
            }
        }
    }
    if ret == SUCCESS as ::core::ffi::c_int {
        if php_zend_type_core::ptr_is_absent(value.is_null()) || php_zend_type_core::ptr_is_present((*key).name.is_null()) && strlen((*key).name) != 0 {
            ret = inifile_truncate(
                dba,
                if php_zend_type_core::value_is_nonzero(append) { pos_grp_next } else { pos_grp_start },
            );
        }
    }
    if ret == SUCCESS as ::core::ffi::c_int {
        if php_zend_type_core::ptr_is_present((*key).name.is_null()) && strlen((*key).name) != 0 {
            if php_zend_type_core::value_is_zero(append) && php_zend_type_core::ptr_is_present(ini_tmp.is_null()) {
                ret = inifile_filter(dba, ini_tmp, key, found);
            }
            if php_zend_type_core::ptr_is_present(value.is_null()) {
                if pos_grp_start == pos_grp_next && php_zend_type_core::ptr_is_present((*key).group.is_null())
                    && strlen((*key).group) != 0
                {
                    _php_stream_printf(
                        (*dba).fp,
                        b"[%s]\n\0" as *const u8 as *const ::core::ffi::c_char,
                        (*key).group,
                    );
                }
                _php_stream_printf(
                    (*dba).fp,
                    b"%s=%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (*key).name,
                    if php_zend_type_core::ptr_is_present((*value).value.is_null()) {
                        (*value).value as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
            }
        }
        if php_zend_type_core::ptr_is_present(fp_tmp.is_null()) && _php_stream_tell(fp_tmp) != 0 {
            _php_stream_seek(fp_tmp, 0 as zend_off_t, 0 as ::core::ffi::c_int);
            _php_stream_seek((*dba).fp, 0 as zend_off_t, 2 as ::core::ffi::c_int);
            if SUCCESS as ::core::ffi::c_int
                != _php_stream_copy_to_stream_ex(
                    fp_tmp,
                    (*dba).fp,
                    -(1 as ::core::ffi::c_int) as size_t,
                    ::core::ptr::null_mut::<size_t>(),
                ) as ::core::ffi::c_int
            {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"Could not copy from temporary stream - ini file truncated\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                ret = FAILURE as ::core::ffi::c_int;
            }
        }
    }
    if php_zend_type_core::ptr_is_present(ini_tmp.is_null()) {
        _php_stream_free((*ini_tmp).fp, PHP_STREAM_FREE_CLOSE);
        inifile_free(ini_tmp, 0 as ::core::ffi::c_int);
    }
    if php_zend_type_core::ptr_is_present(fp_tmp.is_null()) {
        _php_stream_free(fp_tmp, PHP_STREAM_FREE_CLOSE);
    }
    _php_stream_flush((*dba).fp, 0 as ::core::ffi::c_int);
    _php_stream_seek((*dba).fp, 0 as zend_off_t, 0 as ::core::ffi::c_int);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn inifile_delete(
    mut dba: *mut inifile,
    mut key: *const key_type,
) -> ::core::ffi::c_int {
    return inifile_delete_replace_append(
        dba,
        key,
        ::core::ptr::null::<val_type>(),
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<bool>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn inifile_delete_ex(
    mut dba: *mut inifile,
    mut key: *const key_type,
    mut found: *mut bool,
) -> ::core::ffi::c_int {
    return inifile_delete_replace_append(
        dba,
        key,
        ::core::ptr::null::<val_type>(),
        0 as ::core::ffi::c_int,
        found,
    );
}
#[no_mangle]
pub unsafe extern "C" fn inifile_replace(
    mut dba: *mut inifile,
    mut key: *const key_type,
    mut value: *const val_type,
) -> ::core::ffi::c_int {
    return inifile_delete_replace_append(
        dba,
        key,
        value,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<bool>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn inifile_replace_ex(
    mut dba: *mut inifile,
    mut key: *const key_type,
    mut value: *const val_type,
    mut found: *mut bool,
) -> ::core::ffi::c_int {
    return inifile_delete_replace_append(
        dba,
        key,
        value,
        0 as ::core::ffi::c_int,
        found,
    );
}
#[no_mangle]
pub unsafe extern "C" fn inifile_append(
    mut dba: *mut inifile,
    mut key: *const key_type,
    mut value: *const val_type,
) -> ::core::ffi::c_int {
    return inifile_delete_replace_append(
        dba,
        key,
        value,
        1 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<bool>(),
    );
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
