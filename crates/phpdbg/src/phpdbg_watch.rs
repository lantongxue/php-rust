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
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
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
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn zend_print_flat_zval_r(expr: *mut zval);
    static mut zend_write: zend_write_func_t;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn read(
        __fd: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_void,
        __nbytes: size_t,
    ) -> ssize_t;
    fn sysconf(__name: ::core::ffi::c_int) -> ::core::ffi::c_long;
    fn syscall(__sysno: ::core::ffi::c_long, ...) -> ::core::ffi::c_long;
    static mut zend_known_strings: *mut *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_clean(ht: *mut HashTable);
    fn zend_hash_update(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_add(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_add(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_add_empty_element(ht: *mut HashTable, h: zend_ulong) -> *mut zval;
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_index_del(ht: *mut HashTable, h: zend_ulong) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zend_long_to_str(num: zend_long) -> *mut zend_string;
    static mut executor_globals: zend_executor_globals;
    fn zend_get_executed_scope() -> *mut zend_class_entry;
    fn phpdbg_print(
        severity: ::core::ffi::c_int,
        fd: ::core::ffi::c_int,
        strfmt: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn phpdbg_out_internal(
        fd: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn phpdbg_get_param_type(_: *const phpdbg_param_t) -> *const ::core::ffi::c_char;
    fn phpdbg_rebuild_symtable() -> ::core::ffi::c_int;
    fn phpdbg_get_property_key(
        key: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn phpdbg_parse_variable_with_arg(
        input: *mut ::core::ffi::c_char,
        len: size_t,
        parent: *mut HashTable,
        i: size_t,
        callback: phpdbg_parse_var_with_arg_func,
        step_cb: phpdbg_parse_var_with_arg_func,
        silent: bool,
        arg: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn phpdbg_is_auto_global(
        name: *mut ::core::ffi::c_char,
        len: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn phpdbg_btree_init(tree: *mut phpdbg_btree, depth: zend_ulong);
    fn phpdbg_btree_clean(tree: *mut phpdbg_btree);
    fn phpdbg_btree_find(
        tree: *mut phpdbg_btree,
        idx: zend_ulong,
    ) -> *mut phpdbg_btree_result;
    fn phpdbg_btree_find_closest(
        tree: *mut phpdbg_btree,
        idx: zend_ulong,
    ) -> *mut phpdbg_btree_result;
    fn phpdbg_btree_find_between(
        tree: *mut phpdbg_btree,
        lower_idx: zend_ulong,
        higher_idx: zend_ulong,
    ) -> phpdbg_btree_position;
    fn phpdbg_btree_next(pos: *mut phpdbg_btree_position) -> *mut phpdbg_btree_result;
    fn phpdbg_btree_delete(
        tree: *mut phpdbg_btree,
        idx: zend_ulong,
    ) -> ::core::ffi::c_int;
    fn phpdbg_btree_insert_or_update(
        tree: *mut phpdbg_btree,
        idx: zend_ulong,
        ptr: *mut ::core::ffi::c_void,
        flags: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut phpdbg_globals: zend_phpdbg_globals;
    static phpdbg_prompt_commands: [phpdbg_command_t; 0];
    fn mprotect(
        __addr: *mut ::core::ffi::c_void,
        __len: size_t,
        __prot: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn pthread_create(
        __newthread: *mut pthread_t,
        __attr: *const pthread_attr_t,
        __start_routine: Option<
            unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void,
        >,
        __arg: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn pthread_setcanceltype(
        __type: ::core::ffi::c_int,
        __oldtype: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn pthread_cancel(__th: pthread_t) -> ::core::ffi::c_int;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub union pthread_attr_t {
    pub __size: [::core::ffi::c_char; 56],
    pub __align: ::core::ffi::c_long,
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
pub type zend_mm_heap = _zend_mm_heap;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const _SC_SIGSTKSZ: C2RustUnnamed_15 = 250;
pub const _SC_MINSIGSTKSZ: C2RustUnnamed_15 = 249;
pub const _SC_THREAD_ROBUST_PRIO_PROTECT: C2RustUnnamed_15 = 248;
pub const _SC_THREAD_ROBUST_PRIO_INHERIT: C2RustUnnamed_15 = 247;
pub const _SC_XOPEN_STREAMS: C2RustUnnamed_15 = 246;
pub const _SC_TRACE_USER_EVENT_MAX: C2RustUnnamed_15 = 245;
pub const _SC_TRACE_SYS_MAX: C2RustUnnamed_15 = 244;
pub const _SC_TRACE_NAME_MAX: C2RustUnnamed_15 = 243;
pub const _SC_TRACE_EVENT_NAME_MAX: C2RustUnnamed_15 = 242;
pub const _SC_SS_REPL_MAX: C2RustUnnamed_15 = 241;
pub const _SC_V7_LPBIG_OFFBIG: C2RustUnnamed_15 = 240;
pub const _SC_V7_LP64_OFF64: C2RustUnnamed_15 = 239;
pub const _SC_V7_ILP32_OFFBIG: C2RustUnnamed_15 = 238;
pub const _SC_V7_ILP32_OFF32: C2RustUnnamed_15 = 237;
pub const _SC_RAW_SOCKETS: C2RustUnnamed_15 = 236;
pub const _SC_IPV6: C2RustUnnamed_15 = 235;
pub const _SC_LEVEL4_CACHE_LINESIZE: C2RustUnnamed_15 = 199;
pub const _SC_LEVEL4_CACHE_ASSOC: C2RustUnnamed_15 = 198;
pub const _SC_LEVEL4_CACHE_SIZE: C2RustUnnamed_15 = 197;
pub const _SC_LEVEL3_CACHE_LINESIZE: C2RustUnnamed_15 = 196;
pub const _SC_LEVEL3_CACHE_ASSOC: C2RustUnnamed_15 = 195;
pub const _SC_LEVEL3_CACHE_SIZE: C2RustUnnamed_15 = 194;
pub const _SC_LEVEL2_CACHE_LINESIZE: C2RustUnnamed_15 = 193;
pub const _SC_LEVEL2_CACHE_ASSOC: C2RustUnnamed_15 = 192;
pub const _SC_LEVEL2_CACHE_SIZE: C2RustUnnamed_15 = 191;
pub const _SC_LEVEL1_DCACHE_LINESIZE: C2RustUnnamed_15 = 190;
pub const _SC_LEVEL1_DCACHE_ASSOC: C2RustUnnamed_15 = 189;
pub const _SC_LEVEL1_DCACHE_SIZE: C2RustUnnamed_15 = 188;
pub const _SC_LEVEL1_ICACHE_LINESIZE: C2RustUnnamed_15 = 187;
pub const _SC_LEVEL1_ICACHE_ASSOC: C2RustUnnamed_15 = 186;
pub const _SC_LEVEL1_ICACHE_SIZE: C2RustUnnamed_15 = 185;
pub const _SC_TRACE_LOG: C2RustUnnamed_15 = 184;
pub const _SC_TRACE_INHERIT: C2RustUnnamed_15 = 183;
pub const _SC_TRACE_EVENT_FILTER: C2RustUnnamed_15 = 182;
pub const _SC_TRACE: C2RustUnnamed_15 = 181;
pub const _SC_HOST_NAME_MAX: C2RustUnnamed_15 = 180;
pub const _SC_V6_LPBIG_OFFBIG: C2RustUnnamed_15 = 179;
pub const _SC_V6_LP64_OFF64: C2RustUnnamed_15 = 178;
pub const _SC_V6_ILP32_OFFBIG: C2RustUnnamed_15 = 177;
pub const _SC_V6_ILP32_OFF32: C2RustUnnamed_15 = 176;
pub const _SC_2_PBS_CHECKPOINT: C2RustUnnamed_15 = 175;
pub const _SC_STREAMS: C2RustUnnamed_15 = 174;
pub const _SC_SYMLOOP_MAX: C2RustUnnamed_15 = 173;
pub const _SC_2_PBS_TRACK: C2RustUnnamed_15 = 172;
pub const _SC_2_PBS_MESSAGE: C2RustUnnamed_15 = 171;
pub const _SC_2_PBS_LOCATE: C2RustUnnamed_15 = 170;
pub const _SC_2_PBS_ACCOUNTING: C2RustUnnamed_15 = 169;
pub const _SC_2_PBS: C2RustUnnamed_15 = 168;
pub const _SC_USER_GROUPS_R: C2RustUnnamed_15 = 167;
pub const _SC_USER_GROUPS: C2RustUnnamed_15 = 166;
pub const _SC_TYPED_MEMORY_OBJECTS: C2RustUnnamed_15 = 165;
pub const _SC_TIMEOUTS: C2RustUnnamed_15 = 164;
pub const _SC_SYSTEM_DATABASE_R: C2RustUnnamed_15 = 163;
pub const _SC_SYSTEM_DATABASE: C2RustUnnamed_15 = 162;
pub const _SC_THREAD_SPORADIC_SERVER: C2RustUnnamed_15 = 161;
pub const _SC_SPORADIC_SERVER: C2RustUnnamed_15 = 160;
pub const _SC_SPAWN: C2RustUnnamed_15 = 159;
pub const _SC_SIGNALS: C2RustUnnamed_15 = 158;
pub const _SC_SHELL: C2RustUnnamed_15 = 157;
pub const _SC_REGEX_VERSION: C2RustUnnamed_15 = 156;
pub const _SC_REGEXP: C2RustUnnamed_15 = 155;
pub const _SC_SPIN_LOCKS: C2RustUnnamed_15 = 154;
pub const _SC_READER_WRITER_LOCKS: C2RustUnnamed_15 = 153;
pub const _SC_NETWORKING: C2RustUnnamed_15 = 152;
pub const _SC_SINGLE_PROCESS: C2RustUnnamed_15 = 151;
pub const _SC_MULTI_PROCESS: C2RustUnnamed_15 = 150;
pub const _SC_MONOTONIC_CLOCK: C2RustUnnamed_15 = 149;
pub const _SC_FILE_SYSTEM: C2RustUnnamed_15 = 148;
pub const _SC_FILE_LOCKING: C2RustUnnamed_15 = 147;
pub const _SC_FILE_ATTRIBUTES: C2RustUnnamed_15 = 146;
pub const _SC_PIPE: C2RustUnnamed_15 = 145;
pub const _SC_FIFO: C2RustUnnamed_15 = 144;
pub const _SC_FD_MGMT: C2RustUnnamed_15 = 143;
pub const _SC_DEVICE_SPECIFIC_R: C2RustUnnamed_15 = 142;
pub const _SC_DEVICE_SPECIFIC: C2RustUnnamed_15 = 141;
pub const _SC_DEVICE_IO: C2RustUnnamed_15 = 140;
pub const _SC_THREAD_CPUTIME: C2RustUnnamed_15 = 139;
pub const _SC_CPUTIME: C2RustUnnamed_15 = 138;
pub const _SC_CLOCK_SELECTION: C2RustUnnamed_15 = 137;
pub const _SC_C_LANG_SUPPORT_R: C2RustUnnamed_15 = 136;
pub const _SC_C_LANG_SUPPORT: C2RustUnnamed_15 = 135;
pub const _SC_BASE: C2RustUnnamed_15 = 134;
pub const _SC_BARRIERS: C2RustUnnamed_15 = 133;
pub const _SC_ADVISORY_INFO: C2RustUnnamed_15 = 132;
pub const _SC_XOPEN_REALTIME_THREADS: C2RustUnnamed_15 = 131;
pub const _SC_XOPEN_REALTIME: C2RustUnnamed_15 = 130;
pub const _SC_XOPEN_LEGACY: C2RustUnnamed_15 = 129;
pub const _SC_XBS5_LPBIG_OFFBIG: C2RustUnnamed_15 = 128;
pub const _SC_XBS5_LP64_OFF64: C2RustUnnamed_15 = 127;
pub const _SC_XBS5_ILP32_OFFBIG: C2RustUnnamed_15 = 126;
pub const _SC_XBS5_ILP32_OFF32: C2RustUnnamed_15 = 125;
pub const _SC_NL_TEXTMAX: C2RustUnnamed_15 = 124;
pub const _SC_NL_SETMAX: C2RustUnnamed_15 = 123;
pub const _SC_NL_NMAX: C2RustUnnamed_15 = 122;
pub const _SC_NL_MSGMAX: C2RustUnnamed_15 = 121;
pub const _SC_NL_LANGMAX: C2RustUnnamed_15 = 120;
pub const _SC_NL_ARGMAX: C2RustUnnamed_15 = 119;
pub const _SC_USHRT_MAX: C2RustUnnamed_15 = 118;
pub const _SC_ULONG_MAX: C2RustUnnamed_15 = 117;
pub const _SC_UINT_MAX: C2RustUnnamed_15 = 116;
pub const _SC_UCHAR_MAX: C2RustUnnamed_15 = 115;
pub const _SC_SHRT_MIN: C2RustUnnamed_15 = 114;
pub const _SC_SHRT_MAX: C2RustUnnamed_15 = 113;
pub const _SC_SCHAR_MIN: C2RustUnnamed_15 = 112;
pub const _SC_SCHAR_MAX: C2RustUnnamed_15 = 111;
pub const _SC_SSIZE_MAX: C2RustUnnamed_15 = 110;
pub const _SC_NZERO: C2RustUnnamed_15 = 109;
pub const _SC_MB_LEN_MAX: C2RustUnnamed_15 = 108;
pub const _SC_WORD_BIT: C2RustUnnamed_15 = 107;
pub const _SC_LONG_BIT: C2RustUnnamed_15 = 106;
pub const _SC_INT_MIN: C2RustUnnamed_15 = 105;
pub const _SC_INT_MAX: C2RustUnnamed_15 = 104;
pub const _SC_CHAR_MIN: C2RustUnnamed_15 = 103;
pub const _SC_CHAR_MAX: C2RustUnnamed_15 = 102;
pub const _SC_CHAR_BIT: C2RustUnnamed_15 = 101;
pub const _SC_XOPEN_XPG4: C2RustUnnamed_15 = 100;
pub const _SC_XOPEN_XPG3: C2RustUnnamed_15 = 99;
pub const _SC_XOPEN_XPG2: C2RustUnnamed_15 = 98;
pub const _SC_2_UPE: C2RustUnnamed_15 = 97;
pub const _SC_2_C_VERSION: C2RustUnnamed_15 = 96;
pub const _SC_2_CHAR_TERM: C2RustUnnamed_15 = 95;
pub const _SC_XOPEN_SHM: C2RustUnnamed_15 = 94;
pub const _SC_XOPEN_ENH_I18N: C2RustUnnamed_15 = 93;
pub const _SC_XOPEN_CRYPT: C2RustUnnamed_15 = 92;
pub const _SC_XOPEN_UNIX: C2RustUnnamed_15 = 91;
pub const _SC_XOPEN_XCU_VERSION: C2RustUnnamed_15 = 90;
pub const _SC_XOPEN_VERSION: C2RustUnnamed_15 = 89;
pub const _SC_PASS_MAX: C2RustUnnamed_15 = 88;
pub const _SC_ATEXIT_MAX: C2RustUnnamed_15 = 87;
pub const _SC_AVPHYS_PAGES: C2RustUnnamed_15 = 86;
pub const _SC_PHYS_PAGES: C2RustUnnamed_15 = 85;
pub const _SC_NPROCESSORS_ONLN: C2RustUnnamed_15 = 84;
pub const _SC_NPROCESSORS_CONF: C2RustUnnamed_15 = 83;
pub const _SC_THREAD_PROCESS_SHARED: C2RustUnnamed_15 = 82;
pub const _SC_THREAD_PRIO_PROTECT: C2RustUnnamed_15 = 81;
pub const _SC_THREAD_PRIO_INHERIT: C2RustUnnamed_15 = 80;
pub const _SC_THREAD_PRIORITY_SCHEDULING: C2RustUnnamed_15 = 79;
pub const _SC_THREAD_ATTR_STACKSIZE: C2RustUnnamed_15 = 78;
pub const _SC_THREAD_ATTR_STACKADDR: C2RustUnnamed_15 = 77;
pub const _SC_THREAD_THREADS_MAX: C2RustUnnamed_15 = 76;
pub const _SC_THREAD_STACK_MIN: C2RustUnnamed_15 = 75;
pub const _SC_THREAD_KEYS_MAX: C2RustUnnamed_15 = 74;
pub const _SC_THREAD_DESTRUCTOR_ITERATIONS: C2RustUnnamed_15 = 73;
pub const _SC_TTY_NAME_MAX: C2RustUnnamed_15 = 72;
pub const _SC_LOGIN_NAME_MAX: C2RustUnnamed_15 = 71;
pub const _SC_GETPW_R_SIZE_MAX: C2RustUnnamed_15 = 70;
pub const _SC_GETGR_R_SIZE_MAX: C2RustUnnamed_15 = 69;
pub const _SC_THREAD_SAFE_FUNCTIONS: C2RustUnnamed_15 = 68;
pub const _SC_THREADS: C2RustUnnamed_15 = 67;
pub const _SC_T_IOV_MAX: C2RustUnnamed_15 = 66;
pub const _SC_PII_OSI_M: C2RustUnnamed_15 = 65;
pub const _SC_PII_OSI_CLTS: C2RustUnnamed_15 = 64;
pub const _SC_PII_OSI_COTS: C2RustUnnamed_15 = 63;
pub const _SC_PII_INTERNET_DGRAM: C2RustUnnamed_15 = 62;
pub const _SC_PII_INTERNET_STREAM: C2RustUnnamed_15 = 61;
pub const _SC_IOV_MAX: C2RustUnnamed_15 = 60;
pub const _SC_UIO_MAXIOV: C2RustUnnamed_15 = 60;
pub const _SC_SELECT: C2RustUnnamed_15 = 59;
pub const _SC_POLL: C2RustUnnamed_15 = 58;
pub const _SC_PII_OSI: C2RustUnnamed_15 = 57;
pub const _SC_PII_INTERNET: C2RustUnnamed_15 = 56;
pub const _SC_PII_SOCKET: C2RustUnnamed_15 = 55;
pub const _SC_PII_XTI: C2RustUnnamed_15 = 54;
pub const _SC_PII: C2RustUnnamed_15 = 53;
pub const _SC_2_LOCALEDEF: C2RustUnnamed_15 = 52;
pub const _SC_2_SW_DEV: C2RustUnnamed_15 = 51;
pub const _SC_2_FORT_RUN: C2RustUnnamed_15 = 50;
pub const _SC_2_FORT_DEV: C2RustUnnamed_15 = 49;
pub const _SC_2_C_DEV: C2RustUnnamed_15 = 48;
pub const _SC_2_C_BIND: C2RustUnnamed_15 = 47;
pub const _SC_2_VERSION: C2RustUnnamed_15 = 46;
pub const _SC_CHARCLASS_NAME_MAX: C2RustUnnamed_15 = 45;
pub const _SC_RE_DUP_MAX: C2RustUnnamed_15 = 44;
pub const _SC_LINE_MAX: C2RustUnnamed_15 = 43;
pub const _SC_EXPR_NEST_MAX: C2RustUnnamed_15 = 42;
pub const _SC_EQUIV_CLASS_MAX: C2RustUnnamed_15 = 41;
pub const _SC_COLL_WEIGHTS_MAX: C2RustUnnamed_15 = 40;
pub const _SC_BC_STRING_MAX: C2RustUnnamed_15 = 39;
pub const _SC_BC_SCALE_MAX: C2RustUnnamed_15 = 38;
pub const _SC_BC_DIM_MAX: C2RustUnnamed_15 = 37;
pub const _SC_BC_BASE_MAX: C2RustUnnamed_15 = 36;
pub const _SC_TIMER_MAX: C2RustUnnamed_15 = 35;
pub const _SC_SIGQUEUE_MAX: C2RustUnnamed_15 = 34;
pub const _SC_SEM_VALUE_MAX: C2RustUnnamed_15 = 33;
pub const _SC_SEM_NSEMS_MAX: C2RustUnnamed_15 = 32;
pub const _SC_RTSIG_MAX: C2RustUnnamed_15 = 31;
pub const _SC_PAGESIZE: C2RustUnnamed_15 = 30;
pub const _SC_VERSION: C2RustUnnamed_15 = 29;
pub const _SC_MQ_PRIO_MAX: C2RustUnnamed_15 = 28;
pub const _SC_MQ_OPEN_MAX: C2RustUnnamed_15 = 27;
pub const _SC_DELAYTIMER_MAX: C2RustUnnamed_15 = 26;
pub const _SC_AIO_PRIO_DELTA_MAX: C2RustUnnamed_15 = 25;
pub const _SC_AIO_MAX: C2RustUnnamed_15 = 24;
pub const _SC_AIO_LISTIO_MAX: C2RustUnnamed_15 = 23;
pub const _SC_SHARED_MEMORY_OBJECTS: C2RustUnnamed_15 = 22;
pub const _SC_SEMAPHORES: C2RustUnnamed_15 = 21;
pub const _SC_MESSAGE_PASSING: C2RustUnnamed_15 = 20;
pub const _SC_MEMORY_PROTECTION: C2RustUnnamed_15 = 19;
pub const _SC_MEMLOCK_RANGE: C2RustUnnamed_15 = 18;
pub const _SC_MEMLOCK: C2RustUnnamed_15 = 17;
pub const _SC_MAPPED_FILES: C2RustUnnamed_15 = 16;
pub const _SC_FSYNC: C2RustUnnamed_15 = 15;
pub const _SC_SYNCHRONIZED_IO: C2RustUnnamed_15 = 14;
pub const _SC_PRIORITIZED_IO: C2RustUnnamed_15 = 13;
pub const _SC_ASYNCHRONOUS_IO: C2RustUnnamed_15 = 12;
pub const _SC_TIMERS: C2RustUnnamed_15 = 11;
pub const _SC_PRIORITY_SCHEDULING: C2RustUnnamed_15 = 10;
pub const _SC_REALTIME_SIGNALS: C2RustUnnamed_15 = 9;
pub const _SC_SAVED_IDS: C2RustUnnamed_15 = 8;
pub const _SC_JOB_CONTROL: C2RustUnnamed_15 = 7;
pub const _SC_TZNAME_MAX: C2RustUnnamed_15 = 6;
pub const _SC_STREAM_MAX: C2RustUnnamed_15 = 5;
pub const _SC_OPEN_MAX: C2RustUnnamed_15 = 4;
pub const _SC_NGROUPS_MAX: C2RustUnnamed_15 = 3;
pub const _SC_CLK_TCK: C2RustUnnamed_15 = 2;
pub const _SC_CHILD_MAX: C2RustUnnamed_15 = 1;
pub const _SC_ARG_MAX: C2RustUnnamed_15 = 0;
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
pub type _zend_known_string_id = ::core::ffi::c_uint;
pub const ZEND_STR_LAST_KNOWN: _zend_known_string_id = 88;
pub const ZEND_STR_8_DOT_5: _zend_known_string_id = 87;
pub const ZEND_STR_8_DOT_4: _zend_known_string_id = 86;
pub const ZEND_STR_8_DOT_3: _zend_known_string_id = 85;
pub const ZEND_STR_8_DOT_2: _zend_known_string_id = 84;
pub const ZEND_STR_8_DOT_1: _zend_known_string_id = 83;
pub const ZEND_STR_8_DOT_0: _zend_known_string_id = 82;
pub const ZEND_STR_SET: _zend_known_string_id = 81;
pub const ZEND_STR_GET: _zend_known_string_id = 80;
pub const ZEND_STR_SINCE: _zend_known_string_id = 79;
pub const ZEND_STR_DEPRECATED_CAPITALIZED: _zend_known_string_id = 78;
pub const ZEND_STR_CONST_EXPR_PLACEHOLDER: _zend_known_string_id = 77;
pub const ZEND_STR_SENSITIVEPARAMETER: _zend_known_string_id = 76;
pub const ZEND_STR_COUNT: _zend_known_string_id = 75;
pub const ZEND_STR_AUTOGLOBAL_REQUEST: _zend_known_string_id = 74;
pub const ZEND_STR_AUTOGLOBAL_ENV: _zend_known_string_id = 73;
pub const ZEND_STR_AUTOGLOBAL_SERVER: _zend_known_string_id = 72;
pub const ZEND_STR_TRYFROM_LOWERCASE: _zend_known_string_id = 71;
pub const ZEND_STR_TRYFROM: _zend_known_string_id = 70;
pub const ZEND_STR_FROM: _zend_known_string_id = 69;
pub const ZEND_STR_CASES: _zend_known_string_id = 68;
pub const ZEND_STR_WAKEUP: _zend_known_string_id = 67;
pub const ZEND_STR_SLEEP: _zend_known_string_id = 66;
pub const ZEND_STR_PARENT: _zend_known_string_id = 65;
pub const ZEND_STR_SELF: _zend_known_string_id = 64;
pub const ZEND_STR_TRAVERSABLE: _zend_known_string_id = 63;
pub const ZEND_STR_MIXED: _zend_known_string_id = 62;
pub const ZEND_STR_NULL_LOWERCASE: _zend_known_string_id = 61;
pub const ZEND_STR_TRUE: _zend_known_string_id = 60;
pub const ZEND_STR_FALSE: _zend_known_string_id = 59;
pub const ZEND_STR_NEVER: _zend_known_string_id = 58;
pub const ZEND_STR_VOID: _zend_known_string_id = 57;
pub const ZEND_STR_ITERABLE: _zend_known_string_id = 56;
pub const ZEND_STR_CALLABLE: _zend_known_string_id = 55;
pub const ZEND_STR_FLOAT: _zend_known_string_id = 54;
pub const ZEND_STR_INT: _zend_known_string_id = 53;
pub const ZEND_STR_BOOL: _zend_known_string_id = 52;
pub const ZEND_STR_ARRAY_CAPITALIZED: _zend_known_string_id = 51;
pub const ZEND_STR_ARGC: _zend_known_string_id = 50;
pub const ZEND_STR_ARGV: _zend_known_string_id = 49;
pub const ZEND_STR_NAME: _zend_known_string_id = 48;
pub const ZEND_STR_CLOSED_RESOURCE: _zend_known_string_id = 47;
pub const ZEND_STR_RESOURCE: _zend_known_string_id = 46;
pub const ZEND_STR_ARRAY: _zend_known_string_id = 45;
pub const ZEND_STR_DOUBLE: _zend_known_string_id = 44;
pub const ZEND_STR_INTEGER: _zend_known_string_id = 43;
pub const ZEND_STR_BOOLEAN: _zend_known_string_id = 42;
pub const ZEND_STR_NULL: _zend_known_string_id = 41;
pub const ZEND_STR_FRAGMENT: _zend_known_string_id = 40;
pub const ZEND_STR_QUERY: _zend_known_string_id = 39;
pub const ZEND_STR_PATH: _zend_known_string_id = 38;
pub const ZEND_STR_PASSWORD: _zend_known_string_id = 37;
pub const ZEND_STR_PASS: _zend_known_string_id = 36;
pub const ZEND_STR_USERNAME: _zend_known_string_id = 35;
pub const ZEND_STR_USER: _zend_known_string_id = 34;
pub const ZEND_STR_PORT: _zend_known_string_id = 33;
pub const ZEND_STR_HOST: _zend_known_string_id = 32;
pub const ZEND_STR_SCHEME: _zend_known_string_id = 31;
pub const ZEND_STR_TRACE: _zend_known_string_id = 30;
pub const ZEND_STR_STRING: _zend_known_string_id = 29;
pub const ZEND_STR_SEVERITY: _zend_known_string_id = 28;
pub const ZEND_STR_MESSAGE: _zend_known_string_id = 27;
pub const ZEND_STR_CODE: _zend_known_string_id = 26;
pub const ZEND_STR_PREVIOUS: _zend_known_string_id = 25;
pub const ZEND_STR_MAGIC_INVOKE: _zend_known_string_id = 24;
pub const ZEND_STR_KEY: _zend_known_string_id = 23;
pub const ZEND_STR_VALUE: _zend_known_string_id = 22;
pub const ZEND_STR_THIS: _zend_known_string_id = 21;
pub const ZEND_STR_STATIC: _zend_known_string_id = 20;
pub const ZEND_STR_ERROR_REPORTING: _zend_known_string_id = 19;
pub const ZEND_STR_SCALAR: _zend_known_string_id = 18;
pub const ZEND_STR_REQUIRE_ONCE: _zend_known_string_id = 17;
pub const ZEND_STR_INCLUDE_ONCE: _zend_known_string_id = 16;
pub const ZEND_STR_REQUIRE: _zend_known_string_id = 15;
pub const ZEND_STR_INCLUDE: _zend_known_string_id = 14;
pub const ZEND_STR_EVAL: _zend_known_string_id = 13;
pub const ZEND_STR_CLONE: _zend_known_string_id = 12;
pub const ZEND_STR_EXIT: _zend_known_string_id = 11;
pub const ZEND_STR_UNKNOWN_CAPITALIZED: _zend_known_string_id = 10;
pub const ZEND_STR_UNKNOWN: _zend_known_string_id = 9;
pub const ZEND_STR_ARGS: _zend_known_string_id = 8;
pub const ZEND_STR_PAAMAYIM_NEKUDOTAYIM: _zend_known_string_id = 7;
pub const ZEND_STR_OBJECT_OPERATOR: _zend_known_string_id = 6;
pub const ZEND_STR_TYPE: _zend_known_string_id = 5;
pub const ZEND_STR_OBJECT: _zend_known_string_id = 4;
pub const ZEND_STR_CLASS: _zend_known_string_id = 3;
pub const ZEND_STR_FUNCTION: _zend_known_string_id = 2;
pub const ZEND_STR_LINE: _zend_known_string_id = 1;
pub const ZEND_STR_FILE: _zend_known_string_id = 0;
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
pub type __u8 = ::core::ffi::c_uchar;
pub type __u16 = ::core::ffi::c_ushort;
pub type __u32 = ::core::ffi::c_uint;
pub type __u64 = ::core::ffi::c_ulonglong;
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
    pub handle: C2RustUnnamed_16,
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
pub union C2RustUnnamed_16 {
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
    pub _sifields: C2RustUnnamed_17,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_17 {
    pub _pad: [::core::ffi::c_int; 28],
    pub _kill: C2RustUnnamed_26,
    pub _timer: C2RustUnnamed_25,
    pub _rt: C2RustUnnamed_24,
    pub _sigchld: C2RustUnnamed_23,
    pub _sigfault: C2RustUnnamed_20,
    pub _sigpoll: C2RustUnnamed_19,
    pub _sigsys: C2RustUnnamed_18,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub _call_addr: *mut ::core::ffi::c_void,
    pub _syscall: ::core::ffi::c_int,
    pub _arch: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub si_band: ::core::ffi::c_long,
    pub si_fd: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_20 {
    pub si_addr: *mut ::core::ffi::c_void,
    pub si_addr_lsb: ::core::ffi::c_short,
    pub _bounds: C2RustUnnamed_21,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_21 {
    pub _addr_bnd: C2RustUnnamed_22,
    pub _pkey: __uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_22 {
    pub _lower: *mut ::core::ffi::c_void,
    pub _upper: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_23 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_status: ::core::ffi::c_int,
    pub si_utime: __clock_t,
    pub si_stime: __clock_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_24 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_25 {
    pub si_tid: ::core::ffi::c_int,
    pub si_overrun: ::core::ffi::c_int,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_26 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
}
pub type __sighandler_t = Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sigaction {
    pub __sigaction_handler: C2RustUnnamed_27,
    pub sa_mask: __sigset_t,
    pub sa_flags: ::core::ffi::c_int,
    pub sa_restorer: Option<unsafe extern "C" fn() -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_27 {
    pub sa_handler: __sighandler_t,
    pub sa_sigaction: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut siginfo_t,
            *mut ::core::ffi::c_void,
        ) -> (),
    >,
}
pub type zend_write_func_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
>;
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
pub type phpdbg_command_handler_t = Option<
    unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_command_t {
    pub name: *const ::core::ffi::c_char,
    pub name_len: size_t,
    pub tip: *const ::core::ffi::c_char,
    pub tip_len: size_t,
    pub alias: ::core::ffi::c_char,
    pub handler: phpdbg_command_handler_t,
    pub subs: *const phpdbg_command_t,
    pub args: *mut ::core::ffi::c_char,
    pub parent: *const phpdbg_command_t,
    pub flags: bool,
}
pub type phpdbg_command_t = _phpdbg_command_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_color_t {
    pub name: *mut ::core::ffi::c_char,
    pub name_length: size_t,
    pub code: [::core::ffi::c_char; 12],
}
pub type phpdbg_color_t = _phpdbg_color_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_btree_result {
    pub idx: zend_ulong,
    pub ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union _phpdbg_btree_branch {
    pub branches: [*mut phpdbg_btree_branch; 2],
    pub result: phpdbg_btree_result,
}
pub type phpdbg_btree_branch = _phpdbg_btree_branch;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_btree {
    pub count: zend_ulong,
    pub depth: zend_ulong,
    pub persistent: bool,
    pub branch: *mut phpdbg_btree_branch,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_btree_position {
    pub tree: *mut phpdbg_btree,
    pub cur: zend_ulong,
    pub end: zend_ulong,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_33 {
    pub fd: ::core::ffi::c_int,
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
    pub io: [C2RustUnnamed_33; 3],
    pub php_stdiop_write: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *const ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub err_buf: C2RustUnnamed_34,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_34 {
    pub active: bool,
    pub type_0: ::core::ffi::c_int,
    pub fd: ::core::ffi::c_int,
    pub msg: *mut ::core::ffi::c_char,
    pub msglen: ::core::ffi::c_int,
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
pub type phpdbg_watch_add_result = ::core::ffi::c_uint;
pub const PHPDBG_WATCH_ADD_DUPLICATE: phpdbg_watch_add_result = 2;
pub const PHPDBG_WATCH_ADD_FAILED: phpdbg_watch_add_result = 1;
pub const PHPDBG_WATCH_ADD_OK: phpdbg_watch_add_result = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct uffdio_register {
    pub range: uffdio_range,
    pub mode: __u64,
    pub ioctls: __u64,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct uffdio_range {
    pub start: __u64,
    pub len: __u64,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct uffdio_writeprotect {
    pub range: uffdio_range,
    pub mode: __u64,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_watch_ht_info {
    pub hash_watch: phpdbg_watchpoint_t,
    pub ht: *mut HashTable,
    pub watches: HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_watch_parse_struct {
    pub callback: Option<
        unsafe extern "C" fn(
            *mut zval,
            *mut *mut phpdbg_watch_element,
        ) -> phpdbg_watch_add_result,
    >,
    pub str_0: *mut zend_string,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_38 {
    pub flags: __u64,
    pub address: __u64,
    pub feat: C2RustUnnamed_39,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_39 {
    pub ptid: __u32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_40 {
    pub pagefault: C2RustUnnamed_38,
    pub fork: C2RustUnnamed_44,
    pub remap: C2RustUnnamed_43,
    pub remove: C2RustUnnamed_42,
    pub reserved: C2RustUnnamed_41,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_41 {
    pub reserved1: __u64,
    pub reserved2: __u64,
    pub reserved3: __u64,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_42 {
    pub start: __u64,
    pub end: __u64,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_43 {
    pub from: __u64,
    pub to: __u64,
    pub len: __u64,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_44 {
    pub ufd: __u32,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct uffd_msg {
    pub event: __u8,
    pub reserved1: __u8,
    pub reserved2: __u16,
    pub reserved3: __u32,
    pub arg: C2RustUnnamed_40,
}
pub const PTHREAD_CANCEL_ASYNCHRONOUS: C2RustUnnamed_45 = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct uffdio_api {
    pub api: __u64,
    pub features: __u64,
    pub ioctls: __u64,
}
pub type C2RustUnnamed_45 = ::core::ffi::c_uint;
pub const PTHREAD_CANCEL_DEFERRED: C2RustUnnamed_45 = 0;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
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
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zend_symtable_find(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut zval {
    let mut idx: zend_ulong = 0;
    if _zend_handle_numeric_str(
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len,
        &raw mut idx,
    ) {
        return zend_hash_index_find(ht, idx)
    } else {
        return zend_hash_find(ht, key)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_add_ptr(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_add(ht, key, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_update_ptr(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_update(ht, key, &raw mut tmp);
    return (*zv).value.ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_add_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_index_add(ht, h, &raw mut tmp);
    return if php_zend_type_core::ptr_is_present(zv.is_null()) { (*zv).value.ptr } else { NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_next_index_insert_ptr(
    mut ht: *mut HashTable,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_next_index_insert(ht, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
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
unsafe extern "C" fn zend_hash_index_find_ptr(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_index_find(ht, h);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
pub const __O_CLOEXEC: ::core::ffi::c_int = 0o2000000 as ::core::ffi::c_int;
pub const O_CLOEXEC: ::core::ffi::c_int = __O_CLOEXEC;
pub const PHPDBG_BTREE_INSERT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut phpdbg_watch_commands: [phpdbg_command_t; 4] = [_phpdbg_command_t {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    name_len: 0,
    tip: ::core::ptr::null::<::core::ffi::c_char>(),
    tip_len: 0,
    alias: 0,
    handler: None,
    subs: ::core::ptr::null::<phpdbg_command_t>(),
    args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    parent: ::core::ptr::null::<phpdbg_command_t>(),
    flags: false,
}; 4];
pub const HT_WATCH_OFFSET: usize = (::core::mem::size_of::<*mut zend_refcounted>()
    as usize)
    .wrapping_add(::core::mem::size_of::<uint32_t>() as usize);
unsafe extern "C" fn phpdbg_check_zval_watch_diff(
    mut oldPtr: *mut zval,
    mut newPtr: *mut zval,
) -> bool {
    if (*oldPtr).u1.type_info != (*newPtr).u1.type_info {
        return true_0 != 0;
    }
    if (zval_get_type(oldPtr) as ::core::ffi::c_int) < IS_LONG {
        return false_0 != 0;
    }
    return memcmp(
        oldPtr as *const ::core::ffi::c_void,
        newPtr as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_value>() as size_t,
    ) != 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_check_watch_diff(
    mut type_0: phpdbg_watchtype,
    mut oldPtr: *mut ::core::ffi::c_void,
    mut newPtr: *mut ::core::ffi::c_void,
) -> bool {
    's_40: {
        match type_0 as ::core::ffi::c_uint {
            5 => {
                if memcmp(
                    &raw mut (*(oldPtr as *mut Bucket)).h as *const ::core::ffi::c_void,
                    &raw mut (*(newPtr as *mut Bucket)).h as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t),
                ) != 0 as ::core::ffi::c_int
                {
                    return true_0 != 0;
                }
            }
            0 => {}
            1 => {
                return zend_hash_num_elements(
                    (oldPtr as *mut ::core::ffi::c_char)
                        .offset(-(HT_WATCH_OFFSET as isize)) as *mut HashTable,
                )
                    != zend_hash_num_elements(
                        (newPtr as *mut ::core::ffi::c_char)
                            .offset(-(HT_WATCH_OFFSET as isize)) as *mut HashTable,
                    );
            }
            2 => {
                return memcmp(
                    oldPtr,
                    newPtr,
                    ::core::mem::size_of::<uint32_t>() as size_t,
                ) != 0 as ::core::ffi::c_int;
            }
            3 => {
                return memcmp(
                    oldPtr,
                    newPtr,
                    (*(oldPtr as *mut size_t))
                        .wrapping_add(24 as size_t)
                        .wrapping_sub(16 as size_t),
                ) != 0 as ::core::ffi::c_int;
            }
            4 => {
                unreachable!();
            }
            _ => {
                break 's_40;
            }
        }
        return phpdbg_check_zval_watch_diff(oldPtr as *mut zval, newPtr as *mut zval);
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_print_watch_diff(
    mut type_0: phpdbg_watchtype,
    mut name: *mut zend_string,
    mut oldPtr: *mut ::core::ffi::c_void,
    mut newPtr: *mut ::core::ffi::c_void,
) {
    let mut elementDiff: int32_t = 0;
    phpdbg_globals.watchpoint_hit = 1 as ::core::ffi::c_int != 0;
    phpdbg_print(
        P_NOTICE as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Breaking on watchpoint %.*s\0" as *const u8 as *const ::core::ffi::c_char,
        (*name).len as ::core::ffi::c_int,
        &raw mut (*name).val as *mut ::core::ffi::c_char,
    );
    match type_0 as ::core::ffi::c_uint {
        5 | 0 => {
            if (*(oldPtr as *mut zval)).u1.v.type_flags as ::core::ffi::c_int
                != 0 as ::core::ffi::c_int
            {
                phpdbg_print(
                    P_WRITELN as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Old value inaccessible or destroyed\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            } else if zval_get_type(oldPtr as *mut zval) as ::core::ffi::c_int
                == IS_INDIRECT
            {
                phpdbg_print(
                    P_WRITELN as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Old value inaccessible or destroyed (was indirect)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            } else {
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Old value: \0" as *const u8 as *const ::core::ffi::c_char,
                );
                zend_print_flat_zval_r(oldPtr as *mut zval);
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            while zval_get_type(newPtr as *mut zval) as ::core::ffi::c_int == IS_INDIRECT
            {
                newPtr = (*(newPtr as *mut zval)).value.zv as *mut ::core::ffi::c_void;
            }
            phpdbg_out_internal(
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"New value%s: \0" as *const u8 as *const ::core::ffi::c_char,
                if zval_get_type(newPtr as *mut zval) as ::core::ffi::c_int
                    == IS_REFERENCE
                {
                    b" (reference)\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zend_print_flat_zval_r(newPtr as *mut zval);
            phpdbg_out_internal(
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        1 => {
            elementDiff = zend_hash_num_elements(
                    (oldPtr as *mut ::core::ffi::c_char)
                        .offset(-(HT_WATCH_OFFSET as isize)) as *mut HashTable,
                )
                .wrapping_sub(
                    zend_hash_num_elements(
                        (newPtr as *mut ::core::ffi::c_char)
                            .offset(-(HT_WATCH_OFFSET as isize)) as *mut HashTable,
                    ),
                ) as int32_t;
            if php_zend_type_core::value_is_positive(elementDiff) {
                phpdbg_print(
                    P_WRITELN as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"%d elements were removed from the array\0" as *const u8
                        as *const ::core::ffi::c_char,
                    elementDiff as ::core::ffi::c_int,
                );
            } else if php_zend_type_core::value_is_negative(elementDiff) {
                phpdbg_print(
                    P_WRITELN as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"%d elements were added to the array\0" as *const u8
                        as *const ::core::ffi::c_char,
                    -elementDiff as ::core::ffi::c_int,
                );
            }
        }
        2 => {
            phpdbg_print(
                P_WRITELN as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Old refcount: %d\0" as *const u8 as *const ::core::ffi::c_char,
                zend_gc_refcount(&raw mut (*(oldPtr as *mut zend_refcounted)).gc),
            );
            phpdbg_print(
                P_WRITELN as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"New refcount: %d\0" as *const u8 as *const ::core::ffi::c_char,
                zend_gc_refcount(&raw mut (*(newPtr as *mut zend_refcounted)).gc),
            );
        }
        3 => {
            phpdbg_out_internal(
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Old value: \0" as *const u8 as *const ::core::ffi::c_char,
            );
            zend_write
                .expect(
                    "non-null function pointer",
                )(
                (oldPtr as *mut ::core::ffi::c_char)
                    .offset(24 as ::core::ffi::c_ulong as isize)
                    .offset(-(16 as ::core::ffi::c_ulong as isize)),
                *(oldPtr as *mut size_t),
            );
            phpdbg_out_internal(
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            phpdbg_out_internal(
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"New value: \0" as *const u8 as *const ::core::ffi::c_char,
            );
            zend_write
                .expect(
                    "non-null function pointer",
                )(
                (newPtr as *mut ::core::ffi::c_char)
                    .offset(24 as ::core::ffi::c_ulong as isize)
                    .offset(-(16 as ::core::ffi::c_ulong as isize)),
                *(newPtr as *mut size_t),
            );
            phpdbg_out_internal(
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        4 => {
            unreachable!();
        }
        _ => {}
    };
}
unsafe extern "C" fn phpdbg_check_for_watchpoint(
    mut tree: *mut phpdbg_btree,
    mut addr: *mut ::core::ffi::c_void,
) -> *mut phpdbg_watchpoint_t {
    let mut watch: *mut phpdbg_watchpoint_t = ::core::ptr::null_mut::<
        phpdbg_watchpoint_t,
    >();
    let mut result: *mut phpdbg_btree_result = phpdbg_btree_find_closest(
        tree,
        (phpdbg_get_page_boundary(addr) as zend_ulong)
            .wrapping_add(phpdbg_pagesize as zend_ulong)
            .wrapping_sub(1 as zend_ulong),
    );
    if php_zend_type_core::ptr_is_absent(result.is_null()) {
        return ::core::ptr::null_mut::<phpdbg_watchpoint_t>();
    }
    watch = (*result).ptr as *mut phpdbg_watchpoint_t;
    if phpdbg_get_page_boundary((*watch).addr.ptr) as *mut ::core::ffi::c_char
        > addr as *mut ::core::ffi::c_char
        || (phpdbg_get_page_boundary((*watch).addr.ptr) as *mut ::core::ffi::c_char)
            .offset(
                phpdbg_get_total_page_size((*watch).addr.ptr, (*watch).size) as isize,
            ) < addr as *mut ::core::ffi::c_char
    {
        return ::core::ptr::null_mut::<phpdbg_watchpoint_t>();
    }
    return watch;
}
unsafe extern "C" fn phpdbg_change_watchpoint_access(
    mut watch: *mut phpdbg_watchpoint_t,
    mut access: ::core::ffi::c_int,
) {
    let mut page_addr: *mut ::core::ffi::c_void = phpdbg_get_page_boundary(
        (*watch).addr.ptr,
    );
    let mut size: size_t = phpdbg_get_total_page_size((*watch).addr.ptr, (*watch).size);
    if php_zend_type_core::value_is_nonzero(phpdbg_globals.watch_userfaultfd) {
        let mut range: uffdio_range = uffdio_range {
            start: page_addr as uintptr_t as __u64,
            len: size as __u64,
        };
        if access == PROT_READ {
            let mut reg: uffdio_register = uffdio_register {
                range: range,
                mode: UFFDIO_REGISTER_MODE_WP,
                ioctls: 0,
            };
            let mut protect: uffdio_writeprotect = uffdio_writeprotect {
                range: range,
                mode: UFFDIO_WRITEPROTECT_MODE_WP,
            };
            ioctl(
                phpdbg_globals.watch_userfaultfd,
                UFFDIO_REGISTER as ::core::ffi::c_ulong,
                &raw mut reg,
            );
            ioctl(
                phpdbg_globals.watch_userfaultfd,
                UFFDIO_WRITEPROTECT as ::core::ffi::c_ulong,
                &raw mut protect,
            );
        } else {
            let mut reg_0: uffdio_register = uffdio_register {
                range: range,
                mode: UFFDIO_REGISTER_MODE_WP,
                ioctls: 0,
            };
            ioctl(
                phpdbg_globals.watch_userfaultfd,
                UFFDIO_UNREGISTER as ::core::ffi::c_ulong,
                &raw mut reg_0,
            );
        }
    } else {
        mprotect(page_addr, size, access);
    };
}
#[inline]
unsafe extern "C" fn phpdbg_activate_watchpoint(mut watch: *mut phpdbg_watchpoint_t) {
    phpdbg_change_watchpoint_access(watch, PROT_READ);
}
#[inline]
unsafe extern "C" fn phpdbg_deactivate_watchpoint(mut watch: *mut phpdbg_watchpoint_t) {
    phpdbg_change_watchpoint_access(watch, PROT_READ | PROT_WRITE);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_watchpoint_segfault_handler(
    mut info: *mut siginfo_t,
    mut context: *mut ::core::ffi::c_void,
) -> zend_result {
    let mut page: *mut ::core::ffi::c_void = phpdbg_get_page_boundary(
        (*info)._sifields._sigfault.si_addr,
    );
    if phpdbg_check_for_watchpoint(&raw mut phpdbg_globals.watchpoint_tree, page)
        .is_null()
    {
        return FAILURE;
    }
    mprotect(page, phpdbg_pagesize as size_t, PROT_READ | PROT_WRITE);
    zend_hash_index_add_empty_element(phpdbg_globals.watchlist_mem, page as zend_ulong);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_watchpoint_userfaultfd_thread(
    mut phpdbg_globals_ptr: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    pthread_setcanceltype(
        PTHREAD_CANCEL_ASYNCHRONOUS as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    );
    let mut globals: *mut zend_phpdbg_globals = phpdbg_globals_ptr
        as *mut zend_phpdbg_globals;
    let mut fault_msg: uffd_msg = uffd_msg {
        event: 0 as __u8,
        reserved1: 0,
        reserved2: 0,
        reserved3: 0,
        arg: C2RustUnnamed_40 {
            pagefault: C2RustUnnamed_38 {
                flags: 0,
                address: 0,
                feat: C2RustUnnamed_39 { ptid: 0 },
            },
        },
    };
    while read(
        (*globals).watch_userfaultfd,
        &raw mut fault_msg as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<uffd_msg>() as size_t,
    ) as usize == ::core::mem::size_of::<uffd_msg>() as usize
    {
        let mut page: *mut ::core::ffi::c_void = phpdbg_get_page_boundary(
            fault_msg.arg.pagefault.address as uintptr_t as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
        );
        zend_hash_index_add_empty_element((*globals).watchlist_mem, page as zend_ulong);
        let mut unprotect: uffdio_writeprotect = uffdio_writeprotect {
            range: uffdio_range {
                start: page as uintptr_t as __u64,
                len: phpdbg_pagesize as __u64,
            },
            mode: 0 as __u64,
        };
        ioctl(
            (*globals).watch_userfaultfd,
            UFFDIO_WRITEPROTECT as ::core::ffi::c_ulong,
            &raw mut unprotect,
        );
    }
    return NULL_0;
}
#[inline]
unsafe extern "C" fn phpdbg_store_watchpoint_btree(mut watch: *mut phpdbg_watchpoint_t) {
    phpdbg_btree_insert_or_update(
        &raw mut phpdbg_globals.watchpoint_tree,
        (*watch).addr.ptr as zend_ulong,
        watch as *mut ::core::ffi::c_void,
        PHPDBG_BTREE_INSERT,
    );
}
#[inline]
unsafe extern "C" fn phpdbg_remove_watchpoint_btree(
    mut watch: *mut phpdbg_watchpoint_t,
) {
    phpdbg_btree_delete(
        &raw mut phpdbg_globals.watchpoint_tree,
        (*watch).addr.ptr as zend_ulong,
    );
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_set_addr_watchpoint(
    mut addr: *mut ::core::ffi::c_void,
    mut size: size_t,
    mut watch: *mut phpdbg_watchpoint_t,
) {
    (*watch).addr.ptr = addr;
    (*watch).size = size;
    (*watch).ref_0 = ::core::ptr::null_mut::<zend_refcounted>();
    (*watch).coll = ::core::ptr::null_mut::<phpdbg_watch_collision>();
    _zend_hash_init(
        &raw mut (*watch).elements,
        8 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_set_zval_watchpoint(
    mut zv: *mut zval,
    mut watch: *mut phpdbg_watchpoint_t,
) {
    phpdbg_set_addr_watchpoint(
        zv as *mut ::core::ffi::c_void,
        (::core::mem::size_of::<zval>() as size_t)
            .wrapping_sub(::core::mem::size_of::<uint32_t>() as size_t),
        watch,
    );
    (*watch).type_0 = WATCH_ON_ZVAL;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_set_bucket_watchpoint(
    mut bucket: *mut Bucket,
    mut watch: *mut phpdbg_watchpoint_t,
) {
    phpdbg_set_addr_watchpoint(
        bucket as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<Bucket>() as size_t,
        watch,
    );
    (*watch).type_0 = WATCH_ON_BUCKET;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_set_ht_watchpoint(
    mut ht: *mut HashTable,
    mut watch: *mut phpdbg_watchpoint_t,
) {
    phpdbg_set_addr_watchpoint(
        (ht as *mut ::core::ffi::c_char).offset(HT_WATCH_OFFSET as isize)
            as *mut ::core::ffi::c_void,
        (::core::mem::size_of::<HashTable>() as size_t).wrapping_sub(HT_WATCH_OFFSET),
        watch,
    );
    (*watch).type_0 = WATCH_ON_HASHTABLE;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_watch_backup_data(mut watch: *mut phpdbg_watchpoint_t) {
    match (*watch).type_0 as ::core::ffi::c_uint {
        5 | 0 | 2 => {
            memcpy(
                &raw mut (*watch).backup as *mut ::core::ffi::c_void,
                (*watch).addr.ptr,
                (*watch).size,
            );
        }
        3 => {
            if php_zend_type_core::ptr_is_present((*watch).backup.str_0.is_null()) {
                zend_string_release((*watch).backup.str_0 as *mut zend_string);
            }
            (*watch).backup.str_0 = zend_string_init(
                ((*watch).addr.ptr as *mut ::core::ffi::c_char)
                    .offset(24 as ::core::ffi::c_ulong as isize)
                    .offset(-(16 as ::core::ffi::c_ulong as isize)),
                *((*watch).addr.ptr as *mut size_t),
                1 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
        }
        1 => {
            memcpy(
                (&raw mut (*watch).backup as *mut ::core::ffi::c_char)
                    .offset(HT_WATCH_OFFSET as isize) as *mut ::core::ffi::c_void,
                (*watch).addr.ptr,
                (*watch).size,
            );
        }
        4 | _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_delete_watch_collision(
    mut watch: *mut phpdbg_watchpoint_t,
) {
    let mut coll: *mut phpdbg_watch_collision = ::core::ptr::null_mut::<
        phpdbg_watch_collision,
    >();
    coll = zend_hash_index_find_ptr(
        &raw mut phpdbg_globals.watch_collisions,
        (*watch).ref_0 as zend_ulong,
    ) as *mut phpdbg_watch_collision;
    if php_zend_type_core::ptr_is_present(coll.is_null()) {
        zend_hash_index_del(&raw mut (*coll).parents, watch as zend_ulong);
        if zend_hash_num_elements(&raw mut (*coll).parents) == 0 as uint32_t {
            phpdbg_remove_watchpoint_btree(&raw mut (*coll).ref_0);
            phpdbg_deactivate_watchpoint(&raw mut (*coll).ref_0);
            if (*coll).ref_0.type_0 as ::core::ffi::c_uint
                == WATCH_ON_ZVAL as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                phpdbg_delete_watch_collision(&raw mut (*coll).ref_0);
            } else if php_zend_type_core::ptr_is_present((*coll).reference.addr.ptr.is_null()) {
                phpdbg_remove_watchpoint_btree(&raw mut (*coll).reference);
                phpdbg_deactivate_watchpoint(&raw mut (*coll).reference);
                phpdbg_delete_watch_collision(&raw mut (*coll).reference);
                if (*coll).reference.type_0 as ::core::ffi::c_uint
                    == WATCH_ON_STR as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    zend_string_release(
                        (*coll).reference.backup.str_0 as *mut zend_string,
                    );
                }
            }
            zend_hash_index_del(
                &raw mut phpdbg_globals.watch_collisions,
                (*watch).ref_0 as zend_ulong,
            );
            zend_hash_destroy(&raw mut (*coll).parents);
            _efree(coll as *mut ::core::ffi::c_void);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_update_watch_ref(mut watch: *mut phpdbg_watchpoint_t) {
    let mut coll: *mut phpdbg_watch_collision = ::core::ptr::null_mut::<
        phpdbg_watch_collision,
    >();
    if (*(*watch).addr.zv).u1.v.type_flags as ::core::ffi::c_int
        != 0 as ::core::ffi::c_int
    {
        if (*(*watch).addr.zv).value.counted == (*watch).ref_0 {
            return;
        }
        if php_zend_type_core::ptr_is_present((*watch).ref_0.is_null()) {
            phpdbg_delete_watch_collision(watch);
        }
        (*watch).ref_0 = (*(*watch).addr.zv).value.counted;
        coll = zend_hash_index_find_ptr(
            &raw mut phpdbg_globals.watch_collisions,
            (*watch).ref_0 as zend_ulong,
        ) as *mut phpdbg_watch_collision;
        if php_zend_type_core::ptr_is_absent(coll.is_null()) {
            coll = (if 0 != 0 {
                if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 8 as usize
                {
                    _emalloc_8()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        ::core::mem::size_of::<phpdbg_watch_collision>() as size_t,
                    )
                } else {
                    _emalloc_huge(
                        ::core::mem::size_of::<phpdbg_watch_collision>() as size_t,
                    )
                }
            } else {
                _emalloc(::core::mem::size_of::<phpdbg_watch_collision>() as size_t)
            }) as *mut phpdbg_watch_collision;
            (*coll).ref_0.type_0 = WATCH_ON_REFCOUNTED;
            phpdbg_set_addr_watchpoint(
                (*(*watch).addr.zv).value.counted as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<uint32_t>() as size_t,
                &raw mut (*coll).ref_0,
            );
            (*coll).ref_0.coll = coll;
            phpdbg_store_watchpoint_btree(&raw mut (*coll).ref_0);
            phpdbg_activate_watchpoint(&raw mut (*coll).ref_0);
            phpdbg_watch_backup_data(&raw mut (*coll).ref_0);
            if zval_get_type((*watch).addr.zv) as ::core::ffi::c_int == IS_REFERENCE {
                phpdbg_set_zval_watchpoint(
                    &raw mut (*(*(*watch).addr.zv).value.ref_0).val,
                    &raw mut (*coll).reference,
                );
                (*coll).reference.coll = coll;
                phpdbg_update_watch_ref(&raw mut (*coll).reference);
                phpdbg_store_watchpoint_btree(&raw mut (*coll).reference);
                phpdbg_activate_watchpoint(&raw mut (*coll).reference);
                phpdbg_watch_backup_data(&raw mut (*coll).reference);
            } else if zval_get_type((*watch).addr.zv) as ::core::ffi::c_int == IS_STRING
            {
                (*coll).reference.type_0 = WATCH_ON_STR;
                phpdbg_set_addr_watchpoint(
                    &raw mut (*(*(*watch).addr.zv).value.str_0).len
                        as *mut ::core::ffi::c_void,
                    (24 as size_t)
                        .wrapping_sub(16 as size_t)
                        .wrapping_add((*(*(*watch).addr.zv).value.str_0).len)
                        .wrapping_add(1 as size_t),
                    &raw mut (*coll).reference,
                );
                (*coll).reference.coll = coll;
                phpdbg_store_watchpoint_btree(&raw mut (*coll).reference);
                phpdbg_activate_watchpoint(&raw mut (*coll).reference);
                (*coll).reference.backup.str_0 = ::core::ptr::null_mut::<zend_string>();
                phpdbg_watch_backup_data(&raw mut (*coll).reference);
            } else {
                (*coll).reference.addr.ptr = NULL_0;
            }
            _zend_hash_init(
                &raw mut (*coll).parents,
                8 as uint32_t,
                None,
                0 as ::core::ffi::c_int != 0,
            );
            zend_hash_index_add_ptr(
                &raw mut phpdbg_globals.watch_collisions,
                (*watch).ref_0 as zend_ulong,
                coll as *mut ::core::ffi::c_void,
            );
        }
        zend_hash_index_add_ptr(
            &raw mut (*coll).parents,
            watch as zend_long as zend_ulong,
            watch as *mut ::core::ffi::c_void,
        );
    } else if zval_get_type((*watch).addr.zv) as ::core::ffi::c_int == IS_INDIRECT {
        if (*(*watch).addr.zv).value.zv as *mut zend_refcounted == (*watch).ref_0 {
            return;
        }
        if php_zend_type_core::ptr_is_present((*watch).ref_0.is_null()) {
            phpdbg_delete_watch_collision(watch);
        }
        (*watch).ref_0 = (*(*watch).addr.zv).value.zv as *mut zend_refcounted;
        coll = zend_hash_index_find_ptr(
            &raw mut phpdbg_globals.watch_collisions,
            (*watch).ref_0 as zend_ulong,
        ) as *mut phpdbg_watch_collision;
        if php_zend_type_core::ptr_is_absent(coll.is_null()) {
            coll = (if 0 != 0 {
                if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 8 as usize
                {
                    _emalloc_8()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<phpdbg_watch_collision>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        ::core::mem::size_of::<phpdbg_watch_collision>() as size_t,
                    )
                } else {
                    _emalloc_huge(
                        ::core::mem::size_of::<phpdbg_watch_collision>() as size_t,
                    )
                }
            } else {
                _emalloc(::core::mem::size_of::<phpdbg_watch_collision>() as size_t)
            }) as *mut phpdbg_watch_collision;
            phpdbg_set_zval_watchpoint(
                (*(*watch).addr.zv).value.zv as *mut zval,
                &raw mut (*coll).ref_0,
            );
            (*coll).ref_0.coll = coll;
            phpdbg_update_watch_ref(&raw mut (*coll).ref_0);
            phpdbg_store_watchpoint_btree(&raw mut (*coll).ref_0);
            phpdbg_activate_watchpoint(&raw mut (*coll).ref_0);
            phpdbg_watch_backup_data(&raw mut (*coll).ref_0);
            _zend_hash_init(
                &raw mut (*coll).parents,
                8 as uint32_t,
                None,
                0 as ::core::ffi::c_int != 0,
            );
            zend_hash_index_add_ptr(
                &raw mut phpdbg_globals.watch_collisions,
                (*watch).ref_0 as zend_ulong,
                coll as *mut ::core::ffi::c_void,
            );
        }
        zend_hash_index_add_ptr(
            &raw mut (*coll).parents,
            watch as zend_long as zend_ulong,
            watch as *mut ::core::ffi::c_void,
        );
    } else if php_zend_type_core::ptr_is_present((*watch).ref_0.is_null()) {
        phpdbg_delete_watch_collision(watch);
        (*watch).ref_0 = ::core::ptr::null_mut::<zend_refcounted>();
    }
}
unsafe extern "C" fn phpdbg_watch_element_collides(
    mut addr: *mut ::core::ffi::c_void,
    mut type_0: phpdbg_watchtype,
    mut element: *mut phpdbg_watch_element,
) -> bool {
    let mut old: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
        phpdbg_watch_element,
    >();
    let mut res: *mut phpdbg_btree_result = phpdbg_btree_find(
        &raw mut phpdbg_globals.watchpoint_tree,
        addr as zend_ulong,
    );
    if php_zend_type_core::ptr_is_present(res.is_null()) {
        let mut watch: *mut phpdbg_watchpoint_t = (*res).ptr as *mut phpdbg_watchpoint_t;
        if (*watch).type_0 as ::core::ffi::c_uint == type_0 as ::core::ffi::c_uint
            && {
                old = zend_hash_find_ptr(
                    &raw mut (*watch).elements,
                    (*element).str_0 as *mut zend_string,
                ) as *mut phpdbg_watch_element;
                php_zend_type_core::ptr_is_present(old.is_null())
            } && old != element
        {
            return true_0 != 0;
        }
    }
    old = zend_hash_find_ptr(
        &raw mut phpdbg_globals.watch_recreation,
        (*element).str_0 as *mut zend_string,
    ) as *mut phpdbg_watch_element;
    return php_zend_type_core::ptr_is_present(old.is_null()) && old != element;
}
unsafe extern "C" fn phpdbg_ht_watch_element_collides(
    mut zv: *mut zval,
    mut element: *mut phpdbg_watch_element,
) -> bool {
    let mut ht: *mut HashTable = if zval_get_type(zv) as ::core::ffi::c_int == IS_OBJECT
    {
        (*(*(*zv).value.obj).handlers)
            .get_properties
            .expect("non-null function pointer")((*zv).value.obj as *mut zend_object)
    } else if zval_get_type(zv) as ::core::ffi::c_int == IS_ARRAY {
        (*zv).value.arr as *mut HashTable
    } else {
        ::core::ptr::null_mut::<HashTable>()
    };
    if php_zend_type_core::ptr_is_absent(ht.is_null()) {
        return false_0 != 0;
    }
    return phpdbg_watch_element_collides(
        (ht as *mut ::core::ffi::c_char).offset(HT_WATCH_OFFSET as isize)
            as *mut ::core::ffi::c_void,
        WATCH_ON_HASHTABLE,
        element,
    );
}
unsafe extern "C" fn phpdbg_bucket_watch_element_collides(
    mut zv: *mut zval,
    mut element: *mut phpdbg_watch_element,
) -> bool {
    return phpdbg_watch_element_collides(
        zv as *mut Bucket as *mut ::core::ffi::c_void,
        WATCH_ON_BUCKET,
        element,
    );
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_add_watch_element(
    mut watch: *mut phpdbg_watchpoint_t,
    mut element: *mut phpdbg_watch_element,
    mut is_new: *mut bool,
) -> *mut phpdbg_watch_element {
    let mut res: *mut phpdbg_btree_result = ::core::ptr::null_mut::<
        phpdbg_btree_result,
    >();
    if php_zend_type_core::ptr_is_present(is_new.is_null()) {
        *is_new = true_0 != 0;
    }
    res = phpdbg_btree_find(
        &raw mut phpdbg_globals.watchpoint_tree,
        (*watch).addr.ptr as zend_ulong,
    );
    if php_zend_type_core::ptr_is_absent(res.is_null()) {
        let mut mem: *mut phpdbg_watchpoint_t = (if 0 != 0 {
            if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 16 as usize
            {
                _emalloc_16()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 24 as usize
            {
                _emalloc_24()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 32 as usize
            {
                _emalloc_32()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 40 as usize
            {
                _emalloc_40()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 48 as usize
            {
                _emalloc_48()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 56 as usize
            {
                _emalloc_56()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 64 as usize
            {
                _emalloc_64()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 80 as usize
            {
                _emalloc_80()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 96 as usize
            {
                _emalloc_96()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 112 as usize
            {
                _emalloc_112()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 128 as usize
            {
                _emalloc_128()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 160 as usize
            {
                _emalloc_160()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 192 as usize
            {
                _emalloc_192()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 224 as usize
            {
                _emalloc_224()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 256 as usize
            {
                _emalloc_256()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 320 as usize
            {
                _emalloc_320()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 384 as usize
            {
                _emalloc_384()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 448 as usize
            {
                _emalloc_448()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 512 as usize
            {
                _emalloc_512()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 640 as usize
            {
                _emalloc_640()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 768 as usize
            {
                _emalloc_768()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 896 as usize
            {
                _emalloc_896()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if ::core::mem::size_of::<phpdbg_watchpoint_t>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<phpdbg_watchpoint_t>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<phpdbg_watchpoint_t>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<phpdbg_watchpoint_t>() as size_t)
        }) as *mut phpdbg_watchpoint_t;
        *mem = *watch;
        watch = mem;
        phpdbg_store_watchpoint_btree(watch);
        if (*watch).type_0 as ::core::ffi::c_uint
            == WATCH_ON_ZVAL as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*watch).type_0 as ::core::ffi::c_uint
                == WATCH_ON_BUCKET as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            phpdbg_update_watch_ref(watch);
        }
        phpdbg_activate_watchpoint(watch);
        phpdbg_watch_backup_data(watch);
    } else {
        let mut old_element: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
            phpdbg_watch_element,
        >();
        watch = (*res).ptr as *mut phpdbg_watchpoint_t;
        old_element = zend_hash_find_ptr(
            &raw mut (*watch).elements,
            (*element).str_0 as *mut zend_string,
        ) as *mut phpdbg_watch_element;
        if php_zend_type_core::ptr_is_present(old_element.is_null()) {
            if element != old_element {
                phpdbg_free_watch_element(element);
            }
            if php_zend_type_core::ptr_is_present(is_new.is_null()) {
                *is_new = false_0 != 0;
            }
            return old_element;
        }
    }
    (*element).watch = watch;
    zend_hash_add_ptr(
        &raw mut (*watch).elements,
        (*element).str_0 as *mut zend_string,
        element as *mut ::core::ffi::c_void,
    );
    if php_zend_type_core::flags_any_set((*element).flags as ::core::ffi::c_int, PHPDBG_WATCH_RECURSIVE) {
        phpdbg_recurse_watch_element(element);
    }
    return element;
}
unsafe extern "C" fn phpdbg_zval_is_bucket_of(
    mut ht: *mut HashTable,
    mut zv: *mut zval,
) -> bool {
    if php_zend_type_core::ptr_is_absent(ht.is_null()) || php_zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        return false_0 != 0;
    }
    if (zv as uintptr_t) < (*ht).c2rust_unnamed.arData as uintptr_t
        || zv as uintptr_t
            >= (*ht).c2rust_unnamed.arData.offset((*ht).nNumUsed as isize) as uintptr_t
    {
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_add_bucket_watch_element(
    mut zv: *mut zval,
    mut element: *mut phpdbg_watch_element,
    mut is_new: *mut bool,
) -> *mut phpdbg_watch_element {
    let mut watch: phpdbg_watchpoint_t = _phpdbg_watchpoint_t {
        addr: C2RustUnnamed_37 {
            zv: ::core::ptr::null_mut::<zval>(),
        },
        size: 0,
        type_0: WATCH_ON_ZVAL,
        ref_0: ::core::ptr::null_mut::<zend_refcounted>(),
        elements: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        coll: ::core::ptr::null_mut::<phpdbg_watch_collision>(),
        backup: C2RustUnnamed_36 {
            zv: _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            },
        },
    };
    if phpdbg_zval_is_bucket_of((*element).parent_container, zv) {
        phpdbg_set_bucket_watchpoint(zv as *mut Bucket, &raw mut watch);
    } else {
        phpdbg_set_zval_watchpoint(zv, &raw mut watch);
    }
    let mut added_new: bool = false;
    let mut added: *mut phpdbg_watch_element = phpdbg_add_watch_element(
        &raw mut watch,
        element,
        &raw mut added_new,
    );
    if added_new {
        phpdbg_watch_parent_ht(added);
    }
    if php_zend_type_core::ptr_is_present(is_new.is_null()) {
        *is_new = added_new;
    }
    return added;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_add_ht_watch_element(
    mut zv: *mut zval,
    mut element: *mut phpdbg_watch_element,
    mut is_new: *mut bool,
) -> *mut phpdbg_watch_element {
    let mut watch: phpdbg_watchpoint_t = _phpdbg_watchpoint_t {
        addr: C2RustUnnamed_37 {
            zv: ::core::ptr::null_mut::<zval>(),
        },
        size: 0,
        type_0: WATCH_ON_ZVAL,
        ref_0: ::core::ptr::null_mut::<zend_refcounted>(),
        elements: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        coll: ::core::ptr::null_mut::<phpdbg_watch_collision>(),
        backup: C2RustUnnamed_36 {
            zv: _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            },
        },
    };
    let mut ht: *mut HashTable = if zval_get_type(zv) as ::core::ffi::c_int == IS_OBJECT
    {
        (*(*(*zv).value.obj).handlers)
            .get_properties
            .expect("non-null function pointer")((*zv).value.obj as *mut zend_object)
    } else if zval_get_type(zv) as ::core::ffi::c_int == IS_ARRAY {
        (*zv).value.arr as *mut HashTable
    } else {
        ::core::ptr::null_mut::<HashTable>()
    };
    if php_zend_type_core::ptr_is_present(is_new.is_null()) {
        *is_new = false_0 != 0;
    }
    if php_zend_type_core::ptr_is_absent(ht.is_null()) {
        return ::core::ptr::null_mut::<phpdbg_watch_element>();
    }
    (*element).flags = ((*element).flags as ::core::ffi::c_int
        | if zval_get_type(zv) as ::core::ffi::c_int == IS_ARRAY {
            PHPDBG_WATCH_ARRAY
        } else {
            PHPDBG_WATCH_OBJECT
        }) as ::core::ffi::c_char;
    phpdbg_set_ht_watchpoint(ht, &raw mut watch);
    return phpdbg_add_watch_element(&raw mut watch, element, is_new);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_is_recursively_watched(
    mut ptr: *mut ::core::ffi::c_void,
    mut element: *mut phpdbg_watch_element,
) -> bool {
    let mut next: *mut phpdbg_watch_element = element;
    loop {
        element = next;
        if (*(*element).watch).addr.ptr == ptr {
            return true_0 != 0;
        }
        next = (*element).parent as *mut phpdbg_watch_element;
        if !(php_zend_type_core::flags_are_clear((*element).flags as ::core::ffi::c_int, PHPDBG_WATCH_RECURSIVE_ROOT)) {
            break;
        }
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_add_recursive_watch_from_ht(
    mut element: *mut phpdbg_watch_element,
    mut idx: zend_long,
    mut str: *mut zend_string,
    mut zv: *mut zval,
) {
    let mut child: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
        phpdbg_watch_element,
    >();
    if phpdbg_is_recursively_watched(zv as *mut ::core::ffi::c_void, element) {
        return;
    }
    child = (if 0 != 0 {
        if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 16 as usize
        {
            _emalloc_16()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 24 as usize
        {
            _emalloc_24()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 32 as usize
        {
            _emalloc_32()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 40 as usize
        {
            _emalloc_40()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 48 as usize
        {
            _emalloc_48()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 56 as usize
        {
            _emalloc_56()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 64 as usize
        {
            _emalloc_64()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 80 as usize
        {
            _emalloc_80()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 96 as usize
        {
            _emalloc_96()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 112 as usize
        {
            _emalloc_112()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 128 as usize
        {
            _emalloc_128()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 160 as usize
        {
            _emalloc_160()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 192 as usize
        {
            _emalloc_192()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 224 as usize
        {
            _emalloc_224()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 256 as usize
        {
            _emalloc_256()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 320 as usize
        {
            _emalloc_320()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 384 as usize
        {
            _emalloc_384()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 448 as usize
        {
            _emalloc_448()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 512 as usize
        {
            _emalloc_512()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 640 as usize
        {
            _emalloc_640()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 768 as usize
        {
            _emalloc_768()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 896 as usize
        {
            _emalloc_896()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
            <= 1024 as usize
        {
            _emalloc_1024()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
            <= 1280 as usize
        {
            _emalloc_1280()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
            <= 1536 as usize
        {
            _emalloc_1536()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
            <= 1792 as usize
        {
            _emalloc_1792()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
            <= 2048 as usize
        {
            _emalloc_2048()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
            <= 2560 as usize
        {
            _emalloc_2560()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
            <= 3072 as usize
        {
            _emalloc_3072()
        } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<phpdbg_watch_element>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<phpdbg_watch_element>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<phpdbg_watch_element>() as size_t)
    }) as *mut phpdbg_watch_element;
    (*child).flags = PHPDBG_WATCH_RECURSIVE as ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(str.is_null()) {
        (*child).str_0 = zend_strpprintf(
            0 as size_t,
            if php_zend_type_core::flags_any_set((*element).flags as ::core::ffi::c_int, PHPDBG_WATCH_ARRAY) {
                b"%.*s[%s]\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"%.*s->%s\0" as *const u8 as *const ::core::ffi::c_char
            },
            (*(*element).str_0).len as ::core::ffi::c_int - 2 as ::core::ffi::c_int,
            &raw mut (*(*element).str_0).val as *mut ::core::ffi::c_char,
            phpdbg_get_property_key(&raw mut (*str).val as *mut ::core::ffi::c_char),
        );
    } else {
        (*child).str_0 = zend_strpprintf(
            0 as size_t,
            if php_zend_type_core::flags_any_set((*element).flags as ::core::ffi::c_int, PHPDBG_WATCH_ARRAY) {
                b"%.*s[%ld]\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"%.*s->%ld\0" as *const u8 as *const ::core::ffi::c_char
            },
            (*(*element).str_0).len as ::core::ffi::c_int - 2 as ::core::ffi::c_int,
            &raw mut (*(*element).str_0).val as *mut ::core::ffi::c_char,
            idx,
        );
    }
    if php_zend_type_core::ptr_is_absent(str.is_null()) {
        str = zend_long_to_str(idx);
    } else {
        str = zend_string_copy(str as *mut zend_string) as *mut zend_string;
    }
    (*child).name_in_parent = str;
    (*child).parent = element as *mut _phpdbg_watch_element;
    (*child).child = ::core::ptr::null_mut::<_phpdbg_watch_element>();
    (*child).parent_container = ((*(*element).watch).addr.ptr
        as *mut ::core::ffi::c_char)
        .offset(-(HT_WATCH_OFFSET as isize)) as *mut HashTable;
    if phpdbg_bucket_watch_element_collides(zv, child) {
        phpdbg_free_watch_element(child);
        return;
    }
    let mut added_new: bool = false;
    phpdbg_add_bucket_watch_element(zv, child, &raw mut added_new);
    if added_new {
        zend_hash_add_ptr(
            &raw mut (*element).child_container,
            (*child).str_0 as *mut zend_string,
            child as *mut ::core::ffi::c_void,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_recurse_watch_element(
    mut element: *mut phpdbg_watch_element,
) {
    let mut child: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
        phpdbg_watch_element,
    >();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    if (*(*element).watch).type_0 as ::core::ffi::c_uint
        == WATCH_ON_ZVAL as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*(*element).watch).type_0 as ::core::ffi::c_uint
            == WATCH_ON_BUCKET as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zv = (*(*element).watch).addr.zv;
        while zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
            zv = (*zv).value.zv as *mut zval;
        }
        if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zv = &raw mut (*(*zv).value.ref_0).val as *mut zval;
        }
        if php_zend_type_core::ptr_is_present((*element).child.is_null()) {
            phpdbg_remove_watch_element_recursively(
                (*element).child as *mut phpdbg_watch_element,
            );
        }
        if zval_get_type(zv) as ::core::ffi::c_int != IS_ARRAY
            && zval_get_type(zv) as ::core::ffi::c_int != IS_OBJECT
            || phpdbg_is_recursively_watched(
                ((if zval_get_type(zv) as ::core::ffi::c_int == IS_OBJECT {
                    (*(*(*zv).value.obj).handlers)
                        .get_properties
                        .expect(
                            "non-null function pointer",
                        )((*zv).value.obj as *mut zend_object) as *mut _zend_array
                } else {
                    (if zval_get_type(zv) as ::core::ffi::c_int == IS_ARRAY {
                        (*zv).value.arr as *mut _zend_array
                    } else {
                        ::core::ptr::null_mut::<_zend_array>()
                    })
                }) as *mut ::core::ffi::c_char)
                    .offset(HT_WATCH_OFFSET as isize) as *mut ::core::ffi::c_void,
                element,
            ) as ::core::ffi::c_int != 0
        {
            if php_zend_type_core::ptr_is_present((*element).child.is_null()) {
                phpdbg_free_watch_element((*element).child as *mut phpdbg_watch_element);
                (*element).child = ::core::ptr::null_mut::<_phpdbg_watch_element>();
            }
            return;
        }
        if php_zend_type_core::ptr_is_present((*element).child.is_null()) {
            child = (*element).child as *mut phpdbg_watch_element;
        } else {
            child = (if 0 != 0 {
                if ::core::mem::size_of::<phpdbg_watch_element>() as usize <= 8 as usize
                {
                    _emalloc_8()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<phpdbg_watch_element>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        ::core::mem::size_of::<phpdbg_watch_element>() as size_t,
                    )
                } else {
                    _emalloc_huge(
                        ::core::mem::size_of::<phpdbg_watch_element>() as size_t,
                    )
                }
            } else {
                _emalloc(::core::mem::size_of::<phpdbg_watch_element>() as size_t)
            }) as *mut phpdbg_watch_element;
            (*child).flags = PHPDBG_WATCH_RECURSIVE as ::core::ffi::c_char;
            (*child).str_0 = zend_strpprintf(
                0 as size_t,
                b"%.*s[]\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*element).str_0).len as ::core::ffi::c_int,
                &raw mut (*(*element).str_0).val as *mut ::core::ffi::c_char,
            );
            (*child).name_in_parent = ::core::ptr::null_mut::<zend_string>();
            (*child).parent = element as *mut _phpdbg_watch_element;
            (*child).child = ::core::ptr::null_mut::<_phpdbg_watch_element>();
            (*element).child = child as *mut _phpdbg_watch_element;
        }
        if phpdbg_ht_watch_element_collides(zv, child) {
            phpdbg_free_watch_element(child);
            (*element).child = ::core::ptr::null_mut::<_phpdbg_watch_element>();
            return;
        }
        _zend_hash_init(
            &raw mut (*child).child_container,
            8 as uint32_t,
            None,
            0 as ::core::ffi::c_int != 0,
        );
        phpdbg_add_ht_watch_element(zv, child, ::core::ptr::null_mut::<bool>());
    } else if zend_hash_num_elements(&raw mut (*element).child_container)
        == 0 as uint32_t
    {
        let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut idx: zend_long = 0;
        let mut __ht: *const HashTable = ((*(*element).watch).addr.ptr
            as *mut ::core::ffi::c_char)
            .offset(
                -((::core::mem::size_of::<*mut zend_refcounted>() as usize)
                    .wrapping_add(::core::mem::size_of::<uint32_t>() as usize) as isize),
            ) as *mut HashTable;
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
        let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z = __z.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z as *mut Bucket;
                __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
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
                idx = __h as zend_long;
                str = __key;
                zv = _z;
                phpdbg_add_recursive_watch_from_ht(element, idx, str, zv);
            }
            _count = _count.wrapping_sub(1);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_watch_parent_ht(mut element: *mut phpdbg_watch_element) {
    if (*(*element).watch).type_0 as ::core::ffi::c_uint
        == WATCH_ON_BUCKET as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*(*element).watch).type_0 as ::core::ffi::c_uint
            == WATCH_ON_ZVAL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut res: *mut phpdbg_btree_result = ::core::ptr::null_mut::<
            phpdbg_btree_result,
        >();
        let mut hti: *mut phpdbg_watch_ht_info = ::core::ptr::null_mut::<
            phpdbg_watch_ht_info,
        >();
        res = phpdbg_btree_find(
            &raw mut phpdbg_globals.watch_HashTables,
            (*element).parent_container as zend_ulong,
        );
        if php_zend_type_core::ptr_is_absent(res.is_null()) {
            hti = (if 0 != 0 {
                if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize <= 8 as usize
                {
                    _emalloc_8()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<phpdbg_watch_ht_info>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        ::core::mem::size_of::<phpdbg_watch_ht_info>() as size_t,
                    )
                } else {
                    _emalloc_huge(
                        ::core::mem::size_of::<phpdbg_watch_ht_info>() as size_t,
                    )
                }
            } else {
                _emalloc(::core::mem::size_of::<phpdbg_watch_ht_info>() as size_t)
            }) as *mut phpdbg_watch_ht_info;
            (*hti).ht = (*element).parent_container;
            _zend_hash_init(
                &raw mut (*hti).watches,
                0 as uint32_t,
                Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ()),
                0 as ::core::ffi::c_int != 0,
            );
            phpdbg_btree_insert_or_update(
                &raw mut phpdbg_globals.watch_HashTables,
                (*hti).ht as zend_ulong,
                hti as *mut ::core::ffi::c_void,
                PHPDBG_BTREE_INSERT,
            );
            phpdbg_set_addr_watchpoint(
                ((*(*hti).ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char)
                    .offset(
                        -(((*(*hti).ht).nTableMask.wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                            as isize),
                    ) as *mut ::core::ffi::c_void,
                ((*(*hti).ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                &raw mut (*hti).hash_watch,
            );
            (*hti).hash_watch.type_0 = WATCH_ON_HASHDATA;
            phpdbg_store_watchpoint_btree(&raw mut (*hti).hash_watch);
            phpdbg_activate_watchpoint(&raw mut (*hti).hash_watch);
        } else {
            hti = (*res).ptr as *mut phpdbg_watch_ht_info;
        }
        if !zend_hash_add_ptr(
                &raw mut (*hti).watches,
                (*element).name_in_parent as *mut zend_string,
                element as *mut ::core::ffi::c_void,
            )
            .is_null()
        {
            (*element).flags = ((*element).flags as ::core::ffi::c_int
                | PHPDBG_WATCH_HT_REGISTERED) as ::core::ffi::c_char;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_unwatch_parent_ht(
    mut element: *mut phpdbg_watch_element,
) {
    if php_zend_type_core::flags_any_set((*element).flags as ::core::ffi::c_int, PHPDBG_WATCH_HT_REGISTERED) {
        let mut res: *mut phpdbg_btree_result = phpdbg_btree_find(
            &raw mut phpdbg_globals.watch_HashTables,
            (*element).parent_container as zend_ulong,
        );
        (*element).flags = ((*element).flags as ::core::ffi::c_int
            & !PHPDBG_WATCH_HT_REGISTERED) as ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_present(res.is_null()) {
            let mut hti: *mut phpdbg_watch_ht_info = (*res).ptr
                as *mut phpdbg_watch_ht_info;
            if zend_hash_num_elements(&raw mut (*hti).watches) == 1 as uint32_t {
                zend_hash_destroy(&raw mut (*hti).watches);
                phpdbg_btree_delete(
                    &raw mut phpdbg_globals.watch_HashTables,
                    (*hti).ht as zend_ulong,
                );
                phpdbg_remove_watchpoint_btree(&raw mut (*hti).hash_watch);
                phpdbg_deactivate_watchpoint(&raw mut (*hti).hash_watch);
                _efree(hti as *mut ::core::ffi::c_void);
            } else {
                zend_hash_del(
                    &raw mut (*hti).watches,
                    (*element).name_in_parent as *mut zend_string,
                );
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_queue_element_for_recreation(
    mut element: *mut phpdbg_watch_element,
) {
    let mut prev: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
        phpdbg_watch_element,
    >();
    prev = zend_hash_find_ptr(
        &raw mut phpdbg_globals.watch_recreation,
        (*element).str_0 as *mut zend_string,
    ) as *mut phpdbg_watch_element;
    if php_zend_type_core::ptr_is_present(prev.is_null()) {
        let mut child: *mut phpdbg_watch_element = prev;
        loop {
            if child == element {
                return;
            }
            child = (*child).child as *mut phpdbg_watch_element;
            if php_zend_type_core::ptr_is_absent(child.is_null()) {
                break;
            }
        }
    }
    zend_hash_update_ptr(
        &raw mut phpdbg_globals.watch_recreation,
        (*element).str_0 as *mut zend_string,
        element as *mut ::core::ffi::c_void,
    );
    phpdbg_dissociate_watch_element(element, prev);
    if php_zend_type_core::ptr_is_absent((*element).parent.is_null()) {
        zend_hash_index_add_empty_element(
            &raw mut phpdbg_globals.watch_free,
            (*element).parent_container as zend_ulong,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_try_re_adding_watch_element(
    mut parent: *mut zval,
    mut element: *mut phpdbg_watch_element,
) -> bool {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ht: *mut HashTable = if zval_get_type(parent) as ::core::ffi::c_int
        == IS_OBJECT
    {
        (*(*(*parent).value.obj).handlers)
            .get_properties
            .expect("non-null function pointer")((*parent).value.obj as *mut zend_object)
    } else if zval_get_type(parent) as ::core::ffi::c_int == IS_ARRAY {
        (*parent).value.arr as *mut HashTable
    } else {
        ::core::ptr::null_mut::<HashTable>()
    };
    if php_zend_type_core::ptr_is_absent(ht.is_null()) {
        return false_0 != 0
    } else if (*element).flags as ::core::ffi::c_int
        & (PHPDBG_WATCH_ARRAY | PHPDBG_WATCH_OBJECT) != 0
    {
        let mut htPtr: *mut ::core::ffi::c_char = (ht as *mut ::core::ffi::c_char)
            .offset(HT_WATCH_OFFSET as isize);
        let mut oldPtr: *mut ::core::ffi::c_char = (&raw mut (*element).backup.ht
            as *mut ::core::ffi::c_char)
            .offset(HT_WATCH_OFFSET as isize);
        if phpdbg_check_watch_diff(
            WATCH_ON_HASHTABLE,
            oldPtr as *mut ::core::ffi::c_void,
            htPtr as *mut ::core::ffi::c_void,
        ) {
            phpdbg_print_watch_diff(
                WATCH_ON_HASHTABLE,
                (*element).str_0,
                oldPtr as *mut ::core::ffi::c_void,
                htPtr as *mut ::core::ffi::c_void,
            );
        }
        if php_zend_type_core::flags_any_set((*element).flags as ::core::ffi::c_int, PHPDBG_WATCH_RECURSIVE)
            && phpdbg_ht_watch_element_collides(parent, element) as ::core::ffi::c_int
                != 0
        {
            return false_0 != 0;
        }
        element = phpdbg_add_ht_watch_element(
            parent,
            element,
            ::core::ptr::null_mut::<bool>(),
        );
    } else {
        zv = zend_symtable_find(ht, (*element).name_in_parent as *mut zend_string)
            as *mut zval;
        if php_zend_type_core::ptr_is_present(zv.is_null()) {
            if php_zend_type_core::flags_any_set((*element).flags as ::core::ffi::c_int, PHPDBG_WATCH_IMPLICIT) {
                let mut next: *mut zval = zv;
                while zval_get_type(next) as ::core::ffi::c_int == IS_INDIRECT {
                    next = (*next).value.zv as *mut zval;
                }
                if zval_get_type(next) as ::core::ffi::c_int == IS_REFERENCE {
                    next = &raw mut (*(*next).value.ref_0).val as *mut zval;
                }
                if !phpdbg_try_re_adding_watch_element(
                    next,
                    (*element).child as *mut phpdbg_watch_element,
                ) {
                    return false_0 != 0;
                }
            } else if phpdbg_check_watch_diff(
                WATCH_ON_ZVAL,
                &raw mut (*element).backup.zv as *mut ::core::ffi::c_void,
                zv as *mut ::core::ffi::c_void,
            ) {
                phpdbg_print_watch_diff(
                    WATCH_ON_ZVAL,
                    (*element).str_0,
                    &raw mut (*element).backup.zv as *mut ::core::ffi::c_void,
                    zv as *mut ::core::ffi::c_void,
                );
            }
            if php_zend_type_core::flags_any_set((*element).flags as ::core::ffi::c_int, PHPDBG_WATCH_RECURSIVE)
                && phpdbg_bucket_watch_element_collides(zv, element)
                    as ::core::ffi::c_int != 0
            {
                return false_0 != 0;
            }
            (*element).parent_container = ht;
            element = phpdbg_add_bucket_watch_element(
                zv,
                element,
                ::core::ptr::null_mut::<bool>(),
            );
        } else {
            return false_0 != 0
        }
    }
    return true_0 != 0;
}
unsafe extern "C" fn phpdbg_forget_queued_watch_element(
    mut element: *mut phpdbg_watch_element,
) {
    let mut zv: *mut zval = zend_hash_find(
        &raw mut phpdbg_globals.watch_recreation,
        (*element).str_0 as *mut zend_string,
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(zv.is_null()) && (*zv).value.ptr == element as *mut ::core::ffi::c_void {
        (*zv).value.ptr = NULL_0;
    }
}
unsafe extern "C" fn phpdbg_dequeue_watch_element_tree(
    mut element: *mut phpdbg_watch_element,
) {
    let mut cur: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
        phpdbg_watch_element,
    >();
    cur = (*element).parent as *mut phpdbg_watch_element;
    while php_zend_type_core::ptr_is_present(cur.is_null()) {
        phpdbg_forget_queued_watch_element(cur);
        cur = (*cur).parent as *mut phpdbg_watch_element;
    }
    cur = (*element).child as *mut phpdbg_watch_element;
    while php_zend_type_core::ptr_is_present(cur.is_null()) {
        phpdbg_forget_queued_watch_element(cur);
        cur = (*cur).child as *mut phpdbg_watch_element;
    }
    phpdbg_forget_queued_watch_element(element);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_automatic_dequeue_free(
    mut element: *mut phpdbg_watch_element,
) {
    let mut child: *mut phpdbg_watch_element = element;
    phpdbg_dequeue_watch_element_tree(element);
    while php_zend_type_core::ptr_is_present((*child).child.is_null())
        && php_zend_type_core::flags_are_clear((*child).flags as ::core::ffi::c_int, PHPDBG_WATCH_RECURSIVE_ROOT)
    {
        child = (*child).child as *mut phpdbg_watch_element;
    }
    phpdbg_globals.watchpoint_hit = 1 as ::core::ffi::c_int != 0;
    if zend_hash_index_del(
        &raw mut phpdbg_globals.watch_elements,
        (*child).id as zend_ulong,
    ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"%.*s has been removed, removing watchpoint%s\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*child).str_0).len as ::core::ffi::c_int,
            &raw mut (*(*child).str_0).val as *mut ::core::ffi::c_char,
            if php_zend_type_core::flags_any_set((*child).flags as ::core::ffi::c_int, PHPDBG_WATCH_RECURSIVE_ROOT) {
                b" recursively\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    }
    phpdbg_free_watch_element_tree(element);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_dequeue_elements_for_recreation() {
    let mut element: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
        phpdbg_watch_element,
    >();
    let mut __ht: *const HashTable = &raw mut phpdbg_globals.watch_recreation;
    let mut _p: *mut Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end: *const Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset((*__ht).nNumUsed as isize);
    while _p != _end as *mut Bucket {
        let mut _z: *mut zval = &raw mut (*_p).val;
        if 0 as ::core::ffi::c_int != 0
            && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            element = (*_z).value.ptr as *mut phpdbg_watch_element;
            if php_zend_type_core::ptr_is_present(element.is_null()) {
                if php_zend_type_core::ptr_is_present((*element).parent.is_null())
                    || !zend_hash_index_find(
                            &raw mut phpdbg_globals.watch_free,
                            (*element).parent_container as zend_ulong,
                        )
                        .is_null()
                {
                    let mut _zv: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut zv: *mut zval = &raw mut _zv;
                    if php_zend_type_core::ptr_is_present((*element).parent.is_null()) {
                        zv = (*(*(*element).parent).watch).addr.zv;
                        while zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
                            zv = (*zv).value.zv as *mut zval;
                        }
                        if (zval_get_type(zv) as ::core::ffi::c_int
                            == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            zv = &raw mut (*(*zv).value.ref_0).val as *mut zval;
                        }
                    } else {
                        let mut __arr: *mut zend_array = (*element).parent_container
                            as *mut zend_array;
                        let mut __z: *mut zval = zv;
                        (*__z).value.arr = __arr as *mut zend_array;
                        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                    }
                    if !phpdbg_try_re_adding_watch_element(zv, element) {
                        phpdbg_automatic_dequeue_free(element);
                    }
                } else {
                    phpdbg_automatic_dequeue_free(element);
                }
            }
        }
        _p = _p.offset(1);
    }
    zend_hash_clean(&raw mut phpdbg_globals.watch_recreation);
    zend_hash_clean(&raw mut phpdbg_globals.watch_free);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_free_watch_element(
    mut element: *mut phpdbg_watch_element,
) {
    zend_string_release((*element).str_0 as *mut zend_string);
    if php_zend_type_core::ptr_is_present((*element).name_in_parent.is_null()) {
        zend_string_release((*element).name_in_parent as *mut zend_string);
    }
    _efree(element as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_remove_watch_element_recursively(
    mut element: *mut phpdbg_watch_element,
) {
    if php_zend_type_core::ptr_is_present((*element).child.is_null()) {
        phpdbg_remove_watch_element_recursively(
            (*element).child as *mut phpdbg_watch_element,
        );
        phpdbg_free_watch_element((*element).child as *mut phpdbg_watch_element);
        (*element).child = ::core::ptr::null_mut::<_phpdbg_watch_element>();
    } else if (*element).flags as ::core::ffi::c_int
        & (PHPDBG_WATCH_ARRAY | PHPDBG_WATCH_OBJECT) != 0
    {
        let mut child: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
            phpdbg_watch_element,
        >();
        let mut __ht: *const HashTable = &raw mut (*element).child_container;
        let mut _p: *mut Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *const Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset((*__ht).nNumUsed as isize);
        while _p != _end as *mut Bucket {
            let mut _z: *mut zval = &raw mut (*_p).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                child = (*_z).value.ptr as *mut phpdbg_watch_element;
                phpdbg_remove_watch_element_recursively(child);
                phpdbg_free_watch_element(child);
            }
            _p = _p.offset(1);
        }
        zend_hash_destroy(&raw mut (*element).child_container);
    }
    phpdbg_clean_watch_element(element);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_remove_watch_element(
    mut element: *mut phpdbg_watch_element,
) {
    let mut parent: *mut phpdbg_watch_element = (*element).parent
        as *mut phpdbg_watch_element;
    let mut child: *mut phpdbg_watch_element = (*element).child
        as *mut phpdbg_watch_element;
    while php_zend_type_core::ptr_is_present(parent.is_null()) {
        let mut cur: *mut phpdbg_watch_element = parent;
        parent = (*parent).parent as *mut phpdbg_watch_element;
        phpdbg_clean_watch_element(cur);
        phpdbg_free_watch_element(cur);
    }
    while php_zend_type_core::ptr_is_present(child.is_null()) {
        let mut cur_0: *mut phpdbg_watch_element = child;
        child = (*child).child as *mut phpdbg_watch_element;
        if php_zend_type_core::flags_any_set((*cur_0).flags as ::core::ffi::c_int, PHPDBG_WATCH_RECURSIVE_ROOT) {
            phpdbg_remove_watch_element_recursively(cur_0);
            child = ::core::ptr::null_mut::<phpdbg_watch_element>();
        } else {
            phpdbg_clean_watch_element(cur_0);
        }
        phpdbg_free_watch_element(cur_0);
    }
    if php_zend_type_core::flags_any_set((*element).flags as ::core::ffi::c_int, PHPDBG_WATCH_RECURSIVE_ROOT) {
        phpdbg_remove_watch_element_recursively(element);
    } else {
        phpdbg_clean_watch_element(element);
    }
    zend_hash_index_del(
        &raw mut phpdbg_globals.watch_elements,
        (*element).id as zend_ulong,
    );
    phpdbg_free_watch_element(element);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_backup_watch_element(
    mut element: *mut phpdbg_watch_element,
) {
    memcpy(
        &raw mut (*element).backup as *mut ::core::ffi::c_void,
        &raw mut (*(*element).watch).backup as *const ::core::ffi::c_void,
        ::core::mem::size_of::<C2RustUnnamed_35>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_dissociate_watch_element(
    mut element: *mut phpdbg_watch_element,
    mut until: *mut phpdbg_watch_element,
) {
    let mut child: *mut phpdbg_watch_element = element;
    if php_zend_type_core::flags_any_set((*element).flags as ::core::ffi::c_int, PHPDBG_WATCH_RECURSIVE_ROOT) {
        phpdbg_backup_watch_element(element);
        phpdbg_remove_watch_element_recursively(element);
        return;
    }
    while (*child).child != until {
        child = (*child).child as *mut phpdbg_watch_element;
        if php_zend_type_core::flags_any_set((*child).flags as ::core::ffi::c_int, PHPDBG_WATCH_RECURSIVE_ROOT) {
            phpdbg_backup_watch_element(child);
            phpdbg_remove_watch_element_recursively(child);
            (*child).child = ::core::ptr::null_mut::<_phpdbg_watch_element>();
            break;
        } else {
            if php_zend_type_core::ptr_is_absent((*child).child.is_null())
                || php_zend_type_core::flags_any_set((*child).flags as ::core::ffi::c_int, PHPDBG_WATCH_RECURSIVE_ROOT)
            {
                phpdbg_backup_watch_element(child);
            }
            phpdbg_clean_watch_element(child);
        }
    }
    if php_zend_type_core::ptr_is_absent((*element).child.is_null()) {
        phpdbg_backup_watch_element(element);
    }
    phpdbg_clean_watch_element(element);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_free_watch_element_tree(
    mut element: *mut phpdbg_watch_element,
) {
    let mut parent: *mut phpdbg_watch_element = (*element).parent
        as *mut phpdbg_watch_element;
    let mut child: *mut phpdbg_watch_element = (*element).child
        as *mut phpdbg_watch_element;
    while php_zend_type_core::ptr_is_present(parent.is_null()) {
        let mut cur: *mut phpdbg_watch_element = parent;
        parent = (*parent).parent as *mut phpdbg_watch_element;
        phpdbg_clean_watch_element(cur);
        phpdbg_free_watch_element(cur);
    }
    while php_zend_type_core::ptr_is_present(child.is_null()) {
        let mut cur_0: *mut phpdbg_watch_element = child;
        child = (*child).child as *mut phpdbg_watch_element;
        phpdbg_free_watch_element(cur_0);
    }
    phpdbg_free_watch_element(element);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_update_watch_element_watch(
    mut element: *mut phpdbg_watch_element,
) {
    if php_zend_type_core::flags_any_set((*element).flags as ::core::ffi::c_int, PHPDBG_WATCH_IMPLICIT) {
        let mut child: *mut phpdbg_watch_element = (*element).child
            as *mut phpdbg_watch_element;
        while php_zend_type_core::flags_any_set((*child).flags as ::core::ffi::c_int, PHPDBG_WATCH_IMPLICIT) {
            child = (*child).child as *mut phpdbg_watch_element;
        }
        phpdbg_queue_element_for_recreation(element);
    } else if (*element).flags as ::core::ffi::c_int
        & (PHPDBG_WATCH_RECURSIVE_ROOT | PHPDBG_WATCH_SIMPLE) != 0
    {
        phpdbg_queue_element_for_recreation(element);
    } else if php_zend_type_core::flags_any_set((*element).flags as ::core::ffi::c_int, PHPDBG_WATCH_RECURSIVE) {
        phpdbg_remove_watch_element_recursively(element);
        if (*(*element).parent).flags as ::core::ffi::c_int
            & (PHPDBG_WATCH_OBJECT | PHPDBG_WATCH_ARRAY) != 0
        {
            zend_hash_del(
                &raw mut (*(*element).parent).child_container,
                (*element).str_0 as *mut zend_string,
            );
        } else {
            (*(*element).parent).child = ::core::ptr::null_mut::<
                _phpdbg_watch_element,
            >();
        }
        phpdbg_free_watch_element(element);
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_update_watch_collision_elements(
    mut watch: *mut phpdbg_watchpoint_t,
) {
    let mut parent: *mut phpdbg_watchpoint_t = ::core::ptr::null_mut::<
        phpdbg_watchpoint_t,
    >();
    let mut element: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
        phpdbg_watch_element,
    >();
    let mut __ht: *const HashTable = &raw mut (*(*watch).coll).parents;
    let mut _p: *mut Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end: *const Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset((*__ht).nNumUsed as isize);
    while _p != _end as *mut Bucket {
        let mut _z: *mut zval = &raw mut (*_p).val;
        if 0 as ::core::ffi::c_int != 0
            && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            parent = (*_z).value.ptr as *mut phpdbg_watchpoint_t;
            if php_zend_type_core::ptr_is_present((*parent).coll.is_null()) {
                phpdbg_update_watch_collision_elements(parent);
            } else {
                let mut __ht_0: *const HashTable = &raw mut (*parent).elements;
                let mut _p_0: *mut Bucket = (*__ht_0)
                    .c2rust_unnamed
                    .arData
                    .offset(0 as ::core::ffi::c_int as isize);
                let mut _end_0: *const Bucket = (*__ht_0)
                    .c2rust_unnamed
                    .arData
                    .offset((*__ht_0).nNumUsed as isize);
                while _p_0 != _end_0 as *mut Bucket {
                    let mut _z_0: *mut zval = &raw mut (*_p_0).val;
                    if 0 as ::core::ffi::c_int != 0
                        && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z_0 = (*_z_0).value.zv as *mut zval;
                    }
                    if !((zval_get_type(_z_0) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        element = (*_z_0).value.ptr as *mut phpdbg_watch_element;
                        phpdbg_update_watch_element_watch(element);
                    }
                    _p_0 = _p_0.offset(1);
                }
            }
        }
        _p = _p.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_remove_watchpoint(mut watch: *mut phpdbg_watchpoint_t) {
    let mut element: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
        phpdbg_watch_element,
    >();
    phpdbg_remove_watchpoint_btree(watch);
    phpdbg_deactivate_watchpoint(watch);
    phpdbg_delete_watch_collision(watch);
    if php_zend_type_core::ptr_is_present((*watch).coll.is_null()) {
        phpdbg_update_watch_collision_elements(watch);
        return;
    }
    (*watch).elements.nNumOfElements = (*watch).elements.nNumOfElements.wrapping_add(1);
    let mut __ht: *const HashTable = &raw mut (*watch).elements;
    let mut _p: *mut Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end: *const Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset((*__ht).nNumUsed as isize);
    while _p != _end as *mut Bucket {
        let mut _z: *mut zval = &raw mut (*_p).val;
        if 0 as ::core::ffi::c_int != 0
            && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            element = (*_z).value.ptr as *mut phpdbg_watch_element;
            phpdbg_update_watch_element_watch(element);
        }
        _p = _p.offset(1);
    }
    zend_hash_destroy(&raw mut (*watch).elements);
    _efree(watch as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_clean_watch_element(
    mut element: *mut phpdbg_watch_element,
) {
    phpdbg_unwatch_parent_ht(element);
    if php_zend_type_core::ptr_is_present((*element).watch.is_null()) {
        let mut elements: *mut HashTable = &raw mut (*(*element).watch).elements;
        zend_hash_del(elements, (*element).str_0 as *mut zend_string);
        if zend_hash_num_elements(elements) == 0 as uint32_t {
            phpdbg_remove_watchpoint((*element).watch);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_watchpoint_change_collision_name(
    mut watch: *mut phpdbg_watchpoint_t,
) -> *mut zend_string {
    let mut parent: *mut phpdbg_watchpoint_t = ::core::ptr::null_mut::<
        phpdbg_watchpoint_t,
    >();
    let mut element: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
        phpdbg_watch_element,
    >();
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_present((*watch).coll.is_null()) {
        let mut __ht: *const HashTable = &raw mut (*(*watch).coll).parents;
        let mut _p: *mut Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *const Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset((*__ht).nNumUsed as isize);
        while _p != _end as *mut Bucket {
            let mut _z: *mut zval = &raw mut (*_p).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                parent = (*_z).value.ptr as *mut phpdbg_watchpoint_t;
                if php_zend_type_core::ptr_is_present(name.is_null()) {
                    zend_string_release(name as *mut zend_string);
                }
                name = phpdbg_watchpoint_change_collision_name(parent);
            }
            _p = _p.offset(1);
        }
        return name;
    }
    let mut __ht_0: *const HashTable = &raw mut (*watch).elements;
    let mut _p_0: *mut Bucket = (*__ht_0)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end_0: *const Bucket = (*__ht_0)
        .c2rust_unnamed
        .arData
        .offset((*__ht_0).nNumUsed as isize);
    while _p_0 != _end_0 as *mut Bucket {
        let mut _z_0: *mut zval = &raw mut (*_p_0).val;
        if 0 as ::core::ffi::c_int != 0
            && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_0 = (*_z_0).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            element = (*_z_0).value.ptr as *mut phpdbg_watch_element;
            if php_zend_type_core::flags_any_set((*element).flags as ::core::ffi::c_int, PHPDBG_WATCH_IMPLICIT) {
                if ((*watch).type_0 as ::core::ffi::c_uint
                    == WATCH_ON_ZVAL as ::core::ffi::c_int as ::core::ffi::c_uint
                    || (*watch).type_0 as ::core::ffi::c_uint
                        == WATCH_ON_BUCKET as ::core::ffi::c_int as ::core::ffi::c_uint)
                    && zval_get_type(&raw mut (*watch).backup.zv) as ::core::ffi::c_int
                        > IS_STRING
                {
                    phpdbg_update_watch_element_watch(
                        (*element).child as *mut phpdbg_watch_element,
                    );
                }
            } else {
                name = (*element).str_0;
            }
        }
        _p_0 = _p_0.offset(1);
    }
    return if php_zend_type_core::ptr_is_present(name.is_null()) {
        zend_string_copy(name as *mut zend_string) as *mut zend_string
    } else {
        ::core::ptr::null_mut::<zend_string>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_check_watchpoint(mut watch: *mut phpdbg_watchpoint_t) {
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut comparePtr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*watch).type_0 as ::core::ffi::c_uint
        == WATCH_ON_HASHTABLE as ::core::ffi::c_int as ::core::ffi::c_uint
        && phpdbg_check_watch_diff(
            WATCH_ON_HASHTABLE,
            (&raw mut (*watch).backup.ht as *mut ::core::ffi::c_char)
                .offset(HT_WATCH_OFFSET as isize) as *mut ::core::ffi::c_void,
            (*watch).addr.ptr,
        ) as ::core::ffi::c_int != 0
    {
        let mut element: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
            phpdbg_watch_element,
        >();
        let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut idx: zend_long = 0;
        let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut __ht: *const HashTable = &raw mut (*watch).elements;
        let mut _p: *mut Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *const Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset((*__ht).nNumUsed as isize);
        while _p != _end as *mut Bucket {
            let mut _z: *mut zval = &raw mut (*_p).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                element = (*_z).value.ptr as *mut phpdbg_watch_element;
                if php_zend_type_core::flags_any_set((*element).flags as ::core::ffi::c_int, PHPDBG_WATCH_RECURSIVE) {
                    let mut res: *mut phpdbg_btree_result = phpdbg_btree_find(
                        &raw mut phpdbg_globals.watch_HashTables,
                        ((*watch).addr.ptr as *mut ::core::ffi::c_char)
                            .offset(-(HT_WATCH_OFFSET as isize)) as *mut HashTable
                            as zend_ulong,
                    );
                    let mut hti: *mut phpdbg_watch_ht_info = (if php_zend_type_core::ptr_is_present(res.is_null()) {
                        (*res).ptr
                    } else {
                        NULL_0
                    }) as *mut phpdbg_watch_ht_info;
                    let mut __ht_0: *const HashTable = ((*watch).addr.ptr
                        as *mut ::core::ffi::c_char)
                        .offset(
                            -((::core::mem::size_of::<*mut zend_refcounted>() as usize)
                                .wrapping_add(::core::mem::size_of::<uint32_t>() as usize)
                                as isize),
                        ) as *mut HashTable;
                    let mut _idx: uint32_t = (*__ht_0).nNumUsed;
                    let mut _z_0: *mut zval = ::core::ptr::null_mut::<zval>();
                    let mut __h: zend_ulong = 0;
                    let mut __key: *mut zend_string = ::core::ptr::null_mut::<
                        zend_string,
                    >();
                    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t)
                                as size_t)
                                .wrapping_mul(
                                    (::core::mem::size_of::<Bucket>() as size_t)
                                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                                ),
                        );
                    let mut __z: *mut zval = ((*__ht_0).c2rust_unnamed.arPacked
                        as *mut ::core::ffi::c_char)
                        .offset((_idx as size_t).wrapping_mul(_size) as isize)
                        as *mut zval;
                    while php_zend_type_core::value_is_positive(_idx) {
                        if php_zend_type_core::flags_any_set((*__ht_0).u.flags, HASH_FLAG_PACKED as uint32_t)
                        {
                            __z = __z.offset(-1);
                            _z_0 = __z;
                            __h = _idx.wrapping_sub(1 as uint32_t) as zend_ulong;
                        } else {
                            let mut _p_0: *mut Bucket = __z as *mut Bucket;
                            _p_0 = _p_0.offset(-1);
                            __z = &raw mut (*_p_0).val as *mut zval;
                            _z_0 = __z;
                            __h = (*_p_0).h;
                            __key = (*_p_0).key as *mut zend_string;
                            if 0 as ::core::ffi::c_int != 0
                                && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                            {
                                _z_0 = (*_z_0).value.zv as *mut zval;
                            }
                        }
                        if !((zval_get_type(_z_0) as ::core::ffi::c_int
                            == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0)
                        {
                            idx = __h as zend_long;
                            str = __key;
                            zv = _z_0;
                            if php_zend_type_core::ptr_is_absent(str.is_null()) {
                                str = zend_long_to_str(idx);
                            } else {
                                str = zend_string_copy(str as *mut zend_string)
                                    as *mut zend_string;
                            }
                            if php_zend_type_core::ptr_is_present(hti.is_null())
                                && !zend_hash_find(
                                        &raw mut (*hti).watches,
                                        str as *mut zend_string,
                                    )
                                    .is_null()
                            {
                                zend_string_release(str as *mut zend_string);
                                break;
                            } else {
                                let mut __ht_1: *const HashTable = &raw mut (*watch)
                                    .elements;
                                let mut _p_1: *mut Bucket = (*__ht_1)
                                    .c2rust_unnamed
                                    .arData
                                    .offset(0 as ::core::ffi::c_int as isize);
                                let mut _end_0: *const Bucket = (*__ht_1)
                                    .c2rust_unnamed
                                    .arData
                                    .offset((*__ht_1).nNumUsed as isize);
                                while _p_1 != _end_0 as *mut Bucket {
                                    let mut _z_1: *mut zval = &raw mut (*_p_1).val;
                                    if 0 as ::core::ffi::c_int != 0
                                        && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
                                    {
                                        _z_1 = (*_z_1).value.zv as *mut zval;
                                    }
                                    if !((zval_get_type(_z_1) as ::core::ffi::c_int
                                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0)
                                    {
                                        element = (*_z_1).value.ptr as *mut phpdbg_watch_element;
                                        if php_zend_type_core::flags_any_set((*element).flags as ::core::ffi::c_int, PHPDBG_WATCH_RECURSIVE)
                                        {
                                            phpdbg_add_recursive_watch_from_ht(element, idx, str, zv);
                                        }
                                    }
                                    _p_1 = _p_1.offset(1);
                                }
                                phpdbg_print(
                                    P_NOTICE as ::core::ffi::c_int,
                                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                    b"Element %.*s has been added to watchpoint\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*str).len as ::core::ffi::c_int,
                                    &raw mut (*str).val as *mut ::core::ffi::c_char,
                                );
                                zend_string_release(str as *mut zend_string);
                                phpdbg_globals.watchpoint_hit = 1 as ::core::ffi::c_int
                                    != 0;
                            }
                        }
                        _idx = _idx.wrapping_sub(1);
                    }
                    break;
                }
            }
            _p = _p.offset(1);
        }
    }
    if (*watch).type_0 as ::core::ffi::c_uint
        == WATCH_ON_HASHDATA as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return;
    }
    match (*watch).type_0 as ::core::ffi::c_uint {
        3 => {
            comparePtr = &raw mut (*(*watch).backup.str_0).len
                as *mut ::core::ffi::c_void;
        }
        1 => {
            comparePtr = (&raw mut (*watch).backup.ht as *mut ::core::ffi::c_char)
                .offset(HT_WATCH_OFFSET as isize) as *mut ::core::ffi::c_void;
        }
        _ => {
            comparePtr = &raw mut (*watch).backup as *mut ::core::ffi::c_void;
        }
    }
    if !phpdbg_check_watch_diff((*watch).type_0, comparePtr, (*watch).addr.ptr) {
        return;
    }
    if (*watch).type_0 as ::core::ffi::c_uint
        == WATCH_ON_REFCOUNTED as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::flags_are_clear(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_SHOW_REFCOUNTS)
    {
        phpdbg_watch_backup_data(watch);
        return;
    }
    if (*watch).type_0 as ::core::ffi::c_uint
        == WATCH_ON_BUCKET as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*watch).backup.bucket.key != (*(*watch).addr.bucket).key
            || php_zend_type_core::ptr_is_present((*watch).backup.bucket.key.is_null())
                && (*watch).backup.bucket.h != (*(*watch).addr.bucket).h
        {
            let mut element_0: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
                phpdbg_watch_element,
            >();
            let mut new: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut __ht_2: *const HashTable = &raw mut (*watch).elements;
            let mut _p_2: *mut Bucket = (*__ht_2)
                .c2rust_unnamed
                .arData
                .offset(0 as ::core::ffi::c_int as isize);
            let mut _end_1: *const Bucket = (*__ht_2)
                .c2rust_unnamed
                .arData
                .offset((*__ht_2).nNumUsed as isize);
            while _p_2 != _end_1 as *mut Bucket {
                let mut _z_2: *mut zval = &raw mut (*_p_2).val;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_2) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_2 = (*_z_2).value.zv as *mut zval;
                }
                if (php_zend_type_core::value_is_zero(zval_get_type(_z_2) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _p_2 = _p_2.offset(1);
                } else {
                    element_0 = (*_z_2).value.ptr as *mut phpdbg_watch_element;
                    break;
                }
            }
            new = zend_symtable_find(
                (*element_0).parent_container,
                (*element_0).name_in_parent as *mut zend_string,
            ) as *mut zval;
            if php_zend_type_core::ptr_is_absent(new.is_null()) {
                phpdbg_remove_watchpoint(watch);
                return;
            }
            phpdbg_remove_watchpoint_btree(watch);
            phpdbg_deactivate_watchpoint(watch);
            (*watch).addr.zv = new;
            phpdbg_store_watchpoint_btree(watch);
            phpdbg_activate_watchpoint(watch);
            if !phpdbg_check_watch_diff(
                WATCH_ON_ZVAL,
                &raw mut (*watch).backup.bucket.val as *mut ::core::ffi::c_void,
                (*watch).addr.ptr,
            ) {
                phpdbg_watch_backup_data(watch);
                return;
            }
        } else if zval_get_type((*watch).addr.zv) as ::core::ffi::c_int == IS_UNDEF {
            phpdbg_remove_watchpoint(watch);
            return;
        }
    }
    name = phpdbg_watchpoint_change_collision_name(watch);
    if php_zend_type_core::ptr_is_present(name.is_null()) {
        phpdbg_print_watch_diff((*watch).type_0, name, comparePtr, (*watch).addr.ptr);
        zend_string_release(name as *mut zend_string);
    }
    if (*watch).type_0 as ::core::ffi::c_uint
        == WATCH_ON_ZVAL as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*watch).type_0 as ::core::ffi::c_uint
            == WATCH_ON_BUCKET as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut element_1: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
            phpdbg_watch_element,
        >();
        phpdbg_update_watch_ref(watch);
        let mut __ht_3: *const HashTable = &raw mut (*watch).elements;
        let mut _p_3: *mut Bucket = (*__ht_3)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_2: *const Bucket = (*__ht_3)
            .c2rust_unnamed
            .arData
            .offset((*__ht_3).nNumUsed as isize);
        while _p_3 != _end_2 as *mut Bucket {
            let mut _z_3: *mut zval = &raw mut (*_p_3).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_3) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_3 = (*_z_3).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_3) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                element_1 = (*_z_3).value.ptr as *mut phpdbg_watch_element;
                if php_zend_type_core::flags_any_set((*element_1).flags as ::core::ffi::c_int, PHPDBG_WATCH_RECURSIVE)
                {
                    phpdbg_recurse_watch_element(element_1);
                }
            }
            _p_3 = _p_3.offset(1);
        }
    }
    phpdbg_watch_backup_data(watch);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_reenable_memory_watches() {
    let mut page: zend_ulong = 0;
    let mut res: *mut phpdbg_btree_result = ::core::ptr::null_mut::<
        phpdbg_btree_result,
    >();
    let mut watch: *mut phpdbg_watchpoint_t = ::core::ptr::null_mut::<
        phpdbg_watchpoint_t,
    >();
    let mut __ht: *const HashTable = phpdbg_globals.watchlist_mem;
    let mut _p: *mut Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end: *const Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset((*__ht).nNumUsed as isize);
    while _p != _end as *mut Bucket {
        let mut _z: *mut zval = &raw mut (*_p).val;
        if 0 as ::core::ffi::c_int != 0
            && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            page = (*_p).h;
            res = phpdbg_btree_find_closest(
                &raw mut phpdbg_globals.watchpoint_tree,
                page
                    .wrapping_add(phpdbg_pagesize as zend_ulong)
                    .wrapping_sub(1 as zend_ulong),
            );
            if php_zend_type_core::ptr_is_present(res.is_null()) {
                watch = (*res).ptr as *mut phpdbg_watchpoint_t;
                if (page as *mut ::core::ffi::c_char)
                    < ((*watch).addr.ptr as *mut ::core::ffi::c_char)
                        .offset((*watch).size as isize)
                {
                    if php_zend_type_core::value_is_nonzero(phpdbg_globals.watch_userfaultfd) {
                        let mut protect: uffdio_writeprotect = uffdio_writeprotect {
                            range: uffdio_range {
                                start: page as __u64,
                                len: phpdbg_pagesize as __u64,
                            },
                            mode: UFFDIO_WRITEPROTECT_MODE_WP,
                        };
                        ioctl(
                            phpdbg_globals.watch_userfaultfd,
                            UFFDIO_WRITEPROTECT as ::core::ffi::c_ulong,
                            &raw mut protect,
                        );
                    } else {
                        mprotect(
                            page as *mut ::core::ffi::c_void,
                            phpdbg_pagesize as size_t,
                            PROT_READ,
                        );
                    }
                }
            }
        }
        _p = _p.offset(1);
    }
    zend_hash_clean(phpdbg_globals.watchlist_mem);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_print_changed_zvals() -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut page: zend_ulong = 0;
    let mut watch: *mut phpdbg_watchpoint_t = ::core::ptr::null_mut::<
        phpdbg_watchpoint_t,
    >();
    let mut res: *mut phpdbg_btree_result = ::core::ptr::null_mut::<
        phpdbg_btree_result,
    >();
    let mut mem_list: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    if zend_hash_num_elements(&raw mut phpdbg_globals.watch_elements) == 0 as uint32_t {
        return FAILURE as ::core::ffi::c_int;
    }
    if zend_hash_num_elements(phpdbg_globals.watchlist_mem) > 0 as uint32_t {
        mem_list = phpdbg_globals.watchlist_mem;
        phpdbg_globals.watchlist_mem = phpdbg_globals.watchlist_mem_backup;
        let mut __ht: *const HashTable = mem_list;
        let mut _p: *mut Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *const Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset((*__ht).nNumUsed as isize);
        while _p != _end as *mut Bucket {
            let mut _z: *mut zval = &raw mut (*_p).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                page = (*_p).h;
                let mut pos: phpdbg_btree_position = phpdbg_btree_find_between(
                    &raw mut phpdbg_globals.watchpoint_tree,
                    page,
                    page.wrapping_add(phpdbg_pagesize as zend_ulong),
                );
                loop {
                    res = phpdbg_btree_next(&raw mut pos);
                    if php_zend_type_core::ptr_is_absent(res.is_null()) {
                        break;
                    }
                    watch = (*res).ptr as *mut phpdbg_watchpoint_t;
                    phpdbg_check_watchpoint(watch);
                }
                res = phpdbg_btree_find_closest(
                    &raw mut phpdbg_globals.watchpoint_tree,
                    page.wrapping_sub(1 as zend_ulong),
                );
                if php_zend_type_core::ptr_is_present(res.is_null()) {
                    watch = (*res).ptr as *mut phpdbg_watchpoint_t;
                    if (page as *mut ::core::ffi::c_char)
                        < ((*watch).addr.ptr as *mut ::core::ffi::c_char)
                            .offset((*watch).size as isize)
                    {
                        phpdbg_check_watchpoint(watch);
                    }
                }
            }
            _p = _p.offset(1);
        }
    }
    phpdbg_dequeue_elements_for_recreation();
    phpdbg_reenable_memory_watches();
    if php_zend_type_core::ptr_is_present(mem_list.is_null()) {
        phpdbg_globals.watchlist_mem = mem_list;
        phpdbg_reenable_memory_watches();
    }
    ret = if php_zend_type_core::value_is_nonzero(phpdbg_globals.watchpoint_hit as ::core::ffi::c_int) {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    };
    phpdbg_globals.watchpoint_hit = 0 as ::core::ffi::c_int != 0;
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_watch_efree(mut ptr: *mut ::core::ffi::c_void) {
    let mut result: *mut phpdbg_btree_result = ::core::ptr::null_mut::<
        phpdbg_btree_result,
    >();
    if zend_hash_num_elements(&raw mut phpdbg_globals.watch_elements) != 0 {
        result = phpdbg_btree_find(
            &raw mut phpdbg_globals.watchpoint_tree,
            ptr as zend_ulong,
        );
        if php_zend_type_core::ptr_is_present(result.is_null()) {
            let mut watch: *mut phpdbg_watchpoint_t = (*result).ptr
                as *mut phpdbg_watchpoint_t;
            if (*watch).type_0 as ::core::ffi::c_uint
                != WATCH_ON_HASHDATA as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                phpdbg_remove_watchpoint(watch);
            } else {
                let mut element: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
                    phpdbg_watch_element,
                >();
                let mut hti: *mut phpdbg_watch_ht_info = watch
                    as *mut phpdbg_watch_ht_info;
                let mut __ht: *const HashTable = &raw mut (*hti).watches;
                let mut _p: *mut Bucket = (*__ht)
                    .c2rust_unnamed
                    .arData
                    .offset(0 as ::core::ffi::c_int as isize);
                let mut _end: *const Bucket = (*__ht)
                    .c2rust_unnamed
                    .arData
                    .offset((*__ht).nNumUsed as isize);
                while _p != _end as *mut Bucket {
                    let mut _z: *mut zval = &raw mut (*_p).val;
                    if 0 as ::core::ffi::c_int != 0
                        && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z = (*_z).value.zv as *mut zval;
                    }
                    if !((zval_get_type(_z) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        element = (*_z).value.ptr as *mut phpdbg_watch_element;
                        let mut num: zend_ulong = zend_hash_num_elements(
                            &raw mut (*hti).watches,
                        ) as zend_ulong;
                        phpdbg_remove_watchpoint((*element).watch);
                        if php_zend_type_core::value_is_one(num) {
                            break;
                        }
                    }
                    _p = _p.offset(1);
                }
            }
        }
        result = phpdbg_btree_find(
            &raw mut phpdbg_globals.watchpoint_tree,
            (HT_WATCH_OFFSET as zend_ulong).wrapping_add(ptr as zend_ulong),
        );
        if php_zend_type_core::ptr_is_present(result.is_null()) {
            let mut watch_0: *mut phpdbg_watchpoint_t = (*result).ptr
                as *mut phpdbg_watchpoint_t;
            if (*watch_0).type_0 as ::core::ffi::c_uint
                == WATCH_ON_HASHTABLE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                phpdbg_remove_watchpoint(watch_0);
            }
        }
        zend_hash_index_del(&raw mut phpdbg_globals.watch_free, ptr as zend_ulong);
    }
    if phpdbg_globals.original_free_function.is_some() {
        phpdbg_globals.original_free_function.expect("non-null function pointer")(ptr);
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_list_watchpoints() {
    let mut element: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
        phpdbg_watch_element,
    >();
    let mut __ht: *const HashTable = &raw mut phpdbg_globals.watch_elements;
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
            element = (*_z).value.ptr as *mut phpdbg_watch_element;
            phpdbg_print(
                P_WRITELN as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"%.*s (%s, %s)\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*element).str_0).len as ::core::ffi::c_int,
                &raw mut (*(*element).str_0).val as *mut ::core::ffi::c_char,
                if (*element).flags as ::core::ffi::c_int
                    & (PHPDBG_WATCH_ARRAY | PHPDBG_WATCH_OBJECT) != 0
                {
                    b"array\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"variable\0" as *const u8 as *const ::core::ffi::c_char
                },
                if php_zend_type_core::flags_any_set((*element).flags as ::core::ffi::c_int, PHPDBG_WATCH_RECURSIVE) {
                    b"recursive\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"simple\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
}
unsafe extern "C" fn phpdbg_create_simple_watchpoint(
    mut zv: *mut zval,
    mut element: *mut *mut phpdbg_watch_element,
) -> phpdbg_watch_add_result {
    let mut added: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
        phpdbg_watch_element,
    >();
    (**element).flags = PHPDBG_WATCH_SIMPLE as ::core::ffi::c_char;
    let mut added_new: bool = false;
    added = phpdbg_add_bucket_watch_element(zv, *element, &raw mut added_new);
    if !added_new {
        *element = added;
        return PHPDBG_WATCH_ADD_DUPLICATE;
    }
    return PHPDBG_WATCH_ADD_OK;
}
unsafe extern "C" fn phpdbg_create_array_watchpoint(
    mut zv: *mut zval,
    mut element_ptr: *mut *mut phpdbg_watch_element,
) -> phpdbg_watch_add_result {
    let mut element: *mut phpdbg_watch_element = *element_ptr;
    let mut new: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
        phpdbg_watch_element,
    >();
    let mut added: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
        phpdbg_watch_element,
    >();
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut orig_zv: *mut zval = zv;
    if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zv = &raw mut (*(*zv).value.ref_0).val as *mut zval;
    }
    if zval_get_type(zv) as ::core::ffi::c_int != IS_ARRAY
        && zval_get_type(zv) as ::core::ffi::c_int != IS_OBJECT
    {
        return PHPDBG_WATCH_ADD_FAILED;
    }
    str = zend_strpprintf(
        0 as size_t,
        b"%.*s[]\0" as *const u8 as *const ::core::ffi::c_char,
        (*(*element).str_0).len as ::core::ffi::c_int,
        &raw mut (*(*element).str_0).val as *mut ::core::ffi::c_char,
    );
    zend_string_release((*element).str_0 as *mut zend_string);
    (*element).str_0 = str;
    (*element).flags = PHPDBG_WATCH_IMPLICIT as ::core::ffi::c_char;
    let mut added_new: bool = false;
    added = phpdbg_add_bucket_watch_element(orig_zv, element, &raw mut added_new);
    if !added_new {
        *element_ptr = added;
        return PHPDBG_WATCH_ADD_DUPLICATE;
    }
    element = added;
    new = _ecalloc(1 as size_t, ::core::mem::size_of::<phpdbg_watch_element>() as size_t)
        as *mut phpdbg_watch_element;
    (*new).flags = PHPDBG_WATCH_SIMPLE as ::core::ffi::c_char;
    (*new).str_0 = zend_string_copy(str as *mut zend_string) as *mut zend_string;
    (*new).parent = element as *mut _phpdbg_watch_element;
    added = phpdbg_add_ht_watch_element(zv, new, &raw mut added_new);
    if php_zend_type_core::ptr_is_present(added.is_null()) && !added_new {
        phpdbg_clean_watch_element(element);
        phpdbg_free_watch_element(element);
        *element_ptr = added;
        return PHPDBG_WATCH_ADD_DUPLICATE;
    }
    (*element).child = new as *mut _phpdbg_watch_element;
    *element_ptr = element;
    return PHPDBG_WATCH_ADD_OK;
}
unsafe extern "C" fn phpdbg_create_recursive_watchpoint(
    mut zv: *mut zval,
    mut element: *mut *mut phpdbg_watch_element,
) -> phpdbg_watch_add_result {
    let mut added: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
        phpdbg_watch_element,
    >();
    (**element).flags = (PHPDBG_WATCH_RECURSIVE | PHPDBG_WATCH_RECURSIVE_ROOT)
        as ::core::ffi::c_char;
    (**element).child = ::core::ptr::null_mut::<_phpdbg_watch_element>();
    let mut added_new: bool = false;
    added = phpdbg_add_bucket_watch_element(zv, *element, &raw mut added_new);
    if !added_new {
        *element = added;
        return PHPDBG_WATCH_ADD_DUPLICATE;
    }
    return PHPDBG_WATCH_ADD_OK;
}
unsafe extern "C" fn phpdbg_watchpoint_parse_wrapper(
    mut name: *mut ::core::ffi::c_char,
    mut namelen: size_t,
    mut key: *mut ::core::ffi::c_char,
    mut keylen: size_t,
    mut parent: *mut HashTable,
    mut zv: *mut zval,
    mut info: *mut phpdbg_watch_parse_struct,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = SUCCESS as ::core::ffi::c_int;
    let mut element: *mut phpdbg_watch_element = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<phpdbg_watch_element>() as size_t,
    ) as *mut phpdbg_watch_element;
    (*element).str_0 = zend_string_init(name, namelen, 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
    (*element).name_in_parent = zend_string_init(
        key,
        keylen,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*element).parent_container = parent;
    (*element).parent = phpdbg_globals.watch_tmp as *mut _phpdbg_watch_element;
    (*element).child = ::core::ptr::null_mut::<_phpdbg_watch_element>();
    let mut result: phpdbg_watch_add_result = (*info)
        .callback
        .expect("non-null function pointer")(zv, &raw mut element);
    _efree(name as *mut ::core::ffi::c_void);
    _efree(key as *mut ::core::ffi::c_void);
    if result as ::core::ffi::c_uint
        == PHPDBG_WATCH_ADD_FAILED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        phpdbg_remove_watch_element(element);
        ret = FAILURE as ::core::ffi::c_int;
    } else if result as ::core::ffi::c_uint
        == PHPDBG_WATCH_ADD_DUPLICATE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"%.*s is already being watched\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*element).str_0).len as ::core::ffi::c_int,
            &raw mut (*(*element).str_0).val as *mut ::core::ffi::c_char,
        );
        while php_zend_type_core::ptr_is_present(phpdbg_globals.watch_tmp.is_null())
            && php_zend_type_core::ptr_is_absent((*phpdbg_globals.watch_tmp).child.is_null())
        {
            let mut parent_0: *mut phpdbg_watch_element = (*phpdbg_globals.watch_tmp)
                .parent as *mut phpdbg_watch_element;
            phpdbg_clean_watch_element(phpdbg_globals.watch_tmp);
            phpdbg_free_watch_element(phpdbg_globals.watch_tmp);
            if php_zend_type_core::ptr_is_present(parent_0.is_null()) {
                (*parent_0).child = ::core::ptr::null_mut::<_phpdbg_watch_element>();
            }
            phpdbg_globals.watch_tmp = parent_0;
        }
    } else {
        if php_zend_type_core::ptr_is_present(phpdbg_globals.watch_tmp.is_null()) {
            (*phpdbg_globals.watch_tmp).child = element as *mut _phpdbg_watch_element;
        }
        if php_zend_type_core::ptr_is_present((*element).child.is_null()) {
            element = (*element).child as *mut phpdbg_watch_element;
        }
        zend_hash_next_index_insert_ptr(
            &raw mut phpdbg_globals.watch_elements,
            element as *mut ::core::ffi::c_void,
        );
        (*element).id = (phpdbg_globals.watch_elements.nNextFreeElement - 1 as zend_long)
            as uint32_t;
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Added%s watchpoint #%u for %.*s\0" as *const u8
                as *const ::core::ffi::c_char,
            if php_zend_type_core::flags_any_set((*element).flags as ::core::ffi::c_int, PHPDBG_WATCH_RECURSIVE_ROOT)
            {
                b" recursive\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
            (*element).id,
            (*(*element).str_0).len as ::core::ffi::c_int,
            &raw mut (*(*element).str_0).val as *mut ::core::ffi::c_char,
        );
    }
    phpdbg_globals.watch_tmp = ::core::ptr::null_mut::<phpdbg_watch_element>();
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_watchpoint_parse_input(
    mut input: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut parent: *mut HashTable,
    mut i: size_t,
    mut info: *mut phpdbg_watch_parse_struct,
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
                    *mut phpdbg_watch_parse_struct,
                ) -> ::core::ffi::c_int,
            >,
            phpdbg_parse_var_with_arg_func,
        >(
            Some(
                phpdbg_watchpoint_parse_wrapper
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_char,
                        size_t,
                        *mut ::core::ffi::c_char,
                        size_t,
                        *mut HashTable,
                        *mut zval,
                        *mut phpdbg_watch_parse_struct,
                    ) -> ::core::ffi::c_int,
            ),
        ),
        None,
        0 as ::core::ffi::c_int != 0,
        info as *mut ::core::ffi::c_void,
    );
}
unsafe extern "C" fn phpdbg_watchpoint_parse_step(
    mut name: *mut ::core::ffi::c_char,
    mut namelen: size_t,
    mut key: *mut ::core::ffi::c_char,
    mut keylen: size_t,
    mut parent: *mut HashTable,
    mut zv: *mut zval,
    mut info: *mut phpdbg_watch_parse_struct,
) -> ::core::ffi::c_int {
    let mut element: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
        phpdbg_watch_element,
    >();
    if php_zend_type_core::ptr_is_present(phpdbg_globals.watch_tmp.is_null())
        && zval_get_type((*(*phpdbg_globals.watch_tmp).watch).addr.zv)
            as ::core::ffi::c_int == IS_REFERENCE
        && &raw mut (*(*(*(*phpdbg_globals.watch_tmp).watch).addr.zv).value.ref_0).val
            == zv
    {
        _efree(name as *mut ::core::ffi::c_void);
        _efree(key as *mut ::core::ffi::c_void);
        return SUCCESS as ::core::ffi::c_int;
    }
    element = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<phpdbg_watch_element>() as size_t,
    ) as *mut phpdbg_watch_element;
    (*element).flags = PHPDBG_WATCH_IMPLICIT as ::core::ffi::c_char;
    (*element).str_0 = zend_string_copy((*info).str_0 as *mut zend_string)
        as *mut zend_string;
    (*element).name_in_parent = zend_string_init(
        key,
        keylen,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*element).parent_container = parent;
    (*element).parent = phpdbg_globals.watch_tmp as *mut _phpdbg_watch_element;
    element = phpdbg_add_bucket_watch_element(
        zv,
        element,
        ::core::ptr::null_mut::<bool>(),
    );
    _efree(name as *mut ::core::ffi::c_void);
    _efree(key as *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_present(phpdbg_globals.watch_tmp.is_null()) {
        (*phpdbg_globals.watch_tmp).child = element as *mut _phpdbg_watch_element;
    }
    phpdbg_globals.watch_tmp = element;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn phpdbg_watchpoint_parse_symtables(
    mut input: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut callback: Option<
        unsafe extern "C" fn(
            *mut zval,
            *mut *mut phpdbg_watch_element,
        ) -> phpdbg_watch_add_result,
    >,
) -> ::core::ffi::c_int {
    let mut scope: *mut zend_class_entry = zend_get_executed_scope();
    let mut info: phpdbg_watch_parse_struct = phpdbg_watch_parse_struct {
        callback: None,
        str_0: ::core::ptr::null_mut::<zend_string>(),
    };
    let mut ret: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_present(scope.is_null()) && len >= 5 as size_t
        && memcmp(
            b"$this\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            input as *const ::core::ffi::c_void,
            5 as size_t,
        ) == 0
    {
        zend_hash_add(
            (*executor_globals.current_execute_data).symbol_table as *mut HashTable,
            *zend_known_strings.offset(ZEND_STR_THIS as ::core::ffi::c_int as isize),
            &raw mut (*executor_globals.current_execute_data).This,
        );
    }
    if callback
        == Some(
            phpdbg_create_array_watchpoint
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut phpdbg_watch_element,
                ) -> phpdbg_watch_add_result,
        )
    {
        info.str_0 = zend_strpprintf(
            0 as size_t,
            b"%.*s[]\0" as *const u8 as *const ::core::ffi::c_char,
            len as ::core::ffi::c_int,
            input,
        );
    } else {
        info.str_0 = zend_string_init(input, len, 0 as ::core::ffi::c_int != 0)
            as *mut zend_string;
    }
    info.callback = callback;
    if phpdbg_is_auto_global(input, len as ::core::ffi::c_int) != 0
        && phpdbg_watchpoint_parse_input(
            input,
            len,
            &raw mut executor_globals.symbol_table,
            0 as size_t,
            &raw mut info,
            1 as ::core::ffi::c_int != 0,
        ) != FAILURE as ::core::ffi::c_int
    {
        zend_string_release(info.str_0 as *mut zend_string);
        return SUCCESS as ::core::ffi::c_int;
    }
    ret = phpdbg_parse_variable_with_arg(
        input,
        len,
        (*executor_globals.current_execute_data).symbol_table as *mut HashTable,
        0 as size_t,
        ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_char,
                    size_t,
                    *mut ::core::ffi::c_char,
                    size_t,
                    *mut HashTable,
                    *mut zval,
                    *mut phpdbg_watch_parse_struct,
                ) -> ::core::ffi::c_int,
            >,
            phpdbg_parse_var_with_arg_func,
        >(
            Some(
                phpdbg_watchpoint_parse_wrapper
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_char,
                        size_t,
                        *mut ::core::ffi::c_char,
                        size_t,
                        *mut HashTable,
                        *mut zval,
                        *mut phpdbg_watch_parse_struct,
                    ) -> ::core::ffi::c_int,
            ),
        ),
        ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_char,
                    size_t,
                    *mut ::core::ffi::c_char,
                    size_t,
                    *mut HashTable,
                    *mut zval,
                    *mut phpdbg_watch_parse_struct,
                ) -> ::core::ffi::c_int,
            >,
            phpdbg_parse_var_with_arg_func,
        >(
            Some(
                phpdbg_watchpoint_parse_step
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_char,
                        size_t,
                        *mut ::core::ffi::c_char,
                        size_t,
                        *mut HashTable,
                        *mut zval,
                        *mut phpdbg_watch_parse_struct,
                    ) -> ::core::ffi::c_int,
            ),
        ),
        0 as ::core::ffi::c_int != 0,
        &raw mut info as *mut ::core::ffi::c_void,
    );
    zend_string_release(info.str_0 as *mut zend_string);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_watch_delete(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut element: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
        phpdbg_watch_element,
    >();
    match (*param).type_0 as ::core::ffi::c_uint {
        6 => {
            element = zend_hash_index_find_ptr(
                &raw mut phpdbg_globals.watch_elements,
                (*param).num as zend_ulong,
            ) as *mut phpdbg_watch_element;
            if php_zend_type_core::ptr_is_present(element.is_null()) {
                phpdbg_remove_watch_element(element);
                phpdbg_print(
                    P_NOTICE as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Removed watchpoint %d\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*param).num as ::core::ffi::c_int,
                );
            } else {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Nothing was deleted, no corresponding watchpoint found\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
        _ => {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Unsupported parameter type (%s) for command\0" as *const u8
                    as *const ::core::ffi::c_char,
                phpdbg_get_param_type(param),
            );
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_create_var_watchpoint(
    mut input: *mut ::core::ffi::c_char,
    mut len: size_t,
) -> ::core::ffi::c_int {
    if phpdbg_rebuild_symtable() == FAILURE as ::core::ffi::c_int {
        return FAILURE as ::core::ffi::c_int;
    }
    return phpdbg_watchpoint_parse_symtables(
        input,
        len,
        Some(
            phpdbg_create_simple_watchpoint
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut phpdbg_watch_element,
                ) -> phpdbg_watch_add_result,
        ),
    );
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_watch_recursive(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if phpdbg_rebuild_symtable() == FAILURE as ::core::ffi::c_int {
        return SUCCESS as ::core::ffi::c_int;
    }
    match (*param).type_0 as ::core::ffi::c_uint {
        5 => {
            phpdbg_watchpoint_parse_symtables(
                (*param).str_0,
                (*param).len,
                Some(
                    phpdbg_create_recursive_watchpoint
                        as unsafe extern "C" fn(
                            *mut zval,
                            *mut *mut phpdbg_watch_element,
                        ) -> phpdbg_watch_add_result,
                ),
            );
        }
        _ => {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Unsupported parameter type (%s) for command\0" as *const u8
                    as *const ::core::ffi::c_char,
                phpdbg_get_param_type(param),
            );
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_watch_array(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if phpdbg_rebuild_symtable() == FAILURE as ::core::ffi::c_int {
        return SUCCESS as ::core::ffi::c_int;
    }
    match (*param).type_0 as ::core::ffi::c_uint {
        5 => {
            phpdbg_watchpoint_parse_symtables(
                (*param).str_0,
                (*param).len,
                Some(
                    phpdbg_create_array_watchpoint
                        as unsafe extern "C" fn(
                            *mut zval,
                            *mut *mut phpdbg_watch_element,
                        ) -> phpdbg_watch_add_result,
                ),
            );
        }
        _ => {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Unsupported parameter type (%s) for command\0" as *const u8
                    as *const ::core::ffi::c_char,
                phpdbg_get_param_type(param),
            );
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_setup_watchpoints() {
    phpdbg_pagesize = sysconf(_SC_PAGESIZE as ::core::ffi::c_int);
    phpdbg_btree_init(
        &raw mut phpdbg_globals.watchpoint_tree,
        (::core::mem::size_of::<*mut ::core::ffi::c_void>() as zend_ulong)
            .wrapping_mul(8 as zend_ulong),
    );
    phpdbg_btree_init(
        &raw mut phpdbg_globals.watch_HashTables,
        (::core::mem::size_of::<*mut ::core::ffi::c_void>() as zend_ulong)
            .wrapping_mul(8 as zend_ulong),
    );
    _zend_hash_init(
        &raw mut phpdbg_globals.watch_elements,
        8 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut phpdbg_globals.watch_collisions,
        8 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut phpdbg_globals.watch_recreation,
        8 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut phpdbg_globals.watch_free,
        8 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    phpdbg_globals.watchlist_mem = malloc(
        if phpdbg_pagesize as usize > ::core::mem::size_of::<HashTable>() as usize {
            phpdbg_pagesize as size_t
        } else {
            ::core::mem::size_of::<HashTable>() as size_t
        },
    ) as *mut HashTable;
    phpdbg_globals.original_watchlist_mem = phpdbg_globals.watchlist_mem;
    _zend_hash_init(
        phpdbg_globals.watchlist_mem,
        (phpdbg_pagesize as usize)
            .wrapping_div(
                (::core::mem::size_of::<Bucket>() as usize)
                    .wrapping_add(::core::mem::size_of::<uint32_t>() as usize),
            ) as uint32_t,
        None,
        1 as ::core::ffi::c_int != 0,
    );
    phpdbg_globals.watchlist_mem_backup = malloc(
        if phpdbg_pagesize as usize > ::core::mem::size_of::<HashTable>() as usize {
            phpdbg_pagesize as size_t
        } else {
            ::core::mem::size_of::<HashTable>() as size_t
        },
    ) as *mut HashTable;
    _zend_hash_init(
        phpdbg_globals.watchlist_mem_backup,
        (phpdbg_pagesize as usize)
            .wrapping_div(
                (::core::mem::size_of::<Bucket>() as usize)
                    .wrapping_add(::core::mem::size_of::<uint32_t>() as usize),
            ) as uint32_t,
        None,
        1 as ::core::ffi::c_int != 0,
    );
    phpdbg_globals.watch_tmp = ::core::ptr::null_mut::<phpdbg_watch_element>();
    phpdbg_globals.watchpoint_hit = false_0 != 0;
    let mut flags: ::core::ffi::c_int = O_CLOEXEC;
    flags |= UFFD_USER_MODE_ONLY;
    phpdbg_globals.watch_userfaultfd = syscall(
        SYS_userfaultfd as ::core::ffi::c_long,
        flags,
    ) as ::core::ffi::c_int;
    if phpdbg_globals.watch_userfaultfd < 0 as ::core::ffi::c_int {
        phpdbg_globals.watch_userfaultfd = 0 as ::core::ffi::c_int;
    } else {
        let mut userfaultfd_features: uffdio_api = uffdio_api {
            api: 0 as __u64,
            features: 0,
            ioctls: 0,
        };
        userfaultfd_features.api = UFFD_API;
        userfaultfd_features.features = UFFD_FEATURE_PAGEFAULT_FLAG_WP as __u64;
        ioctl(
            phpdbg_globals.watch_userfaultfd,
            UFFDIO_API as ::core::ffi::c_ulong,
            &raw mut userfaultfd_features,
        );
        if php_zend_type_core::flags_any_set(userfaultfd_features.features, UFFD_FEATURE_PAGEFAULT_FLAG_WP as __u64) {
            pthread_create(
                &raw mut phpdbg_globals.watch_userfault_thread,
                ::core::ptr::null::<pthread_attr_t>(),
                Some(
                    phpdbg_watchpoint_userfaultfd_thread
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                        ) -> *mut ::core::ffi::c_void,
                ),
                &raw mut phpdbg_globals as *mut ::core::ffi::c_void,
            );
        } else {
            phpdbg_globals.watch_userfaultfd = 0 as ::core::ffi::c_int;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_destroy_watchpoints() {
    let mut element: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
        phpdbg_watch_element,
    >();
    let mut __ht: *const HashTable = &raw mut phpdbg_globals.watch_recreation;
    let mut _p: *mut Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end: *const Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset((*__ht).nNumUsed as isize);
    while _p != _end as *mut Bucket {
        let mut _z: *mut zval = &raw mut (*_p).val;
        if 0 as ::core::ffi::c_int != 0
            && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            element = (*_z).value.ptr as *mut phpdbg_watch_element;
            if php_zend_type_core::ptr_is_present(element.is_null()) {
                phpdbg_automatic_dequeue_free(element);
            }
        }
        _p = _p.offset(1);
    }
    phpdbg_purge_watchpoint_tree();
    if php_zend_type_core::value_is_nonzero(phpdbg_globals.watch_userfaultfd) {
        pthread_cancel(phpdbg_globals.watch_userfault_thread);
        close(phpdbg_globals.watch_userfaultfd);
    }
    zend_hash_destroy(&raw mut phpdbg_globals.watch_elements);
    phpdbg_globals.watch_elements.nNumOfElements = 0 as uint32_t;
    zend_hash_destroy(&raw mut phpdbg_globals.watch_recreation);
    zend_hash_destroy(&raw mut phpdbg_globals.watch_free);
    zend_hash_destroy(&raw mut phpdbg_globals.watch_collisions);
    zend_hash_destroy(phpdbg_globals.original_watchlist_mem);
    free(phpdbg_globals.original_watchlist_mem as *mut ::core::ffi::c_void);
    zend_hash_destroy(phpdbg_globals.watchlist_mem_backup);
    free(phpdbg_globals.watchlist_mem_backup as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_release_watch_elements() {
    let mut element: *mut phpdbg_watch_element = ::core::ptr::null_mut::<
        phpdbg_watch_element,
    >();
    let mut guard: uint32_t = 0;
    let mut __ht: *const HashTable = &raw mut phpdbg_globals.watch_recreation;
    let mut _p: *mut Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end: *const Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset((*__ht).nNumUsed as isize);
    while _p != _end as *mut Bucket {
        let mut _z: *mut zval = &raw mut (*_p).val;
        if 0 as ::core::ffi::c_int != 0
            && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            element = (*_z).value.ptr as *mut phpdbg_watch_element;
            if php_zend_type_core::ptr_is_present(element.is_null()) {
                phpdbg_automatic_dequeue_free(element);
            }
        }
        _p = _p.offset(1);
    }
    zend_hash_clean(&raw mut phpdbg_globals.watch_recreation);
    guard = zend_hash_num_elements(&raw mut phpdbg_globals.watch_elements)
        .wrapping_add(1 as uint32_t);
    while zend_hash_num_elements(&raw mut phpdbg_globals.watch_elements) > 0 as uint32_t
        && {
            let fresh0 = guard;
            guard = guard.wrapping_sub(1);
            php_zend_type_core::value_is_positive(fresh0)
        }
    {
        let mut __ht_0: *const HashTable = &raw mut phpdbg_globals.watch_elements;
        let mut _count: uint32_t = (*__ht_0).nNumUsed;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut _z_0: *mut zval = (*__ht_0).c2rust_unnamed.arPacked as *mut zval;
        while php_zend_type_core::value_is_positive(_count) {
            if (php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                _z_0 = (_z_0 as *mut ::core::ffi::c_char).offset(_size as isize)
                    as *mut zval;
                _count = _count.wrapping_sub(1);
            } else {
                element = (*_z_0).value.ptr as *mut phpdbg_watch_element;
                phpdbg_remove_watch_element(element);
                break;
            }
        }
    }
    zend_hash_clean(&raw mut phpdbg_globals.watch_recreation);
    phpdbg_btree_clean(&raw mut phpdbg_globals.watchpoint_tree);
    phpdbg_btree_clean(&raw mut phpdbg_globals.watch_HashTables);
    zend_hash_destroy(&raw mut phpdbg_globals.watch_elements);
    _zend_hash_init(
        &raw mut phpdbg_globals.watch_elements,
        8 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    zend_hash_destroy(&raw mut phpdbg_globals.watch_recreation);
    _zend_hash_init(
        &raw mut phpdbg_globals.watch_recreation,
        8 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    zend_hash_destroy(&raw mut phpdbg_globals.watch_free);
    _zend_hash_init(
        &raw mut phpdbg_globals.watch_free,
        8 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    zend_hash_destroy(&raw mut phpdbg_globals.watch_collisions);
    _zend_hash_init(
        &raw mut phpdbg_globals.watch_collisions,
        8 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_purge_watchpoint_tree() {
    let mut pos: phpdbg_btree_position = phpdbg_btree_position {
        tree: ::core::ptr::null_mut::<phpdbg_btree>(),
        cur: 0,
        end: 0,
    };
    let mut res: *mut phpdbg_btree_result = ::core::ptr::null_mut::<
        phpdbg_btree_result,
    >();
    pos = phpdbg_btree_find_between(
        &raw mut phpdbg_globals.watchpoint_tree,
        0 as zend_ulong,
        -(1 as ::core::ffi::c_int) as zend_ulong,
    );
    loop {
        res = phpdbg_btree_next(&raw mut pos);
        if php_zend_type_core::ptr_is_absent(res.is_null()) {
            break;
        }
        phpdbg_deactivate_watchpoint((*res).ptr as *mut phpdbg_watchpoint_t);
    };
}
pub const PHPDBG_WATCH_SIMPLE: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PHPDBG_WATCH_RECURSIVE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const PHPDBG_WATCH_ARRAY: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const PHPDBG_WATCH_OBJECT: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const PHPDBG_WATCH_IMPLICIT: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const PHPDBG_WATCH_RECURSIVE_ROOT: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const PHPDBG_WATCH_HT_REGISTERED: ::core::ffi::c_int = 0x40 as ::core::ffi::c_int;
static mut phpdbg_pagesize: ::core::ffi::c_long = 0;
#[inline(always)]
unsafe extern "C" fn phpdbg_get_page_boundary(
    mut addr: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    return (addr as size_t & !(phpdbg_pagesize - 1 as ::core::ffi::c_long) as size_t)
        as *mut ::core::ffi::c_void;
}
#[inline(always)]
unsafe extern "C" fn phpdbg_get_total_page_size(
    mut addr: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> size_t {
    return (phpdbg_get_page_boundary(
        (addr as size_t).wrapping_add(size).wrapping_sub(1 as size_t)
            as *mut ::core::ffi::c_void,
    ) as size_t)
        .wrapping_sub(phpdbg_get_page_boundary(addr) as size_t)
        .wrapping_add(phpdbg_pagesize as size_t);
}
pub const PHPDBG_SHOW_REFCOUNTS: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 30 as ::core::ffi::c_int;
pub const PHPDBG_STDOUT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const UFFD_API: __u64 = 0xaa as ::core::ffi::c_int as __u64;
pub const UFFDIO_API: usize = ((2 as ::core::ffi::c_uint | 1 as ::core::ffi::c_uint)
    << _IOC_DIRSHIFT
    | ((0xaa as ::core::ffi::c_int) << _IOC_TYPESHIFT) as ::core::ffi::c_uint
    | ((0x3f as ::core::ffi::c_int) << _IOC_NRSHIFT) as ::core::ffi::c_uint) as usize
    | (::core::mem::size_of::<uffdio_api>() as usize) << _IOC_SIZESHIFT;
pub const UFFDIO_REGISTER: usize = ((2 as ::core::ffi::c_uint | 1 as ::core::ffi::c_uint)
    << _IOC_DIRSHIFT
    | ((0xaa as ::core::ffi::c_int) << _IOC_TYPESHIFT) as ::core::ffi::c_uint
    | ((0 as ::core::ffi::c_int) << _IOC_NRSHIFT) as ::core::ffi::c_uint) as usize
    | (::core::mem::size_of::<uffdio_register>() as usize) << _IOC_SIZESHIFT;
pub const UFFDIO_UNREGISTER: usize = ((2 as ::core::ffi::c_uint) << _IOC_DIRSHIFT
    | ((0xaa as ::core::ffi::c_int) << _IOC_TYPESHIFT) as ::core::ffi::c_uint
    | ((0x1 as ::core::ffi::c_int) << _IOC_NRSHIFT) as ::core::ffi::c_uint) as usize
    | (::core::mem::size_of::<uffdio_range>() as usize) << _IOC_SIZESHIFT;
pub const UFFDIO_WRITEPROTECT: usize = ((2 as ::core::ffi::c_uint
    | 1 as ::core::ffi::c_uint) << _IOC_DIRSHIFT
    | ((0xaa as ::core::ffi::c_int) << _IOC_TYPESHIFT) as ::core::ffi::c_uint
    | ((0x6 as ::core::ffi::c_int) << _IOC_NRSHIFT) as ::core::ffi::c_uint) as usize
    | (::core::mem::size_of::<uffdio_writeprotect>() as usize) << _IOC_SIZESHIFT;
pub const UFFD_FEATURE_PAGEFAULT_FLAG_WP: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const UFFDIO_REGISTER_MODE_WP: __u64 = (1 as ::core::ffi::c_int as __u64)
    << 1 as ::core::ffi::c_int;
pub const UFFDIO_WRITEPROTECT_MODE_WP: __u64 = (1 as ::core::ffi::c_int as __u64)
    << 0 as ::core::ffi::c_int;
pub const UFFD_USER_MODE_ONLY: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const PROT_READ: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PROT_WRITE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const _IOC_NRBITS: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const _IOC_TYPEBITS: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const _IOC_SIZEBITS: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
pub const _IOC_NRSHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const _IOC_TYPESHIFT: ::core::ffi::c_int = _IOC_NRSHIFT + _IOC_NRBITS;
pub const _IOC_SIZESHIFT: ::core::ffi::c_int = _IOC_TYPESHIFT + _IOC_TYPEBITS;
pub const _IOC_DIRSHIFT: ::core::ffi::c_int = _IOC_SIZESHIFT + _IOC_SIZEBITS;
pub const __NR_userfaultfd: ::core::ffi::c_int = 323 as ::core::ffi::c_int;
pub const SYS_userfaultfd: ::core::ffi::c_int = __NR_userfaultfd;
unsafe extern "C" fn run_static_initializers() {
    phpdbg_watch_commands = [
        _phpdbg_command_t {
            name: b"array\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"create watchpoint on an array\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'a' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_watch_array
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(24 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            args: b"s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"delete\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"delete watchpoint\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'd' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_watch_delete
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(24 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            args: b"n\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"recursive\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"create recursive watchpoints\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'r' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_watch_recursive
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(24 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            args: b"s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            name_len: 0 as size_t,
            tip: ::core::ptr::null::<::core::ffi::c_char>(),
            tip_len: 0 as size_t,
            alias: '\0' as i32 as ::core::ffi::c_char,
            handler: None,
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
