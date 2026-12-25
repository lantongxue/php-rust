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
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn abort() -> !;
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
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
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn zend_alter_ini_entry(
        name: *mut zend_string,
        new_value: *mut zend_string,
        modify_type: ::core::ffi::c_int,
        stage: ::core::ffi::c_int,
    ) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn getcwd(
        __buf: *mut ::core::ffi::c_char,
        __size: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    static mut executor_globals: zend_executor_globals;
    fn zend_set_user_opcode_handler(
        opcode: uint8_t,
        handler: user_opcode_handler_t,
    ) -> zend_result;
    fn zend_get_user_opcode_handler(opcode: uint8_t) -> user_opcode_handler_t;
    static mut core_globals: _php_core_globals;
    fn xdebug_llist_alloc(dtor: xdebug_llist_dtor) -> *mut xdebug_llist;
    fn xdebug_llist_insert_next(
        l: *mut xdebug_llist,
        e: *mut xdebug_llist_element,
        p: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_llist_destroy(l: *mut xdebug_llist, user: *mut ::core::ffi::c_void);
    fn xdebug_hash_alloc(
        slots: ::core::ffi::c_int,
        dtor: xdebug_hash_dtor_t,
    ) -> *mut xdebug_hash;
    fn xdebug_hash_alloc_with_sort(
        slots: ::core::ffi::c_int,
        dtor: xdebug_hash_dtor_t,
        sort_func: xdebug_hash_apply_sorter_t,
    ) -> *mut xdebug_hash;
    fn xdebug_hash_add_or_update(
        h: *mut xdebug_hash,
        str_key: *const ::core::ffi::c_char,
        str_key_len: ::core::ffi::c_uint,
        num_key: ::core::ffi::c_ulong,
        p: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_hash_extended_find(
        h: *mut xdebug_hash,
        str_key: *const ::core::ffi::c_char,
        str_key_len: ::core::ffi::c_uint,
        num_key: ::core::ffi::c_ulong,
        p: *mut *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_hash_destroy(h: *mut xdebug_hash);
    fn xdebug_set_create(size: ::core::ffi::c_uint) -> *mut xdebug_set;
    fn xdebug_set_add(set: *mut xdebug_set, position: ::core::ffi::c_uint);
    fn xdebug_set_in_ex(
        set: *mut xdebug_set,
        position: ::core::ffi::c_uint,
        noisy: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn xdebug_set_free(set: *mut xdebug_set);
    fn xdebug_str_new() -> *mut xdebug_str;
    fn xdebug_str_create(c: *const ::core::ffi::c_char, len: size_t) -> *mut xdebug_str;
    fn xdebug_str_copy(orig: *mut xdebug_str) -> *mut xdebug_str;
    fn xdebug_str_free(s: *mut xdebug_str);
    fn xdebug_path_maps_ctor() -> *mut xdebug_path_maps;
    fn xdebug_path_maps_dtor(maps: *mut xdebug_path_maps);
    fn xdebug_path_maps_scan(script_source: *const ::core::ffi::c_char);
    static mut xdebug_global_mode: ::core::ffi::c_int;
    static mut xdebug_globals: zend_xdebug_globals;
    static mut sapi_globals: sapi_globals_struct;
    fn xdebug_lib_zend_startup_overload_sapi_headers();
    fn xdebug_lib_zend_shutdown_restore_sapi_headers();
    fn xdebug_open_log();
    fn xdebug_close_log();
    fn xdebug_arg_ctor() -> *mut xdebug_arg;
    fn xdebug_arg_dtor(arg: *mut xdebug_arg);
    fn xdebug_explode(
        delim: *const ::core::ffi::c_char,
        str: *const ::core::ffi::c_char,
        args: *mut xdebug_arg,
        limit: ::core::ffi::c_int,
    );
    fn xdebug_log_ex(
        channel: ::core::ffi::c_int,
        log_level: ::core::ffi::c_int,
        error_code: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn xdebug_trim(str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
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
pub type off64_t = __off64_t;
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
pub type user_opcode_handler_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
>;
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
pub type zend_bool = bool;
pub type xdebug_llist_dtor = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_llist_element {
    pub ptr: *mut ::core::ffi::c_void,
    pub prev: *mut _xdebug_llist_element,
    pub next: *mut _xdebug_llist_element,
}
pub type xdebug_llist_element = _xdebug_llist_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_llist {
    pub head: *mut xdebug_llist_element,
    pub tail: *mut xdebug_llist_element,
    pub dtor: xdebug_llist_dtor,
    pub size: size_t,
}
pub type xdebug_llist = _xdebug_llist;
pub type xdebug_hash_dtor_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type xdebug_hash_apply_sorter_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_hash {
    pub table: *mut *mut xdebug_llist,
    pub dtor: xdebug_hash_dtor_t,
    pub sorter: xdebug_hash_apply_sorter_t,
    pub slots: ::core::ffi::c_int,
    pub size: size_t,
}
pub type xdebug_hash = _xdebug_hash;
pub type xdebug_vector_dtor = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_vector {
    pub capacity: size_t,
    pub count: size_t,
    pub element_size: size_t,
    pub data: *mut ::core::ffi::c_void,
    pub dtor: xdebug_vector_dtor,
}
pub type xdebug_vector = _xdebug_vector;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_nanotime_context {
    pub start_abs: uint64_t,
    pub last_abs: uint64_t,
    pub start_rel: uint64_t,
    pub last_rel: uint64_t,
    pub use_rel_time: ::core::ffi::c_int,
}
pub type xdebug_nanotime_context = _xdebug_nanotime_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_base_globals_t {
    pub stack: *mut xdebug_vector,
    pub fiber_stacks: *mut xdebug_hash,
    pub nanotime_context: xdebug_nanotime_context,
    pub start_nanotime: uint64_t,
    pub working_tsc_clock: ::core::ffi::c_uint,
    pub prev_memory: ::core::ffi::c_uint,
    pub output_is_tty: ::core::ffi::c_int,
    pub in_debug_info: zend_bool,
    pub error_reporting_override: zend_long,
    pub error_reporting_overridden: zend_bool,
    pub function_count: ::core::ffi::c_uint,
    pub last_eval_statement: *mut zend_string,
    pub last_exception_trace: *mut ::core::ffi::c_char,
    pub in_execution: zend_bool,
    pub in_var_serialisation: zend_bool,
    pub private_tmp: *mut ::core::ffi::c_char,
    pub control_socket_path: *mut ::core::ffi::c_char,
    pub control_socket_last_trigger: zend_long,
    pub control_socket_fd: ::core::ffi::c_int,
    pub filter_type_code_coverage: zend_long,
    pub filter_type_stack: zend_long,
    pub filter_type_tracing: zend_long,
    pub filters_code_coverage: *mut xdebug_llist,
    pub filters_stack: *mut xdebug_llist,
    pub filters_tracing: *mut xdebug_llist,
    pub php_version_compile_time: *const ::core::ffi::c_char,
    pub php_version_run_time: *const ::core::ffi::c_char,
}
pub type xdebug_base_globals_t = _xdebug_base_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_base_settings_t {
    pub control_socket_granularity: ::core::ffi::c_int,
    pub control_socket_threshold_ms: zend_long,
    pub max_nesting_level: zend_long,
}
pub type xdebug_base_settings_t = _xdebug_base_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_set {
    pub size: ::core::ffi::c_uint,
    pub setinfo: *mut ::core::ffi::c_uchar,
}
pub type xdebug_set = _xdebug_set;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_str {
    pub l: size_t,
    pub a: size_t,
    pub d: *mut ::core::ffi::c_char,
    pub rc: size_t,
    pub is_static: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_path {
    pub elements_count: ::core::ffi::c_uint,
    pub elements_size: ::core::ffi::c_uint,
    pub elements: *mut ::core::ffi::c_uint,
    pub hit: ::core::ffi::c_uchar,
}
pub type xdebug_path = _xdebug_path;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_path_info {
    pub paths_count: ::core::ffi::c_uint,
    pub paths_size: ::core::ffi::c_uint,
    pub paths: *mut *mut xdebug_path,
    pub path_hash: *mut xdebug_hash,
}
pub type xdebug_path_info = _xdebug_path_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_path_maps {
    pub remote_to_local_map: *mut xdebug_hash,
    pub local_to_remote_map: *mut xdebug_hash,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_var_name {
    pub name: *mut zend_string,
    pub data: zval,
    pub is_variadic: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_func {
    pub object_class: *mut zend_string,
    pub scope_class: *mut zend_string,
    pub function: *mut zend_string,
    pub include_filename: *mut zend_string,
    pub type_0: ::core::ffi::c_int,
    pub internal: ::core::ffi::c_int,
}
pub type xdebug_func = _xdebug_func;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_profile {
    pub nanotime: uint64_t,
    pub nanotime_mark: uint64_t,
    pub memory: ::core::ffi::c_long,
    pub mem_mark: ::core::ffi::c_long,
    pub call_list: *mut xdebug_llist,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _function_stack_entry {
    pub function: xdebug_func,
    pub function_nr: ::core::ffi::c_uint,
    pub user_defined_level: [u8; 2],
    pub varc: ::core::ffi::c_ushort,
    pub var: *mut xdebug_var_name,
    pub return_value: *mut zval,
    pub declared_vars: *mut xdebug_llist,
    pub symbol_table: *mut HashTable,
    pub execute_data: *mut zend_execute_data,
    pub is_variadic: ::core::ffi::c_uchar,
    pub is_trampoline: ::core::ffi::c_uchar,
    pub arg_done: ::core::ffi::c_uchar,
    pub has_line_breakpoints: bool,
    pub filtered_code_coverage: ::core::ffi::c_uchar,
    pub filtered_stack: ::core::ffi::c_uchar,
    pub filtered_tracing: ::core::ffi::c_uchar,
    pub code_coverage_init: bool,
    pub code_coverage_function_name: *mut ::core::ffi::c_char,
    pub code_coverage_filename: *mut zend_string,
    pub lineno: ::core::ffi::c_int,
    pub filename: *mut zend_string,
    pub memory: ::core::ffi::c_long,
    pub prev_memory: ::core::ffi::c_long,
    pub nanotime: uint64_t,
    pub function_call_traced: bool,
    pub profile: xdebug_profile,
    pub profiler: C2RustUnnamed_15,
    pub op_array: *mut zend_op_array,
    pub soap_error_cb: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut zend_string,
            uint32_t,
            *mut zend_string,
        ) -> (),
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub lineno: ::core::ffi::c_int,
    pub filename: *mut zend_string,
    pub function: *mut zend_string,
}
pub type function_stack_entry = _function_stack_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub base: xdebug_base_globals_t,
    pub coverage: xdebug_coverage_globals_t,
    pub debugger: xdebug_debugger_globals_t,
    pub develop: xdebug_develop_globals_t,
    pub gc_stats: xdebug_gc_stats_globals_t,
    pub library: xdebug_library_globals_t,
    pub profiler: xdebug_profiler_globals_t,
    pub tracing: xdebug_tracing_globals_t,
}
pub type xdebug_tracing_globals_t = _xdebug_tracing_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_tracing_globals_t {
    pub trace_handler: *mut xdebug_trace_handler_t,
    pub trace_context: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_trace_handler_t {
    pub init: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_char,
            *mut zend_string,
            ::core::ffi::c_long,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub deinit: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub write_header: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub write_footer: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub get_filename: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_char,
    >,
    pub function_entry: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut function_stack_entry) -> (),
    >,
    pub function_exit: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut function_stack_entry) -> (),
    >,
    pub return_value: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut function_stack_entry,
            *mut zval,
        ) -> (),
    >,
    pub generator_return_value: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut function_stack_entry,
            *mut zend_generator,
        ) -> (),
    >,
    pub assignment: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut function_stack_entry,
            *mut ::core::ffi::c_char,
            *mut zval,
            *mut ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            *mut ::core::ffi::c_char,
            ::core::ffi::c_int,
        ) -> (),
    >,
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
pub struct _zend_generator_node {
    pub parent: *mut zend_generator,
    pub children: uint32_t,
    pub child: C2RustUnnamed_18,
    pub ptr: C2RustUnnamed_17,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_17 {
    pub leaf: *mut zend_generator,
    pub root: *mut zend_generator,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_18 {
    pub ht: *mut HashTable,
    pub single: *mut zend_generator,
}
pub type xdebug_profiler_globals_t = _xdebug_profiler_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_profiler_globals_t {
    pub active: zend_bool,
    pub profiler_start_nanotime: uint64_t,
    pub profile_file: xdebug_file,
    pub profile_filename_refs: *mut xdebug_hash,
    pub profile_last_filename_ref: ::core::ffi::c_int,
    pub php_internal_seen_before: ::core::ffi::c_int,
    pub profile_functionname_refs: *mut xdebug_hash,
    pub profile_last_functionname_ref: ::core::ffi::c_int,
}
pub type xdebug_file = _xdebug_file;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_file {
    pub type_0: ::core::ffi::c_int,
    pub fp: C2RustUnnamed_19,
    pub name: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub normal: *mut FILE,
    pub gz: gzFile,
}
pub type gzFile = *mut gzFile_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct gzFile_s {
    pub have: ::core::ffi::c_uint,
    pub next: *mut ::core::ffi::c_uchar,
    pub pos: off64_t,
}
pub type xdebug_library_globals_t = _xdebug_library_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_library_globals_t {
    pub start_with_request: ::core::ffi::c_int,
    pub start_upon_error: ::core::ffi::c_int,
    pub mode_from_environment: ::core::ffi::c_int,
    pub active_execute_data: *mut zend_execute_data,
    pub active_stack_entry: *mut function_stack_entry,
    pub active_symbol_table: *mut HashTable,
    pub active_object: *mut zval,
    pub headers: *mut xdebug_llist,
    pub dumped: zend_bool,
    pub do_collect_errors: zend_bool,
    pub log_file: *mut FILE,
    pub log_opened_message_sent: zend_bool,
    pub log_open_timestring: *mut ::core::ffi::c_char,
    pub diagnosis_buffer: *mut xdebug_str,
    pub path_mapping_information: *mut xdebug_path_maps,
    pub trait_location_map: *mut xdebug_hash,
    pub original_opcode_handlers: [user_opcode_handler_t; 256],
    pub opcode_multi_handlers: [*mut xdebug_multi_opcode_handler_t; 256],
    pub opcode_handlers_set: *mut xdebug_set,
}
pub type xdebug_multi_opcode_handler_t = _xdebug_multi_opcode_handler_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_multi_opcode_handler_t {
    pub handler: user_opcode_handler_t,
    pub next: *mut xdebug_multi_opcode_handler_t,
}
pub type xdebug_gc_stats_globals_t = _xdebug_gc_stats_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_gc_stats_globals_t {
    pub active: zend_bool,
    pub file: *mut FILE,
    pub filename: *mut ::core::ffi::c_char,
}
pub type xdebug_develop_globals_t = _xdebug_develop_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_develop_globals_t {
    pub do_monitor_functions: zend_bool,
    pub functions_to_monitor: *mut xdebug_hash,
    pub monitored_functions_found: *mut xdebug_llist,
    pub server: xdebug_llist,
    pub get: xdebug_llist,
    pub post: xdebug_llist,
    pub cookie: xdebug_llist,
    pub files: xdebug_llist,
    pub env: xdebug_llist,
    pub request: xdebug_llist,
    pub session: xdebug_llist,
    pub collected_errors: *mut xdebug_llist,
    pub in_at: zend_bool,
    pub last_exception_trace: C2RustUnnamed_20,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_20 {
    pub next_slot: ::core::ffi::c_int,
    pub obj_ptr: [*mut zend_object; 8],
    pub stack_trace: [zval; 8],
}
pub type xdebug_debugger_globals_t = _xdebug_debugger_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_debugger_globals_t {
    pub status: ::core::ffi::c_int,
    pub reason: ::core::ffi::c_int,
    pub lastcmd: *const ::core::ffi::c_char,
    pub lasttransid: *mut ::core::ffi::c_char,
    pub current_return_value: *mut zval,
    pub remote_connection_enabled: zend_bool,
    pub remote_connection_pid: zend_ulong,
    pub breakpoints_allowed: zend_bool,
    pub suppress_return_value_step: zend_bool,
    pub detached: zend_bool,
    pub context: xdebug_con,
    pub breakpoint_count: ::core::ffi::c_uint,
    pub no_exec: ::core::ffi::c_uint,
    pub ide_key: *mut ::core::ffi::c_char,
    pub function_count: size_t,
    pub class_count: size_t,
    pub breakable_lines_map: *mut xdebug_hash,
    pub stdout_mode: ::core::ffi::c_int,
}
pub type xdebug_con = _xdebug_con;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_con {
    pub socket: ::core::ffi::c_int,
    pub host_type: ::core::ffi::c_int,
    pub options: *mut ::core::ffi::c_void,
    pub handler: *mut xdebug_remote_handler,
    pub buffer: *mut fd_buf,
    pub program_name: *mut zend_string,
    pub breakpoint_list: *mut xdebug_hash,
    pub function_breakpoints: *mut xdebug_hash,
    pub eval_id_lookup: *mut xdebug_hash,
    pub eval_id_sequence: ::core::ffi::c_int,
    pub line_breakpoints: *mut xdebug_llist,
    pub exception_breakpoints: *mut xdebug_hash,
    pub list: xdebug_debug_list,
    pub do_break: ::core::ffi::c_int,
    pub pending_breakpoint: *mut xdebug_brk_info,
    pub next_stack: *mut xdebug_vector,
    pub do_step: ::core::ffi::c_int,
    pub do_next: ::core::ffi::c_int,
    pub next_level: ::core::ffi::c_int,
    pub do_finish: ::core::ffi::c_int,
    pub do_connect_to_client: ::core::ffi::c_int,
    pub finish_level: ::core::ffi::c_int,
    pub finish_func_nr: ::core::ffi::c_int,
    pub send_notifications: ::core::ffi::c_int,
    pub inhibit_notifications: ::core::ffi::c_int,
    pub resolved_breakpoints: ::core::ffi::c_int,
    pub breakpoint_details: ::core::ffi::c_int,
    pub breakpoint_include_return_value: ::core::ffi::c_int,
    pub virtual_exception_value: ::core::ffi::c_int,
    pub connected_hostname: *mut ::core::ffi::c_char,
    pub connected_port: ::core::ffi::c_int,
    pub detached_message: *mut ::core::ffi::c_char,
}
pub type xdebug_brk_info = _xdebug_brk_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_brk_info {
    pub id: ::core::ffi::c_int,
    pub brk_type: ::core::ffi::c_int,
    pub resolved: ::core::ffi::c_int,
    pub classname: *mut ::core::ffi::c_char,
    pub functionname: *mut ::core::ffi::c_char,
    pub exceptionname: *mut ::core::ffi::c_char,
    pub function_break_type: ::core::ffi::c_int,
    pub filename: *mut zend_string,
    pub original_lineno: ::core::ffi::c_int,
    pub resolved_lineno: ::core::ffi::c_int,
    pub condition: *mut ::core::ffi::c_char,
    pub disabled: ::core::ffi::c_int,
    pub temporary: ::core::ffi::c_int,
    pub hit_count: ::core::ffi::c_int,
    pub hit_value: ::core::ffi::c_int,
    pub hit_condition: ::core::ffi::c_int,
}
pub type xdebug_debug_list = _xdebug_debug_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_debug_list {
    pub last_filename: *mut zend_string,
    pub last_line: ::core::ffi::c_int,
}
pub type fd_buf = _fd_buf;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _fd_buf {
    pub buffer: *mut ::core::ffi::c_char,
    pub buffer_size: ::core::ffi::c_int,
}
pub type xdebug_remote_handler = _xdebug_remote_handler;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_remote_handler {
    pub remote_init: Option<
        unsafe extern "C" fn(*mut xdebug_con, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub remote_deinit: Option<
        unsafe extern "C" fn(*mut xdebug_con) -> ::core::ffi::c_int,
    >,
    pub remote_error: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_char,
            *mut ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_uint,
            *mut xdebug_vector,
        ) -> ::core::ffi::c_int,
    >,
    pub break_on_line: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut xdebug_brk_info,
            *mut zend_string,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub remote_breakpoint: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut xdebug_vector,
            *mut xdebug_str,
            ::core::ffi::c_long,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_char,
            *mut ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            *mut xdebug_brk_info,
            *mut zval,
        ) -> ::core::ffi::c_int,
    >,
    pub resolve_breakpoints: Option<
        unsafe extern "C" fn(*mut xdebug_con, *mut zend_string) -> ::core::ffi::c_int,
    >,
    pub remote_stream_output: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            ::core::ffi::c_uint,
        ) -> ::core::ffi::c_int,
    >,
    pub remote_notification: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut xdebug_str,
            ::core::ffi::c_long,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_char,
            *mut ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub user_notification: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut zend_string,
            ::core::ffi::c_long,
            *mut zval,
        ) -> ::core::ffi::c_int,
    >,
    pub register_eval_id: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut function_stack_entry,
        ) -> ::core::ffi::c_int,
    >,
}
pub type xdebug_coverage_globals_t = _xdebug_coverage_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_coverage_globals_t {
    pub code_coverage_active: zend_bool,
    pub code_coverage_info: *mut xdebug_hash,
    pub code_coverage_unused: zend_bool,
    pub code_coverage_dead_code_analysis: zend_bool,
    pub code_coverage_branch_check: zend_bool,
    pub dead_code_analysis_tracker_offset: ::core::ffi::c_int,
    pub dead_code_last_start_id: ::core::ffi::c_long,
    pub code_coverage_filter_offset: ::core::ffi::c_long,
    pub prefill_function_count: size_t,
    pub prefill_class_count: size_t,
    pub previous_filename: *mut zend_string,
    pub previous_file: *mut xdebug_coverage_file,
    pub previous_mark_filename: *mut zend_string,
    pub previous_mark_file: *mut xdebug_coverage_file,
    pub paths_stack: *mut xdebug_path_info,
    pub fiber_path_info_stacks: *mut xdebug_hash,
    pub visited_branches: *mut xdebug_hash,
    pub branches: C2RustUnnamed_21,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_21 {
    pub size: ::core::ffi::c_uint,
    pub last_branch_nr: *mut ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_coverage_file {
    pub name: *mut zend_string,
    pub lines: *mut xdebug_hash,
    pub functions: *mut xdebug_hash,
    pub has_branch_info: ::core::ffi::c_int,
}
pub type zend_xdebug_globals = _zend_xdebug_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_xdebug_globals {
    pub globals: C2RustUnnamed_16,
    pub settings: C2RustUnnamed_22,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_22 {
    pub base: xdebug_base_settings_t,
    pub coverage: xdebug_coverage_settings_t,
    pub debugger: xdebug_debugger_settings_t,
    pub develop: xdebug_develop_settings_t,
    pub gc_stats: xdebug_gc_stats_settings_t,
    pub library: xdebug_library_settings_t,
    pub profiler: xdebug_profiler_settings_t,
    pub tracing: xdebug_tracing_settings_t,
}
pub type xdebug_tracing_settings_t = _xdebug_tracing_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_tracing_settings_t {
    pub trace_output_name: *mut ::core::ffi::c_char,
    pub trace_options: zend_long,
    pub trace_format: zend_long,
    pub collect_assignments: zend_bool,
    pub collect_params: zend_bool,
    pub collect_return: zend_bool,
}
pub type xdebug_profiler_settings_t = _xdebug_profiler_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_profiler_settings_t {
    pub profiler_output_name: *mut ::core::ffi::c_char,
    pub profiler_append: zend_bool,
}
pub type xdebug_library_settings_t = _xdebug_library_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_library_settings_t {
    pub requested_mode: *mut ::core::ffi::c_char,
    pub output_dir: *mut ::core::ffi::c_char,
    pub trigger_value: *mut ::core::ffi::c_char,
    pub file_link_format: *mut ::core::ffi::c_char,
    pub filename_format: *mut ::core::ffi::c_char,
    pub path_mapping: zend_bool,
    pub use_compression: zend_bool,
    pub display_max_children: zend_long,
    pub display_max_data: zend_long,
    pub display_max_depth: zend_long,
    pub log: *mut ::core::ffi::c_char,
    pub log_level: zend_long,
}
pub type xdebug_gc_stats_settings_t = _xdebug_gc_stats_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_gc_stats_settings_t {
    pub output_name: *mut ::core::ffi::c_char,
}
pub type xdebug_develop_settings_t = _xdebug_develop_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_develop_settings_t {
    pub max_stack_frames: zend_long,
    pub show_ex_trace: zend_bool,
    pub show_error_trace: zend_bool,
    pub show_local_vars: zend_bool,
    pub force_display_errors: zend_bool,
    pub force_error_reporting: zend_long,
    pub halt_level: zend_long,
    pub cli_color: zend_long,
    pub dump_globals: zend_bool,
    pub dump_once: zend_bool,
    pub dump_undefined: zend_bool,
    pub do_scream: zend_bool,
}
pub type xdebug_debugger_settings_t = _xdebug_debugger_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_debugger_settings_t {
    pub cloud_id: *mut ::core::ffi::c_char,
    pub cloud_shared_key: *mut ::core::ffi::c_char,
    pub client_port: zend_long,
    pub client_host: *mut ::core::ffi::c_char,
    pub discover_client_host: zend_bool,
    pub client_discovery_header: *mut ::core::ffi::c_char,
    pub connect_timeout_ms: zend_long,
    pub ide_key_setting: *mut ::core::ffi::c_char,
}
pub type xdebug_coverage_settings_t = _xdebug_coverage_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_coverage_settings_t {
    pub dummy: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_request_info {
    pub request_method: *const ::core::ffi::c_char,
    pub query_string: *mut ::core::ffi::c_char,
    pub cookie_data: *mut ::core::ffi::c_char,
    pub content_length: zend_long,
    pub path_translated: *mut ::core::ffi::c_char,
    pub request_uri: *mut ::core::ffi::c_char,
    pub request_body: *mut _php_stream,
    pub content_type: *const ::core::ffi::c_char,
    pub headers_only: bool,
    pub no_headers: bool,
    pub headers_read: bool,
    pub post_entry: *mut sapi_post_entry,
    pub content_type_dup: *mut ::core::ffi::c_char,
    pub auth_user: *mut ::core::ffi::c_char,
    pub auth_password: *mut ::core::ffi::c_char,
    pub auth_digest: *mut ::core::ffi::c_char,
    pub argv0: *mut ::core::ffi::c_char,
    pub current_user: *mut ::core::ffi::c_char,
    pub current_user_length: ::core::ffi::c_int,
    pub argc: ::core::ffi::c_int,
    pub argv: *mut *mut ::core::ffi::c_char,
    pub proto_num: ::core::ffi::c_int,
}
pub type sapi_post_entry = _sapi_post_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_post_entry {
    pub content_type: *mut ::core::ffi::c_char,
    pub content_type_len: uint32_t,
    pub post_reader: Option<unsafe extern "C" fn() -> ()>,
    pub post_handler: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_char, *mut ::core::ffi::c_void) -> (),
    >,
}
pub type sapi_globals_struct = _sapi_globals_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_globals_struct {
    pub server_context: *mut ::core::ffi::c_void,
    pub request_info: sapi_request_info,
    pub sapi_headers: sapi_headers_struct,
    pub read_post_bytes: int64_t,
    pub post_read: ::core::ffi::c_uchar,
    pub headers_sent: ::core::ffi::c_uchar,
    pub global_stat: zend_stat_t,
    pub default_mimetype: *mut ::core::ffi::c_char,
    pub default_charset: *mut ::core::ffi::c_char,
    pub rfc1867_uploaded_files: *mut HashTable,
    pub post_max_size: zend_long,
    pub options: ::core::ffi::c_int,
    pub sapi_started: bool,
    pub global_request_time: ::core::ffi::c_double,
    pub known_post_content_types: HashTable,
    pub callback_func: zval,
    pub fci_cache: zend_fcall_info_cache,
    pub request_parse_body_context: sapi_request_parse_body_context,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_request_parse_body_context {
    pub throw_exceptions: bool,
    pub options_cache: [C2RustUnnamed_23; 5],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_23 {
    pub set: bool,
    pub value: zend_long,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_arg {
    pub c: ::core::ffi::c_int,
    pub args: *mut *mut ::core::ffi::c_char,
}
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_ASSIGN: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_DIM: ::core::ffi::c_int = 23 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_OBJ: ::core::ffi::c_int = 24 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_STATIC_PROP: ::core::ffi::c_int = 25 as ::core::ffi::c_int;
pub const ZEND_QM_ASSIGN: ::core::ffi::c_int = 31 as ::core::ffi::c_int;
pub const ZEND_INCLUDE_OR_EVAL: ::core::ffi::c_int = 73 as ::core::ffi::c_int;
pub const ZEND_INI_SYSTEM: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_STARTUP: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_hash_str_find_deref(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zval {
    let mut zv: *mut zval = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zv = &raw mut (*(*zv).value.ref_0).val;
        }
    }
    return zv;
}
pub const ZEND_USER_OPCODE_DISPATCH: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn xdebug_vector_element_get(
    mut v: *mut xdebug_vector,
    mut index: size_t,
) -> *mut ::core::ffi::c_void {
    if php_zend_type_core::ptr_is_absent(v.is_null()) || index >= (*v).count {
        return NULL;
    }
    return ((*v).data as *mut ::core::ffi::c_char)
        .offset(index.wrapping_mul((*v).element_size) as isize)
        as *mut ::core::ffi::c_void;
}
pub const XDEBUG_MODE_OFF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_MODE_DEVELOP: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const XDEBUG_MODE_COVERAGE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const XDEBUG_MODE_STEP_DEBUG: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const XDEBUG_MODE_GCSTATS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const XDEBUG_MODE_PROFILING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const XDEBUG_MODE_TRACING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 5 as ::core::ffi::c_int;
pub const XDEBUG_START_WITH_REQUEST_DEFAULT: ::core::ffi::c_int = 1
    as ::core::ffi::c_int;
pub const XDEBUG_START_WITH_REQUEST_YES: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const XDEBUG_START_WITH_REQUEST_NO: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const XDEBUG_START_WITH_REQUEST_TRIGGER: ::core::ffi::c_int = 4
    as ::core::ffi::c_int;
pub const XDEBUG_START_UPON_ERROR_DEFAULT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const XDEBUG_START_UPON_ERROR_YES: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const XDEBUG_START_UPON_ERROR_NO: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const XDEBUG_CONTROL_SOCKET_OFF: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const XDEBUG_CONTROL_SOCKET_DEFAULT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const XDEBUG_CONTROL_SOCKET_TIME: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn xdebug_init_library_globals(
    mut xg: *mut xdebug_library_globals_t,
) {
    (*xg).headers = ::core::ptr::null_mut::<xdebug_llist>();
    (*xg).mode_from_environment = 0 as ::core::ffi::c_int;
    (*xg).log_file = ::core::ptr::null_mut::<FILE>();
    (*xg).active_execute_data = ::core::ptr::null_mut::<zend_execute_data>();
    (*xg).opcode_handlers_set = xdebug_set_create(256 as ::core::ffi::c_uint);
    memset(
        &raw mut (*xg).original_opcode_handlers as *mut user_opcode_handler_t
            as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[user_opcode_handler_t; 256]>() as size_t,
    );
    memset(
        &raw mut (*xg).opcode_multi_handlers as *mut *mut xdebug_multi_opcode_handler_t
            as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[*mut xdebug_multi_opcode_handler_t; 256]>() as size_t,
    );
    xdebug_globals.settings.library.log_level = 0 as zend_long;
    (*xg).diagnosis_buffer = ::core::ptr::null_mut::<xdebug_str>();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_library_zend_startup() {
    xdebug_lib_zend_startup_overload_sapi_headers();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_library_zend_shutdown() {
    xdebug_lib_zend_shutdown_restore_sapi_headers();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_library_minit() {
    xdebug_set_opcode_multi_handler(ZEND_ASSIGN);
    xdebug_set_opcode_multi_handler(ZEND_ASSIGN_DIM);
    xdebug_set_opcode_multi_handler(ZEND_ASSIGN_OBJ);
    xdebug_set_opcode_multi_handler(ZEND_ASSIGN_STATIC_PROP);
    xdebug_set_opcode_multi_handler(ZEND_QM_ASSIGN);
    xdebug_set_opcode_multi_handler(ZEND_INCLUDE_OR_EVAL);
}
unsafe extern "C" fn xdebug_multi_opcode_handler_dtor(
    mut ptr: *mut xdebug_multi_opcode_handler_t,
) {
    if php_zend_type_core::ptr_is_present((*ptr).next.is_null()) {
        xdebug_multi_opcode_handler_dtor((*ptr).next);
    }
    free(ptr as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_library_mshutdown() {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < 256 as ::core::ffi::c_int {
        if !xdebug_globals.globals.library.opcode_multi_handlers[i as usize].is_null() {
            xdebug_multi_opcode_handler_dtor(
                xdebug_globals.globals.library.opcode_multi_handlers[i as usize],
            );
        }
        xdebug_unset_opcode_handler(i);
        i += 1;
    }
    xdebug_set_free(xdebug_globals.globals.library.opcode_handlers_set);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_library_rinit() {
    xdebug_globals.globals.library.diagnosis_buffer = xdebug_str_new();
    xdebug_open_log();
    xdebug_globals.globals.library.headers = xdebug_llist_alloc(
        Some(
            xdebug_llist_string_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
    );
    xdebug_globals.globals.library.dumped = 0 as ::core::ffi::c_int != 0;
    xdebug_globals.globals.library.do_collect_errors = 0 as ::core::ffi::c_int != 0;
    xdebug_globals.globals.library.trait_location_map = xdebug_hash_alloc(
        256 as ::core::ffi::c_int,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_string) -> ()>,
            xdebug_hash_dtor_t,
        >(Some(zend_string_release as unsafe extern "C" fn(*mut zend_string) -> ())),
    );
    xdebug_globals.globals.library.path_mapping_information = ::core::ptr::null_mut::<
        xdebug_path_maps,
    >();
    if xdebug_globals.settings.library.path_mapping {
        xdebug_globals.globals.library.path_mapping_information = xdebug_path_maps_ctor();
        if php_zend_type_core::ptr_is_present(sapi_globals.request_info.path_translated.is_null()) {
            xdebug_path_maps_scan(sapi_globals.request_info.path_translated);
        } else {
            let mut path: [::core::ffi::c_char; 4096] = [0; 4096];
            let mut ret: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            ret = getcwd(&raw mut path as *mut ::core::ffi::c_char, 4096 as size_t);
            if php_zend_type_core::ptr_is_present(ret.is_null()) {
                xdebug_log_ex(
                    XLOG_CHAN_PATHMAP,
                    XLOG_DEBUG,
                    b"NO-PATH-TRANSLATED\0" as *const u8 as *const ::core::ffi::c_char,
                    b"The SAPI request info 'path_translated' is empty, falling back to current working directory (%s)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut path as *mut ::core::ffi::c_char,
                );
                xdebug_path_maps_scan(&raw mut path as *mut ::core::ffi::c_char);
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_library_post_deactivate() {
    xdebug_llist_destroy(xdebug_globals.globals.library.headers, NULL_0);
    xdebug_globals.globals.library.headers = ::core::ptr::null_mut::<xdebug_llist>();
    xdebug_hash_destroy(xdebug_globals.globals.library.trait_location_map);
    xdebug_close_log();
    xdebug_str_free(xdebug_globals.globals.library.diagnosis_buffer);
    xdebug_globals.globals.library.diagnosis_buffer = ::core::ptr::null_mut::<
        xdebug_str,
    >();
    if php_zend_type_core::ptr_is_present(xdebug_globals.globals.library.path_mapping_information.is_null()) {
        xdebug_path_maps_dtor(xdebug_globals.globals.library.path_mapping_information);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_disable_opcache_optimizer() {
    let mut key: *mut zend_string = zend_string_init(
        b"opcache.optimization_level\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut value: *mut zend_string = zend_string_init(
        b"0\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_alter_ini_entry(key, value, ZEND_INI_SYSTEM, ZEND_INI_STAGE_STARTUP);
    zend_string_release(key as *mut zend_string);
    zend_string_release(value as *mut zend_string);
}
unsafe extern "C" fn xdebug_lib_set_mode_item(
    mut mode: *const ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if strncmp(mode, b"off\0" as *const u8 as *const ::core::ffi::c_char, len as size_t)
        == 0 as ::core::ffi::c_int
    {
        xdebug_global_mode |= XDEBUG_MODE_OFF;
        return 1 as ::core::ffi::c_int;
    }
    if strncmp(
        mode,
        b"develop\0" as *const u8 as *const ::core::ffi::c_char,
        len as size_t,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_global_mode |= XDEBUG_MODE_DEVELOP;
        return 1 as ::core::ffi::c_int;
    }
    if strncmp(
        mode,
        b"coverage\0" as *const u8 as *const ::core::ffi::c_char,
        len as size_t,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_global_mode |= XDEBUG_MODE_COVERAGE;
        return 1 as ::core::ffi::c_int;
    }
    if strncmp(
        mode,
        b"debug\0" as *const u8 as *const ::core::ffi::c_char,
        len as size_t,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_global_mode |= XDEBUG_MODE_STEP_DEBUG;
        return 1 as ::core::ffi::c_int;
    }
    if strncmp(
        mode,
        b"gcstats\0" as *const u8 as *const ::core::ffi::c_char,
        len as size_t,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_global_mode |= XDEBUG_MODE_GCSTATS;
        return 1 as ::core::ffi::c_int;
    }
    if strncmp(
        mode,
        b"profile\0" as *const u8 as *const ::core::ffi::c_char,
        len as size_t,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_global_mode |= XDEBUG_MODE_PROFILING;
        return 1 as ::core::ffi::c_int;
    }
    if strncmp(
        mode,
        b"trace\0" as *const u8 as *const ::core::ffi::c_char,
        len as size_t,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_global_mode |= XDEBUG_MODE_TRACING;
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn xdebug_lib_set_mode_from_setting(
    mut mode: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut mode_ptr: *const ::core::ffi::c_char = mode;
    let mut comma: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut errors: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    xdebug_global_mode = 0 as ::core::ffi::c_int;
    comma = strchr(mode_ptr, ',' as i32);
    while php_zend_type_core::ptr_is_present(comma.is_null()) {
        errors
            += (xdebug_lib_set_mode_item(
                mode_ptr,
                comma.offset_from(mode_ptr) as ::core::ffi::c_long as ::core::ffi::c_int,
            ) == 0) as ::core::ffi::c_int;
        mode_ptr = comma.offset(1 as ::core::ffi::c_int as isize);
        while *mode_ptr as ::core::ffi::c_int == ' ' as i32 {
            mode_ptr = mode_ptr.offset(1);
        }
        comma = strchr(mode_ptr, ',' as i32);
    }
    errors
        += (xdebug_lib_set_mode_item(mode_ptr, strlen(mode_ptr) as ::core::ffi::c_int)
            == 0) as ::core::ffi::c_int;
    return (php_zend_type_core::value_is_zero(errors)) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_set_mode(
    mut mode: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut config: *mut ::core::ffi::c_char = getenv(
        b"XDEBUG_MODE\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut result: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_present(config.is_null()) && strlen(config) != 0 {
        result = xdebug_lib_set_mode_from_setting(config);
        if php_zend_type_core::value_is_zero(result) {
            xdebug_log_ex(
                XLOG_CHAN_CONFIG,
                XLOG_CRIT,
                b"ENVMODE\0" as *const u8 as *const ::core::ffi::c_char,
                b"Invalid mode '%s' set for 'XDEBUG_MODE' environment variable, fall back to 'xdebug.mode' configuration setting\0"
                    as *const u8 as *const ::core::ffi::c_char,
                config,
            );
        } else {
            xdebug_globals.globals.library.mode_from_environment = 1
                as ::core::ffi::c_int;
            return result;
        }
    }
    result = xdebug_lib_set_mode_from_setting(mode);
    if php_zend_type_core::value_is_zero(result) {
        xdebug_log_ex(
            XLOG_CHAN_CONFIG,
            XLOG_CRIT,
            b"MODE\0" as *const u8 as *const ::core::ffi::c_char,
            b"Invalid mode '%s' set for 'xdebug.mode' configuration setting\0"
                as *const u8 as *const ::core::ffi::c_char,
            mode,
        );
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_set_control_socket_granularity(
    mut value: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if strcmp(value, b"no\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
        || *value.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\0' as i32
    {
        xdebug_globals.settings.base.control_socket_granularity = XDEBUG_CONTROL_SOCKET_OFF;
        return 1 as ::core::ffi::c_int;
    }
    if strcmp(value, b"default\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        xdebug_globals.settings.base.control_socket_granularity = XDEBUG_CONTROL_SOCKET_DEFAULT;
        xdebug_globals.settings.base.control_socket_threshold_ms = 25 as zend_long;
        return 1 as ::core::ffi::c_int;
    }
    if strcmp(value, b"time\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        xdebug_globals.settings.base.control_socket_granularity = XDEBUG_CONTROL_SOCKET_TIME;
        xdebug_globals.settings.base.control_socket_threshold_ms = 25 as zend_long;
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_get_start_with_request() -> ::core::ffi::c_int {
    return xdebug_globals.globals.library.start_with_request;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_set_start_with_request(
    mut value: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if strcmp(value, b"default\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        xdebug_globals.globals.library.start_with_request = XDEBUG_START_WITH_REQUEST_DEFAULT;
        return 1 as ::core::ffi::c_int;
    }
    if strcmp(value, b"yes\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
        || strcmp(value, b"1\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
    {
        xdebug_globals.globals.library.start_with_request = XDEBUG_START_WITH_REQUEST_YES;
        return 1 as ::core::ffi::c_int;
    }
    if strcmp(value, b"no\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
        || *value.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\0' as i32
    {
        xdebug_globals.globals.library.start_with_request = XDEBUG_START_WITH_REQUEST_NO;
        return 1 as ::core::ffi::c_int;
    }
    if strcmp(value, b"trigger\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        xdebug_globals.globals.library.start_with_request = XDEBUG_START_WITH_REQUEST_TRIGGER;
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_start_with_request(
    mut for_mode: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if xdebug_globals.globals.library.start_with_request == XDEBUG_START_WITH_REQUEST_YES
    {
        return 1 as ::core::ffi::c_int;
    }
    if xdebug_globals.globals.library.start_with_request
        == XDEBUG_START_WITH_REQUEST_DEFAULT
    {
        if for_mode == XDEBUG_MODE_PROFILING
            && (if xdebug_global_mode
                & (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int != 0
            {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) != 0
        {
            return 1 as ::core::ffi::c_int;
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_never_start_with_request() -> ::core::ffi::c_int {
    if xdebug_globals.globals.library.start_with_request == XDEBUG_START_WITH_REQUEST_NO
    {
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_get_start_upon_error() -> ::core::ffi::c_int {
    return xdebug_globals.globals.library.start_upon_error;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_set_start_upon_error(
    mut value: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if strcmp(value, b"default\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        xdebug_globals.globals.library.start_upon_error = XDEBUG_START_UPON_ERROR_DEFAULT;
        return 1 as ::core::ffi::c_int;
    }
    if strcmp(value, b"yes\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
        || strcmp(value, b"1\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
    {
        xdebug_globals.globals.library.start_upon_error = XDEBUG_START_UPON_ERROR_YES;
        return 1 as ::core::ffi::c_int;
    }
    if strcmp(value, b"no\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
        || *value.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\0' as i32
    {
        xdebug_globals.globals.library.start_upon_error = XDEBUG_START_UPON_ERROR_NO;
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_start_upon_error() -> ::core::ffi::c_int {
    if xdebug_globals.globals.library.start_upon_error == XDEBUG_START_UPON_ERROR_YES {
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_mode_from_value(
    mut mode: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    match mode {
        XDEBUG_MODE_DEVELOP => {
            return b"develop\0" as *const u8 as *const ::core::ffi::c_char;
        }
        XDEBUG_MODE_COVERAGE => {
            return b"coverage\0" as *const u8 as *const ::core::ffi::c_char;
        }
        XDEBUG_MODE_STEP_DEBUG => {
            return b"debug\0" as *const u8 as *const ::core::ffi::c_char;
        }
        XDEBUG_MODE_GCSTATS => {
            return b"gcstats\0" as *const u8 as *const ::core::ffi::c_char;
        }
        XDEBUG_MODE_PROFILING => {
            return b"profile\0" as *const u8 as *const ::core::ffi::c_char;
        }
        XDEBUG_MODE_TRACING => {
            return b"trace\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ => return b"?\0" as *const u8 as *const ::core::ffi::c_char,
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_find_in_globals(
    mut element: *const ::core::ffi::c_char,
    mut found_in_global: *mut *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut trigger_val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut env_value: *const ::core::ffi::c_char = getenv(element);
    let mut st: *mut zval = ::core::ptr::null_mut::<zval>();
    st = zend_hash_str_find_deref(
        &raw mut executor_globals.symbol_table,
        b"_GET\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"_GET\0" as *const u8 as *const ::core::ffi::c_char),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(st.is_null()) && zval_get_type(st) as ::core::ffi::c_int == IS_ARRAY
        && {
            trigger_val = zend_hash_str_find_deref(
                (*st).value.arr,
                element,
                strlen(element),
            ) as *mut zval;
            php_zend_type_core::ptr_is_present(trigger_val.is_null())
        }
    {
        *found_in_global = b"GET\0" as *const u8 as *const ::core::ffi::c_char;
        return &raw mut (*(*trigger_val).value.str_0).val as *mut ::core::ffi::c_char;
    }
    st = zend_hash_str_find_deref(
        &raw mut executor_globals.symbol_table,
        b"_POST\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"_POST\0" as *const u8 as *const ::core::ffi::c_char),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(st.is_null()) && zval_get_type(st) as ::core::ffi::c_int == IS_ARRAY
        && {
            trigger_val = zend_hash_str_find_deref(
                (*st).value.arr,
                element,
                strlen(element),
            ) as *mut zval;
            php_zend_type_core::ptr_is_present(trigger_val.is_null())
        }
    {
        *found_in_global = b"POST\0" as *const u8 as *const ::core::ffi::c_char;
        return &raw mut (*(*trigger_val).value.str_0).val as *mut ::core::ffi::c_char;
    }
    st = zend_hash_str_find_deref(
        &raw mut executor_globals.symbol_table,
        b"_COOKIE\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"_COOKIE\0" as *const u8 as *const ::core::ffi::c_char),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(st.is_null()) && zval_get_type(st) as ::core::ffi::c_int == IS_ARRAY
        && {
            trigger_val = zend_hash_str_find_deref(
                (*st).value.arr,
                element,
                strlen(element),
            ) as *mut zval;
            php_zend_type_core::ptr_is_present(trigger_val.is_null())
        }
    {
        *found_in_global = b"COOKIE\0" as *const u8 as *const ::core::ffi::c_char;
        return &raw mut (*(*trigger_val).value.str_0).val as *mut ::core::ffi::c_char;
    }
    trigger_val = zend_hash_str_find_deref(
        core_globals.http_globals[1 as ::core::ffi::c_int as usize].value.arr,
        element,
        strlen(element),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(trigger_val.is_null()) {
        *found_in_global = b"GET\0" as *const u8 as *const ::core::ffi::c_char;
        return &raw mut (*(*trigger_val).value.str_0).val as *mut ::core::ffi::c_char;
    }
    trigger_val = zend_hash_str_find_deref(
        core_globals.http_globals[0 as ::core::ffi::c_int as usize].value.arr,
        element,
        strlen(element),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(trigger_val.is_null()) {
        *found_in_global = b"POST\0" as *const u8 as *const ::core::ffi::c_char;
        return &raw mut (*(*trigger_val).value.str_0).val as *mut ::core::ffi::c_char;
    }
    trigger_val = zend_hash_str_find_deref(
        core_globals.http_globals[2 as ::core::ffi::c_int as usize].value.arr,
        element,
        strlen(element),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(trigger_val.is_null()) {
        *found_in_global = b"COOKIE\0" as *const u8 as *const ::core::ffi::c_char;
        return &raw mut (*(*trigger_val).value.str_0).val as *mut ::core::ffi::c_char;
    }
    if php_zend_type_core::ptr_is_present(env_value.is_null()) {
        *found_in_global = b"ENV\0" as *const u8 as *const ::core::ffi::c_char;
        return env_value;
    }
    st = zend_hash_str_find_deref(
        &raw mut executor_globals.symbol_table,
        b"_ENV\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"_ENV\0" as *const u8 as *const ::core::ffi::c_char),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(st.is_null()) && zval_get_type(st) as ::core::ffi::c_int == IS_ARRAY
        && {
            trigger_val = zend_hash_str_find_deref(
                (*st).value.arr,
                element,
                strlen(element),
            ) as *mut zval;
            php_zend_type_core::ptr_is_present(trigger_val.is_null())
        }
    {
        *found_in_global = b"ENV\0" as *const u8 as *const ::core::ffi::c_char;
        return &raw mut (*(*trigger_val).value.str_0).val as *mut ::core::ffi::c_char;
    }
    trigger_val = zend_hash_str_find_deref(
        core_globals.http_globals[4 as ::core::ffi::c_int as usize].value.arr,
        element,
        strlen(element),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(trigger_val.is_null()) {
        *found_in_global = b"ENV\0" as *const u8 as *const ::core::ffi::c_char;
        return &raw mut (*(*trigger_val).value.str_0).val as *mut ::core::ffi::c_char;
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_has_shared_secret() -> ::core::ffi::c_int {
    let mut shared_secret: *mut ::core::ffi::c_char = xdebug_globals
        .settings
        .library
        .trigger_value;
    if php_zend_type_core::ptr_is_present(shared_secret.is_null())
        && *shared_secret.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '\0' as i32
    {
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn does_shared_secret_match_single(
    mut mode: ::core::ffi::c_int,
    mut trimmed_trigger_value: *const ::core::ffi::c_char,
    mut trimmed_shared_secret: *const ::core::ffi::c_char,
    mut found_trigger_value: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if strcmp(trimmed_shared_secret, trimmed_trigger_value) == 0 as ::core::ffi::c_int {
        xdebug_log_ex(
            XLOG_CHAN_CONFIG,
            XLOG_DEBUG,
            b"TRGSEC-MATCH\0" as *const u8 as *const ::core::ffi::c_char,
            b"The trigger value '%s' matched the shared secret '%s' for mode '%s'\0"
                as *const u8 as *const ::core::ffi::c_char,
            trimmed_trigger_value,
            trimmed_shared_secret,
            xdebug_lib_mode_from_value(mode),
        );
        if php_zend_type_core::ptr_is_present(found_trigger_value.is_null()) {
            *found_trigger_value = strdup(trimmed_trigger_value);
        }
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn does_shared_secret_match(
    mut mode: ::core::ffi::c_int,
    mut trigger_name: *const ::core::ffi::c_char,
    mut trigger_value: *const ::core::ffi::c_char,
    mut found_trigger_value: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut retval: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut shared_secret: *const ::core::ffi::c_char = xdebug_globals
        .settings
        .library
        .trigger_value;
    let mut trimmed_trigger_value: *mut ::core::ffi::c_char = xdebug_trim(trigger_value);
    if !strchr(shared_secret, ',' as i32).is_null() {
        let mut i: ::core::ffi::c_int = 0;
        let mut values: *mut xdebug_arg = xdebug_arg_ctor();
        xdebug_log_ex(
            XLOG_CHAN_CONFIG,
            XLOG_DEBUG,
            b"TRGSEC-MULT\0" as *const u8 as *const ::core::ffi::c_char,
            b"The shared secret (xdebug.trigger_value) is multi-value for mode '%s'\0"
                as *const u8 as *const ::core::ffi::c_char,
            xdebug_lib_mode_from_value(mode),
        );
        xdebug_explode(
            b",\0" as *const u8 as *const ::core::ffi::c_char,
            shared_secret,
            values,
            -(1 as ::core::ffi::c_int),
        );
        i = 0 as ::core::ffi::c_int;
        while i < (*values).c {
            let mut trimmed_shared_secret: *mut ::core::ffi::c_char = xdebug_trim(
                *(*values).args.offset(i as isize),
            );
            retval = does_shared_secret_match_single(
                mode,
                trimmed_trigger_value,
                trimmed_shared_secret,
                found_trigger_value,
            );
            free(trimmed_shared_secret as *mut ::core::ffi::c_void);
            if retval != 0 as ::core::ffi::c_int {
                break;
            }
            i += 1;
        }
        xdebug_arg_dtor(values);
        if retval == 0 as ::core::ffi::c_int {
            xdebug_log_ex(
                XLOG_CHAN_CONFIG,
                XLOG_WARN,
                b"TRGSEC-MNO\0" as *const u8 as *const ::core::ffi::c_char,
                b"The trigger value '%s', as set through '%s', did not match any of the shared secrets (xdebug.trigger_value) for mode '%s'\0"
                    as *const u8 as *const ::core::ffi::c_char,
                trimmed_trigger_value,
                trigger_name,
                xdebug_lib_mode_from_value(mode),
            );
        }
    } else {
        let mut trimmed_shared_secret_0: *mut ::core::ffi::c_char = xdebug_trim(
            shared_secret,
        );
        retval = does_shared_secret_match_single(
            mode,
            trimmed_trigger_value,
            trimmed_shared_secret_0,
            found_trigger_value,
        );
        free(trimmed_shared_secret_0 as *mut ::core::ffi::c_void);
        if retval == 0 as ::core::ffi::c_int {
            xdebug_log_ex(
                XLOG_CHAN_CONFIG,
                XLOG_WARN,
                b"TRGSEC-NO\0" as *const u8 as *const ::core::ffi::c_char,
                b"The trigger value '%s', as set through '%s', did not match the shared secret (xdebug.trigger_value) for mode '%s'\0"
                    as *const u8 as *const ::core::ffi::c_char,
                trimmed_trigger_value,
                trigger_name,
                xdebug_lib_mode_from_value(mode),
            );
        }
    }
    free(trimmed_trigger_value as *mut ::core::ffi::c_void);
    return retval;
}
unsafe extern "C" fn trigger_enabled(
    mut for_mode: ::core::ffi::c_int,
    mut found_trigger_value: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut trigger_value: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut trigger_name: *const ::core::ffi::c_char = b"XDEBUG_TRIGGER\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut found_in_global: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    xdebug_log_ex(
        0 as ::core::ffi::c_int,
        10 as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"Checking if trigger 'XDEBUG_TRIGGER' is enabled for mode '%s'\0" as *const u8
            as *const ::core::ffi::c_char,
        xdebug_lib_mode_from_value(for_mode),
    );
    trigger_value = xdebug_lib_find_in_globals(trigger_name, &raw mut found_in_global);
    if php_zend_type_core::ptr_is_absent(trigger_value.is_null()) {
        if (if xdebug_global_mode & (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            != 0
        {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) != 0 && for_mode == XDEBUG_MODE_PROFILING
        {
            trigger_name = b"XDEBUG_PROFILE\0" as *const u8
                as *const ::core::ffi::c_char;
        } else if (if xdebug_global_mode
            & (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int != 0
        {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) != 0 && for_mode == XDEBUG_MODE_TRACING
        {
            trigger_name = b"XDEBUG_TRACE\0" as *const u8 as *const ::core::ffi::c_char;
        } else if (if xdebug_global_mode
            & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0
        {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) != 0 && for_mode == XDEBUG_MODE_STEP_DEBUG
        {
            trigger_name = b"XDEBUG_SESSION\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        if php_zend_type_core::ptr_is_present(trigger_name.is_null()) {
            xdebug_log_ex(
                0 as ::core::ffi::c_int,
                7 as ::core::ffi::c_int,
                ::core::ptr::null::<::core::ffi::c_char>(),
                b"Trigger value for 'XDEBUG_TRIGGER' not found, falling back to '%s'\0"
                    as *const u8 as *const ::core::ffi::c_char,
                trigger_name,
            );
            trigger_value = xdebug_lib_find_in_globals(
                trigger_name,
                &raw mut found_in_global,
            );
        }
    }
    if php_zend_type_core::ptr_is_absent(trigger_value.is_null()) {
        xdebug_log_ex(
            0 as ::core::ffi::c_int,
            7 as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"Trigger value for '%s' not found, so not activating\0" as *const u8
                as *const ::core::ffi::c_char,
            trigger_name,
        );
        if php_zend_type_core::ptr_is_present(found_trigger_value.is_null()) {
            *found_trigger_value = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_zero(xdebug_lib_has_shared_secret()) {
        xdebug_log_ex(
            0 as ::core::ffi::c_int,
            7 as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"No shared secret: Activating\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(found_trigger_value.is_null()) {
            *found_trigger_value = strdup(trigger_value);
        }
        return 1 as ::core::ffi::c_int;
    }
    if does_shared_secret_match(
        for_mode,
        trigger_name,
        trigger_value,
        found_trigger_value,
    ) != 0
    {
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn is_mode_trigger_and_enabled(
    mut for_mode: ::core::ffi::c_int,
    mut force_trigger: ::core::ffi::c_int,
    mut found_trigger_value: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if xdebug_globals.globals.library.start_with_request
        == XDEBUG_START_WITH_REQUEST_TRIGGER
    {
        return (php_zend_type_core::value_is_nonzero(force_trigger)
            || trigger_enabled(for_mode, found_trigger_value) != 0)
            as ::core::ffi::c_int;
    }
    if xdebug_globals.globals.library.start_with_request
        == XDEBUG_START_WITH_REQUEST_DEFAULT
    {
        if (if xdebug_global_mode & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
            != 0
        {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) != 0
            || (if xdebug_global_mode
                & (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int != 0
            {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) != 0
        {
            return (php_zend_type_core::value_is_nonzero(force_trigger)
                || trigger_enabled(for_mode, found_trigger_value) != 0)
                as ::core::ffi::c_int;
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_start_with_trigger(
    mut for_mode: ::core::ffi::c_int,
    mut found_trigger_value: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return is_mode_trigger_and_enabled(
        for_mode,
        0 as ::core::ffi::c_int,
        found_trigger_value,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_start_if_mode_is_trigger(
    mut for_mode: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return is_mode_trigger_and_enabled(
        for_mode,
        1 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_stack_frame(
    mut nr: ::core::ffi::c_int,
) -> *mut function_stack_entry {
    if php_zend_type_core::ptr_is_absent(xdebug_globals.globals.base.stack.is_null()) {
        return ::core::ptr::null_mut::<function_stack_entry>();
    }
    if nr < 0 as ::core::ffi::c_int
        || nr as size_t >= (*xdebug_globals.globals.base.stack).count
    {
        return ::core::ptr::null_mut::<function_stack_entry>();
    }
    return xdebug_vector_element_get(
        xdebug_globals.globals.base.stack,
        (*xdebug_globals.globals.base.stack)
            .count
            .wrapping_sub(nr as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut function_stack_entry;
}
unsafe extern "C" fn xdebug_used_var_hash_from_llist_dtor(
    mut data: *mut ::core::ffi::c_void,
) {
    let mut var_name: *mut xdebug_str = data as *mut xdebug_str;
    xdebug_str_free(var_name);
}
unsafe extern "C" fn xdebug_compare_le_xdebug_str(
    mut le1: *const ::core::ffi::c_void,
    mut le2: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    return strcmp(
        (*((**(le1 as *mut *mut xdebug_llist_element)).ptr as *mut xdebug_str)).d,
        (*((**(le2 as *mut *mut xdebug_llist_element)).ptr as *mut xdebug_str)).d,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_declared_var_hash_from_llist(
    mut list: *mut xdebug_llist,
) -> *mut xdebug_hash {
    let mut tmp: *mut xdebug_hash = ::core::ptr::null_mut::<xdebug_hash>();
    let mut le: *mut xdebug_llist_element = ::core::ptr::null_mut::<
        xdebug_llist_element,
    >();
    let mut var_name: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    tmp = xdebug_hash_alloc_with_sort(
        32 as ::core::ffi::c_int,
        Some(
            xdebug_used_var_hash_from_llist_dtor
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
        ),
        Some(
            xdebug_compare_le_xdebug_str
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    le = (*list).head;
    while php_zend_type_core::ptr_is_present(le.is_null()) {
        var_name = (*le).ptr as *mut xdebug_str;
        xdebug_hash_add_or_update(
            tmp,
            (*var_name).d,
            (*var_name).l as ::core::ffi::c_uint,
            0 as ::core::ffi::c_ulong,
            xdebug_str_copy(var_name) as *const ::core::ffi::c_void,
        );
        le = (*le).next as *mut xdebug_llist_element;
    }
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_set_active_data(
    mut execute_data: *mut zend_execute_data,
) {
    xdebug_globals.globals.library.active_execute_data = execute_data;
    xdebug_globals.globals.library.active_object = if php_zend_type_core::ptr_is_present(execute_data.is_null()) {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_set_active_stack_entry(
    mut fse: *mut function_stack_entry,
) {
    xdebug_globals.globals.library.active_stack_entry = fse;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_set_active_symbol_table(
    mut symbol_table: *mut HashTable,
) {
    xdebug_globals.globals.library.active_symbol_table = symbol_table;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_has_active_data() -> ::core::ffi::c_int {
    return php_zend_type_core::ptr_is_present(xdebug_globals.globals.library.active_execute_data.is_null())
        as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_has_active_function() -> ::core::ffi::c_int {
    return php_zend_type_core::ptr_is_present((*xdebug_globals.globals.library.active_execute_data).func.is_null())
        as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_has_active_object() -> ::core::ffi::c_int {
    return php_zend_type_core::ptr_is_present(xdebug_globals.globals.library.active_object.is_null()) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_has_active_symbol_table() -> ::core::ffi::c_int {
    return php_zend_type_core::ptr_is_present(xdebug_globals.globals.library.active_symbol_table.is_null())
        as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_get_active_data() -> *mut zend_execute_data {
    return xdebug_globals.globals.library.active_execute_data;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_get_active_func_oparray() -> *mut zend_op_array {
    return &raw mut (*(*xdebug_globals.globals.library.active_execute_data).func)
        .op_array;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_get_active_stack_entry() -> *mut function_stack_entry {
    return xdebug_globals.globals.library.active_stack_entry;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_get_active_symbol_table() -> *mut HashTable {
    return xdebug_globals.globals.library.active_symbol_table;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_get_active_object() -> *mut zval {
    return xdebug_globals.globals.library.active_object;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_isset_opcode_handler(
    mut opcode: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return xdebug_set_in_ex(
        xdebug_globals.globals.library.opcode_handlers_set,
        opcode as ::core::ffi::c_uint,
        1 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_set_opcode_handler(
    mut opcode: ::core::ffi::c_int,
    mut handler: user_opcode_handler_t,
) {
    if xdebug_isset_opcode_handler(opcode) != 0 {
        abort();
    }
    xdebug_globals.globals.library.original_opcode_handlers[opcode as usize] = zend_get_user_opcode_handler(
        opcode as uint8_t,
    );
    xdebug_set_add(
        xdebug_globals.globals.library.opcode_handlers_set,
        opcode as ::core::ffi::c_uint,
    );
    zend_set_user_opcode_handler(opcode as uint8_t, handler);
}
unsafe extern "C" fn xdebug_opcode_multi_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    let mut cur_opcode: *const zend_op = (*execute_data).opline;
    let mut handler_ptr: *mut xdebug_multi_opcode_handler_t = xdebug_globals
        .globals
        .library
        .opcode_multi_handlers[(*cur_opcode).opcode as usize];
    while php_zend_type_core::ptr_is_present(handler_ptr.is_null()) {
        (*handler_ptr).handler.expect("non-null function pointer")(execute_data);
        handler_ptr = (*handler_ptr).next;
    }
    return xdebug_call_original_opcode_handler_if_set(
        (*cur_opcode).opcode as ::core::ffi::c_int,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_set_opcode_multi_handler(
    mut opcode: ::core::ffi::c_int,
) {
    if xdebug_isset_opcode_handler(opcode) != 0 {
        abort();
    }
    xdebug_globals.globals.library.original_opcode_handlers[opcode as usize] = zend_get_user_opcode_handler(
        opcode as uint8_t,
    );
    xdebug_set_add(
        xdebug_globals.globals.library.opcode_handlers_set,
        opcode as ::core::ffi::c_uint,
    );
    zend_set_user_opcode_handler(
        opcode as uint8_t,
        Some(
            xdebug_opcode_multi_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_register_with_opcode_multi_handler(
    mut opcode: ::core::ffi::c_int,
    mut handler: user_opcode_handler_t,
) {
    let mut ptr: *mut xdebug_multi_opcode_handler_t = ::core::ptr::null_mut::<
        xdebug_multi_opcode_handler_t,
    >();
    let mut tmp: *mut xdebug_multi_opcode_handler_t = malloc(
        ::core::mem::size_of::<xdebug_multi_opcode_handler_t>() as size_t,
    ) as *mut xdebug_multi_opcode_handler_t;
    (*tmp).handler = handler;
    (*tmp).next = ::core::ptr::null_mut::<xdebug_multi_opcode_handler_t>();
    if xdebug_isset_opcode_handler(opcode) == 0 {
        abort();
    }
    if xdebug_globals.globals.library.opcode_multi_handlers[opcode as usize].is_null() {
        xdebug_globals.globals.library.opcode_multi_handlers[opcode as usize] = tmp;
        return;
    }
    ptr = xdebug_globals.globals.library.opcode_multi_handlers[opcode as usize];
    while php_zend_type_core::ptr_is_present((*ptr).next.is_null()) {
        ptr = (*ptr).next;
    }
    (*ptr).next = tmp;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_unset_opcode_handler(mut opcode: ::core::ffi::c_int) {
    if xdebug_set_in_ex(
        xdebug_globals.globals.library.opcode_handlers_set,
        opcode as ::core::ffi::c_uint,
        1 as ::core::ffi::c_int,
    ) != 0
    {
        zend_set_user_opcode_handler(
            opcode as uint8_t,
            xdebug_globals.globals.library.original_opcode_handlers[opcode as usize],
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_call_original_opcode_handler_if_set(
    mut opcode: ::core::ffi::c_int,
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    if xdebug_isset_opcode_handler(opcode) != 0 {
        let mut handler: user_opcode_handler_t = xdebug_globals
            .globals
            .library
            .original_opcode_handlers[opcode as usize];
        if handler.is_some() {
            return handler.expect("non-null function pointer")(execute_data);
        }
    }
    return ZEND_USER_OPCODE_DISPATCH;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_get_output_dir() -> *mut ::core::ffi::c_char {
    let mut output_dir: *mut ::core::ffi::c_char = xdebug_globals
        .settings
        .library
        .output_dir;
    if php_zend_type_core::ptr_is_absent(output_dir.is_null())
        || *output_dir.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\0' as i32
    {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    return output_dir;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_llist_string_dtor(
    mut dummy: *mut ::core::ffi::c_void,
    mut elem: *mut ::core::ffi::c_void,
) {
    let mut s: *mut ::core::ffi::c_char = elem as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(s.is_null()) {
        free(s as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_trait_scope(
    mut function: *const ::core::ffi::c_char,
) -> *mut zend_string {
    let mut trait_scope: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if *function.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        != '{' as i32
        && *function.offset(strlen(function).wrapping_sub(1 as size_t) as isize)
            as ::core::ffi::c_int == '}' as i32
        && xdebug_hash_extended_find(
            xdebug_globals.globals.library.trait_location_map,
            function,
            strlen(function) as ::core::ffi::c_uint,
            0 as ::core::ffi::c_ulong,
            &raw mut trait_scope as *mut ::core::ffi::c_void
                as *mut *mut ::core::ffi::c_void,
        ) != 0
    {
        return trait_scope;
    }
    return ::core::ptr::null_mut::<zend_string>();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_wrap_location_around_function_name(
    mut prefix: *const ::core::ffi::c_char,
    mut opa: *mut zend_op_array,
    mut fname: *mut zend_string,
) -> *mut zend_string {
    let mut dummy: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut wrapped: *mut zend_string = zend_strpprintf(
        0 as size_t,
        b"%s{%s:%s:%d-%d}\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*fname).val as *mut ::core::ffi::c_char,
        prefix,
        &raw mut (*(*opa).filename).val as *mut ::core::ffi::c_char,
        (*opa).line_start,
        (*opa).line_end,
    );
    if xdebug_hash_extended_find(
        xdebug_globals.globals.library.trait_location_map,
        &raw mut (*wrapped).val as *mut ::core::ffi::c_char,
        (*wrapped).len as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
        &raw mut dummy,
    ) == 0
    {
        xdebug_hash_add_or_update(
            xdebug_globals.globals.library.trait_location_map,
            &raw mut (*wrapped).val as *mut ::core::ffi::c_char,
            (*wrapped).len as ::core::ffi::c_uint,
            0 as ::core::ffi::c_ulong,
            zend_string_copy((*(*opa).scope).name as *mut zend_string)
                as *const ::core::ffi::c_void,
        );
    }
    return wrapped;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_wrap_closure_location_around_function_name(
    mut opa: *mut zend_op_array,
    mut fname: *mut zend_string,
) -> *mut zend_string {
    let mut tmp: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut tmp_loc_info: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if *(&raw mut (*fname).val as *mut ::core::ffi::c_char)
        .offset((*fname).len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
        != '}' as i32
    {
        return zend_string_copy(fname as *mut zend_string) as *mut zend_string;
    }
    tmp = zend_string_init(
        &raw mut (*fname).val as *mut ::core::ffi::c_char,
        strlen(b"{closure\0" as *const u8 as *const ::core::ffi::c_char),
        false_0 != 0,
    ) as *mut zend_string;
    tmp_loc_info = zend_strpprintf(
        0 as size_t,
        b"%s:%s:%d-%d}\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*tmp).val as *mut ::core::ffi::c_char,
        &raw mut (*(*opa).filename).val as *mut ::core::ffi::c_char,
        (*opa).line_start,
        (*opa).line_end,
    );
    zend_string_release(tmp as *mut zend_string);
    return tmp_loc_info;
}
unsafe extern "C" fn xdebug_declared_var_dtor(
    mut dummy: *mut ::core::ffi::c_void,
    mut elem: *mut ::core::ffi::c_void,
) {
    let mut s: *mut xdebug_str = elem as *mut xdebug_str;
    xdebug_str_free(s);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_register_compiled_variables(
    mut fse: *mut function_stack_entry,
) {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    if php_zend_type_core::ptr_is_present((*fse).declared_vars.is_null()) {
        return;
    }
    if (*(*fse).op_array).vars.is_null() {
        return;
    }
    (*fse).declared_vars = xdebug_llist_alloc(
        Some(
            xdebug_declared_var_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
    );
    while i < (*(*fse).op_array).last_var as ::core::ffi::c_uint {
        xdebug_llist_insert_next(
            (*fse).declared_vars,
            (*(*fse).declared_vars).tail,
            xdebug_str_create(
                &raw mut (**(*(*fse).op_array).vars.offset(i as isize)).val
                    as *mut ::core::ffi::c_char,
                (**(*(*fse).op_array).vars.offset(i as isize)).len,
            ) as *const ::core::ffi::c_void,
        );
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_path_mapping_enabled() -> bool {
    return xdebug_globals.settings.library.path_mapping;
}
pub const XLOG_CRIT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XLOG_WARN: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const XLOG_DEBUG: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const XLOG_CHAN_CONFIG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XLOG_CHAN_PATHMAP: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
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
