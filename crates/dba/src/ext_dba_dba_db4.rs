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
#[repr(C)]
pub struct __dbc_internal {
    _private: [u8; 0],
}
#[repr(C)]
pub struct __db_locker {
    _private: [u8; 0],
}
#[repr(C)]
pub struct __db_thread_info {
    _private: [u8; 0],
}
#[repr(C)]
pub struct __env {
    _private: [u8; 0],
}
#[repr(C)]
pub struct __channel {
    _private: [u8; 0],
}
#[repr(C)]
pub struct __mpoolfile {
    _private: [u8; 0],
}
#[repr(C)]
pub struct __fh_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct __txn_logrec {
    _private: [u8; 0],
}
#[repr(C)]
pub struct __txn_event {
    _private: [u8; 0],
}
#[repr(C)]
pub struct __db_txnmgr {
    _private: [u8; 0],
}
#[repr(C)]
pub struct __db_foreign_info {
    _private: [u8; 0],
}
#[repr(C)]
pub struct __fname {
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
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn stat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn get_active_function_name() -> *const ::core::ffi::c_char;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn db_create(_: *mut *mut DB, _: *mut DB_ENV, _: u_int32_t) -> ::core::ffi::c_int;
    fn db_strerror(_: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
}
pub type size_t = usize;
pub type __u_int = ::core::ffi::c_uint;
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
pub type __pid_t = ::core::ffi::c_int;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type u_int = __u_int;
pub type pid_t = __pid_t;
pub type ssize_t = isize;
pub type time_t = __time_t;
pub type int32_t = __int32_t;
pub type int64_t = __int64_t;
pub type u_int8_t = __uint8_t;
pub type u_int32_t = __uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
pub type pthread_t = ::core::ffi::c_ulong;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type uintmax_t = u64;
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
pub type dba_mode_t = ::core::ffi::c_uint;
pub const DBA_CREAT: dba_mode_t = 4;
pub const DBA_TRUNC: dba_mode_t = 3;
pub const DBA_WRITER: dba_mode_t = 2;
pub const DBA_READER: dba_mode_t = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dba_lock {
    pub fp: *mut php_stream,
    pub mode: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dba_info {
    pub dbf: *mut ::core::ffi::c_void,
    pub path: *mut zend_string,
    pub mode: dba_mode_t,
    pub fp: *mut php_stream,
    pub fd: ::core::ffi::c_int,
    pub file_permission: ::core::ffi::c_int,
    pub map_size: zend_long,
    pub driver_flags: zend_long,
    pub flags: ::core::ffi::c_int,
    pub hnd: *const dba_handler,
    pub lock: dba_lock,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dba_handler {
    pub name: *const ::core::ffi::c_char,
    pub flags: ::core::ffi::c_int,
    pub open: Option<
        unsafe extern "C" fn(
            *mut dba_info,
            *mut *const ::core::ffi::c_char,
        ) -> zend_result,
    >,
    pub close: Option<unsafe extern "C" fn(*mut dba_info) -> ()>,
    pub fetch: Option<
        unsafe extern "C" fn(
            *mut dba_info,
            *mut zend_string,
            ::core::ffi::c_int,
        ) -> *mut zend_string,
    >,
    pub update: Option<
        unsafe extern "C" fn(
            *mut dba_info,
            *mut zend_string,
            *mut zend_string,
            ::core::ffi::c_int,
        ) -> zend_result,
    >,
    pub exists: Option<
        unsafe extern "C" fn(*mut dba_info, *mut zend_string) -> zend_result,
    >,
    pub delete: Option<
        unsafe extern "C" fn(*mut dba_info, *mut zend_string) -> zend_result,
    >,
    pub firstkey: Option<unsafe extern "C" fn(*mut dba_info) -> *mut zend_string>,
    pub nextkey: Option<unsafe extern "C" fn(*mut dba_info) -> *mut zend_string>,
    pub optimize: Option<unsafe extern "C" fn(*mut dba_info) -> zend_result>,
    pub sync: Option<unsafe extern "C" fn(*mut dba_info) -> zend_result>,
    pub info: Option<
        unsafe extern "C" fn(
            *const dba_handler,
            *mut dba_info,
        ) -> *mut ::core::ffi::c_char,
    >,
}
pub type DB = __db;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db {
    pub pgsize: u_int32_t,
    pub priority: DB_CACHE_PRIORITY,
    pub db_append_recno: Option<
        unsafe extern "C" fn(*mut DB, *mut DBT, db_recno_t) -> ::core::ffi::c_int,
    >,
    pub db_feedback: Option<
        unsafe extern "C" fn(*mut DB, ::core::ffi::c_int, ::core::ffi::c_int) -> (),
    >,
    pub dup_compare: Option<
        unsafe extern "C" fn(*mut DB, *const DBT, *const DBT) -> ::core::ffi::c_int,
    >,
    pub app_private: *mut ::core::ffi::c_void,
    pub dbenv: *mut DB_ENV,
    pub env: *mut ENV,
    pub type_0: DBTYPE,
    pub mpf: *mut DB_MPOOLFILE,
    pub mutex: db_mutex_t,
    pub fname: *mut ::core::ffi::c_char,
    pub dname: *mut ::core::ffi::c_char,
    pub dirname: *const ::core::ffi::c_char,
    pub open_flags: u_int32_t,
    pub fileid: [u_int8_t; 20],
    pub adj_fileid: u_int32_t,
    pub log_filename: *mut FNAME,
    pub meta_pgno: db_pgno_t,
    pub locker: *mut DB_LOCKER,
    pub cur_locker: *mut DB_LOCKER,
    pub cur_txn: *mut DB_TXN,
    pub associate_locker: *mut DB_LOCKER,
    pub handle_lock: DB_LOCK,
    pub timestamp: time_t,
    pub fid_gen: u_int32_t,
    pub my_rskey: DBT,
    pub my_rkey: DBT,
    pub my_rdata: DBT,
    pub saved_open_fhp: *mut DB_FH,
    pub dblistlinks: C2RustUnnamed_27,
    pub free_queue: __cq_fq,
    pub active_queue: __cq_aq,
    pub join_queue: __cq_jq,
    pub s_secondaries: C2RustUnnamed_26,
    pub s_links: C2RustUnnamed_25,
    pub s_refcnt: u_int32_t,
    pub s_callback: Option<
        unsafe extern "C" fn(
            *mut DB,
            *const DBT,
            *const DBT,
            *mut DBT,
        ) -> ::core::ffi::c_int,
    >,
    pub s_primary: *mut DB,
    pub s_assoc_flags: u_int32_t,
    pub f_primaries: C2RustUnnamed_24,
    pub felink: C2RustUnnamed_23,
    pub s_foreign: *mut DB,
    pub api_internal: *mut ::core::ffi::c_void,
    pub bt_internal: *mut ::core::ffi::c_void,
    pub h_internal: *mut ::core::ffi::c_void,
    pub heap_internal: *mut ::core::ffi::c_void,
    pub p_internal: *mut ::core::ffi::c_void,
    pub q_internal: *mut ::core::ffi::c_void,
    pub associate: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut DB_TXN,
            *mut DB,
            Option<
                unsafe extern "C" fn(
                    *mut DB,
                    *const DBT,
                    *const DBT,
                    *mut DBT,
                ) -> ::core::ffi::c_int,
            >,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub associate_foreign: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut DB,
            Option<
                unsafe extern "C" fn(
                    *mut DB,
                    *const DBT,
                    *mut DBT,
                    *const DBT,
                    *mut ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
            >,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub close: Option<unsafe extern "C" fn(*mut DB, u_int32_t) -> ::core::ffi::c_int>,
    pub compact: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut DB_TXN,
            *mut DBT,
            *mut DBT,
            *mut DB_COMPACT,
            u_int32_t,
            *mut DBT,
        ) -> ::core::ffi::c_int,
    >,
    pub cursor: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut DB_TXN,
            *mut *mut DBC,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub del: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut DB_TXN,
            *mut DBT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub err: Option<
        unsafe extern "C" fn(
            *mut DB,
            ::core::ffi::c_int,
            *const ::core::ffi::c_char,
            ...
        ) -> (),
    >,
    pub errx: Option<
        unsafe extern "C" fn(*mut DB, *const ::core::ffi::c_char, ...) -> (),
    >,
    pub exists: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut DB_TXN,
            *mut DBT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub fd: Option<
        unsafe extern "C" fn(*mut DB, *mut ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub get: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut DB_TXN,
            *mut DBT,
            *mut DBT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub get_alloc: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>,
            *mut Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    size_t,
                ) -> *mut ::core::ffi::c_void,
            >,
            *mut Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        ) -> ::core::ffi::c_int,
    >,
    pub get_append_recno: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut Option<
                unsafe extern "C" fn(*mut DB, *mut DBT, db_recno_t) -> ::core::ffi::c_int,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub get_assoc_flags: Option<
        unsafe extern "C" fn(*mut DB, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_bt_compare: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut Option<
                unsafe extern "C" fn(
                    *mut DB,
                    *const DBT,
                    *const DBT,
                ) -> ::core::ffi::c_int,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub get_bt_compress: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut Option<
                unsafe extern "C" fn(
                    *mut DB,
                    *const DBT,
                    *const DBT,
                    *const DBT,
                    *const DBT,
                    *mut DBT,
                ) -> ::core::ffi::c_int,
            >,
            *mut Option<
                unsafe extern "C" fn(
                    *mut DB,
                    *const DBT,
                    *const DBT,
                    *mut DBT,
                    *mut DBT,
                    *mut DBT,
                ) -> ::core::ffi::c_int,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub get_bt_minkey: Option<
        unsafe extern "C" fn(*mut DB, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_bt_prefix: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut Option<unsafe extern "C" fn(*mut DB, *const DBT, *const DBT) -> size_t>,
        ) -> ::core::ffi::c_int,
    >,
    pub get_byteswapped: Option<
        unsafe extern "C" fn(*mut DB, *mut ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub get_cachesize: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut u_int32_t,
            *mut u_int32_t,
            *mut ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub get_create_dir: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub get_dbname: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut *const ::core::ffi::c_char,
            *mut *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub get_dup_compare: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut Option<
                unsafe extern "C" fn(
                    *mut DB,
                    *const DBT,
                    *const DBT,
                ) -> ::core::ffi::c_int,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub get_encrypt_flags: Option<
        unsafe extern "C" fn(*mut DB, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_env: Option<unsafe extern "C" fn(*mut DB) -> *mut DB_ENV>,
    pub get_errcall: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut Option<
                unsafe extern "C" fn(
                    *const DB_ENV,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                ) -> (),
            >,
        ) -> (),
    >,
    pub get_errfile: Option<unsafe extern "C" fn(*mut DB, *mut *mut FILE) -> ()>,
    pub get_errpfx: Option<
        unsafe extern "C" fn(*mut DB, *mut *const ::core::ffi::c_char) -> (),
    >,
    pub get_feedback: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut Option<
                unsafe extern "C" fn(
                    *mut DB,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> (),
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub get_flags: Option<
        unsafe extern "C" fn(*mut DB, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_h_compare: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut Option<
                unsafe extern "C" fn(
                    *mut DB,
                    *const DBT,
                    *const DBT,
                ) -> ::core::ffi::c_int,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub get_h_ffactor: Option<
        unsafe extern "C" fn(*mut DB, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_h_hash: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut Option<
                unsafe extern "C" fn(
                    *mut DB,
                    *const ::core::ffi::c_void,
                    u_int32_t,
                ) -> u_int32_t,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub get_h_nelem: Option<
        unsafe extern "C" fn(*mut DB, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_heapsize: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut u_int32_t,
            *mut u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub get_heap_regionsize: Option<
        unsafe extern "C" fn(*mut DB, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_lk_exclusive: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut ::core::ffi::c_int,
            *mut ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub get_lorder: Option<
        unsafe extern "C" fn(*mut DB, *mut ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub get_mpf: Option<unsafe extern "C" fn(*mut DB) -> *mut DB_MPOOLFILE>,
    pub get_msgcall: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut Option<
                unsafe extern "C" fn(*const DB_ENV, *const ::core::ffi::c_char) -> (),
            >,
        ) -> (),
    >,
    pub get_msgfile: Option<unsafe extern "C" fn(*mut DB, *mut *mut FILE) -> ()>,
    pub get_multiple: Option<unsafe extern "C" fn(*mut DB) -> ::core::ffi::c_int>,
    pub get_open_flags: Option<
        unsafe extern "C" fn(*mut DB, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_pagesize: Option<
        unsafe extern "C" fn(*mut DB, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_partition_callback: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut u_int32_t,
            *mut Option<unsafe extern "C" fn(*mut DB, *mut DBT) -> u_int32_t>,
        ) -> ::core::ffi::c_int,
    >,
    pub get_partition_dirs: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut *mut *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub get_partition_keys: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut u_int32_t,
            *mut *mut DBT,
        ) -> ::core::ffi::c_int,
    >,
    pub get_priority: Option<
        unsafe extern "C" fn(*mut DB, *mut DB_CACHE_PRIORITY) -> ::core::ffi::c_int,
    >,
    pub get_q_extentsize: Option<
        unsafe extern "C" fn(*mut DB, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_re_delim: Option<
        unsafe extern "C" fn(*mut DB, *mut ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub get_re_len: Option<
        unsafe extern "C" fn(*mut DB, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_re_pad: Option<
        unsafe extern "C" fn(*mut DB, *mut ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub get_re_source: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub get_transactional: Option<unsafe extern "C" fn(*mut DB) -> ::core::ffi::c_int>,
    pub get_type: Option<
        unsafe extern "C" fn(*mut DB, *mut DBTYPE) -> ::core::ffi::c_int,
    >,
    pub join: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut *mut DBC,
            *mut *mut DBC,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub key_range: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut DB_TXN,
            *mut DBT,
            *mut DB_KEY_RANGE,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub open: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut DB_TXN,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            DBTYPE,
            u_int32_t,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub pget: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut DB_TXN,
            *mut DBT,
            *mut DBT,
            *mut DBT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub put: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut DB_TXN,
            *mut DBT,
            *mut DBT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub remove: Option<
        unsafe extern "C" fn(
            *mut DB,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub rename: Option<
        unsafe extern "C" fn(
            *mut DB,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub set_alloc: Option<
        unsafe extern "C" fn(
            *mut DB,
            Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>,
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    size_t,
                ) -> *mut ::core::ffi::c_void,
            >,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        ) -> ::core::ffi::c_int,
    >,
    pub set_append_recno: Option<
        unsafe extern "C" fn(
            *mut DB,
            Option<
                unsafe extern "C" fn(*mut DB, *mut DBT, db_recno_t) -> ::core::ffi::c_int,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub set_bt_compare: Option<
        unsafe extern "C" fn(
            *mut DB,
            Option<
                unsafe extern "C" fn(
                    *mut DB,
                    *const DBT,
                    *const DBT,
                ) -> ::core::ffi::c_int,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub set_bt_compress: Option<
        unsafe extern "C" fn(
            *mut DB,
            Option<
                unsafe extern "C" fn(
                    *mut DB,
                    *const DBT,
                    *const DBT,
                    *const DBT,
                    *const DBT,
                    *mut DBT,
                ) -> ::core::ffi::c_int,
            >,
            Option<
                unsafe extern "C" fn(
                    *mut DB,
                    *const DBT,
                    *const DBT,
                    *mut DBT,
                    *mut DBT,
                    *mut DBT,
                ) -> ::core::ffi::c_int,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub set_bt_minkey: Option<
        unsafe extern "C" fn(*mut DB, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_bt_prefix: Option<
        unsafe extern "C" fn(
            *mut DB,
            Option<unsafe extern "C" fn(*mut DB, *const DBT, *const DBT) -> size_t>,
        ) -> ::core::ffi::c_int,
    >,
    pub set_cachesize: Option<
        unsafe extern "C" fn(
            *mut DB,
            u_int32_t,
            u_int32_t,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub set_create_dir: Option<
        unsafe extern "C" fn(*mut DB, *const ::core::ffi::c_char) -> ::core::ffi::c_int,
    >,
    pub set_dup_compare: Option<
        unsafe extern "C" fn(
            *mut DB,
            Option<
                unsafe extern "C" fn(
                    *mut DB,
                    *const DBT,
                    *const DBT,
                ) -> ::core::ffi::c_int,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub set_encrypt: Option<
        unsafe extern "C" fn(
            *mut DB,
            *const ::core::ffi::c_char,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub set_errcall: Option<
        unsafe extern "C" fn(
            *mut DB,
            Option<
                unsafe extern "C" fn(
                    *const DB_ENV,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                ) -> (),
            >,
        ) -> (),
    >,
    pub set_errfile: Option<unsafe extern "C" fn(*mut DB, *mut FILE) -> ()>,
    pub set_errpfx: Option<
        unsafe extern "C" fn(*mut DB, *const ::core::ffi::c_char) -> (),
    >,
    pub set_feedback: Option<
        unsafe extern "C" fn(
            *mut DB,
            Option<
                unsafe extern "C" fn(
                    *mut DB,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> (),
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub set_flags: Option<
        unsafe extern "C" fn(*mut DB, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_h_compare: Option<
        unsafe extern "C" fn(
            *mut DB,
            Option<
                unsafe extern "C" fn(
                    *mut DB,
                    *const DBT,
                    *const DBT,
                ) -> ::core::ffi::c_int,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub set_h_ffactor: Option<
        unsafe extern "C" fn(*mut DB, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_h_hash: Option<
        unsafe extern "C" fn(
            *mut DB,
            Option<
                unsafe extern "C" fn(
                    *mut DB,
                    *const ::core::ffi::c_void,
                    u_int32_t,
                ) -> u_int32_t,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub set_h_nelem: Option<
        unsafe extern "C" fn(*mut DB, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_heapsize: Option<
        unsafe extern "C" fn(
            *mut DB,
            u_int32_t,
            u_int32_t,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub set_heap_regionsize: Option<
        unsafe extern "C" fn(*mut DB, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_lk_exclusive: Option<
        unsafe extern "C" fn(*mut DB, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub set_lorder: Option<
        unsafe extern "C" fn(*mut DB, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub set_msgcall: Option<
        unsafe extern "C" fn(
            *mut DB,
            Option<unsafe extern "C" fn(*const DB_ENV, *const ::core::ffi::c_char) -> ()>,
        ) -> (),
    >,
    pub set_msgfile: Option<unsafe extern "C" fn(*mut DB, *mut FILE) -> ()>,
    pub set_pagesize: Option<
        unsafe extern "C" fn(*mut DB, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_paniccall: Option<
        unsafe extern "C" fn(
            *mut DB,
            Option<unsafe extern "C" fn(*mut DB_ENV, ::core::ffi::c_int) -> ()>,
        ) -> ::core::ffi::c_int,
    >,
    pub set_partition: Option<
        unsafe extern "C" fn(
            *mut DB,
            u_int32_t,
            *mut DBT,
            Option<unsafe extern "C" fn(*mut DB, *mut DBT) -> u_int32_t>,
        ) -> ::core::ffi::c_int,
    >,
    pub set_partition_dirs: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub set_priority: Option<
        unsafe extern "C" fn(*mut DB, DB_CACHE_PRIORITY) -> ::core::ffi::c_int,
    >,
    pub set_q_extentsize: Option<
        unsafe extern "C" fn(*mut DB, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_re_delim: Option<
        unsafe extern "C" fn(*mut DB, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub set_re_len: Option<
        unsafe extern "C" fn(*mut DB, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_re_pad: Option<
        unsafe extern "C" fn(*mut DB, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub set_re_source: Option<
        unsafe extern "C" fn(*mut DB, *const ::core::ffi::c_char) -> ::core::ffi::c_int,
    >,
    pub sort_multiple: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut DBT,
            *mut DBT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub stat: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut DB_TXN,
            *mut ::core::ffi::c_void,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub stat_print: Option<
        unsafe extern "C" fn(*mut DB, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub sync: Option<unsafe extern "C" fn(*mut DB, u_int32_t) -> ::core::ffi::c_int>,
    pub truncate: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut DB_TXN,
            *mut u_int32_t,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub upgrade: Option<
        unsafe extern "C" fn(
            *mut DB,
            *const ::core::ffi::c_char,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub verify: Option<
        unsafe extern "C" fn(
            *mut DB,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            *mut FILE,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub dump: Option<
        unsafe extern "C" fn(
            *mut DB,
            *const ::core::ffi::c_char,
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
            >,
            *mut ::core::ffi::c_void,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub db_am_remove: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut DB_THREAD_INFO,
            *mut DB_TXN,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub db_am_rename: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut DB_THREAD_INFO,
            *mut DB_TXN,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub stored_get: Option<
        unsafe extern "C" fn(
            *mut DB,
            *mut DB_TXN,
            *mut DBT,
            *mut DBT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub stored_close: Option<
        unsafe extern "C" fn(*mut DB, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub alt_close: Option<
        unsafe extern "C" fn(*mut DB, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub am_ok: u_int32_t,
    pub preserve_fid: ::core::ffi::c_int,
    pub orig_flags: u_int32_t,
    pub flags: u_int32_t,
    pub orig_flags2: u_int32_t,
    pub flags2: u_int32_t,
}
pub type DBT = __db_dbt;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_dbt {
    pub data: *mut ::core::ffi::c_void,
    pub size: u_int32_t,
    pub ulen: u_int32_t,
    pub dlen: u_int32_t,
    pub doff: u_int32_t,
    pub app_data: *mut ::core::ffi::c_void,
    pub flags: u_int32_t,
}
pub type DB_TXN = __db_txn;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_txn {
    pub mgrp: *mut DB_TXNMGR,
    pub parent: *mut DB_TXN,
    pub thread_info: *mut DB_THREAD_INFO,
    pub txnid: u_int32_t,
    pub name: *mut ::core::ffi::c_char,
    pub locker: *mut DB_LOCKER,
    pub td: *mut ::core::ffi::c_void,
    pub lock_timeout: db_timeout_t,
    pub txn_list: *mut ::core::ffi::c_void,
    pub links: C2RustUnnamed_22,
    pub xa_links: C2RustUnnamed_21,
    pub kids: __kids,
    pub events: C2RustUnnamed_20,
    pub logs: C2RustUnnamed_19,
    pub klinks: C2RustUnnamed_18,
    pub my_cursors: __my_cursors,
    pub femfs: __femfs,
    pub token_buffer: *mut DB_TXN_TOKEN,
    pub api_internal: *mut ::core::ffi::c_void,
    pub xml_internal: *mut ::core::ffi::c_void,
    pub cursors: u_int32_t,
    pub abort: Option<unsafe extern "C" fn(*mut DB_TXN) -> ::core::ffi::c_int>,
    pub commit: Option<
        unsafe extern "C" fn(*mut DB_TXN, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub discard: Option<
        unsafe extern "C" fn(*mut DB_TXN, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_name: Option<
        unsafe extern "C" fn(
            *mut DB_TXN,
            *mut *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub get_priority: Option<
        unsafe extern "C" fn(*mut DB_TXN, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub id: Option<unsafe extern "C" fn(*mut DB_TXN) -> u_int32_t>,
    pub prepare: Option<
        unsafe extern "C" fn(*mut DB_TXN, *mut u_int8_t) -> ::core::ffi::c_int,
    >,
    pub set_commit_token: Option<
        unsafe extern "C" fn(*mut DB_TXN, *mut DB_TXN_TOKEN) -> ::core::ffi::c_int,
    >,
    pub set_name: Option<
        unsafe extern "C" fn(
            *mut DB_TXN,
            *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub set_priority: Option<
        unsafe extern "C" fn(*mut DB_TXN, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_timeout: Option<
        unsafe extern "C" fn(*mut DB_TXN, db_timeout_t, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_txn_lsnp: Option<
        unsafe extern "C" fn(*mut DB_TXN, *mut *mut DB_LSN, *mut *mut DB_LSN) -> (),
    >,
    pub xa_thr_status: u_int32_t,
    pub flags: u_int32_t,
}
pub type DB_LSN = __db_lsn;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_lsn {
    pub file: u_int32_t,
    pub offset: u_int32_t,
}
pub type db_timeout_t = u_int32_t;
pub type DB_TXN_TOKEN = __db_txn_token;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_txn_token {
    pub buf: [u_int8_t; 20],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __femfs {
    pub tqh_first: *mut DB,
    pub tqh_last: *mut *mut DB,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __my_cursors {
    pub tqh_first: *mut __dbc,
    pub tqh_last: *mut *mut __dbc,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __dbc {
    pub dbp: *mut DB,
    pub dbenv: *mut DB_ENV,
    pub env: *mut ENV,
    pub thread_info: *mut DB_THREAD_INFO,
    pub txn: *mut DB_TXN,
    pub priority: DB_CACHE_PRIORITY,
    pub links: C2RustUnnamed_16,
    pub txn_cursors: C2RustUnnamed_15,
    pub rskey: *mut DBT,
    pub rkey: *mut DBT,
    pub rdata: *mut DBT,
    pub my_rskey: DBT,
    pub my_rkey: DBT,
    pub my_rdata: DBT,
    pub lref: *mut DB_LOCKER,
    pub locker: *mut DB_LOCKER,
    pub lock_dbt: DBT,
    pub lock: DB_LOCK_ILOCK,
    pub mylock: DB_LOCK,
    pub dbtype: DBTYPE,
    pub internal: *mut DBC_INTERNAL,
    pub close: Option<unsafe extern "C" fn(*mut DBC) -> ::core::ffi::c_int>,
    pub cmp: Option<
        unsafe extern "C" fn(
            *mut DBC,
            *mut DBC,
            *mut ::core::ffi::c_int,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub count: Option<
        unsafe extern "C" fn(*mut DBC, *mut db_recno_t, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub del: Option<unsafe extern "C" fn(*mut DBC, u_int32_t) -> ::core::ffi::c_int>,
    pub dup: Option<
        unsafe extern "C" fn(*mut DBC, *mut *mut DBC, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get: Option<
        unsafe extern "C" fn(
            *mut DBC,
            *mut DBT,
            *mut DBT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub get_priority: Option<
        unsafe extern "C" fn(*mut DBC, *mut DB_CACHE_PRIORITY) -> ::core::ffi::c_int,
    >,
    pub pget: Option<
        unsafe extern "C" fn(
            *mut DBC,
            *mut DBT,
            *mut DBT,
            *mut DBT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub put: Option<
        unsafe extern "C" fn(
            *mut DBC,
            *mut DBT,
            *mut DBT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub set_priority: Option<
        unsafe extern "C" fn(*mut DBC, DB_CACHE_PRIORITY) -> ::core::ffi::c_int,
    >,
    pub c_close: Option<unsafe extern "C" fn(*mut DBC) -> ::core::ffi::c_int>,
    pub c_count: Option<
        unsafe extern "C" fn(*mut DBC, *mut db_recno_t, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub c_del: Option<unsafe extern "C" fn(*mut DBC, u_int32_t) -> ::core::ffi::c_int>,
    pub c_dup: Option<
        unsafe extern "C" fn(*mut DBC, *mut *mut DBC, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub c_get: Option<
        unsafe extern "C" fn(
            *mut DBC,
            *mut DBT,
            *mut DBT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub c_pget: Option<
        unsafe extern "C" fn(
            *mut DBC,
            *mut DBT,
            *mut DBT,
            *mut DBT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub c_put: Option<
        unsafe extern "C" fn(
            *mut DBC,
            *mut DBT,
            *mut DBT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub am_bulk: Option<
        unsafe extern "C" fn(*mut DBC, *mut DBT, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub am_close: Option<
        unsafe extern "C" fn(
            *mut DBC,
            db_pgno_t,
            *mut ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub am_del: Option<unsafe extern "C" fn(*mut DBC, u_int32_t) -> ::core::ffi::c_int>,
    pub am_destroy: Option<unsafe extern "C" fn(*mut DBC) -> ::core::ffi::c_int>,
    pub am_get: Option<
        unsafe extern "C" fn(
            *mut DBC,
            *mut DBT,
            *mut DBT,
            u_int32_t,
            *mut db_pgno_t,
        ) -> ::core::ffi::c_int,
    >,
    pub am_put: Option<
        unsafe extern "C" fn(
            *mut DBC,
            *mut DBT,
            *mut DBT,
            u_int32_t,
            *mut db_pgno_t,
        ) -> ::core::ffi::c_int,
    >,
    pub am_writelock: Option<unsafe extern "C" fn(*mut DBC) -> ::core::ffi::c_int>,
    pub flags: u_int32_t,
}
pub type DBC = __dbc;
pub type db_pgno_t = u_int32_t;
pub type db_recno_t = u_int32_t;
pub type DB_CACHE_PRIORITY = ::core::ffi::c_uint;
pub const DB_PRIORITY_VERY_HIGH: DB_CACHE_PRIORITY = 5;
pub const DB_PRIORITY_HIGH: DB_CACHE_PRIORITY = 4;
pub const DB_PRIORITY_DEFAULT: DB_CACHE_PRIORITY = 3;
pub const DB_PRIORITY_LOW: DB_CACHE_PRIORITY = 2;
pub const DB_PRIORITY_VERY_LOW: DB_CACHE_PRIORITY = 1;
pub const DB_PRIORITY_UNCHANGED: DB_CACHE_PRIORITY = 0;
pub type DBC_INTERNAL = __dbc_internal;
pub type DBTYPE = ::core::ffi::c_uint;
pub const DB_UNKNOWN: DBTYPE = 5;
pub const DB_QUEUE: DBTYPE = 4;
pub const DB_RECNO: DBTYPE = 3;
pub const DB_HEAP: DBTYPE = 6;
pub const DB_HASH: DBTYPE = 2;
pub const DB_BTREE: DBTYPE = 1;
pub type DB_LOCK = __db_lock_u;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_lock_u {
    pub off: roff_t,
    pub ndx: u_int32_t,
    pub gen: u_int32_t,
    pub mode: db_lockmode_t,
}
pub type db_lockmode_t = ::core::ffi::c_uint;
pub const DB_LOCK_WWRITE: db_lockmode_t = 8;
pub const DB_LOCK_READ_UNCOMMITTED: db_lockmode_t = 7;
pub const DB_LOCK_IWR: db_lockmode_t = 6;
pub const DB_LOCK_IREAD: db_lockmode_t = 5;
pub const DB_LOCK_IWRITE: db_lockmode_t = 4;
pub const DB_LOCK_WAIT: db_lockmode_t = 3;
pub const DB_LOCK_WRITE: db_lockmode_t = 2;
pub const DB_LOCK_READ: db_lockmode_t = 1;
pub const DB_LOCK_NG: db_lockmode_t = 0;
pub type roff_t = db_size_t;
pub type db_size_t = size_t;
pub type DB_LOCK_ILOCK = __db_ilock;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_ilock {
    pub pgno: db_pgno_t,
    pub fileid: [u_int8_t; 20],
    pub type_0: u_int32_t,
}
pub type DB_LOCKER = __db_locker;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub tqe_next: *mut DBC,
    pub tqe_prev: *mut *mut DBC,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub tqe_next: *mut DBC,
    pub tqe_prev: *mut *mut DBC,
}
pub type DB_THREAD_INFO = __db_thread_info;
pub type ENV = __env;
pub type DB_ENV = __db_env;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_env {
    pub env: *mut ENV,
    pub mtx_db_env: db_mutex_t,
    pub db_errcall: Option<
        unsafe extern "C" fn(
            *const DB_ENV,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
        ) -> (),
    >,
    pub db_errfile: *mut FILE,
    pub db_errpfx: *const ::core::ffi::c_char,
    pub db_msgcall: Option<
        unsafe extern "C" fn(*const DB_ENV, *const ::core::ffi::c_char) -> (),
    >,
    pub db_msgfile: *mut FILE,
    pub app_dispatch: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut DBT,
            *mut DB_LSN,
            db_recops,
        ) -> ::core::ffi::c_int,
    >,
    pub db_event_func: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t, *mut ::core::ffi::c_void) -> (),
    >,
    pub db_feedback: Option<
        unsafe extern "C" fn(*mut DB_ENV, ::core::ffi::c_int, ::core::ffi::c_int) -> (),
    >,
    pub db_free: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub db_paniccall: Option<
        unsafe extern "C" fn(*mut DB_ENV, ::core::ffi::c_int) -> (),
    >,
    pub db_malloc: Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>,
    pub db_realloc: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            size_t,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub is_alive: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            pid_t,
            db_threadid_t,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub thread_id: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut pid_t, *mut db_threadid_t) -> (),
    >,
    pub thread_id_string: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            pid_t,
            db_threadid_t,
            *mut ::core::ffi::c_char,
        ) -> *mut ::core::ffi::c_char,
    >,
    pub db_log_dir: *mut ::core::ffi::c_char,
    pub db_md_dir: *mut ::core::ffi::c_char,
    pub db_tmp_dir: *mut ::core::ffi::c_char,
    pub db_create_dir: *mut ::core::ffi::c_char,
    pub db_data_dir: *mut *mut ::core::ffi::c_char,
    pub data_cnt: ::core::ffi::c_int,
    pub data_next: ::core::ffi::c_int,
    pub intermediate_dir_mode: *mut ::core::ffi::c_char,
    pub shm_key: ::core::ffi::c_long,
    pub passwd: *mut ::core::ffi::c_char,
    pub passwd_len: size_t,
    pub app_private: *mut ::core::ffi::c_void,
    pub api1_internal: *mut ::core::ffi::c_void,
    pub api2_internal: *mut ::core::ffi::c_void,
    pub verbose: u_int32_t,
    pub mutex_align: u_int32_t,
    pub mutex_cnt: u_int32_t,
    pub mutex_inc: u_int32_t,
    pub mutex_max: u_int32_t,
    pub mutex_tas_spins: u_int32_t,
    pub lk_conflicts: *mut u_int8_t,
    pub lk_modes: ::core::ffi::c_int,
    pub lk_detect: u_int32_t,
    pub lk_max: u_int32_t,
    pub lk_max_lockers: u_int32_t,
    pub lk_max_objects: u_int32_t,
    pub lk_init: u_int32_t,
    pub lk_init_lockers: u_int32_t,
    pub lk_init_objects: u_int32_t,
    pub lk_partitions: u_int32_t,
    pub lk_timeout: db_timeout_t,
    pub locker_t_size: u_int32_t,
    pub object_t_size: u_int32_t,
    pub lg_bsize: u_int32_t,
    pub lg_fileid_init: u_int32_t,
    pub lg_filemode: ::core::ffi::c_int,
    pub lg_regionmax: u_int32_t,
    pub lg_size: u_int32_t,
    pub lg_flags: u_int32_t,
    pub mp_gbytes: u_int32_t,
    pub mp_bytes: u_int32_t,
    pub mp_max_gbytes: u_int32_t,
    pub mp_max_bytes: u_int32_t,
    pub mp_mmapsize: size_t,
    pub mp_maxopenfd: ::core::ffi::c_int,
    pub mp_maxwrite: ::core::ffi::c_int,
    pub mp_ncache: u_int,
    pub mp_pagesize: u_int32_t,
    pub mp_tablesize: u_int32_t,
    pub mp_mtxcount: u_int32_t,
    pub mp_maxwrite_sleep: db_timeout_t,
    pub tx_init: u_int32_t,
    pub tx_max: u_int32_t,
    pub tx_timestamp: time_t,
    pub tx_timeout: db_timeout_t,
    pub thr_init: u_int32_t,
    pub thr_max: u_int32_t,
    pub memory_max: roff_t,
    pub registry: *mut DB_FH,
    pub registry_off: u_int32_t,
    pub envreg_timeout: db_timeout_t,
    pub flags: u_int32_t,
    pub add_data_dir: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub backup: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *const ::core::ffi::c_char,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub cdsgroup_begin: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut *mut DB_TXN) -> ::core::ffi::c_int,
    >,
    pub close: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub dbbackup: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub dbremove: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut DB_TXN,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub dbrename: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut DB_TXN,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub err: Option<
        unsafe extern "C" fn(
            *const DB_ENV,
            ::core::ffi::c_int,
            *const ::core::ffi::c_char,
            ...
        ) -> (),
    >,
    pub errx: Option<
        unsafe extern "C" fn(*const DB_ENV, *const ::core::ffi::c_char, ...) -> (),
    >,
    pub failchk: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub fileid_reset: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *const ::core::ffi::c_char,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub get_alloc: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>,
            *mut Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    size_t,
                ) -> *mut ::core::ffi::c_void,
            >,
            *mut Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        ) -> ::core::ffi::c_int,
    >,
    pub get_app_dispatch: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut Option<
                unsafe extern "C" fn(
                    *mut DB_ENV,
                    *mut DBT,
                    *mut DB_LSN,
                    db_recops,
                ) -> ::core::ffi::c_int,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub get_cache_max: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut u_int32_t,
            *mut u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub get_cachesize: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut u_int32_t,
            *mut u_int32_t,
            *mut ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub get_create_dir: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub get_data_dirs: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut *mut *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub get_data_len: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_backup_callbacks: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut Option<
                unsafe extern "C" fn(
                    *mut DB_ENV,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                    *mut *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
            >,
            *mut Option<
                unsafe extern "C" fn(
                    *mut DB_ENV,
                    u_int32_t,
                    u_int32_t,
                    u_int32_t,
                    *mut u_int8_t,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
            >,
            *mut Option<
                unsafe extern "C" fn(
                    *mut DB_ENV,
                    *const ::core::ffi::c_char,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub get_backup_config: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            DB_BACKUP_CONFIG,
            *mut u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub get_encrypt_flags: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_errcall: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut Option<
                unsafe extern "C" fn(
                    *const DB_ENV,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                ) -> (),
            >,
        ) -> (),
    >,
    pub get_errfile: Option<unsafe extern "C" fn(*mut DB_ENV, *mut *mut FILE) -> ()>,
    pub get_errpfx: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut *const ::core::ffi::c_char) -> (),
    >,
    pub get_flags: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_feedback: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut Option<
                unsafe extern "C" fn(
                    *mut DB_ENV,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> (),
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub get_home: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub get_intermediate_dir_mode: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub get_isalive: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut Option<
                unsafe extern "C" fn(
                    *mut DB_ENV,
                    pid_t,
                    db_threadid_t,
                    u_int32_t,
                ) -> ::core::ffi::c_int,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub get_lg_bsize: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_lg_dir: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub get_lg_filemode: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub get_lg_max: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_lg_regionmax: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_lk_conflicts: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut *const u_int8_t,
            *mut ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub get_lk_detect: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_lk_max_lockers: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_lk_max_locks: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_lk_max_objects: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_lk_partitions: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_lk_priority: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            u_int32_t,
            *mut u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub get_lk_tablesize: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_memory_init: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            DB_MEM_CONFIG,
            *mut u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub get_memory_max: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut u_int32_t,
            *mut u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub get_metadata_dir: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub get_mp_max_openfd: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub get_mp_max_write: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut ::core::ffi::c_int,
            *mut db_timeout_t,
        ) -> ::core::ffi::c_int,
    >,
    pub get_mp_mmapsize: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut size_t) -> ::core::ffi::c_int,
    >,
    pub get_mp_mtxcount: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_mp_pagesize: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_mp_tablesize: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_msgcall: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut Option<
                unsafe extern "C" fn(*const DB_ENV, *const ::core::ffi::c_char) -> (),
            >,
        ) -> (),
    >,
    pub get_msgfile: Option<unsafe extern "C" fn(*mut DB_ENV, *mut *mut FILE) -> ()>,
    pub get_open_flags: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_shm_key: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut ::core::ffi::c_long) -> ::core::ffi::c_int,
    >,
    pub get_thread_count: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_thread_id_fn: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut Option<
                unsafe extern "C" fn(*mut DB_ENV, *mut pid_t, *mut db_threadid_t) -> (),
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub get_thread_id_string_fn: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut Option<
                unsafe extern "C" fn(
                    *mut DB_ENV,
                    pid_t,
                    db_threadid_t,
                    *mut ::core::ffi::c_char,
                ) -> *mut ::core::ffi::c_char,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub get_timeout: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut db_timeout_t,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub get_tmp_dir: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub get_tx_max: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_tx_timestamp: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut time_t) -> ::core::ffi::c_int,
    >,
    pub get_verbose: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            u_int32_t,
            *mut ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub is_bigendian: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub lock_detect: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            u_int32_t,
            u_int32_t,
            *mut ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub lock_get: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            u_int32_t,
            u_int32_t,
            *mut DBT,
            db_lockmode_t,
            *mut DB_LOCK,
        ) -> ::core::ffi::c_int,
    >,
    pub lock_id: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub lock_id_free: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub lock_put: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut DB_LOCK) -> ::core::ffi::c_int,
    >,
    pub lock_stat: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut *mut DB_LOCK_STAT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub lock_stat_print: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub lock_vec: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            u_int32_t,
            u_int32_t,
            *mut DB_LOCKREQ,
            ::core::ffi::c_int,
            *mut *mut DB_LOCKREQ,
        ) -> ::core::ffi::c_int,
    >,
    pub log_archive: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut *mut *mut ::core::ffi::c_char,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub log_cursor: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut *mut DB_LOGC,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub log_file: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *const DB_LSN,
            *mut ::core::ffi::c_char,
            size_t,
        ) -> ::core::ffi::c_int,
    >,
    pub log_flush: Option<
        unsafe extern "C" fn(*mut DB_ENV, *const DB_LSN) -> ::core::ffi::c_int,
    >,
    pub log_get_config: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            u_int32_t,
            *mut ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub log_printf: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut DB_TXN,
            *const ::core::ffi::c_char,
            ...
        ) -> ::core::ffi::c_int,
    >,
    pub log_put: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut DB_LSN,
            *const DBT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub log_put_record: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut DB,
            *mut DB_TXN,
            *mut DB_LSN,
            u_int32_t,
            u_int32_t,
            u_int32_t,
            u_int32_t,
            *const DB_LOG_RECSPEC,
            ...
        ) -> ::core::ffi::c_int,
    >,
    pub log_read_record: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut *mut DB,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            *const DB_LOG_RECSPEC,
            u_int32_t,
            *mut *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
    pub log_set_config: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            u_int32_t,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub log_stat: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut *mut DB_LOG_STAT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub log_stat_print: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub log_verify: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *const DB_LOG_VERIFY_CONFIG,
        ) -> ::core::ffi::c_int,
    >,
    pub lsn_reset: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *const ::core::ffi::c_char,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub memp_fcreate: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut *mut DB_MPOOLFILE,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub memp_register: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            ::core::ffi::c_int,
            Option<
                unsafe extern "C" fn(
                    *mut DB_ENV,
                    db_pgno_t,
                    *mut ::core::ffi::c_void,
                    *mut DBT,
                ) -> ::core::ffi::c_int,
            >,
            Option<
                unsafe extern "C" fn(
                    *mut DB_ENV,
                    db_pgno_t,
                    *mut ::core::ffi::c_void,
                    *mut DBT,
                ) -> ::core::ffi::c_int,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub memp_stat: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut *mut DB_MPOOL_STAT,
            *mut *mut *mut DB_MPOOL_FSTAT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub memp_stat_print: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub memp_sync: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut DB_LSN) -> ::core::ffi::c_int,
    >,
    pub memp_trickle: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub mutex_alloc: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            u_int32_t,
            *mut db_mutex_t,
        ) -> ::core::ffi::c_int,
    >,
    pub mutex_free: Option<
        unsafe extern "C" fn(*mut DB_ENV, db_mutex_t) -> ::core::ffi::c_int,
    >,
    pub mutex_get_align: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub mutex_get_increment: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub mutex_get_init: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub mutex_get_max: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub mutex_get_tas_spins: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub mutex_lock: Option<
        unsafe extern "C" fn(*mut DB_ENV, db_mutex_t) -> ::core::ffi::c_int,
    >,
    pub mutex_set_align: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub mutex_set_increment: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub mutex_set_init: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub mutex_set_max: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub mutex_set_tas_spins: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub mutex_stat: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut *mut DB_MUTEX_STAT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub mutex_stat_print: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub mutex_unlock: Option<
        unsafe extern "C" fn(*mut DB_ENV, db_mutex_t) -> ::core::ffi::c_int,
    >,
    pub open: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *const ::core::ffi::c_char,
            u_int32_t,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub remove: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *const ::core::ffi::c_char,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub rep_elect: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            u_int32_t,
            u_int32_t,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub rep_flush: Option<unsafe extern "C" fn(*mut DB_ENV) -> ::core::ffi::c_int>,
    pub rep_get_clockskew: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut u_int32_t,
            *mut u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub rep_get_config: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            u_int32_t,
            *mut ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub rep_get_limit: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut u_int32_t,
            *mut u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub rep_get_nsites: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub rep_get_priority: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub rep_get_request: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut u_int32_t,
            *mut u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub rep_get_timeout: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            ::core::ffi::c_int,
            *mut u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub rep_process_message: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut DBT,
            *mut DBT,
            ::core::ffi::c_int,
            *mut DB_LSN,
        ) -> ::core::ffi::c_int,
    >,
    pub rep_set_clockskew: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub rep_set_config: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            u_int32_t,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub rep_set_limit: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub rep_set_nsites: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub rep_set_priority: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub rep_set_request: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub rep_set_timeout: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            ::core::ffi::c_int,
            db_timeout_t,
        ) -> ::core::ffi::c_int,
    >,
    pub rep_set_transport: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            ::core::ffi::c_int,
            Option<
                unsafe extern "C" fn(
                    *mut DB_ENV,
                    *const DBT,
                    *const DBT,
                    *const DB_LSN,
                    ::core::ffi::c_int,
                    u_int32_t,
                ) -> ::core::ffi::c_int,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub rep_start: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut DBT, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub rep_stat: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut *mut DB_REP_STAT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub rep_stat_print: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub rep_sync: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub repmgr_channel: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            ::core::ffi::c_int,
            *mut *mut DB_CHANNEL,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub repmgr_get_ack_policy: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub repmgr_local_site: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut *mut DB_SITE) -> ::core::ffi::c_int,
    >,
    pub repmgr_msg_dispatch: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            Option<
                unsafe extern "C" fn(
                    *mut DB_ENV,
                    *mut DB_CHANNEL,
                    *mut DBT,
                    u_int32_t,
                    u_int32_t,
                ) -> (),
            >,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub repmgr_set_ack_policy: Option<
        unsafe extern "C" fn(*mut DB_ENV, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub repmgr_site: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *const ::core::ffi::c_char,
            u_int,
            *mut *mut DB_SITE,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub repmgr_site_by_eid: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            ::core::ffi::c_int,
            *mut *mut DB_SITE,
        ) -> ::core::ffi::c_int,
    >,
    pub repmgr_site_list: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut u_int,
            *mut *mut DB_REPMGR_SITE,
        ) -> ::core::ffi::c_int,
    >,
    pub repmgr_start: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            ::core::ffi::c_int,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub repmgr_stat: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut *mut DB_REPMGR_STAT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub repmgr_stat_print: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_alloc: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>,
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    size_t,
                ) -> *mut ::core::ffi::c_void,
            >,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        ) -> ::core::ffi::c_int,
    >,
    pub set_app_dispatch: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            Option<
                unsafe extern "C" fn(
                    *mut DB_ENV,
                    *mut DBT,
                    *mut DB_LSN,
                    db_recops,
                ) -> ::core::ffi::c_int,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub set_cache_max: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_cachesize: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            u_int32_t,
            u_int32_t,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub set_create_dir: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub set_data_dir: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub set_data_len: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_backup_callbacks: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            Option<
                unsafe extern "C" fn(
                    *mut DB_ENV,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                    *mut *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
            >,
            Option<
                unsafe extern "C" fn(
                    *mut DB_ENV,
                    u_int32_t,
                    u_int32_t,
                    u_int32_t,
                    *mut u_int8_t,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
            >,
            Option<
                unsafe extern "C" fn(
                    *mut DB_ENV,
                    *const ::core::ffi::c_char,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub set_backup_config: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            DB_BACKUP_CONFIG,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub set_encrypt: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *const ::core::ffi::c_char,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub set_errcall: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            Option<
                unsafe extern "C" fn(
                    *const DB_ENV,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                ) -> (),
            >,
        ) -> (),
    >,
    pub set_errfile: Option<unsafe extern "C" fn(*mut DB_ENV, *mut FILE) -> ()>,
    pub set_errpfx: Option<
        unsafe extern "C" fn(*mut DB_ENV, *const ::core::ffi::c_char) -> (),
    >,
    pub set_event_notify: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            Option<
                unsafe extern "C" fn(
                    *mut DB_ENV,
                    u_int32_t,
                    *mut ::core::ffi::c_void,
                ) -> (),
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub set_feedback: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            Option<
                unsafe extern "C" fn(
                    *mut DB_ENV,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> (),
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub set_flags: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            u_int32_t,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub set_intermediate_dir_mode: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub set_isalive: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            Option<
                unsafe extern "C" fn(
                    *mut DB_ENV,
                    pid_t,
                    db_threadid_t,
                    u_int32_t,
                ) -> ::core::ffi::c_int,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub set_lg_bsize: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_lg_dir: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub set_lg_filemode: Option<
        unsafe extern "C" fn(*mut DB_ENV, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub set_lg_max: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_lg_regionmax: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_lk_conflicts: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut u_int8_t,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub set_lk_detect: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_lk_max_lockers: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_lk_max_locks: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_lk_max_objects: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_lk_partitions: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_lk_priority: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_lk_tablesize: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_memory_init: Option<
        unsafe extern "C" fn(*mut DB_ENV, DB_MEM_CONFIG, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_memory_max: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_metadata_dir: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub set_mp_max_openfd: Option<
        unsafe extern "C" fn(*mut DB_ENV, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub set_mp_max_write: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            ::core::ffi::c_int,
            db_timeout_t,
        ) -> ::core::ffi::c_int,
    >,
    pub set_mp_mmapsize: Option<
        unsafe extern "C" fn(*mut DB_ENV, size_t) -> ::core::ffi::c_int,
    >,
    pub set_mp_mtxcount: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_mp_pagesize: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_mp_tablesize: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_msgcall: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            Option<unsafe extern "C" fn(*const DB_ENV, *const ::core::ffi::c_char) -> ()>,
        ) -> (),
    >,
    pub set_msgfile: Option<unsafe extern "C" fn(*mut DB_ENV, *mut FILE) -> ()>,
    pub set_paniccall: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            Option<unsafe extern "C" fn(*mut DB_ENV, ::core::ffi::c_int) -> ()>,
        ) -> ::core::ffi::c_int,
    >,
    pub set_shm_key: Option<
        unsafe extern "C" fn(*mut DB_ENV, ::core::ffi::c_long) -> ::core::ffi::c_int,
    >,
    pub set_thread_count: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_thread_id: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            Option<
                unsafe extern "C" fn(*mut DB_ENV, *mut pid_t, *mut db_threadid_t) -> (),
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub set_thread_id_string: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            Option<
                unsafe extern "C" fn(
                    *mut DB_ENV,
                    pid_t,
                    db_threadid_t,
                    *mut ::core::ffi::c_char,
                ) -> *mut ::core::ffi::c_char,
            >,
        ) -> ::core::ffi::c_int,
    >,
    pub set_timeout: Option<
        unsafe extern "C" fn(*mut DB_ENV, db_timeout_t, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_tmp_dir: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub set_tx_max: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_tx_timestamp: Option<
        unsafe extern "C" fn(*mut DB_ENV, *mut time_t) -> ::core::ffi::c_int,
    >,
    pub set_verbose: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            u_int32_t,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub txn_applied: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut DB_TXN_TOKEN,
            db_timeout_t,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub stat_print: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub txn_begin: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut DB_TXN,
            *mut *mut DB_TXN,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub txn_checkpoint: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            u_int32_t,
            u_int32_t,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub txn_recover: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut DB_PREPLIST,
            ::core::ffi::c_long,
            *mut ::core::ffi::c_long,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub txn_stat: Option<
        unsafe extern "C" fn(
            *mut DB_ENV,
            *mut *mut DB_TXN_STAT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub txn_stat_print: Option<
        unsafe extern "C" fn(*mut DB_ENV, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub prdbt: Option<
        unsafe extern "C" fn(
            *mut DBT,
            ::core::ffi::c_int,
            *const ::core::ffi::c_char,
            *mut ::core::ffi::c_void,
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
            >,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
}
pub type DB_TXN_STAT = __db_txn_stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_txn_stat {
    pub st_nrestores: u_int32_t,
    pub st_last_ckp: DB_LSN,
    pub st_time_ckp: time_t,
    pub st_last_txnid: u_int32_t,
    pub st_inittxns: u_int32_t,
    pub st_maxtxns: u_int32_t,
    pub st_naborts: uintmax_t,
    pub st_nbegins: uintmax_t,
    pub st_ncommits: uintmax_t,
    pub st_nactive: u_int32_t,
    pub st_nsnapshot: u_int32_t,
    pub st_maxnactive: u_int32_t,
    pub st_maxnsnapshot: u_int32_t,
    pub st_region_wait: uintmax_t,
    pub st_region_nowait: uintmax_t,
    pub st_regsize: roff_t,
    pub st_txnarray: *mut DB_TXN_ACTIVE,
}
pub type DB_TXN_ACTIVE = __db_txn_active;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_txn_active {
    pub txnid: u_int32_t,
    pub parentid: u_int32_t,
    pub pid: pid_t,
    pub tid: db_threadid_t,
    pub lsn: DB_LSN,
    pub read_lsn: DB_LSN,
    pub mvcc_ref: u_int32_t,
    pub priority: u_int32_t,
    pub status: u_int32_t,
    pub xa_status: u_int32_t,
    pub gid: [u_int8_t; 128],
    pub name: [::core::ffi::c_char; 51],
}
pub type db_threadid_t = pthread_t;
pub type DB_PREPLIST = __db_preplist;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_preplist {
    pub txn: *mut DB_TXN,
    pub gid: [u_int8_t; 128],
}
pub type DB_MEM_CONFIG = ::core::ffi::c_uint;
pub const DB_MEM_THREAD: DB_MEM_CONFIG = 6;
pub const DB_MEM_TRANSACTION: DB_MEM_CONFIG = 5;
pub const DB_MEM_LOGID: DB_MEM_CONFIG = 4;
pub const DB_MEM_LOCKER: DB_MEM_CONFIG = 3;
pub const DB_MEM_LOCKOBJECT: DB_MEM_CONFIG = 2;
pub const DB_MEM_LOCK: DB_MEM_CONFIG = 1;
pub type DB_BACKUP_CONFIG = ::core::ffi::c_uint;
pub const DB_BACKUP_WRITE_DIRECT: DB_BACKUP_CONFIG = 4;
pub const DB_BACKUP_SIZE: DB_BACKUP_CONFIG = 3;
pub const DB_BACKUP_READ_SLEEP: DB_BACKUP_CONFIG = 2;
pub const DB_BACKUP_READ_COUNT: DB_BACKUP_CONFIG = 1;
pub type db_recops = ::core::ffi::c_uint;
pub const DB_TXN_LOG_VERIFY: db_recops = 8;
pub const DB_TXN_PRINT: db_recops = 7;
pub const DB_TXN_POPENFILES: db_recops = 6;
pub const DB_TXN_OPENFILES: db_recops = 5;
pub const DB_TXN_FORWARD_ROLL: db_recops = 4;
pub const DB_TXN_BACKWARD_ROLL: db_recops = 3;
pub const DB_TXN_APPLY: db_recops = 1;
pub const DB_TXN_ABORT: db_recops = 0;
pub type DB_REPMGR_STAT = __db_repmgr_stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_repmgr_stat {
    pub st_perm_failed: uintmax_t,
    pub st_msgs_queued: uintmax_t,
    pub st_msgs_dropped: uintmax_t,
    pub st_connection_drop: uintmax_t,
    pub st_connect_fail: uintmax_t,
    pub st_elect_threads: uintmax_t,
    pub st_max_elect_threads: uintmax_t,
}
pub type DB_REPMGR_SITE = __db_repmgr_site;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_repmgr_site {
    pub eid: ::core::ffi::c_int,
    pub host: *mut ::core::ffi::c_char,
    pub port: u_int,
    pub status: u_int32_t,
    pub flags: u_int32_t,
}
pub type DB_SITE = __db_site;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_site {
    pub env: *mut ENV,
    pub eid: ::core::ffi::c_int,
    pub host: *const ::core::ffi::c_char,
    pub port: u_int,
    pub flags: u_int32_t,
    pub get_address: Option<
        unsafe extern "C" fn(
            *mut DB_SITE,
            *mut *const ::core::ffi::c_char,
            *mut u_int,
        ) -> ::core::ffi::c_int,
    >,
    pub get_config: Option<
        unsafe extern "C" fn(
            *mut DB_SITE,
            u_int32_t,
            *mut u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub get_eid: Option<
        unsafe extern "C" fn(*mut DB_SITE, *mut ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub set_config: Option<
        unsafe extern "C" fn(*mut DB_SITE, u_int32_t, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub remove: Option<unsafe extern "C" fn(*mut DB_SITE) -> ::core::ffi::c_int>,
    pub close: Option<unsafe extern "C" fn(*mut DB_SITE) -> ::core::ffi::c_int>,
}
pub type DB_CHANNEL = __db_channel;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_channel {
    pub channel: *mut CHANNEL,
    pub eid: ::core::ffi::c_int,
    pub timeout: db_timeout_t,
    pub close: Option<
        unsafe extern "C" fn(*mut DB_CHANNEL, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub send_msg: Option<
        unsafe extern "C" fn(
            *mut DB_CHANNEL,
            *mut DBT,
            u_int32_t,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub send_request: Option<
        unsafe extern "C" fn(
            *mut DB_CHANNEL,
            *mut DBT,
            u_int32_t,
            *mut DBT,
            db_timeout_t,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub set_timeout: Option<
        unsafe extern "C" fn(*mut DB_CHANNEL, db_timeout_t) -> ::core::ffi::c_int,
    >,
}
pub type CHANNEL = __channel;
pub type DB_REP_STAT = __db_rep_stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_rep_stat {
    pub st_startup_complete: u_int32_t,
    pub st_log_queued: uintmax_t,
    pub st_status: u_int32_t,
    pub st_next_lsn: DB_LSN,
    pub st_waiting_lsn: DB_LSN,
    pub st_max_perm_lsn: DB_LSN,
    pub st_next_pg: db_pgno_t,
    pub st_waiting_pg: db_pgno_t,
    pub st_dupmasters: u_int32_t,
    pub st_env_id: db_ssize_t,
    pub st_env_priority: u_int32_t,
    pub st_bulk_fills: uintmax_t,
    pub st_bulk_overflows: uintmax_t,
    pub st_bulk_records: uintmax_t,
    pub st_bulk_transfers: uintmax_t,
    pub st_client_rerequests: uintmax_t,
    pub st_client_svc_req: uintmax_t,
    pub st_client_svc_miss: uintmax_t,
    pub st_gen: u_int32_t,
    pub st_egen: u_int32_t,
    pub st_lease_chk: uintmax_t,
    pub st_lease_chk_misses: uintmax_t,
    pub st_lease_chk_refresh: uintmax_t,
    pub st_lease_sends: uintmax_t,
    pub st_log_duplicated: uintmax_t,
    pub st_log_queued_max: uintmax_t,
    pub st_log_queued_total: uintmax_t,
    pub st_log_records: uintmax_t,
    pub st_log_requested: uintmax_t,
    pub st_master: db_ssize_t,
    pub st_master_changes: uintmax_t,
    pub st_msgs_badgen: uintmax_t,
    pub st_msgs_processed: uintmax_t,
    pub st_msgs_recover: uintmax_t,
    pub st_msgs_send_failures: uintmax_t,
    pub st_msgs_sent: uintmax_t,
    pub st_newsites: uintmax_t,
    pub st_nsites: u_int32_t,
    pub st_nthrottles: uintmax_t,
    pub st_outdated: uintmax_t,
    pub st_pg_duplicated: uintmax_t,
    pub st_pg_records: uintmax_t,
    pub st_pg_requested: uintmax_t,
    pub st_txns_applied: uintmax_t,
    pub st_startsync_delayed: uintmax_t,
    pub st_elections: uintmax_t,
    pub st_elections_won: uintmax_t,
    pub st_election_cur_winner: db_ssize_t,
    pub st_election_gen: u_int32_t,
    pub st_election_datagen: u_int32_t,
    pub st_election_lsn: DB_LSN,
    pub st_election_nsites: u_int32_t,
    pub st_election_nvotes: u_int32_t,
    pub st_election_priority: u_int32_t,
    pub st_election_status: int32_t,
    pub st_election_tiebreaker: u_int32_t,
    pub st_election_votes: u_int32_t,
    pub st_election_sec: u_int32_t,
    pub st_election_usec: u_int32_t,
    pub st_max_lease_sec: u_int32_t,
    pub st_max_lease_usec: u_int32_t,
}
pub type db_ssize_t = ssize_t;
pub type db_mutex_t = uintptr_t;
pub type DB_MUTEX_STAT = __db_mutex_stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_mutex_stat {
    pub st_mutex_align: u_int32_t,
    pub st_mutex_tas_spins: u_int32_t,
    pub st_mutex_init: u_int32_t,
    pub st_mutex_cnt: u_int32_t,
    pub st_mutex_max: u_int32_t,
    pub st_mutex_free: u_int32_t,
    pub st_mutex_inuse: u_int32_t,
    pub st_mutex_inuse_max: u_int32_t,
    pub st_region_wait: uintmax_t,
    pub st_region_nowait: uintmax_t,
    pub st_regsize: roff_t,
    pub st_regmax: roff_t,
}
pub type DB_MPOOL_FSTAT = __db_mpool_fstat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_mpool_fstat {
    pub st_pagesize: u_int32_t,
    pub st_map: u_int32_t,
    pub st_cache_hit: uintmax_t,
    pub st_cache_miss: uintmax_t,
    pub st_page_create: uintmax_t,
    pub st_page_in: uintmax_t,
    pub st_page_out: uintmax_t,
    pub st_backup_spins: uintmax_t,
    pub file_name: *mut ::core::ffi::c_char,
}
pub type DB_MPOOL_STAT = __db_mpool_stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_mpool_stat {
    pub st_gbytes: u_int32_t,
    pub st_bytes: u_int32_t,
    pub st_ncache: u_int32_t,
    pub st_max_ncache: u_int32_t,
    pub st_mmapsize: db_size_t,
    pub st_maxopenfd: int32_t,
    pub st_maxwrite: int32_t,
    pub st_maxwrite_sleep: db_timeout_t,
    pub st_pages: u_int32_t,
    pub st_map: u_int32_t,
    pub st_cache_hit: uintmax_t,
    pub st_cache_miss: uintmax_t,
    pub st_page_create: uintmax_t,
    pub st_page_in: uintmax_t,
    pub st_page_out: uintmax_t,
    pub st_ro_evict: uintmax_t,
    pub st_rw_evict: uintmax_t,
    pub st_page_trickle: uintmax_t,
    pub st_page_clean: u_int32_t,
    pub st_page_dirty: u_int32_t,
    pub st_hash_buckets: u_int32_t,
    pub st_hash_mutexes: u_int32_t,
    pub st_pagesize: u_int32_t,
    pub st_hash_searches: u_int32_t,
    pub st_hash_longest: u_int32_t,
    pub st_hash_examined: uintmax_t,
    pub st_hash_nowait: uintmax_t,
    pub st_hash_wait: uintmax_t,
    pub st_hash_max_nowait: uintmax_t,
    pub st_hash_max_wait: uintmax_t,
    pub st_region_nowait: uintmax_t,
    pub st_region_wait: uintmax_t,
    pub st_mvcc_frozen: uintmax_t,
    pub st_mvcc_thawed: uintmax_t,
    pub st_mvcc_freed: uintmax_t,
    pub st_alloc: uintmax_t,
    pub st_alloc_buckets: uintmax_t,
    pub st_alloc_max_buckets: uintmax_t,
    pub st_alloc_pages: uintmax_t,
    pub st_alloc_max_pages: uintmax_t,
    pub st_io_wait: uintmax_t,
    pub st_sync_interrupted: uintmax_t,
    pub st_regsize: roff_t,
    pub st_regmax: roff_t,
}
pub type DB_MPOOLFILE = __db_mpoolfile;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_mpoolfile {
    pub fhp: *mut DB_FH,
    pub ref_0: u_int32_t,
    pub pinref: u_int32_t,
    pub q: C2RustUnnamed_17,
    pub env: *mut ENV,
    pub mfp: *mut MPOOLFILE,
    pub clear_len: u_int32_t,
    pub fileid: [u_int8_t; 20],
    pub ftype: ::core::ffi::c_int,
    pub lsn_offset: int32_t,
    pub gbytes: u_int32_t,
    pub bytes: u_int32_t,
    pub pgcookie: *mut DBT,
    pub priority: int32_t,
    pub addr: *mut ::core::ffi::c_void,
    pub len: size_t,
    pub config_flags: u_int32_t,
    pub close: Option<
        unsafe extern "C" fn(*mut DB_MPOOLFILE, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get: Option<
        unsafe extern "C" fn(
            *mut DB_MPOOLFILE,
            *mut db_pgno_t,
            *mut DB_TXN,
            u_int32_t,
            *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
    pub get_clear_len: Option<
        unsafe extern "C" fn(*mut DB_MPOOLFILE, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_fileid: Option<
        unsafe extern "C" fn(*mut DB_MPOOLFILE, *mut u_int8_t) -> ::core::ffi::c_int,
    >,
    pub get_flags: Option<
        unsafe extern "C" fn(*mut DB_MPOOLFILE, *mut u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get_ftype: Option<
        unsafe extern "C" fn(
            *mut DB_MPOOLFILE,
            *mut ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub get_last_pgno: Option<
        unsafe extern "C" fn(*mut DB_MPOOLFILE, *mut db_pgno_t) -> ::core::ffi::c_int,
    >,
    pub get_lsn_offset: Option<
        unsafe extern "C" fn(*mut DB_MPOOLFILE, *mut int32_t) -> ::core::ffi::c_int,
    >,
    pub get_maxsize: Option<
        unsafe extern "C" fn(
            *mut DB_MPOOLFILE,
            *mut u_int32_t,
            *mut u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub get_pgcookie: Option<
        unsafe extern "C" fn(*mut DB_MPOOLFILE, *mut DBT) -> ::core::ffi::c_int,
    >,
    pub get_priority: Option<
        unsafe extern "C" fn(
            *mut DB_MPOOLFILE,
            *mut DB_CACHE_PRIORITY,
        ) -> ::core::ffi::c_int,
    >,
    pub open: Option<
        unsafe extern "C" fn(
            *mut DB_MPOOLFILE,
            *const ::core::ffi::c_char,
            u_int32_t,
            ::core::ffi::c_int,
            size_t,
        ) -> ::core::ffi::c_int,
    >,
    pub put: Option<
        unsafe extern "C" fn(
            *mut DB_MPOOLFILE,
            *mut ::core::ffi::c_void,
            DB_CACHE_PRIORITY,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub set_clear_len: Option<
        unsafe extern "C" fn(*mut DB_MPOOLFILE, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub set_fileid: Option<
        unsafe extern "C" fn(*mut DB_MPOOLFILE, *mut u_int8_t) -> ::core::ffi::c_int,
    >,
    pub set_flags: Option<
        unsafe extern "C" fn(
            *mut DB_MPOOLFILE,
            u_int32_t,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub set_ftype: Option<
        unsafe extern "C" fn(*mut DB_MPOOLFILE, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub set_lsn_offset: Option<
        unsafe extern "C" fn(*mut DB_MPOOLFILE, int32_t) -> ::core::ffi::c_int,
    >,
    pub set_maxsize: Option<
        unsafe extern "C" fn(
            *mut DB_MPOOLFILE,
            u_int32_t,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub set_pgcookie: Option<
        unsafe extern "C" fn(*mut DB_MPOOLFILE, *mut DBT) -> ::core::ffi::c_int,
    >,
    pub set_priority: Option<
        unsafe extern "C" fn(*mut DB_MPOOLFILE, DB_CACHE_PRIORITY) -> ::core::ffi::c_int,
    >,
    pub sync: Option<unsafe extern "C" fn(*mut DB_MPOOLFILE) -> ::core::ffi::c_int>,
    pub flags: u_int32_t,
}
pub type MPOOLFILE = __mpoolfile;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub tqe_next: *mut __db_mpoolfile,
    pub tqe_prev: *mut *mut __db_mpoolfile,
}
pub type DB_FH = __fh_t;
pub type DB_LOG_VERIFY_CONFIG = __db_logvrfy_config;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_logvrfy_config {
    pub continue_after_fail: ::core::ffi::c_int,
    pub verbose: ::core::ffi::c_int,
    pub cachesize: u_int32_t,
    pub temp_envhome: *const ::core::ffi::c_char,
    pub dbfile: *const ::core::ffi::c_char,
    pub dbname: *const ::core::ffi::c_char,
    pub start_lsn: DB_LSN,
    pub end_lsn: DB_LSN,
    pub start_time: time_t,
    pub end_time: time_t,
}
pub type DB_LOG_STAT = __db_log_stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_log_stat {
    pub st_magic: u_int32_t,
    pub st_version: u_int32_t,
    pub st_mode: int32_t,
    pub st_lg_bsize: u_int32_t,
    pub st_lg_size: u_int32_t,
    pub st_wc_bytes: u_int32_t,
    pub st_wc_mbytes: u_int32_t,
    pub st_fileid_init: u_int32_t,
    pub st_nfileid: u_int32_t,
    pub st_maxnfileid: u_int32_t,
    pub st_record: uintmax_t,
    pub st_w_bytes: u_int32_t,
    pub st_w_mbytes: u_int32_t,
    pub st_wcount: uintmax_t,
    pub st_wcount_fill: uintmax_t,
    pub st_rcount: uintmax_t,
    pub st_scount: uintmax_t,
    pub st_region_wait: uintmax_t,
    pub st_region_nowait: uintmax_t,
    pub st_cur_file: u_int32_t,
    pub st_cur_offset: u_int32_t,
    pub st_disk_file: u_int32_t,
    pub st_disk_offset: u_int32_t,
    pub st_maxcommitperflush: u_int32_t,
    pub st_mincommitperflush: u_int32_t,
    pub st_regsize: roff_t,
}
pub type DB_LOG_RECSPEC = __log_rec_spec;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __log_rec_spec {
    pub type_0: log_rec_type_t,
    pub offset: u_int32_t,
    pub name: *const ::core::ffi::c_char,
    pub fmt: [::core::ffi::c_char; 4],
}
pub type log_rec_type_t = ::core::ffi::c_uint;
pub const LOGREC_TIME: log_rec_type_t = 13;
pub const LOGREC_POINTER: log_rec_type_t = 12;
pub const LOGREC_PGLIST: log_rec_type_t = 11;
pub const LOGREC_PGDDBT: log_rec_type_t = 10;
pub const LOGREC_PGDBT: log_rec_type_t = 9;
pub const LOGREC_OP: log_rec_type_t = 8;
pub const LOGREC_LOCKS: log_rec_type_t = 7;
pub const LOGREC_DBT: log_rec_type_t = 6;
pub const LOGREC_DBOP: log_rec_type_t = 5;
pub const LOGREC_DB: log_rec_type_t = 4;
pub const LOGREC_DATA: log_rec_type_t = 3;
pub const LOGREC_HDR: log_rec_type_t = 2;
pub const LOGREC_ARG: log_rec_type_t = 1;
pub const LOGREC_Done: log_rec_type_t = 0;
pub type DB_LOGC = __db_log_cursor;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_log_cursor {
    pub env: *mut ENV,
    pub fhp: *mut DB_FH,
    pub lsn: DB_LSN,
    pub len: u_int32_t,
    pub prev: u_int32_t,
    pub dbt: DBT,
    pub p_lsn: DB_LSN,
    pub p_version: u_int32_t,
    pub bp: *mut u_int8_t,
    pub bp_size: u_int32_t,
    pub bp_rlen: u_int32_t,
    pub bp_lsn: DB_LSN,
    pub bp_maxrec: u_int32_t,
    pub close: Option<
        unsafe extern "C" fn(*mut DB_LOGC, u_int32_t) -> ::core::ffi::c_int,
    >,
    pub get: Option<
        unsafe extern "C" fn(
            *mut DB_LOGC,
            *mut DB_LSN,
            *mut DBT,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub version: Option<
        unsafe extern "C" fn(
            *mut DB_LOGC,
            *mut u_int32_t,
            u_int32_t,
        ) -> ::core::ffi::c_int,
    >,
    pub flags: u_int32_t,
}
pub type DB_LOCKREQ = __db_lockreq;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_lockreq {
    pub op: db_lockop_t,
    pub mode: db_lockmode_t,
    pub timeout: db_timeout_t,
    pub obj: *mut DBT,
    pub lock: DB_LOCK,
}
pub type db_lockop_t = ::core::ffi::c_uint;
pub const DB_LOCK_UPGRADE_WRITE: db_lockop_t = 10;
pub const DB_LOCK_TRADE: db_lockop_t = 9;
pub const DB_LOCK_TIMEOUT: db_lockop_t = 8;
pub const DB_LOCK_PUT_READ: db_lockop_t = 7;
pub const DB_LOCK_PUT_OBJ: db_lockop_t = 6;
pub const DB_LOCK_PUT_ALL: db_lockop_t = 5;
pub const DB_LOCK_PUT: db_lockop_t = 4;
pub const DB_LOCK_INHERIT: db_lockop_t = 3;
pub const DB_LOCK_GET_TIMEOUT: db_lockop_t = 2;
pub const DB_LOCK_GET: db_lockop_t = 1;
pub const DB_LOCK_DUMP: db_lockop_t = 0;
pub type DB_LOCK_STAT = __db_lock_stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_lock_stat {
    pub st_id: u_int32_t,
    pub st_cur_maxid: u_int32_t,
    pub st_initlocks: u_int32_t,
    pub st_initlockers: u_int32_t,
    pub st_initobjects: u_int32_t,
    pub st_locks: u_int32_t,
    pub st_lockers: u_int32_t,
    pub st_objects: u_int32_t,
    pub st_maxlocks: u_int32_t,
    pub st_maxlockers: u_int32_t,
    pub st_maxobjects: u_int32_t,
    pub st_partitions: u_int32_t,
    pub st_tablesize: u_int32_t,
    pub st_nmodes: int32_t,
    pub st_nlockers: u_int32_t,
    pub st_nlocks: u_int32_t,
    pub st_maxnlocks: u_int32_t,
    pub st_maxhlocks: u_int32_t,
    pub st_locksteals: uintmax_t,
    pub st_maxlsteals: uintmax_t,
    pub st_maxnlockers: u_int32_t,
    pub st_nobjects: u_int32_t,
    pub st_maxnobjects: u_int32_t,
    pub st_maxhobjects: u_int32_t,
    pub st_objectsteals: uintmax_t,
    pub st_maxosteals: uintmax_t,
    pub st_nrequests: uintmax_t,
    pub st_nreleases: uintmax_t,
    pub st_nupgrade: uintmax_t,
    pub st_ndowngrade: uintmax_t,
    pub st_lock_wait: uintmax_t,
    pub st_lock_nowait: uintmax_t,
    pub st_ndeadlocks: uintmax_t,
    pub st_locktimeout: db_timeout_t,
    pub st_nlocktimeouts: uintmax_t,
    pub st_txntimeout: db_timeout_t,
    pub st_ntxntimeouts: uintmax_t,
    pub st_part_wait: uintmax_t,
    pub st_part_nowait: uintmax_t,
    pub st_part_max_wait: uintmax_t,
    pub st_part_max_nowait: uintmax_t,
    pub st_objs_wait: uintmax_t,
    pub st_objs_nowait: uintmax_t,
    pub st_lockers_wait: uintmax_t,
    pub st_lockers_nowait: uintmax_t,
    pub st_region_wait: uintmax_t,
    pub st_region_nowait: uintmax_t,
    pub st_hash_len: u_int32_t,
    pub st_regsize: roff_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub tqe_next: *mut __db_txn,
    pub tqe_prev: *mut *mut __db_txn,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub stqh_first: *mut __txn_logrec,
    pub stqh_last: *mut *mut __txn_logrec,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_20 {
    pub tqh_first: *mut __txn_event,
    pub tqh_last: *mut *mut __txn_event,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __kids {
    pub tqh_first: *mut __db_txn,
    pub tqh_last: *mut *mut __db_txn,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_21 {
    pub stqe_next: db_ssize_t,
    pub stqe_prev: db_ssize_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_22 {
    pub tqe_next: *mut __db_txn,
    pub tqe_prev: *mut *mut __db_txn,
}
pub type DB_TXNMGR = __db_txnmgr;
pub type DB_KEY_RANGE = __key_range;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __key_range {
    pub less: ::core::ffi::c_double,
    pub equal: ::core::ffi::c_double,
    pub greater: ::core::ffi::c_double,
}
pub type DB_COMPACT = __db_compact;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __db_compact {
    pub compact_fillpercent: u_int32_t,
    pub compact_timeout: db_timeout_t,
    pub compact_pages: u_int32_t,
    pub compact_empty_buckets: u_int32_t,
    pub compact_pages_free: u_int32_t,
    pub compact_pages_examine: u_int32_t,
    pub compact_levels: u_int32_t,
    pub compact_deadlock: u_int32_t,
    pub compact_pages_truncated: db_pgno_t,
    pub compact_truncate: db_pgno_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_23 {
    pub tqe_next: *mut __db,
    pub tqe_prev: *mut *mut __db,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_24 {
    pub lh_first: *mut __db_foreign_info,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_25 {
    pub le_next: *mut __db,
    pub le_prev: *mut *mut __db,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_26 {
    pub lh_first: *mut __db,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __cq_jq {
    pub tqh_first: *mut __dbc,
    pub tqh_last: *mut *mut __dbc,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __cq_aq {
    pub tqh_first: *mut __dbc,
    pub tqh_last: *mut *mut __dbc,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __cq_fq {
    pub tqh_first: *mut __dbc,
    pub tqh_last: *mut *mut __dbc,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_27 {
    pub tqe_next: *mut __db,
    pub tqe_prev: *mut *mut __db,
}
pub type FNAME = __fname;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dba_db4_data {
    pub dbp: *mut DB,
    pub cursor: *mut DBC,
}
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
pub const DBA_PERSISTENT: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
unsafe extern "C" fn php_dba_db4_errcall_fcn(
    mut dbenv: *const DB_ENV,
    mut errpfx: *const ::core::ffi::c_char,
    mut msg: *const ::core::ffi::c_char,
) {
    let mut function: *const ::core::ffi::c_char = get_active_function_name();
    if php_zend_type_core::ptr_is_present(function.is_null())
        && (strcmp(function, b"dba_popen\0" as *const u8 as *const ::core::ffi::c_char)
            == 0
            || strcmp(function, b"dba_open\0" as *const u8 as *const ::core::ffi::c_char)
                == 0)
        && (strncmp(
            msg,
            b"fop_read_meta\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
            || strncmp(
                msg,
                b"BDB0004 fop_read_meta\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0)
    {
        return;
    }
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_NOTICE,
        b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present(errpfx.is_null()) {
            errpfx
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        msg,
    );
}
#[no_mangle]
pub unsafe extern "C" fn dba_open_db4(
    mut info: *mut dba_info,
    mut error: *mut *const ::core::ffi::c_char,
) -> zend_result {
    let mut dbp: *mut DB = ::core::ptr::null_mut::<DB>();
    let mut type_0: DBTYPE = 0 as DBTYPE;
    let mut gmode: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut err: ::core::ffi::c_int = 0;
    let mut filemode: ::core::ffi::c_int = (*info).file_permission;
    let mut check_stat: stat = stat {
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
    };
    let mut s: ::core::ffi::c_int = stat(
        &raw mut (*(*info).path).val as *mut ::core::ffi::c_char,
        &raw mut check_stat,
    );
    if php_zend_type_core::value_is_zero(s) && php_zend_type_core::value_is_zero(check_stat.st_size) {
        (*info).mode = DBA_CREAT;
    }
    type_0 = (if (*info).mode as ::core::ffi::c_uint
        == DBA_READER as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        DB_UNKNOWN as ::core::ffi::c_int
    } else if (*info).mode as ::core::ffi::c_uint
        == DBA_TRUNC as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*info).mode as ::core::ffi::c_uint
            == DBA_CREAT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        DB_BTREE as ::core::ffi::c_int
    } else if php_zend_type_core::value_is_nonzero(s) {
        DB_BTREE as ::core::ffi::c_int
    } else {
        DB_UNKNOWN as ::core::ffi::c_int
    }) as DBTYPE;
    gmode = if (*info).mode as ::core::ffi::c_uint
        == DBA_READER as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        DB_RDONLY
    } else if (*info).mode as ::core::ffi::c_uint
        == DBA_CREAT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        DB_CREATE
    } else if (*info).mode as ::core::ffi::c_uint
        == DBA_WRITER as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        0 as ::core::ffi::c_int
    } else if (*info).mode as ::core::ffi::c_uint
        == DBA_TRUNC as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        DB_CREATE | DB_TRUNCATE
    } else {
        -(1 as ::core::ffi::c_int)
    };
    if gmode == -(1 as ::core::ffi::c_int) {
        return FAILURE;
    }
    if php_zend_type_core::flags_any_set((*info).flags, DBA_PERSISTENT) {
        gmode |= DB_THREAD;
    }
    err = db_create(&raw mut dbp, ::core::ptr::null_mut::<DB_ENV>(), 0 as u_int32_t);
    if err == 0 as ::core::ffi::c_int {
        (*dbp)
            .set_errcall
            .expect(
                "non-null function pointer",
            )(
            dbp,
            Some(
                php_dba_db4_errcall_fcn
                    as unsafe extern "C" fn(
                        *const DB_ENV,
                        *const ::core::ffi::c_char,
                        *const ::core::ffi::c_char,
                    ) -> (),
            ),
        );
        err = (*dbp)
            .open
            .expect(
                "non-null function pointer",
            )(
            dbp,
            ::core::ptr::null_mut::<DB_TXN>(),
            &raw mut (*(*info).path).val as *mut ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
            type_0,
            gmode as u_int32_t,
            filemode,
        );
        if err == 0 as ::core::ffi::c_int {
            let mut data: *mut dba_db4_data = ::core::ptr::null_mut::<dba_db4_data>();
            data = (if (*info).flags & 0x20 as ::core::ffi::c_int != 0 {
                __zend_malloc(::core::mem::size_of::<dba_db4_data>() as size_t)
            } else if 0 != 0 {
                if ::core::mem::size_of::<dba_db4_data>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 16 as usize
                {
                    _emalloc_16()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 24 as usize
                {
                    _emalloc_24()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 32 as usize
                {
                    _emalloc_32()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 40 as usize
                {
                    _emalloc_40()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 48 as usize
                {
                    _emalloc_48()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 56 as usize
                {
                    _emalloc_56()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 64 as usize
                {
                    _emalloc_64()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 80 as usize
                {
                    _emalloc_80()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 96 as usize
                {
                    _emalloc_96()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<dba_db4_data>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<dba_db4_data>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<dba_db4_data>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<dba_db4_data>() as size_t)
            }) as *mut dba_db4_data;
            (*data).dbp = dbp;
            (*data).cursor = ::core::ptr::null_mut::<DBC>();
            (*info).dbf = data as *mut ::core::ffi::c_void;
            return SUCCESS;
        } else {
            (*dbp).close.expect("non-null function pointer")(dbp, 0 as u_int32_t);
            *error = db_strerror(err);
        }
    } else {
        *error = db_strerror(err);
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn dba_close_db4(mut info: *mut dba_info) {
    let mut dba: *mut dba_db4_data = (*info).dbf as *mut dba_db4_data;
    if php_zend_type_core::ptr_is_present((*dba).cursor.is_null()) {
        (*(*dba).cursor).c_close.expect("non-null function pointer")((*dba).cursor);
    }
    (*(*dba).dbp).close.expect("non-null function pointer")((*dba).dbp, 0 as u_int32_t);
    if (*info).flags & 0x20 as ::core::ffi::c_int != 0 {
        free(dba as *mut ::core::ffi::c_void);
    } else {
        _efree(dba as *mut ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn dba_fetch_db4(
    mut info: *mut dba_info,
    mut key: *mut zend_string,
    mut skip: ::core::ffi::c_int,
) -> *mut zend_string {
    let mut dba: *mut dba_db4_data = (*info).dbf as *mut dba_db4_data;
    let mut gval: DBT = __db_dbt {
        data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        size: 0,
        ulen: 0,
        dlen: 0,
        doff: 0,
        app_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        flags: 0,
    };
    let mut gkey: DBT = __db_dbt {
        data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        size: 0,
        ulen: 0,
        dlen: 0,
        doff: 0,
        app_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        flags: 0,
    };
    let mut fetched_value: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    memset(
        &raw mut gkey as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<DBT>() as size_t,
    );
    gkey.data = &raw mut (*key).val as *mut ::core::ffi::c_char
        as *mut ::core::ffi::c_void;
    gkey.size = (*key).len as u_int32_t;
    memset(
        &raw mut gval as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<DBT>() as size_t,
    );
    if php_zend_type_core::flags_any_set((*info).flags, DBA_PERSISTENT) {
        gval.flags |= DB_DBT_MALLOC as u_int32_t;
    }
    if (*(*dba).dbp)
        .get
        .expect(
            "non-null function pointer",
        )(
        (*dba).dbp,
        ::core::ptr::null_mut::<DB_TXN>(),
        &raw mut gkey,
        &raw mut gval,
        0 as u_int32_t,
    ) == 0
    {
        fetched_value = zend_string_init(
            gval.data as *const ::core::ffi::c_char,
            gval.size as size_t,
            false_0 != 0,
        ) as *mut zend_string;
        if php_zend_type_core::flags_any_set((*info).flags, DBA_PERSISTENT) {
            free(gval.data);
        }
    }
    return fetched_value;
}
#[no_mangle]
pub unsafe extern "C" fn dba_update_db4(
    mut info: *mut dba_info,
    mut key: *mut zend_string,
    mut val: *mut zend_string,
    mut mode: ::core::ffi::c_int,
) -> zend_result {
    let mut dba: *mut dba_db4_data = (*info).dbf as *mut dba_db4_data;
    let mut gval: DBT = __db_dbt {
        data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        size: 0,
        ulen: 0,
        dlen: 0,
        doff: 0,
        app_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        flags: 0,
    };
    let mut gkey: DBT = __db_dbt {
        data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        size: 0,
        ulen: 0,
        dlen: 0,
        doff: 0,
        app_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        flags: 0,
    };
    memset(
        &raw mut gkey as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<DBT>() as size_t,
    );
    gkey.data = &raw mut (*key).val as *mut ::core::ffi::c_char
        as *mut ::core::ffi::c_void;
    gkey.size = (*key).len as u_int32_t;
    memset(
        &raw mut gval as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<DBT>() as size_t,
    );
    gval.data = &raw mut (*val).val as *mut ::core::ffi::c_char
        as *mut ::core::ffi::c_void;
    gval.size = (*val).len as u_int32_t;
    if (*(*dba).dbp)
        .put
        .expect(
            "non-null function pointer",
        )(
        (*dba).dbp,
        ::core::ptr::null_mut::<DB_TXN>(),
        &raw mut gkey,
        &raw mut gval,
        (if mode == 1 as ::core::ffi::c_int {
            DB_NOOVERWRITE
        } else {
            0 as ::core::ffi::c_int
        }) as u_int32_t,
    ) == 0
    {
        return SUCCESS;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn dba_exists_db4(
    mut info: *mut dba_info,
    mut key: *mut zend_string,
) -> zend_result {
    let mut dba: *mut dba_db4_data = (*info).dbf as *mut dba_db4_data;
    let mut gval: DBT = __db_dbt {
        data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        size: 0,
        ulen: 0,
        dlen: 0,
        doff: 0,
        app_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        flags: 0,
    };
    let mut gkey: DBT = __db_dbt {
        data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        size: 0,
        ulen: 0,
        dlen: 0,
        doff: 0,
        app_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        flags: 0,
    };
    memset(
        &raw mut gkey as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<DBT>() as size_t,
    );
    gkey.data = &raw mut (*key).val as *mut ::core::ffi::c_char
        as *mut ::core::ffi::c_void;
    gkey.size = (*key).len as u_int32_t;
    memset(
        &raw mut gval as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<DBT>() as size_t,
    );
    if php_zend_type_core::flags_any_set((*info).flags, DBA_PERSISTENT) {
        gval.flags |= DB_DBT_MALLOC as u_int32_t;
    }
    if (*(*dba).dbp)
        .get
        .expect(
            "non-null function pointer",
        )(
        (*dba).dbp,
        ::core::ptr::null_mut::<DB_TXN>(),
        &raw mut gkey,
        &raw mut gval,
        0 as u_int32_t,
    ) == 0
    {
        if php_zend_type_core::flags_any_set((*info).flags, DBA_PERSISTENT) {
            free(gval.data);
        }
        return SUCCESS;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn dba_delete_db4(
    mut info: *mut dba_info,
    mut key: *mut zend_string,
) -> zend_result {
    let mut dba: *mut dba_db4_data = (*info).dbf as *mut dba_db4_data;
    let mut gkey: DBT = __db_dbt {
        data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        size: 0,
        ulen: 0,
        dlen: 0,
        doff: 0,
        app_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        flags: 0,
    };
    memset(
        &raw mut gkey as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<DBT>() as size_t,
    );
    gkey.data = &raw mut (*key).val as *mut ::core::ffi::c_char
        as *mut ::core::ffi::c_void;
    gkey.size = (*key).len as u_int32_t;
    return (if (*(*dba).dbp)
        .del
        .expect(
            "non-null function pointer",
        )((*dba).dbp, ::core::ptr::null_mut::<DB_TXN>(), &raw mut gkey, 0 as u_int32_t)
        != 0
    {
        FAILURE as ::core::ffi::c_int
    } else {
        SUCCESS as ::core::ffi::c_int
    }) as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn dba_firstkey_db4(mut info: *mut dba_info) -> *mut zend_string {
    let mut dba: *mut dba_db4_data = (*info).dbf as *mut dba_db4_data;
    if php_zend_type_core::ptr_is_present((*dba).cursor.is_null()) {
        (*(*dba).cursor).c_close.expect("non-null function pointer")((*dba).cursor);
    }
    (*dba).cursor = ::core::ptr::null_mut::<DBC>();
    if (*(*dba).dbp)
        .cursor
        .expect(
            "non-null function pointer",
        )(
        (*dba).dbp,
        ::core::ptr::null_mut::<DB_TXN>(),
        &raw mut (*dba).cursor,
        0 as u_int32_t,
    ) != 0 as ::core::ffi::c_int
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    return dba_nextkey_db4(info);
}
#[no_mangle]
pub unsafe extern "C" fn dba_nextkey_db4(mut info: *mut dba_info) -> *mut zend_string {
    let mut dba: *mut dba_db4_data = (*info).dbf as *mut dba_db4_data;
    let mut gkey: DBT = __db_dbt {
        data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        size: 0,
        ulen: 0,
        dlen: 0,
        doff: 0,
        app_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        flags: 0,
    };
    let mut gval: DBT = __db_dbt {
        data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        size: 0,
        ulen: 0,
        dlen: 0,
        doff: 0,
        app_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        flags: 0,
    };
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    memset(
        &raw mut gkey as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<DBT>() as size_t,
    );
    memset(
        &raw mut gval as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<DBT>() as size_t,
    );
    if php_zend_type_core::flags_any_set((*info).flags, DBA_PERSISTENT) {
        gkey.flags |= DB_DBT_MALLOC as u_int32_t;
        gval.flags |= DB_DBT_MALLOC as u_int32_t;
    }
    if php_zend_type_core::ptr_is_present((*dba).cursor.is_null())
        && (*(*dba).cursor)
            .c_get
            .expect(
                "non-null function pointer",
            )((*dba).cursor, &raw mut gkey, &raw mut gval, DB_NEXT as u_int32_t)
            == 0 as ::core::ffi::c_int
    {
        if php_zend_type_core::ptr_is_present(gkey.data.is_null()) {
            key = zend_string_init(
                gkey.data as *const ::core::ffi::c_char,
                gkey.size as size_t,
                false_0 != 0,
            ) as *mut zend_string;
        }
        if php_zend_type_core::flags_any_set((*info).flags, DBA_PERSISTENT) {
            if php_zend_type_core::ptr_is_present(gkey.data.is_null()) {
                free(gkey.data);
            }
            if php_zend_type_core::ptr_is_present(gval.data.is_null()) {
                free(gval.data);
            }
        }
    }
    return key;
}
#[no_mangle]
pub unsafe extern "C" fn dba_optimize_db4(mut info: *mut dba_info) -> zend_result {
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dba_sync_db4(mut info: *mut dba_info) -> zend_result {
    let mut dba: *mut dba_db4_data = (*info).dbf as *mut dba_db4_data;
    return (if (*(*dba).dbp)
        .sync
        .expect("non-null function pointer")((*dba).dbp, 0 as u_int32_t) != 0
    {
        FAILURE as ::core::ffi::c_int
    } else {
        SUCCESS as ::core::ffi::c_int
    }) as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn dba_info_db4(
    mut hnd: *const dba_handler,
    mut info: *mut dba_info,
) -> *mut ::core::ffi::c_char {
    return _estrdup(
        b"Berkeley DB 5.3.28: (September  9, 2013)\0" as *const u8
            as *const ::core::ffi::c_char,
    );
}
pub const DB_DBT_MALLOC: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const DB_NEXT: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const DB_NOOVERWRITE: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const DB_CREATE: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const DB_RDONLY: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
pub const DB_THREAD: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const DB_TRUNCATE: ::core::ffi::c_int = 0x20000 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_long;
