// Round 550: sapi/phpdbg TU translated mechanically with
// c2rust (see NOTES.md); one of 19 modules of crates/phpdbg,
// linked into the phpdbg bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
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
pub struct _zend_mm_heap {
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
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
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
    static mut stdout: *mut FILE;
    fn asprintf(
        __ptr: *mut *mut ::core::ffi::c_char,
        __fmt: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fileno(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_is_auto_global_str(name: *const ::core::ffi::c_char, len: size_t) -> bool;
    fn zend_rebuild_symbol_table() -> *mut zend_array;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn getpid() -> __pid_t;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn zend_hash_str_find_ptr_lc(
        ht: *const HashTable,
        str: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zend_string_tolower_ex(
        str: *mut zend_string,
        persistent: bool,
    ) -> *mut zend_string;
    fn __sigsetjmp(
        __env: *mut __jmp_buf_tag,
        __savemask: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn zend_lookup_class(name: *mut zend_string) -> *mut zend_class_entry;
    fn zend_get_executed_filename() -> *const ::core::ffi::c_char;
    fn zend_fetch_class_by_name(
        class_name: *mut zend_string,
        lcname: *mut zend_string,
        fetch_type: uint32_t,
    ) -> *mut zend_class_entry;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn expand_filepath(
        filepath: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn fcntl(
        __fd: ::core::ffi::c_int,
        __cmd: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn phpdbg_print(
        severity: ::core::ffi::c_int,
        fd: ::core::ffi::c_int,
        strfmt: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    static mut phpdbg_globals: zend_phpdbg_globals;
    fn php_addcslashes(
        str: *mut zend_string,
        what: *const ::core::ffi::c_char,
        what_len: size_t,
    ) -> *mut zend_string;
    fn ioctl(
        __fd: ::core::ffi::c_int,
        __request: ::core::ffi::c_ulong,
        ...
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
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
pub type __clock_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type ssize_t = isize;
pub type int32_t = __int32_t;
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
pub type pthread_t = ::core::ffi::c_ulong;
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
pub type zend_mm_heap = _zend_mm_heap;
pub type __sigval_t = sigval;
#[derive(Copy, Clone)]
#[repr(C)]
pub union sigval {
    pub sival_int: ::core::ffi::c_int,
    pub sival_ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
pub type _zend_ast_kind = ::core::ffi::c_uint;
pub const ZEND_AST_PARAM: _zend_ast_kind = 1536;
pub const ZEND_AST_PROP_ELEM: _zend_ast_kind = 1027;
pub const ZEND_AST_ENUM_CASE: _zend_ast_kind = 1026;
pub const ZEND_AST_FOREACH: _zend_ast_kind = 1025;
pub const ZEND_AST_FOR: _zend_ast_kind = 1024;
pub const ZEND_AST_CONST_ENUM_INIT: _zend_ast_kind = 777;
pub const ZEND_AST_CLASS_CONST_GROUP: _zend_ast_kind = 776;
pub const ZEND_AST_CONST_ELEM: _zend_ast_kind = 775;
pub const ZEND_AST_PROP_GROUP: _zend_ast_kind = 774;
pub const ZEND_AST_CATCH: _zend_ast_kind = 773;
pub const ZEND_AST_TRY: _zend_ast_kind = 772;
pub const ZEND_AST_CONDITIONAL: _zend_ast_kind = 771;
pub const ZEND_AST_STATIC_CALL: _zend_ast_kind = 770;
pub const ZEND_AST_NULLSAFE_METHOD_CALL: _zend_ast_kind = 769;
pub const ZEND_AST_METHOD_CALL: _zend_ast_kind = 768;
pub const ZEND_AST_PIPE: _zend_ast_kind = 551;
pub const ZEND_AST_PARENT_PROPERTY_HOOK_CALL: _zend_ast_kind = 550;
pub const ZEND_AST_NAMED_ARG: _zend_ast_kind = 549;
pub const ZEND_AST_MATCH_ARM: _zend_ast_kind = 548;
pub const ZEND_AST_MATCH: _zend_ast_kind = 547;
pub const ZEND_AST_ATTRIBUTE: _zend_ast_kind = 546;
pub const ZEND_AST_GROUP_USE: _zend_ast_kind = 545;
pub const ZEND_AST_TRAIT_ALIAS: _zend_ast_kind = 544;
pub const ZEND_AST_USE_ELEM: _zend_ast_kind = 543;
pub const ZEND_AST_NAMESPACE: _zend_ast_kind = 542;
pub const ZEND_AST_METHOD_REFERENCE: _zend_ast_kind = 541;
pub const ZEND_AST_TRAIT_PRECEDENCE: _zend_ast_kind = 540;
pub const ZEND_AST_USE_TRAIT: _zend_ast_kind = 539;
pub const ZEND_AST_DECLARE: _zend_ast_kind = 538;
pub const ZEND_AST_SWITCH_CASE: _zend_ast_kind = 537;
pub const ZEND_AST_SWITCH: _zend_ast_kind = 536;
pub const ZEND_AST_IF_ELEM: _zend_ast_kind = 535;
pub const ZEND_AST_DO_WHILE: _zend_ast_kind = 534;
pub const ZEND_AST_WHILE: _zend_ast_kind = 533;
pub const ZEND_AST_STATIC: _zend_ast_kind = 532;
pub const ZEND_AST_ASSIGN_COALESCE: _zend_ast_kind = 531;
pub const ZEND_AST_COALESCE: _zend_ast_kind = 530;
pub const ZEND_AST_YIELD: _zend_ast_kind = 529;
pub const ZEND_AST_INSTANCEOF: _zend_ast_kind = 528;
pub const ZEND_AST_NEW: _zend_ast_kind = 527;
pub const ZEND_AST_ARRAY_ELEM: _zend_ast_kind = 526;
pub const ZEND_AST_OR: _zend_ast_kind = 525;
pub const ZEND_AST_AND: _zend_ast_kind = 524;
pub const ZEND_AST_GREATER_EQUAL: _zend_ast_kind = 523;
pub const ZEND_AST_GREATER: _zend_ast_kind = 522;
pub const ZEND_AST_BINARY_OP: _zend_ast_kind = 521;
pub const ZEND_AST_ASSIGN_OP: _zend_ast_kind = 520;
pub const ZEND_AST_ASSIGN_REF: _zend_ast_kind = 519;
pub const ZEND_AST_ASSIGN: _zend_ast_kind = 518;
pub const ZEND_AST_CLASS_CONST: _zend_ast_kind = 517;
pub const ZEND_AST_CALL: _zend_ast_kind = 516;
pub const ZEND_AST_STATIC_PROP: _zend_ast_kind = 515;
pub const ZEND_AST_NULLSAFE_PROP: _zend_ast_kind = 514;
pub const ZEND_AST_PROP: _zend_ast_kind = 513;
pub const ZEND_AST_DIM: _zend_ast_kind = 512;
pub const ZEND_AST_PROPERTY_HOOK_SHORT_BODY: _zend_ast_kind = 287;
pub const ZEND_AST_CONTINUE: _zend_ast_kind = 286;
pub const ZEND_AST_BREAK: _zend_ast_kind = 285;
pub const ZEND_AST_GOTO: _zend_ast_kind = 284;
pub const ZEND_AST_THROW: _zend_ast_kind = 283;
pub const ZEND_AST_ECHO: _zend_ast_kind = 282;
pub const ZEND_AST_HALT_COMPILER: _zend_ast_kind = 281;
pub const ZEND_AST_REF: _zend_ast_kind = 280;
pub const ZEND_AST_LABEL: _zend_ast_kind = 279;
pub const ZEND_AST_RETURN: _zend_ast_kind = 278;
pub const ZEND_AST_UNSET: _zend_ast_kind = 277;
pub const ZEND_AST_GLOBAL: _zend_ast_kind = 276;
pub const ZEND_AST_CLASS_NAME: _zend_ast_kind = 275;
pub const ZEND_AST_YIELD_FROM: _zend_ast_kind = 274;
pub const ZEND_AST_POST_DEC: _zend_ast_kind = 273;
pub const ZEND_AST_POST_INC: _zend_ast_kind = 272;
pub const ZEND_AST_PRE_DEC: _zend_ast_kind = 271;
pub const ZEND_AST_PRE_INC: _zend_ast_kind = 270;
pub const ZEND_AST_UNARY_OP: _zend_ast_kind = 269;
pub const ZEND_AST_INCLUDE_OR_EVAL: _zend_ast_kind = 268;
pub const ZEND_AST_PRINT: _zend_ast_kind = 267;
pub const ZEND_AST_SHELL_EXEC: _zend_ast_kind = 266;
pub const ZEND_AST_SILENCE: _zend_ast_kind = 265;
pub const ZEND_AST_ISSET: _zend_ast_kind = 264;
pub const ZEND_AST_EMPTY: _zend_ast_kind = 263;
pub const ZEND_AST_CAST_VOID: _zend_ast_kind = 262;
pub const ZEND_AST_CAST: _zend_ast_kind = 261;
pub const ZEND_AST_UNARY_MINUS: _zend_ast_kind = 260;
pub const ZEND_AST_UNARY_PLUS: _zend_ast_kind = 259;
pub const ZEND_AST_UNPACK: _zend_ast_kind = 258;
pub const ZEND_AST_CONST: _zend_ast_kind = 257;
pub const ZEND_AST_VAR: _zend_ast_kind = 256;
pub const ZEND_AST_CALLABLE_CONVERT: _zend_ast_kind = 3;
pub const ZEND_AST_CONSTANT_CLASS: _zend_ast_kind = 2;
pub const ZEND_AST_TYPE: _zend_ast_kind = 1;
pub const ZEND_AST_MAGIC_CONST: _zend_ast_kind = 0;
pub const ZEND_AST_MODIFIER_LIST: _zend_ast_kind = 149;
pub const ZEND_AST_MATCH_ARM_LIST: _zend_ast_kind = 148;
pub const ZEND_AST_ATTRIBUTE_GROUP: _zend_ast_kind = 147;
pub const ZEND_AST_ATTRIBUTE_LIST: _zend_ast_kind = 146;
pub const ZEND_AST_TYPE_INTERSECTION: _zend_ast_kind = 145;
pub const ZEND_AST_TYPE_UNION: _zend_ast_kind = 144;
pub const ZEND_AST_USE: _zend_ast_kind = 143;
pub const ZEND_AST_TRAIT_ADAPTATIONS: _zend_ast_kind = 142;
pub const ZEND_AST_NAME_LIST: _zend_ast_kind = 141;
pub const ZEND_AST_CLASS_CONST_DECL: _zend_ast_kind = 140;
pub const ZEND_AST_CONST_DECL: _zend_ast_kind = 139;
pub const ZEND_AST_PROP_DECL: _zend_ast_kind = 138;
pub const ZEND_AST_CLOSURE_USES: _zend_ast_kind = 137;
pub const ZEND_AST_PARAM_LIST: _zend_ast_kind = 136;
pub const ZEND_AST_CATCH_LIST: _zend_ast_kind = 135;
pub const ZEND_AST_SWITCH_LIST: _zend_ast_kind = 134;
pub const ZEND_AST_IF: _zend_ast_kind = 133;
pub const ZEND_AST_STMT_LIST: _zend_ast_kind = 132;
pub const ZEND_AST_EXPR_LIST: _zend_ast_kind = 131;
pub const ZEND_AST_ENCAPS_LIST: _zend_ast_kind = 130;
pub const ZEND_AST_ARRAY: _zend_ast_kind = 129;
pub const ZEND_AST_ARG_LIST: _zend_ast_kind = 128;
pub const ZEND_AST_PROPERTY_HOOK: _zend_ast_kind = 73;
pub const ZEND_AST_ARROW_FUNC: _zend_ast_kind = 72;
pub const ZEND_AST_CLASS: _zend_ast_kind = 71;
pub const ZEND_AST_METHOD: _zend_ast_kind = 70;
pub const ZEND_AST_CLOSURE: _zend_ast_kind = 69;
pub const ZEND_AST_FUNC_DECL: _zend_ast_kind = 68;
pub const ZEND_AST_ZNODE: _zend_ast_kind = 67;
pub const ZEND_AST_OP_ARRAY: _zend_ast_kind = 66;
pub const ZEND_AST_CONSTANT: _zend_ast_kind = 65;
pub const ZEND_AST_ZVAL: _zend_ast_kind = 64;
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
pub type zend_stream_fsizer_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> size_t,
>;
pub type zend_stream_reader_t = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_char,
        size_t,
    ) -> ssize_t,
>;
pub type zend_stream_closer_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stream {
    pub handle: *mut ::core::ffi::c_void,
    pub isatty: ::core::ffi::c_int,
    pub reader: zend_stream_reader_t,
    pub fsizer: zend_stream_fsizer_t,
    pub closer: zend_stream_closer_t,
}
pub type zend_stream = _zend_stream;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_file_handle {
    pub handle: C2RustUnnamed_15,
    pub filename: *mut zend_string,
    pub opened_path: *mut zend_string,
    pub type_0: uint8_t,
    pub primary_script: bool,
    pub in_list: bool,
    pub buf: *mut ::core::ffi::c_char,
    pub len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub fp: *mut FILE,
    pub stream: zend_stream,
}
pub type zend_file_handle = _zend_file_handle;
pub type zend_stat_t = stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct siginfo_t {
    pub si_signo: ::core::ffi::c_int,
    pub si_errno: ::core::ffi::c_int,
    pub si_code: ::core::ffi::c_int,
    pub __pad0: ::core::ffi::c_int,
    pub _sifields: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
    pub _pad: [::core::ffi::c_int; 28],
    pub _kill: C2RustUnnamed_25,
    pub _timer: C2RustUnnamed_24,
    pub _rt: C2RustUnnamed_23,
    pub _sigchld: C2RustUnnamed_22,
    pub _sigfault: C2RustUnnamed_19,
    pub _sigpoll: C2RustUnnamed_18,
    pub _sigsys: C2RustUnnamed_17,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub _call_addr: *mut ::core::ffi::c_void,
    pub _syscall: ::core::ffi::c_int,
    pub _arch: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub si_band: ::core::ffi::c_long,
    pub si_fd: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub si_addr: *mut ::core::ffi::c_void,
    pub si_addr_lsb: ::core::ffi::c_short,
    pub _bounds: C2RustUnnamed_20,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_20 {
    pub _addr_bnd: C2RustUnnamed_21,
    pub _pkey: __uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_21 {
    pub _lower: *mut ::core::ffi::c_void,
    pub _upper: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_22 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_status: ::core::ffi::c_int,
    pub si_utime: __clock_t,
    pub si_stime: __clock_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_23 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_24 {
    pub si_tid: ::core::ffi::c_int,
    pub si_overrun: ::core::ffi::c_int,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_25 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
}
pub type __sighandler_t = Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sigaction {
    pub __sigaction_handler: C2RustUnnamed_26,
    pub sa_mask: __sigset_t,
    pub sa_flags: ::core::ffi::c_int,
    pub sa_restorer: Option<unsafe extern "C" fn() -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_26 {
    pub sa_handler: __sighandler_t,
    pub sa_sigaction: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut siginfo_t,
            *mut ::core::ffi::c_void,
        ) -> (),
    >,
}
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
pub type zend_arena = _zend_arena;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arena {
    pub ptr: *mut ::core::ffi::c_char,
    pub end: *mut ::core::ffi::c_char,
    pub prev: *mut zend_arena,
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
pub type _zend_compile_position = ::core::ffi::c_uint;
pub const ZEND_COMPILE_POSITION_AFTER_OPEN_TAG: _zend_compile_position = 2;
pub const ZEND_COMPILE_POSITION_AT_OPEN_TAG: _zend_compile_position = 1;
pub const ZEND_COMPILE_POSITION_AT_SHEBANG: _zend_compile_position = 0;
pub type zend_compile_position = _zend_compile_position;
pub type C2RustUnnamed_27 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_27 = 8;
pub const _ISpunct: C2RustUnnamed_27 = 4;
pub const _IScntrl: C2RustUnnamed_27 = 2;
pub const _ISblank: C2RustUnnamed_27 = 1;
pub const _ISgraph: C2RustUnnamed_27 = 32768;
pub const _ISprint: C2RustUnnamed_27 = 16384;
pub const _ISspace: C2RustUnnamed_27 = 8192;
pub const _ISxdigit: C2RustUnnamed_27 = 4096;
pub const _ISdigit: C2RustUnnamed_27 = 2048;
pub const _ISalpha: C2RustUnnamed_27 = 1024;
pub const _ISlower: C2RustUnnamed_27 = 512;
pub const _ISupper: C2RustUnnamed_27 = 256;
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
// Hand-written bitfield accessors (round 549, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
pub struct phpdbg_signal_safe_mem {
    pub mem: *mut ::core::ffi::c_char,
    pub allocated: bool,
    pub heap: *mut zend_mm_heap,
    pub old_heap: *mut zend_mm_heap,
}
pub type C2RustUnnamed_28 = ::core::ffi::c_uint;
pub const P_LOG: C2RustUnnamed_28 = 7;
pub const P_STDERR: C2RustUnnamed_28 = 6;
pub const P_STDOUT: C2RustUnnamed_28 = 5;
pub const P_WRITE: C2RustUnnamed_28 = 4;
pub const P_WRITELN: C2RustUnnamed_28 = 3;
pub const P_NOTICE: C2RustUnnamed_28 = 2;
pub const P_ERROR: C2RustUnnamed_28 = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_generator_node {
    pub parent: *mut zend_generator,
    pub children: uint32_t,
    pub child: C2RustUnnamed_30,
    pub ptr: C2RustUnnamed_29,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_29 {
    pub leaf: *mut zend_generator,
    pub root: *mut zend_generator,
}
pub type zend_generator = _zend_generator;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_generator {
    pub std: zend_object,
    pub execute_data: *mut zend_execute_data,
    pub frozen_call_stack: *mut zend_execute_data,
    pub value: zval,
    pub key: zval,
    pub retval: zval,
    pub send_target: *mut zval,
    pub largest_used_integer_key: zend_long,
    pub values: zval,
    pub node: zend_generator_node,
    pub execute_fake: zend_execute_data,
    pub func: *mut zend_function,
    pub flags: uint8_t,
}
pub type zend_generator_node = _zend_generator_node;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_30 {
    pub ht: *mut HashTable,
    pub single: *mut zend_generator,
}
pub type phpdbg_param_type = ::core::ffi::c_uint;
pub const RUN_PARAM: phpdbg_param_type = 15;
pub const ORIG_PARAM: phpdbg_param_type = 14;
pub const OP_PARAM: phpdbg_param_type = 13;
pub const COND_PARAM: phpdbg_param_type = 12;
pub const SHELL_PARAM: phpdbg_param_type = 11;
pub const EVAL_PARAM: phpdbg_param_type = 10;
pub const STACK_PARAM: phpdbg_param_type = 9;
pub const NUMERIC_METHOD_PARAM: phpdbg_param_type = 8;
pub const NUMERIC_FUNCTION_PARAM: phpdbg_param_type = 7;
pub const NUMERIC_PARAM: phpdbg_param_type = 6;
pub const STR_PARAM: phpdbg_param_type = 5;
pub const METHOD_PARAM: phpdbg_param_type = 4;
pub const NUMERIC_FILE_PARAM: phpdbg_param_type = 3;
pub const FILE_PARAM: phpdbg_param_type = 2;
pub const ADDR_PARAM: phpdbg_param_type = 1;
pub const EMPTY_PARAM: phpdbg_param_type = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_param {
    pub type_0: phpdbg_param_type,
    pub num: zend_long,
    pub addr: zend_ulong,
    pub file: C2RustUnnamed_32,
    pub method: C2RustUnnamed_31,
    pub str_0: *mut ::core::ffi::c_char,
    pub len: size_t,
    pub next: *mut phpdbg_param_t,
    pub top: *mut phpdbg_param_t,
}
pub type phpdbg_param_t = _phpdbg_param;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_31 {
    pub class: *mut ::core::ffi::c_char,
    pub name: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_32 {
    pub name: *mut ::core::ffi::c_char,
    pub line: zend_ulong,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_frame_t {
    pub num: ::core::ffi::c_int,
    pub generator: *mut zend_generator,
    pub execute_data: *mut zend_execute_data,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_lexer_data {
    pub len: ::core::ffi::c_uint,
    pub text: *mut ::core::ffi::c_uchar,
    pub cursor: *mut ::core::ffi::c_uchar,
    pub marker: *mut ::core::ffi::c_uchar,
    pub ctxmarker: *mut ::core::ffi::c_uchar,
    pub state: ::core::ffi::c_int,
}
pub type zend_phpdbg_globals = _zend_phpdbg_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_phpdbg_globals {
    pub bp: [HashTable; 11],
    pub registered: HashTable,
    pub seek: HashTable,
    pub seek_ex: *mut zend_execute_data,
    pub handled_exception: *mut zend_object,
    pub frame: phpdbg_frame_t,
    pub last_line: uint32_t,
    pub cur_command: *mut ::core::ffi::c_char,
    pub lexer: phpdbg_lexer_data,
    pub parser_stack: *mut phpdbg_param_t,
    pub old_sigsegv_signal: sigaction,
    pub watch_userfaultfd: ::core::ffi::c_int,
    pub watch_userfault_thread: pthread_t,
    pub watchpoint_tree: phpdbg_btree,
    pub watch_HashTables: phpdbg_btree,
    pub watch_elements: HashTable,
    pub watch_collisions: HashTable,
    pub watch_recreation: HashTable,
    pub watch_free: HashTable,
    pub watchlist_mem: *mut HashTable,
    pub original_watchlist_mem: *mut HashTable,
    pub watchlist_mem_backup: *mut HashTable,
    pub watchpoint_hit: bool,
    pub original_free_function: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
    >,
    pub watch_tmp: *mut phpdbg_watch_element,
    pub exec: *mut ::core::ffi::c_char,
    pub exec_len: size_t,
    pub ops: *mut zend_op_array,
    pub retval: zval,
    pub bp_count: ::core::ffi::c_int,
    pub vmret: ::core::ffi::c_int,
    pub in_execution: bool,
    pub unclean_eval: bool,
    pub compile_file: Option<
        unsafe extern "C" fn(
            *mut zend_file_handle,
            ::core::ffi::c_int,
        ) -> *mut zend_op_array,
    >,
    pub init_compile_file: Option<
        unsafe extern "C" fn(
            *mut zend_file_handle,
            ::core::ffi::c_int,
        ) -> *mut zend_op_array,
    >,
    pub compile_string: Option<
        unsafe extern "C" fn(
            *mut zend_string,
            *const ::core::ffi::c_char,
            zend_compile_position,
        ) -> *mut zend_op_array,
    >,
    pub file_sources: HashTable,
    pub oplog_arena: *mut zend_arena,
    pub oplog_list: *mut phpdbg_oplog_list,
    pub oplog_cur: *mut phpdbg_oplog_entry,
    pub io: [C2RustUnnamed_34; 3],
    pub php_stdiop_write: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *const ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub err_buf: C2RustUnnamed_33,
    pub req_id: zend_ulong,
    pub prompt: [*mut ::core::ffi::c_char; 2],
    pub colors: [*const phpdbg_color_t; 3],
    pub buffer: *mut ::core::ffi::c_char,
    pub last_was_newline: bool,
    pub stdin_file: *mut FILE,
    pub orig_url_wrap_php: *const php_stream_wrapper,
    pub input_buffer: [::core::ffi::c_char; 500],
    pub input_buflen: ::core::ffi::c_int,
    pub sigsafe_mem: phpdbg_signal_safe_mem,
    pub sigsegv_bailout: *mut sigjmp_buf,
    pub flags: uint64_t,
    pub sapi_name_ptr: *mut ::core::ffi::c_char,
    pub lines: zend_ulong,
}
pub type phpdbg_color_t = _phpdbg_color_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_color_t {
    pub name: *mut ::core::ffi::c_char,
    pub name_length: size_t,
    pub code: [::core::ffi::c_char; 12],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_33 {
    pub active: bool,
    pub type_0: ::core::ffi::c_int,
    pub fd: ::core::ffi::c_int,
    pub msg: *mut ::core::ffi::c_char,
    pub msglen: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_34 {
    pub fd: ::core::ffi::c_int,
}
pub type phpdbg_oplog_entry = _phpdbg_oplog_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_oplog_entry {
    pub next: *mut phpdbg_oplog_entry,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub filename: *mut zend_string,
    pub opcodes: *mut zend_op,
    pub op: *mut zend_op,
}
pub type phpdbg_oplog_list = _phpdbg_oplog_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_oplog_list {
    pub prev: *mut phpdbg_oplog_list,
    pub start: phpdbg_oplog_entry,
}
pub type phpdbg_watch_element = _phpdbg_watch_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_watch_element {
    pub id: uint32_t,
    pub watch: *mut phpdbg_watchpoint_t,
    pub flags: ::core::ffi::c_char,
    pub child: *mut _phpdbg_watch_element,
    pub parent: *mut _phpdbg_watch_element,
    pub child_container: HashTable,
    pub parent_container: *mut HashTable,
    pub name_in_parent: *mut zend_string,
    pub str_0: *mut zend_string,
    pub backup: C2RustUnnamed_35,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_35 {
    pub zv: zval,
    pub ref_0: zend_refcounted,
    pub ht: HashTable,
}
pub type phpdbg_watchpoint_t = _phpdbg_watchpoint_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_watchpoint_t {
    pub addr: C2RustUnnamed_37,
    pub size: size_t,
    pub type_0: phpdbg_watchtype,
    pub ref_0: *mut zend_refcounted,
    pub elements: HashTable,
    pub coll: *mut phpdbg_watch_collision,
    pub backup: C2RustUnnamed_36,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_36 {
    pub zv: zval,
    pub bucket: Bucket,
    pub ref_0: zend_refcounted,
    pub ht: HashTable,
    pub str_0: *mut zend_string,
}
pub type phpdbg_watch_collision = _phpdbg_watch_collision;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_watch_collision {
    pub ref_0: phpdbg_watchpoint_t,
    pub reference: phpdbg_watchpoint_t,
    pub parents: HashTable,
}
pub type phpdbg_watchtype = ::core::ffi::c_uint;
pub const WATCH_ON_BUCKET: phpdbg_watchtype = 5;
pub const WATCH_ON_HASHDATA: phpdbg_watchtype = 4;
pub const WATCH_ON_STR: phpdbg_watchtype = 3;
pub const WATCH_ON_REFCOUNTED: phpdbg_watchtype = 2;
pub const WATCH_ON_HASHTABLE: phpdbg_watchtype = 1;
pub const WATCH_ON_ZVAL: phpdbg_watchtype = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_37 {
    pub zv: *mut zval,
    pub ref_0: *mut zend_refcounted,
    pub bucket: *mut Bucket,
    pub ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_btree {
    pub count: zend_ulong,
    pub depth: zend_ulong,
    pub persistent: bool,
    pub branch: *mut phpdbg_btree_branch,
}
pub type phpdbg_btree_branch = _phpdbg_btree_branch;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _phpdbg_btree_branch {
    pub branches: [*mut phpdbg_btree_branch; 2],
    pub result: phpdbg_btree_result,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_btree_result {
    pub idx: zend_ulong,
    pub ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_element_t {
    pub name: *mut ::core::ffi::c_char,
    pub name_length: size_t,
    pub id: ::core::ffi::c_int,
}
pub type phpdbg_element_t = _phpdbg_element_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct winsize {
    pub ws_row: ::core::ffi::c_ushort,
    pub ws_col: ::core::ffi::c_ushort,
    pub ws_xpixel: ::core::ffi::c_ushort,
    pub ws_ypixel: ::core::ffi::c_ushort,
}
pub type phpdbg_parse_var_func = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_char,
        size_t,
        *mut ::core::ffi::c_char,
        size_t,
        *mut HashTable,
        *mut zval,
    ) -> ::core::ffi::c_int,
>;
pub type phpdbg_parse_var_with_arg_func = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_char,
        size_t,
        *mut ::core::ffi::c_char,
        size_t,
        *mut HashTable,
        *mut zval,
        *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
pub const IS_CONSTANT_AST: ::core::ffi::c_int = 11;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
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
pub const ZEND_FETCH_CLASS_NO_AUTOLOAD: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const ZEND_LAST_CATCH: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_CATCH: ::core::ffi::c_int = 107 as ::core::ffi::c_int;
pub const STDIN_FILENO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn _zend_handle_numeric_str(
    mut key: *const ::core::ffi::c_char,
    mut length: size_t,
    mut idx: *mut zend_ulong,
) -> bool {
    let mut tmp: *const ::core::ffi::c_char = key;
    if (*tmp as ::core::ffi::c_int > '9' as i32) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return 0 as ::core::ffi::c_int != 0
    } else if (*tmp as ::core::ffi::c_int) < '0' as i32 {
        if *tmp as ::core::ffi::c_int != '-' as i32 {
            return 0 as ::core::ffi::c_int != 0;
        }
        tmp = tmp.offset(1);
        if *tmp as ::core::ffi::c_int > '9' as i32
            || (*tmp as ::core::ffi::c_int) < '0' as i32
        {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    return _zend_handle_numeric_str_ex(key, length, idx);
}
#[inline(always)]
unsafe extern "C" fn zend_symtable_str_find(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zval {
    let mut idx: zend_ulong = 0;
    if _zend_handle_numeric_str(str, len, &raw mut idx) {
        return zend_hash_index_find(ht, idx)
    } else {
        return zend_hash_str_find(ht, str, len)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || php_zend_type_core::value_is_nonzero(instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_string_tolower(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_tolower_ex(str, false_0 != 0);
}
pub const O_ASYNC: ::core::ffi::c_int = 0o20000 as ::core::ffi::c_int;
pub const F_GETFL: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const F_SETFL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const __F_SETOWN: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const F_SETOWN: ::core::ffi::c_int = __F_SETOWN;
pub const FASYNC: ::core::ffi::c_int = O_ASYNC;
static mut colors: [phpdbg_color_t; 26] = [_phpdbg_color_t {
    name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    name_length: 0,
    code: [0; 12],
}; 26];
static mut elements: [phpdbg_element_t; 4] = [_phpdbg_element_t {
    name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    name_length: 0,
    id: 0,
}; 4];
#[no_mangle]
pub unsafe extern "C" fn phpdbg_is_numeric(
    mut str: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(str.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    while *str != 0 {
        if *(*__ctype_b_loc())
            .offset(*str as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0 || *str as ::core::ffi::c_int == '-' as i32
        {
            str = str.offset(1);
        } else {
            return *(*__ctype_b_loc())
                .offset(*str as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_is_empty(
    mut str: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(str.is_null()) {
        return 1 as ::core::ffi::c_int;
    }
    while *str != 0 {
        if *(*__ctype_b_loc())
            .offset(*str as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
        {
            str = str.offset(1);
        } else {
            return 0 as ::core::ffi::c_int
        }
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_is_addr(
    mut str: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return (php_zend_type_core::value_is_nonzero(*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        && php_zend_type_core::value_is_nonzero(*str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        && memcmp(
            str as *const ::core::ffi::c_void,
            b"0x\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            2 as size_t,
        ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_is_class_method(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut class: *mut *mut ::core::ffi::c_char,
    mut method: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut sep: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if !strstr(str, b"#\0" as *const u8 as *const ::core::ffi::c_char).is_null() {
        return 0 as ::core::ffi::c_int;
    }
    if !strstr(str, b" \0" as *const u8 as *const ::core::ffi::c_char).is_null() {
        return 0 as ::core::ffi::c_int;
    }
    sep = strstr(str, b"::\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(sep.is_null()) || sep == str
        || sep.offset(2 as ::core::ffi::c_int as isize)
            == str.offset(len as isize).offset(-(1 as ::core::ffi::c_int as isize))
    {
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(class.is_null()) {
        if *str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\\' as i32
        {
            str = str.offset(1);
            len = len.wrapping_sub(1);
        }
        *class = _estrndup(str, sep.offset_from(str) as ::core::ffi::c_long as size_t);
        *(*class).offset(sep.offset_from(str) as ::core::ffi::c_long as isize) = 0
            as ::core::ffi::c_char;
    }
    if php_zend_type_core::ptr_is_present(method.is_null()) {
        *method = _estrndup(
            sep.offset(2 as ::core::ffi::c_int as isize),
            str
                .offset(len as isize)
                .offset_from(sep.offset(2 as ::core::ffi::c_int as isize))
                as ::core::ffi::c_long as size_t,
        );
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_resolve_path(
    mut path: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut resolved_name: [::core::ffi::c_char; 4096] = [0; 4096];
    if expand_filepath(path, &raw mut resolved_name as *mut ::core::ffi::c_char)
        .is_null()
    {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    return strdup(&raw mut resolved_name as *mut ::core::ffi::c_char);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_current_file() -> *const ::core::ffi::c_char {
    let mut file: *const ::core::ffi::c_char = zend_get_executed_filename();
    if memcmp(
        file as *const ::core::ffi::c_void,
        b"[no active file]\0" as *const u8 as *const ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t,
    ) == 0 as ::core::ffi::c_int
    {
        return phpdbg_globals.exec;
    }
    return file;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_get_function(
    mut fname: *const ::core::ffi::c_char,
    mut cname: *const ::core::ffi::c_char,
) -> *const zend_function {
    let mut func: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut lfname: *mut zend_string = zend_string_init(
        fname,
        strlen(fname),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut tmp: *mut zend_string = zend_string_tolower(lfname);
    zend_string_release(lfname as *mut zend_string);
    lfname = tmp;
    if php_zend_type_core::ptr_is_present(cname.is_null()) {
        let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
        let mut lcname: *mut zend_string = zend_string_init(
            cname,
            strlen(cname),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        tmp = zend_string_tolower(lcname);
        zend_string_release(lcname as *mut zend_string);
        lcname = tmp;
        ce = zend_lookup_class(lcname);
        zend_string_release(lcname as *mut zend_string);
        if php_zend_type_core::ptr_is_present(ce.is_null()) {
            func = zend_hash_find_ptr(
                &raw mut (*ce).function_table,
                lfname as *mut zend_string,
            ) as *mut zend_function;
        }
    } else {
        func = zend_hash_find_ptr(
            executor_globals.function_table,
            lfname as *mut zend_string,
        ) as *mut zend_function;
    }
    zend_string_release(lfname as *mut zend_string);
    return func;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_trim(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut new_len: *mut size_t,
) -> *mut ::core::ffi::c_char {
    let mut p: *const ::core::ffi::c_char = str;
    let mut new: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    while *(*__ctype_b_loc())
        .offset(*p as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
    {
        p = p.offset(1);
        len = len.wrapping_sub(1);
    }
    while php_zend_type_core::value_is_nonzero(*p as ::core::ffi::c_int)
        && *(*__ctype_b_loc())
            .offset(
                *p.offset(len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_uchar
                    as ::core::ffi::c_int as isize,
            ) as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
    {
        len = len.wrapping_sub(1);
    }
    if php_zend_type_core::value_is_zero(len) {
        new = _estrndup(
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 1]>() as size_t,
        );
        *new_len = 0 as size_t;
    } else {
        new = _estrndup(p, len);
        *new.offset(len as isize) = '\0' as i32 as ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_present(new_len.is_null()) {
            *new_len = len;
        }
    }
    return new;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_get_color(
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
) -> *const phpdbg_color_t {
    let mut color: *const phpdbg_color_t = &raw const colors as *const phpdbg_color_t;
    while php_zend_type_core::ptr_is_present(color.is_null()) && php_zend_type_core::ptr_is_present((*color).name.is_null()) {
        if name_length == (*color).name_length
            && memcmp(
                name as *const ::core::ffi::c_void,
                (*color).name as *const ::core::ffi::c_void,
                name_length,
            ) == SUCCESS as ::core::ffi::c_int
        {
            return color;
        }
        color = color.offset(1);
    }
    return ::core::ptr::null::<phpdbg_color_t>();
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_set_color(
    mut element: ::core::ffi::c_int,
    mut color: *const phpdbg_color_t,
) {
    phpdbg_globals.colors[element as usize] = color;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_set_color_ex(
    mut element: ::core::ffi::c_int,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
) {
    let mut color: *const phpdbg_color_t = phpdbg_get_color(name, name_length);
    if php_zend_type_core::ptr_is_present(color.is_null()) {
        phpdbg_set_color(element, color);
    } else {
        phpdbg_globals.colors[element as usize] = &raw const colors
            as *const phpdbg_color_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_get_colors() -> *const phpdbg_color_t {
    return &raw const colors as *const phpdbg_color_t;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_get_element(
    mut name: *const ::core::ffi::c_char,
    mut len: size_t,
) -> ::core::ffi::c_int {
    let mut element: *const phpdbg_element_t = &raw const elements
        as *const phpdbg_element_t;
    while php_zend_type_core::ptr_is_present(element.is_null()) && php_zend_type_core::ptr_is_present((*element).name.is_null()) {
        if len == (*element).name_length {
            if strncasecmp(name, (*element).name, len) == SUCCESS as ::core::ffi::c_int {
                return (*element).id;
            }
        }
        element = element.offset(1);
    }
    return PHPDBG_COLOR_INVALID;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_set_prompt(mut prompt: *const ::core::ffi::c_char) {
    if !phpdbg_globals.prompt[1 as ::core::ffi::c_int as usize].is_null() {
        free(
            phpdbg_globals.prompt[1 as ::core::ffi::c_int as usize]
                as *mut ::core::ffi::c_void,
        );
        phpdbg_globals.prompt[1 as ::core::ffi::c_int as usize] = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
    }
    if !phpdbg_globals.prompt[0 as ::core::ffi::c_int as usize].is_null() {
        free(
            phpdbg_globals.prompt[0 as ::core::ffi::c_int as usize]
                as *mut ::core::ffi::c_void,
        );
        phpdbg_globals.prompt[0 as ::core::ffi::c_int as usize] = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
    }
    phpdbg_globals.prompt[0 as ::core::ffi::c_int as usize] = strdup(prompt);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_get_prompt() -> *const ::core::ffi::c_char {
    if !phpdbg_globals.prompt[1 as ::core::ffi::c_int as usize].is_null() {
        return phpdbg_globals.prompt[1 as ::core::ffi::c_int as usize];
    }
    let mut pos: uint32_t = 0 as uint32_t;
    let mut end: uint32_t = strlen(
        phpdbg_globals.prompt[0 as ::core::ffi::c_int as usize],
    ) as uint32_t;
    let mut unicode_warned: bool = false_0 != 0;
    while pos < end {
        if *phpdbg_globals.prompt[0 as ::core::ffi::c_int as usize].offset(pos as isize)
            as ::core::ffi::c_int & 0x80 as ::core::ffi::c_int != 0
        {
            *phpdbg_globals
                .prompt[0 as ::core::ffi::c_int as usize]
                .offset(pos as isize) = '?' as i32 as ::core::ffi::c_char;
            if !unicode_warned {
                zend_error(
                    E_WARNING,
                    b"prompt contains unsupported unicode characters\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                unicode_warned = true_0 != 0;
            }
        }
        pos = pos.wrapping_add(1);
    }
    if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_COLOURED) {
        ({
            let mut __x: ::core::ffi::c_int = asprintf(
                (&raw mut phpdbg_globals.prompt as *mut *mut ::core::ffi::c_char)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut *mut ::core::ffi::c_char,
                b"\x1B[%sm%s\x1B[0m \0" as *const u8 as *const ::core::ffi::c_char,
                &raw const (**(&raw mut phpdbg_globals.colors
                    as *mut *const phpdbg_color_t)
                    .offset(0 as ::core::ffi::c_int as isize))
                    .code as *const ::core::ffi::c_char,
                phpdbg_globals.prompt[0 as ::core::ffi::c_int as usize],
            ) as ::core::ffi::c_int;
        });
    } else {
        ({
            let mut __x: ::core::ffi::c_int = asprintf(
                (&raw mut phpdbg_globals.prompt as *mut *mut ::core::ffi::c_char)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut *mut ::core::ffi::c_char,
                b"%s \0" as *const u8 as *const ::core::ffi::c_char,
                phpdbg_globals.prompt[0 as ::core::ffi::c_int as usize],
            ) as ::core::ffi::c_int;
        });
    }
    return phpdbg_globals.prompt[1 as ::core::ffi::c_int as usize];
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_rebuild_symtable() -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(executor_globals.current_execute_data.is_null())
        || php_zend_type_core::ptr_is_absent((*executor_globals.current_execute_data).func.is_null())
    {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"No active op array!\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if zend_rebuild_symbol_table().is_null() {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"No active symbol table!\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_get_terminal_width() -> uint32_t {
    let mut columns: uint32_t = 0;
    let mut w: winsize = winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    columns = (if ioctl(fileno(stdout), TIOCGWINSZ as ::core::ffi::c_ulong, &raw mut w)
        as uint32_t == 0 as uint32_t
    {
        w.ws_col as ::core::ffi::c_int
    } else {
        80 as ::core::ffi::c_int
    }) as uint32_t;
    return columns;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_get_terminal_height() -> uint32_t {
    let mut lines: uint32_t = 0;
    let mut w: winsize = winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    lines = (if ioctl(fileno(stdout), TIOCGWINSZ as ::core::ffi::c_ulong, &raw mut w)
        as uint32_t == 0 as uint32_t
    {
        w.ws_row as ::core::ffi::c_int
    } else {
        40 as ::core::ffi::c_int
    }) as uint32_t;
    return lines;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_set_async_io(mut fd: ::core::ffi::c_int) {
    let mut flags: ::core::ffi::c_int = 0;
    fcntl(STDIN_FILENO, F_SETOWN, getpid());
    flags = fcntl(STDIN_FILENO, F_GETFL);
    fcntl(STDIN_FILENO, F_SETFL, flags | FASYNC);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_safe_class_lookup(
    mut name: *const ::core::ffi::c_char,
    mut name_length: ::core::ffi::c_int,
    mut ce: *mut *mut zend_class_entry,
) -> ::core::ffi::c_int {
    if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IN_SIGNAL_HANDLER) {
        if php_zend_type_core::ptr_is_absent(name.is_null()) || php_zend_type_core::value_is_zero(name_length) {
            return FAILURE as ::core::ffi::c_int;
        }
        if *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\\' as i32
        {
            name = name.offset(1 as ::core::ffi::c_int as isize);
            name_length -= 1 as ::core::ffi::c_int;
        }
        let mut __orig_bailout: *mut sigjmp_buf = phpdbg_globals.sigsegv_bailout;
        let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
            __jmpbuf: [0; 8],
            __mask_was_saved: 0,
            __saved_mask: __sigset_t { __val: [0; 16] },
        }; 1];
        phpdbg_globals.sigsegv_bailout = &raw mut __bailout;
        if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
            == 0 as ::core::ffi::c_int
        {
            *ce = zend_hash_str_find_ptr_lc(
                executor_globals.class_table,
                name,
                name_length as size_t,
            ) as *mut zend_class_entry;
        } else {
            phpdbg_globals.sigsegv_bailout = __orig_bailout;
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Could not fetch class %.*s, invalid data source\0" as *const u8
                    as *const ::core::ffi::c_char,
                name_length,
                name,
            );
        }
        phpdbg_globals.sigsegv_bailout = __orig_bailout;
    } else {
        let mut str_name: *mut zend_string = zend_string_init(
            name,
            name_length as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        *ce = zend_lookup_class(str_name);
        _efree(str_name as *mut ::core::ffi::c_void);
    }
    return if php_zend_type_core::ptr_is_present((*ce).is_null()) {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_get_property_key(
    mut key: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    if php_zend_type_core::value_is_nonzero(*key as ::core::ffi::c_int) {
        return key;
    }
    return strchr(key.offset(1 as ::core::ffi::c_int as isize), 0 as ::core::ffi::c_int)
        .offset(1 as ::core::ffi::c_int as isize);
}
unsafe extern "C" fn phpdbg_parse_variable_arg_wrapper(
    mut name: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut keyname: *mut ::core::ffi::c_char,
    mut keylen: size_t,
    mut parent: *mut HashTable,
    mut zv: *mut zval,
    mut callback: phpdbg_parse_var_func,
) -> ::core::ffi::c_int {
    return callback
        .expect("non-null function pointer")(name, len, keyname, keylen, parent, zv);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_parse_variable(
    mut input: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut parent: *mut HashTable,
    mut i: size_t,
    mut callback: phpdbg_parse_var_func,
    mut silent: bool,
) -> ::core::ffi::c_int {
    return phpdbg_parse_variable_with_arg(
        input,
        len,
        parent,
        i,
        ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_char,
                    size_t,
                    *mut ::core::ffi::c_char,
                    size_t,
                    *mut HashTable,
                    *mut zval,
                    phpdbg_parse_var_func,
                ) -> ::core::ffi::c_int,
            >,
            phpdbg_parse_var_with_arg_func,
        >(
            Some(
                phpdbg_parse_variable_arg_wrapper
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_char,
                        size_t,
                        *mut ::core::ffi::c_char,
                        size_t,
                        *mut HashTable,
                        *mut zval,
                        phpdbg_parse_var_func,
                    ) -> ::core::ffi::c_int,
            ),
        ),
        None,
        silent,
        ::core::mem::transmute::<
            phpdbg_parse_var_func,
            *mut ::core::ffi::c_void,
        >(callback),
    );
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_parse_variable_with_arg(
    mut input: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut parent: *mut HashTable,
    mut i: size_t,
    mut callback: phpdbg_parse_var_with_arg_func,
    mut step_cb: phpdbg_parse_var_with_arg_func,
    mut silent: bool,
    mut arg: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut ret: ::core::ffi::c_int = FAILURE as ::core::ffi::c_int;
    let mut new_index: bool = 1 as ::core::ffi::c_int != 0;
    let mut last_index: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut index_len: size_t = 0 as size_t;
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    if len < 2 as size_t || *input as ::core::ffi::c_int != '$' as i32 {
        current_block = 4180211977438565704;
    } else {
        current_block = 16658872821858055392;
    }
    loop {
        match current_block {
            4180211977438565704 => {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Malformed input\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return FAILURE as ::core::ffi::c_int;
            }
            _ => {
                let fresh0 = i;
                i = i.wrapping_add(1);
                if fresh0 < len {
                    if i == len {
                        new_index = 1 as ::core::ffi::c_int != 0;
                    } else {
                        match *input.offset(i as isize) as ::core::ffi::c_int {
                            91 => {
                                current_block = 2904935780059874614;
                                match current_block {
                                    2904935780059874614 => {
                                        new_index = 1 as ::core::ffi::c_int != 0;
                                    }
                                    987986481018586535 => {
                                        if new_index {
                                            last_index = input.offset(i as isize);
                                            new_index = 0 as ::core::ffi::c_int != 0;
                                        }
                                        if *input.offset(i.wrapping_sub(1 as size_t) as isize)
                                            as ::core::ffi::c_int == ']' as i32
                                        {
                                            current_block = 4180211977438565704;
                                            continue;
                                        }
                                        index_len = index_len.wrapping_add(1);
                                    }
                                    _ => {
                                        if php_zend_type_core::ptr_is_absent(last_index.is_null()) {
                                            current_block = 4180211977438565704;
                                            continue;
                                        }
                                        if *last_index
                                            .offset(index_len.wrapping_sub(1 as size_t) as isize)
                                            as ::core::ffi::c_int == '-' as i32
                                        {
                                            new_index = 1 as ::core::ffi::c_int != 0;
                                            index_len = index_len.wrapping_sub(1);
                                        }
                                    }
                                }
                            }
                            93 => {}
                            62 => {
                                current_block = 5866581941865648217;
                                match current_block {
                                    2904935780059874614 => {
                                        new_index = 1 as ::core::ffi::c_int != 0;
                                    }
                                    987986481018586535 => {
                                        if new_index {
                                            last_index = input.offset(i as isize);
                                            new_index = 0 as ::core::ffi::c_int != 0;
                                        }
                                        if *input.offset(i.wrapping_sub(1 as size_t) as isize)
                                            as ::core::ffi::c_int == ']' as i32
                                        {
                                            current_block = 4180211977438565704;
                                            continue;
                                        }
                                        index_len = index_len.wrapping_add(1);
                                    }
                                    _ => {
                                        if php_zend_type_core::ptr_is_absent(last_index.is_null()) {
                                            current_block = 4180211977438565704;
                                            continue;
                                        }
                                        if *last_index
                                            .offset(index_len.wrapping_sub(1 as size_t) as isize)
                                            as ::core::ffi::c_int == '-' as i32
                                        {
                                            new_index = 1 as ::core::ffi::c_int != 0;
                                            index_len = index_len.wrapping_sub(1);
                                        }
                                    }
                                }
                            }
                            _ => {
                                current_block = 987986481018586535;
                                match current_block {
                                    2904935780059874614 => {
                                        new_index = 1 as ::core::ffi::c_int != 0;
                                    }
                                    987986481018586535 => {
                                        if new_index {
                                            last_index = input.offset(i as isize);
                                            new_index = 0 as ::core::ffi::c_int != 0;
                                        }
                                        if *input.offset(i.wrapping_sub(1 as size_t) as isize)
                                            as ::core::ffi::c_int == ']' as i32
                                        {
                                            current_block = 4180211977438565704;
                                            continue;
                                        }
                                        index_len = index_len.wrapping_add(1);
                                    }
                                    _ => {
                                        if php_zend_type_core::ptr_is_absent(last_index.is_null()) {
                                            current_block = 4180211977438565704;
                                            continue;
                                        }
                                        if *last_index
                                            .offset(index_len.wrapping_sub(1 as size_t) as isize)
                                            as ::core::ffi::c_int == '-' as i32
                                        {
                                            new_index = 1 as ::core::ffi::c_int != 0;
                                            index_len = index_len.wrapping_sub(1);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if php_zend_type_core::value_is_nonzero(new_index as ::core::ffi::c_int) && php_zend_type_core::value_is_zero(index_len) {
                        let mut numkey: zend_ulong = 0;
                        let mut strkey: *mut zend_string = ::core::ptr::null_mut::<
                            zend_string,
                        >();
                        let mut __ht: *const HashTable = parent;
                        let mut __h: zend_ulong = 0;
                        let mut __key: *mut zend_string = ::core::ptr::null_mut::<
                            zend_string,
                        >();
                        let mut _idx: uint32_t = 0 as uint32_t;
                        let mut _size: size_t = (::core::mem::size_of::<zval>()
                            as size_t)
                            .wrapping_add(
                                ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t)
                                    as size_t)
                                    .wrapping_mul(
                                        (::core::mem::size_of::<Bucket>() as size_t)
                                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                                    ),
                            );
                        let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
                            as *mut ::core::ffi::c_char)
                            .offset((_idx as size_t).wrapping_mul(_size) as isize)
                            as *mut zval;
                        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
                        while php_zend_type_core::value_is_positive(_count) {
                            let mut _z: *mut zval = __z;
                            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t)
                            {
                                __z = __z.offset(1);
                                __h = _idx as zend_ulong;
                                _idx = _idx.wrapping_add(1);
                            } else {
                                let mut _p: *mut Bucket = __z as *mut Bucket;
                                __z = &raw mut (*_p
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .val as *mut zval;
                                __h = (*_p).h;
                                __key = (*_p).key as *mut zend_string;
                                if 1 as ::core::ffi::c_int != 0
                                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                                {
                                    _z = (*_z).value.zv as *mut zval;
                                }
                            }
                            if !((zval_get_type(_z) as ::core::ffi::c_int
                                == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0)
                            {
                                numkey = __h;
                                strkey = __key;
                                zv = _z;
                                if i == len
                                    || i == len.wrapping_sub(1 as size_t)
                                        && *input.offset(len.wrapping_sub(1 as size_t) as isize)
                                            as ::core::ffi::c_int == ']' as i32
                                {
                                    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                        ::core::ffi::c_char,
                                    >();
                                    let mut propkey: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                        ::core::ffi::c_char,
                                    >();
                                    let mut namelen: size_t = 0;
                                    let mut keylen: size_t = 0;
                                    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                        ::core::ffi::c_char,
                                    >();
                                    let mut keyname: *mut ::core::ffi::c_char = _estrndup(
                                        last_index,
                                        index_len,
                                    );
                                    if php_zend_type_core::ptr_is_present(strkey.is_null()) {
                                        key = &raw mut (*strkey).val as *mut ::core::ffi::c_char;
                                        keylen = (*strkey).len;
                                    } else {
                                        keylen = zend_spprintf(
                                            &raw mut key,
                                            0 as size_t,
                                            b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                                            numkey,
                                        );
                                    }
                                    propkey = phpdbg_get_property_key(key);
                                    namelen = i.wrapping_add(keylen).wrapping_add(2 as size_t);
                                    name = (if 0 != 0 {
                                        if namelen <= 8 as size_t {
                                            _emalloc_8()
                                        } else if namelen <= 16 as size_t {
                                            _emalloc_16()
                                        } else if namelen <= 24 as size_t {
                                            _emalloc_24()
                                        } else if namelen <= 32 as size_t {
                                            _emalloc_32()
                                        } else if namelen <= 40 as size_t {
                                            _emalloc_40()
                                        } else if namelen <= 48 as size_t {
                                            _emalloc_48()
                                        } else if namelen <= 56 as size_t {
                                            _emalloc_56()
                                        } else if namelen <= 64 as size_t {
                                            _emalloc_64()
                                        } else if namelen <= 80 as size_t {
                                            _emalloc_80()
                                        } else if namelen <= 96 as size_t {
                                            _emalloc_96()
                                        } else if namelen <= 112 as size_t {
                                            _emalloc_112()
                                        } else if namelen <= 128 as size_t {
                                            _emalloc_128()
                                        } else if namelen <= 160 as size_t {
                                            _emalloc_160()
                                        } else if namelen <= 192 as size_t {
                                            _emalloc_192()
                                        } else if namelen <= 224 as size_t {
                                            _emalloc_224()
                                        } else if namelen <= 256 as size_t {
                                            _emalloc_256()
                                        } else if namelen <= 320 as size_t {
                                            _emalloc_320()
                                        } else if namelen <= 384 as size_t {
                                            _emalloc_384()
                                        } else if namelen <= 448 as size_t {
                                            _emalloc_448()
                                        } else if namelen <= 512 as size_t {
                                            _emalloc_512()
                                        } else if namelen <= 640 as size_t {
                                            _emalloc_640()
                                        } else if namelen <= 768 as size_t {
                                            _emalloc_768()
                                        } else if namelen <= 896 as size_t {
                                            _emalloc_896()
                                        } else if namelen <= 1024 as size_t {
                                            _emalloc_1024()
                                        } else if namelen <= 1280 as size_t {
                                            _emalloc_1280()
                                        } else if namelen <= 1536 as size_t {
                                            _emalloc_1536()
                                        } else if namelen <= 1792 as size_t {
                                            _emalloc_1792()
                                        } else if namelen <= 2048 as size_t {
                                            _emalloc_2048()
                                        } else if namelen <= 2560 as size_t {
                                            _emalloc_2560()
                                        } else if namelen <= 3072 as size_t {
                                            _emalloc_3072()
                                        } else if namelen <= ZEND_MM_MAX_LARGE_SIZE {
                                            _emalloc_large(namelen)
                                        } else {
                                            _emalloc_huge(namelen)
                                        }
                                    } else {
                                        _emalloc(namelen)
                                    }) as *mut ::core::ffi::c_char;
                                    namelen = ap_php_snprintf(
                                        name,
                                        namelen,
                                        b"%.*s%.*s%s\0" as *const u8 as *const ::core::ffi::c_char,
                                        i as ::core::ffi::c_int,
                                        input,
                                        keylen
                                            .wrapping_sub(
                                                propkey.offset_from(key) as ::core::ffi::c_long as size_t,
                                            ) as ::core::ffi::c_int,
                                        propkey,
                                        if *input.offset(len.wrapping_sub(1 as size_t) as isize)
                                            as ::core::ffi::c_int == ']' as i32
                                        {
                                            b"]\0" as *const u8 as *const ::core::ffi::c_char
                                        } else {
                                            b"\0" as *const u8 as *const ::core::ffi::c_char
                                        },
                                    ) as size_t;
                                    if php_zend_type_core::ptr_is_absent(strkey.is_null()) {
                                        _efree(key as *mut ::core::ffi::c_void);
                                    }
                                    ret = if callback
                                        .expect(
                                            "non-null function pointer",
                                        )(name, namelen, keyname, index_len, parent, zv, arg)
                                        == SUCCESS as ::core::ffi::c_int
                                        || ret == SUCCESS as ::core::ffi::c_int
                                    {
                                        SUCCESS as ::core::ffi::c_int
                                    } else {
                                        FAILURE as ::core::ffi::c_int
                                    };
                                } else {
                                    loop {
                                        if zval_get_type(zv) as ::core::ffi::c_int == IS_OBJECT {
                                            if step_cb.is_some() {
                                                let mut name_0: *mut ::core::ffi::c_char = _estrndup(
                                                    input,
                                                    i,
                                                );
                                                let mut keyname_0: *mut ::core::ffi::c_char = _estrndup(
                                                    last_index,
                                                    index_len,
                                                );
                                                ret = if step_cb
                                                    .expect(
                                                        "non-null function pointer",
                                                    )(name_0, i, keyname_0, index_len, parent, zv, arg)
                                                    == SUCCESS as ::core::ffi::c_int
                                                    || ret == SUCCESS as ::core::ffi::c_int
                                                {
                                                    SUCCESS as ::core::ffi::c_int
                                                } else {
                                                    FAILURE as ::core::ffi::c_int
                                                };
                                            }
                                            phpdbg_parse_variable_with_arg(
                                                input,
                                                len,
                                                (*(*(*zv).value.obj).handlers)
                                                    .get_properties
                                                    .expect(
                                                        "non-null function pointer",
                                                    )((*zv).value.obj as *mut zend_object),
                                                i,
                                                callback,
                                                step_cb,
                                                silent,
                                                arg,
                                            );
                                            break;
                                        } else if zval_get_type(zv) as ::core::ffi::c_int
                                            == IS_ARRAY
                                        {
                                            if step_cb.is_some() {
                                                let mut name_1: *mut ::core::ffi::c_char = _estrndup(
                                                    input,
                                                    i,
                                                );
                                                let mut keyname_1: *mut ::core::ffi::c_char = _estrndup(
                                                    last_index,
                                                    index_len,
                                                );
                                                ret = if step_cb
                                                    .expect(
                                                        "non-null function pointer",
                                                    )(name_1, i, keyname_1, index_len, parent, zv, arg)
                                                    == SUCCESS as ::core::ffi::c_int
                                                    || ret == SUCCESS as ::core::ffi::c_int
                                                {
                                                    SUCCESS as ::core::ffi::c_int
                                                } else {
                                                    FAILURE as ::core::ffi::c_int
                                                };
                                            }
                                            phpdbg_parse_variable_with_arg(
                                                input,
                                                len,
                                                (*zv).value.arr as *mut HashTable,
                                                i,
                                                callback,
                                                step_cb,
                                                silent,
                                                arg,
                                            );
                                            break;
                                        } else {
                                            if !(zval_get_type(zv) as ::core::ffi::c_int
                                                == IS_REFERENCE)
                                            {
                                                break;
                                            }
                                            if step_cb.is_some() {
                                                let mut name_2: *mut ::core::ffi::c_char = _estrndup(
                                                    input,
                                                    i,
                                                );
                                                let mut keyname_2: *mut ::core::ffi::c_char = _estrndup(
                                                    last_index,
                                                    index_len,
                                                );
                                                ret = if step_cb
                                                    .expect(
                                                        "non-null function pointer",
                                                    )(name_2, i, keyname_2, index_len, parent, zv, arg)
                                                    == SUCCESS as ::core::ffi::c_int
                                                    || ret == SUCCESS as ::core::ffi::c_int
                                                {
                                                    SUCCESS as ::core::ffi::c_int
                                                } else {
                                                    FAILURE as ::core::ffi::c_int
                                                };
                                            }
                                            if (zval_get_type(zv) as ::core::ffi::c_int
                                                == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                                as ::core::ffi::c_long != 0
                                            {
                                                zv = &raw mut (*(*zv).value.ref_0).val as *mut zval;
                                            }
                                        }
                                    }
                                }
                            }
                            _count = _count.wrapping_sub(1);
                        }
                        return ret;
                    } else if new_index {
                        let mut last_chr: ::core::ffi::c_char = *last_index
                            .offset(index_len as isize);
                        *last_index.offset(index_len as isize) = 0
                            as ::core::ffi::c_char;
                        zv = zend_symtable_str_find(parent, last_index, index_len)
                            as *mut zval;
                        if php_zend_type_core::ptr_is_absent(zv.is_null()) {
                            if !silent {
                                phpdbg_print(
                                    P_ERROR as ::core::ffi::c_int,
                                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                    b"%.*s is undefined\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (if *input.offset(i as isize) as ::core::ffi::c_int
                                        == ']' as i32
                                    {
                                        i.wrapping_add(1 as size_t)
                                    } else {
                                        i
                                    }) as ::core::ffi::c_int,
                                    input,
                                );
                            }
                            return FAILURE as ::core::ffi::c_int;
                        }
                        while zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
                            zv = (*zv).value.zv as *mut zval;
                        }
                        *last_index.offset(index_len as isize) = last_chr;
                        if i == len {
                            let mut name_3: *mut ::core::ffi::c_char = _estrndup(
                                input,
                                i,
                            );
                            let mut keyname_3: *mut ::core::ffi::c_char = _estrndup(
                                last_index,
                                index_len,
                            );
                            ret = if callback
                                .expect(
                                    "non-null function pointer",
                                )(name_3, i, keyname_3, index_len, parent, zv, arg)
                                == SUCCESS as ::core::ffi::c_int
                                || ret == SUCCESS as ::core::ffi::c_int
                            {
                                SUCCESS as ::core::ffi::c_int
                            } else {
                                FAILURE as ::core::ffi::c_int
                            };
                        } else {
                            loop {
                                if zval_get_type(zv) as ::core::ffi::c_int == IS_OBJECT {
                                    if step_cb.is_some() {
                                        let mut name_4: *mut ::core::ffi::c_char = _estrndup(
                                            input,
                                            i,
                                        );
                                        let mut keyname_4: *mut ::core::ffi::c_char = _estrndup(
                                            last_index,
                                            index_len,
                                        );
                                        ret = if step_cb
                                            .expect(
                                                "non-null function pointer",
                                            )(name_4, i, keyname_4, index_len, parent, zv, arg)
                                            == SUCCESS as ::core::ffi::c_int
                                            || ret == SUCCESS as ::core::ffi::c_int
                                        {
                                            SUCCESS as ::core::ffi::c_int
                                        } else {
                                            FAILURE as ::core::ffi::c_int
                                        };
                                    }
                                    parent = (*(*(*zv).value.obj).handlers)
                                        .get_properties
                                        .expect(
                                            "non-null function pointer",
                                        )((*zv).value.obj as *mut zend_object);
                                    break;
                                } else if zval_get_type(zv) as ::core::ffi::c_int
                                    == IS_ARRAY
                                {
                                    if step_cb.is_some() {
                                        let mut name_5: *mut ::core::ffi::c_char = _estrndup(
                                            input,
                                            i,
                                        );
                                        let mut keyname_5: *mut ::core::ffi::c_char = _estrndup(
                                            last_index,
                                            index_len,
                                        );
                                        ret = if step_cb
                                            .expect(
                                                "non-null function pointer",
                                            )(name_5, i, keyname_5, index_len, parent, zv, arg)
                                            == SUCCESS as ::core::ffi::c_int
                                            || ret == SUCCESS as ::core::ffi::c_int
                                        {
                                            SUCCESS as ::core::ffi::c_int
                                        } else {
                                            FAILURE as ::core::ffi::c_int
                                        };
                                    }
                                    parent = (*zv).value.arr as *mut HashTable;
                                    break;
                                } else if zval_get_type(zv) as ::core::ffi::c_int
                                    == IS_REFERENCE
                                {
                                    if step_cb.is_some() {
                                        let mut name_6: *mut ::core::ffi::c_char = _estrndup(
                                            input,
                                            i,
                                        );
                                        let mut keyname_6: *mut ::core::ffi::c_char = _estrndup(
                                            last_index,
                                            index_len,
                                        );
                                        ret = if step_cb
                                            .expect(
                                                "non-null function pointer",
                                            )(name_6, i, keyname_6, index_len, parent, zv, arg)
                                            == SUCCESS as ::core::ffi::c_int
                                            || ret == SUCCESS as ::core::ffi::c_int
                                        {
                                            SUCCESS as ::core::ffi::c_int
                                        } else {
                                            FAILURE as ::core::ffi::c_int
                                        };
                                    }
                                    if (zval_get_type(zv) as ::core::ffi::c_int
                                        == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        zv = &raw mut (*(*zv).value.ref_0).val as *mut zval;
                                    }
                                } else {
                                    phpdbg_print(
                                        P_ERROR as ::core::ffi::c_int,
                                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                        b"%.*s is nor an array nor an object\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        (if *input.offset(i as isize) as ::core::ffi::c_int
                                            == '>' as i32
                                        {
                                            i.wrapping_sub(1 as size_t)
                                        } else {
                                            i
                                        }) as ::core::ffi::c_int,
                                        input,
                                    );
                                    return FAILURE as ::core::ffi::c_int;
                                }
                            }
                        }
                        index_len = 0 as size_t;
                    }
                    current_block = 16658872821858055392;
                } else {
                    return ret
                }
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_is_auto_global(
    mut name: *mut ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return zend_is_auto_global_str(name, len as size_t) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_check_caught_ex(
    mut execute_data: *mut zend_execute_data,
    mut exception: *mut zend_object,
) -> bool {
    let mut op: *const zend_op = ::core::ptr::null::<zend_op>();
    let mut cur: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut op_num: uint32_t = 0;
    let mut i: uint32_t = 0;
    let mut op_array: *mut zend_op_array = &raw mut (*(*execute_data).func).op_array;
    if (*execute_data).opline
        >= &raw mut executor_globals.exception_op as *mut zend_op as *const zend_op
        && (*execute_data).opline
            < (&raw mut executor_globals.exception_op as *mut zend_op)
                .offset(3 as ::core::ffi::c_int as isize) as *const zend_op
        && php_zend_type_core::ptr_is_present(executor_globals.opline_before_exception.is_null())
    {
        op = executor_globals.opline_before_exception;
    } else {
        op = (*execute_data).opline;
    }
    op_num = op.offset_from((*op_array).opcodes) as ::core::ffi::c_long as uint32_t;
    i = 0 as uint32_t;
    while i < (*op_array).last_try_catch as uint32_t
        && (*(*op_array).try_catch_array.offset(i as isize)).try_op <= op_num
    {
        let mut catch: uint32_t = (*(*op_array).try_catch_array.offset(i as isize))
            .catch_op;
        let mut finally: uint32_t = (*(*op_array).try_catch_array.offset(i as isize))
            .finally_op;
        if op_num <= catch || op_num <= finally {
            if php_zend_type_core::value_is_nonzero(finally) {
                return 1 as ::core::ffi::c_int != 0;
            }
            cur = (*op_array).opcodes.offset(catch as isize) as *mut zend_op;
            loop {
                let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<
                    zend_class_entry,
                >();
                ce = *(((*execute_data).run_time_cache as *mut ::core::ffi::c_char)
                    .offset(
                        ((*cur).extended_value
                            & !((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
                                as uint32_t) as isize,
                    ) as *mut *mut ::core::ffi::c_void)
                    .offset(0 as ::core::ffi::c_int as isize) as *mut zend_class_entry;
                if php_zend_type_core::ptr_is_absent(ce.is_null()) {
                    ce = zend_fetch_class_by_name(
                        (*((cur as *mut ::core::ffi::c_char)
                            .offset((*cur).op1.constant as int32_t as isize)
                            as *mut zval))
                            .value
                            .str_0 as *mut zend_string,
                        (*((cur as *mut ::core::ffi::c_char)
                            .offset((*cur).op1.constant as int32_t as isize)
                            as *mut zval)
                            .offset(1 as ::core::ffi::c_int as isize))
                            .value
                            .str_0 as *mut zend_string,
                        ZEND_FETCH_CLASS_NO_AUTOLOAD as uint32_t,
                    );
                    let ref mut fresh1 = *(((*execute_data).run_time_cache
                        as *mut ::core::ffi::c_char)
                        .offset(
                            ((*cur).extended_value
                                & !((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
                                    as uint32_t) as isize,
                        ) as *mut *mut ::core::ffi::c_void)
                        .offset(0 as ::core::ffi::c_int as isize);
                    *fresh1 = ce as *mut ::core::ffi::c_void;
                }
                if ce == (*exception).ce
                    || php_zend_type_core::ptr_is_present(ce.is_null())
                        && instanceof_function((*exception).ce, ce) as ::core::ffi::c_int
                            != 0
                {
                    return 1 as ::core::ffi::c_int != 0;
                }
                if php_zend_type_core::flags_any_set((*cur).extended_value, ZEND_LAST_CATCH as uint32_t) {
                    return 0 as ::core::ffi::c_int != 0;
                }
                cur = (cur as *mut ::core::ffi::c_char)
                    .offset((*cur).op2.jmp_offset as ::core::ffi::c_int as isize)
                    as *mut zend_op;
            }
        }
        i = i.wrapping_add(1);
    }
    return (*op).opcode as ::core::ffi::c_int == ZEND_CATCH;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_short_zval_print(
    mut zv: *mut zval,
    mut maxlen: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut decode: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    match zval_get_type(zv) as ::core::ffi::c_int {
        IS_UNDEF => {
            decode = _estrdup(b"\0" as *const u8 as *const ::core::ffi::c_char);
        }
        IS_NULL => {
            decode = _estrdup(b"null\0" as *const u8 as *const ::core::ffi::c_char);
        }
        IS_FALSE => {
            decode = _estrdup(b"false\0" as *const u8 as *const ::core::ffi::c_char);
        }
        IS_TRUE => {
            decode = _estrdup(b"true\0" as *const u8 as *const ::core::ffi::c_char);
        }
        IS_LONG => {
            zend_spprintf(
                &raw mut decode,
                0 as size_t,
                b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                (*zv).value.lval,
            );
        }
        IS_DOUBLE => {
            zend_spprintf(
                &raw mut decode,
                0 as size_t,
                b"%.*G\0" as *const u8 as *const ::core::ffi::c_char,
                14 as ::core::ffi::c_int,
                (*zv).value.dval,
            );
            if php_zend_type_core::value_is_nonzero((*zv).value.dval.is_finite() as i32)
                && strchr(decode, '.' as i32).is_null()
            {
                let mut len: size_t = strlen(decode);
                let mut decode2: *mut ::core::ffi::c_char = (if 0 != 0 {
                    if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 8 as size_t
                    {
                        _emalloc_8()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 16 as size_t
                    {
                        _emalloc_16()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 24 as size_t
                    {
                        _emalloc_24()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 32 as size_t
                    {
                        _emalloc_32()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 40 as size_t
                    {
                        _emalloc_40()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 48 as size_t
                    {
                        _emalloc_48()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 56 as size_t
                    {
                        _emalloc_56()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 64 as size_t
                    {
                        _emalloc_64()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 80 as size_t
                    {
                        _emalloc_80()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 96 as size_t
                    {
                        _emalloc_96()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 112 as size_t
                    {
                        _emalloc_112()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 128 as size_t
                    {
                        _emalloc_128()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 160 as size_t
                    {
                        _emalloc_160()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 192 as size_t
                    {
                        _emalloc_192()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 224 as size_t
                    {
                        _emalloc_224()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 256 as size_t
                    {
                        _emalloc_256()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 320 as size_t
                    {
                        _emalloc_320()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 384 as size_t
                    {
                        _emalloc_384()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 448 as size_t
                    {
                        _emalloc_448()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 512 as size_t
                    {
                        _emalloc_512()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 640 as size_t
                    {
                        _emalloc_640()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 768 as size_t
                    {
                        _emalloc_768()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 896 as size_t
                    {
                        _emalloc_896()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 1024 as size_t
                    {
                        _emalloc_1024()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 1280 as size_t
                    {
                        _emalloc_1280()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 1536 as size_t
                    {
                        _emalloc_1536()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 1792 as size_t
                    {
                        _emalloc_1792()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 2048 as size_t
                    {
                        _emalloc_2048()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 2560 as size_t
                    {
                        _emalloc_2560()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= 3072 as size_t
                    {
                        _emalloc_3072()
                    } else if len
                        .wrapping_add(
                            strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                        )
                        .wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(
                            len
                                .wrapping_add(
                                    strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                                )
                                .wrapping_add(1 as size_t),
                        )
                    } else {
                        _emalloc_huge(
                            len
                                .wrapping_add(
                                    strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                                )
                                .wrapping_add(1 as size_t),
                        )
                    }
                } else {
                    _emalloc(
                        len
                            .wrapping_add(
                                strlen(b".0\0" as *const u8 as *const ::core::ffi::c_char),
                            )
                            .wrapping_add(1 as size_t),
                    )
                }) as *mut ::core::ffi::c_char;
                memcpy(
                    decode2 as *mut ::core::ffi::c_void,
                    decode as *const ::core::ffi::c_void,
                    len,
                );
                *decode2.offset(len as isize) = '.' as i32 as ::core::ffi::c_char;
                *decode2.offset(len.wrapping_add(1 as size_t) as isize) = '0' as i32
                    as ::core::ffi::c_char;
                *decode2.offset(len.wrapping_add(2 as size_t) as isize) = '\0' as i32
                    as ::core::ffi::c_char;
                _efree(decode as *mut ::core::ffi::c_void);
                decode = decode2;
            }
        }
        IS_STRING => {
            let mut i: ::core::ffi::c_int = 0;
            let mut str: *mut zend_string = php_addcslashes(
                (*zv).value.str_0 as *mut zend_string,
                b"\\\"\n\t\0\0" as *const u8 as *const ::core::ffi::c_char,
                5 as size_t,
            );
            i = 0 as ::core::ffi::c_int;
            while (i as size_t) < (*str).len {
                if (*(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(i as isize)
                    as ::core::ffi::c_int) < 32 as ::core::ffi::c_int
                {
                    *(&raw mut (*str).val as *mut ::core::ffi::c_char)
                        .offset(i as isize) = ' ' as i32 as ::core::ffi::c_char;
                }
                i += 1;
            }
            zend_spprintf(
                &raw mut decode,
                0 as size_t,
                b"\"%.*s\"%c\0" as *const u8 as *const ::core::ffi::c_char,
                if (*str).len <= (maxlen - 2 as ::core::ffi::c_int) as size_t {
                    (*str).len as ::core::ffi::c_int
                } else {
                    maxlen - 3 as ::core::ffi::c_int
                },
                &raw mut (*str).val as *mut ::core::ffi::c_char,
                if (*str).len <= (maxlen - 2 as ::core::ffi::c_int) as size_t {
                    0 as ::core::ffi::c_int
                } else {
                    '+' as i32
                },
            );
            zend_string_release(str as *mut zend_string);
        }
        IS_RESOURCE => {
            zend_spprintf(
                &raw mut decode,
                0 as size_t,
                b"Rsrc #%ld\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*zv).value.res).handle,
            );
        }
        IS_ARRAY => {
            zend_spprintf(
                &raw mut decode,
                0 as size_t,
                b"array(%d)\0" as *const u8 as *const ::core::ffi::c_char,
                zend_hash_num_elements((*zv).value.arr),
            );
        }
        IS_OBJECT => {
            let mut str_0: *mut zend_string = (*(*(*zv).value.obj).ce).name;
            zend_spprintf(
                &raw mut decode,
                0 as size_t,
                b"%.*s%c\0" as *const u8 as *const ::core::ffi::c_char,
                if (*str_0).len <= maxlen as size_t {
                    (*str_0).len as ::core::ffi::c_int
                } else {
                    maxlen - 1 as ::core::ffi::c_int
                },
                &raw mut (*str_0).val as *mut ::core::ffi::c_char,
                if (*str_0).len <= maxlen as size_t {
                    0 as ::core::ffi::c_int
                } else {
                    '+' as i32
                },
            );
        }
        IS_CONSTANT_AST => {
            let mut ast: *mut zend_ast = ((*zv).value.ast as *mut ::core::ffi::c_char)
                .offset(::core::mem::size_of::<zend_ast_ref>() as usize as isize)
                as *mut zend_ast;
            if (*ast).kind as ::core::ffi::c_int
                == ZEND_AST_CONSTANT as ::core::ffi::c_int
                || (*ast).kind as ::core::ffi::c_int
                    == ZEND_AST_CONSTANT_CLASS as ::core::ffi::c_int
                || (*ast).kind as ::core::ffi::c_int
                    == ZEND_AST_CLASS_CONST as ::core::ffi::c_int
            {
                decode = _estrdup(
                    b"<constant>\0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else {
                decode = _estrdup(b"<ast>\0" as *const u8 as *const ::core::ffi::c_char);
            }
        }
        _ => {
            zend_spprintf(
                &raw mut decode,
                0 as size_t,
                b"unknown type: %d\0" as *const u8 as *const ::core::ffi::c_char,
                zval_get_type(zv) as ::core::ffi::c_int,
            );
        }
    }
    return decode;
}
pub const PHPDBG_COLOR_INVALID: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const PHPDBG_IS_COLOURED: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 17 as ::core::ffi::c_int;
pub const PHPDBG_IN_SIGNAL_HANDLER: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 31 as ::core::ffi::c_int;
pub const PHPDBG_STDOUT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const TIOCGWINSZ: ::core::ffi::c_int = 0x5413 as ::core::ffi::c_int;
unsafe extern "C" fn run_static_initializers() {
    colors = [
        _phpdbg_color_t {
            name: b"none\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"0;0\0\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"white\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"0;64\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"white-bold\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"1;64\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"white-underline\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"4;64\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"red\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"0;31\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"red-bold\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"1;31\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"red-underline\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"4;31\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"green\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"0;32\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"green-bold\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"1;32\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"green-underline\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"4;32\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"yellow\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"0;33\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"yellow-bold\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"1;33\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"yellow-underline\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"4;33\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"blue\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"0;34\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"blue-bold\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"1;34\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"blue-underline\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"4;34\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"purple\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"0;35\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"purple-bold\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"1;35\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"purple-underline\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"4;35\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"cyan\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"0;36\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"cyan-bold\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"1;36\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"cyan-underline\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"4;36\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"black\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"0;30\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"black-bold\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"1;30\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: b"black-underline\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
            code: ::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"4;30\0\0\0\0\0\0\0\0"),
        },
        _phpdbg_color_t {
            name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            name_length: 0 as size_t,
            code: [
                0 as ::core::ffi::c_int as ::core::ffi::c_char,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
            ],
        },
    ];
    elements = [
        _phpdbg_element_t {
            name: b"prompt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
            id: 0 as ::core::ffi::c_int,
        },
        _phpdbg_element_t {
            name: b"error\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            id: 1 as ::core::ffi::c_int,
        },
        _phpdbg_element_t {
            name: b"notice\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
            id: 2 as ::core::ffi::c_int,
        },
        _phpdbg_element_t {
            name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            name_length: 0 as size_t,
            id: 0 as ::core::ffi::c_int,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
