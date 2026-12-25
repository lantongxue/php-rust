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
pub struct _zend_encoding {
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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn fputs(__s: *const ::core::ffi::c_char, __stream: *mut FILE) -> ::core::ffi::c_int;
    static mut zend_compile_string: Option<
        unsafe extern "C" fn(
            *mut zend_string,
            *const ::core::ffi::c_char,
            zend_compile_position,
        ) -> *mut zend_op_array,
    >;
    fn zend_get_opcode_name(opcode: uint8_t) -> *const ::core::ffi::c_char;
    fn zend_rebuild_symbol_table() -> *mut zend_array;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_func(str: *const ::core::ffi::c_char, len: size_t) -> zend_ulong;
    fn zend_string_concat3(
        str1: *const ::core::ffi::c_char,
        str1_len: size_t,
        str2: *const ::core::ffi::c_char,
        str2_len: size_t,
        str3: *const ::core::ffi::c_char,
        str3_len: size_t,
    ) -> *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_clean(ht: *mut HashTable);
    fn zend_hash_add(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_add(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_add(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_update(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_fupdate(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_str_del(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> zend_result;
    fn zend_hash_index_del(ht: *mut HashTable, h: zend_ulong) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zend_hash_get_current_data_ex(
        ht: *const HashTable,
        pos: *const HashPosition,
    ) -> *mut zval;
    fn zend_hash_internal_pointer_end_ex(ht: *const HashTable, pos: *mut HashPosition);
    fn zend_hash_str_find_ptr_lc(
        ht: *const HashTable,
        str: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_str_tolower_dup(
        source: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn zend_string_tolower_ex(
        str: *mut zend_string,
        persistent: bool,
    ) -> *mut zend_string;
    fn __sigsetjmp(
        __env: *mut __jmp_buf_tag,
        __savemask: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_execute(op_array: *mut zend_op_array, return_value: *mut zval);
    fn zend_get_executed_filename() -> *const ::core::ffi::c_char;
    fn zend_get_executed_lineno() -> uint32_t;
    fn _php_stream_stat_path(
        path: *const ::core::ffi::c_char,
        flags: ::core::ffi::c_int,
        ssb: *mut php_stream_statbuf,
        context: *mut php_stream_context,
    ) -> ::core::ffi::c_int;
    fn tsrm_realpath(
        path: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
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
    fn _phpdbg_asprintf(
        buf: *mut *mut ::core::ffi::c_char,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn phpdbg_clear_param(_: *mut phpdbg_param_t);
    fn phpdbg_copy_param(_: *const phpdbg_param_t, _: *mut phpdbg_param_t);
    fn phpdbg_param_tostring(
        param: *const phpdbg_param_t,
        pointer: *mut *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    static mut phpdbg_globals: zend_phpdbg_globals;
    fn php_addcslashes_str(
        str: *const ::core::ffi::c_char,
        len: size_t,
        what: *const ::core::ffi::c_char,
        what_len: size_t,
    ) -> *mut zend_string;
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
pub type __pid_t = ::core::ffi::c_int;
pub type __clock_t = ::core::ffi::c_long;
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
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_declarables {
    pub ticks: zend_long,
}
pub type zend_declarables = _zend_declarables;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_file_context {
    pub declarables: zend_declarables,
    pub current_namespace: *mut zend_string,
    pub in_namespace: bool,
    pub has_bracketed_namespaces: bool,
    pub imports: *mut HashTable,
    pub imports_function: *mut HashTable,
    pub imports_const: *mut HashTable,
    pub seen_symbols: HashTable,
}
pub type zend_file_context = _zend_file_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_brk_cont_element {
    pub start: ::core::ffi::c_int,
    pub cont: ::core::ffi::c_int,
    pub brk: ::core::ffi::c_int,
    pub parent: ::core::ffi::c_int,
    pub is_switch: bool,
}
pub type zend_brk_cont_element = _zend_brk_cont_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_oparray_context {
    pub prev: *mut _zend_oparray_context,
    pub op_array: *mut zend_op_array,
    pub opcodes_size: uint32_t,
    pub vars_size: ::core::ffi::c_int,
    pub literals_size: ::core::ffi::c_int,
    pub fast_call_var: uint32_t,
    pub try_catch_offset: uint32_t,
    pub current_brk_cont: ::core::ffi::c_int,
    pub last_brk_cont: ::core::ffi::c_int,
    pub brk_cont_array: *mut zend_brk_cont_element,
    pub labels: *mut HashTable,
    pub active_property_info_name: *mut zend_string,
    pub active_property_hook_kind: zend_property_hook_kind,
    pub in_jmp_frameless_branch: bool,
    pub has_assigned_to_http_response_header: bool,
}
pub type zend_oparray_context = _zend_oparray_context;
pub type __jmp_buf = [::core::ffi::c_long; 8];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_compiler_globals {
    pub loop_var_stack: zend_stack,
    pub active_class_entry: *mut zend_class_entry,
    pub compiled_filename: *mut zend_string,
    pub zend_lineno: ::core::ffi::c_int,
    pub active_op_array: *mut zend_op_array,
    pub function_table: *mut HashTable,
    pub class_table: *mut HashTable,
    pub auto_globals: *mut HashTable,
    pub parse_error: uint8_t,
    pub in_compilation: bool,
    pub short_tags: bool,
    pub unclean_shutdown: bool,
    pub ini_parser_unbuffered_errors: bool,
    pub open_files: zend_llist,
    pub ini_parser_param: *mut _zend_ini_parser_param,
    pub skip_shebang: bool,
    pub increment_lineno: bool,
    pub variable_width_locale: bool,
    pub ascii_compatible_locale: bool,
    pub doc_comment: *mut zend_string,
    pub extra_fn_flags: uint32_t,
    pub compiler_options: uint32_t,
    pub context: zend_oparray_context,
    pub file_context: zend_file_context,
    pub arena: *mut zend_arena,
    pub interned_strings: HashTable,
    pub script_encoding_list: *mut *const zend_encoding,
    pub script_encoding_list_size: size_t,
    pub multibyte: bool,
    pub detect_unicode: bool,
    pub encoding_declared: bool,
    pub interned_strings_fallible: bool,
    pub ast: *mut zend_ast,
    pub ast_arena: *mut zend_arena,
    pub delayed_oplines_stack: zend_stack,
    pub memoized_exprs: *mut HashTable,
    pub memoize_mode: zend_memoize_mode,
    pub map_ptr_real_base: *mut ::core::ffi::c_void,
    pub map_ptr_base: *mut ::core::ffi::c_void,
    pub map_ptr_size: size_t,
    pub map_ptr_last: size_t,
    pub delayed_variance_obligations: *mut HashTable,
    pub delayed_autoloads: *mut HashTable,
    pub unlinked_uses: *mut HashTable,
    pub current_linking_class: *mut zend_class_entry,
    pub rtd_key_counter: uint32_t,
    pub internal_run_time_cache: *mut ::core::ffi::c_void,
    pub internal_run_time_cache_size: uint32_t,
    pub short_circuiting_opnums: zend_stack,
}
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
pub type zend_memoize_mode = ::core::ffi::c_uint;
pub const ZEND_MEMOIZE_FETCH: zend_memoize_mode = 2;
pub const ZEND_MEMOIZE_COMPILE: zend_memoize_mode = 1;
pub const ZEND_MEMOIZE_NONE: zend_memoize_mode = 0;
pub type zend_arena = _zend_arena;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arena {
    pub ptr: *mut ::core::ffi::c_char,
    pub end: *mut ::core::ffi::c_char,
    pub prev: *mut zend_arena,
}
pub type zend_encoding = _zend_encoding;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ini_parser_param {
    pub ini_parser_cb: zend_ini_parser_cb_t,
    pub arg: *mut ::core::ffi::c_void,
}
pub type zend_ini_parser_cb_t = Option<
    unsafe extern "C" fn(
        *mut zval,
        *mut zval,
        *mut zval,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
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
pub type C2RustUnnamed_27 = ::core::ffi::c_uint;
pub const P_LOG: C2RustUnnamed_27 = 7;
pub const P_STDERR: C2RustUnnamed_27 = 6;
pub const P_STDOUT: C2RustUnnamed_27 = 5;
pub const P_WRITE: C2RustUnnamed_27 = 4;
pub const P_WRITELN: C2RustUnnamed_27 = 3;
pub const P_NOTICE: C2RustUnnamed_27 = 2;
pub const P_ERROR: C2RustUnnamed_27 = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_generator_node {
    pub parent: *mut zend_generator,
    pub children: uint32_t,
    pub child: C2RustUnnamed_29,
    pub ptr: C2RustUnnamed_28,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_28 {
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
pub union C2RustUnnamed_29 {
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
    pub file: C2RustUnnamed_31,
    pub method: C2RustUnnamed_30,
    pub str_0: *mut ::core::ffi::c_char,
    pub len: size_t,
    pub next: *mut phpdbg_param_t,
    pub top: *mut phpdbg_param_t,
}
pub type phpdbg_param_t = _phpdbg_param;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_30 {
    pub class: *mut ::core::ffi::c_char,
    pub name: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_31 {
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_color_t {
    pub name: *mut ::core::ffi::c_char,
    pub name_length: size_t,
    pub code: [::core::ffi::c_char; 12],
}
pub type phpdbg_color_t = _phpdbg_color_t;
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
pub type phpdbg_watchtype = ::core::ffi::c_uint;
pub const WATCH_ON_BUCKET: phpdbg_watchtype = 5;
pub const WATCH_ON_HASHDATA: phpdbg_watchtype = 4;
pub const WATCH_ON_STR: phpdbg_watchtype = 3;
pub const WATCH_ON_REFCOUNTED: phpdbg_watchtype = 2;
pub const WATCH_ON_HASHTABLE: phpdbg_watchtype = 1;
pub const WATCH_ON_ZVAL: phpdbg_watchtype = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_watch_collision {
    pub ref_0: phpdbg_watchpoint_t,
    pub reference: phpdbg_watchpoint_t,
    pub parents: HashTable,
}
pub type phpdbg_watchpoint_t = _phpdbg_watchpoint_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_watchpoint_t {
    pub addr: C2RustUnnamed_33,
    pub size: size_t,
    pub type_0: phpdbg_watchtype,
    pub ref_0: *mut zend_refcounted,
    pub elements: HashTable,
    pub coll: *mut phpdbg_watch_collision,
    pub backup: C2RustUnnamed_32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_32 {
    pub zv: zval,
    pub bucket: Bucket,
    pub ref_0: zend_refcounted,
    pub ht: HashTable,
    pub str_0: *mut zend_string,
}
pub type phpdbg_watch_collision = _phpdbg_watch_collision;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_33 {
    pub zv: *mut zval,
    pub ref_0: *mut zend_refcounted,
    pub bucket: *mut Bucket,
    pub ptr: *mut ::core::ffi::c_void,
}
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
    pub backup: C2RustUnnamed_34,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_34 {
    pub zv: zval,
    pub ref_0: zend_refcounted,
    pub ht: HashTable,
}
pub type phpdbg_watch_element = _phpdbg_watch_element;
pub type phpdbg_opline_ptr_t = *mut _zend_op;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_breakbase_t {
    pub id: ::core::ffi::c_int,
    pub type_0: uint8_t,
    pub hits: zend_ulong,
    pub disabled: bool,
    pub name: *const ::core::ffi::c_char,
}
pub type phpdbg_breakbase_t = _phpdbg_breakbase_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_breakfile_t {
    pub id: ::core::ffi::c_int,
    pub type_0: uint8_t,
    pub hits: zend_ulong,
    pub disabled: bool,
    pub filename: *const ::core::ffi::c_char,
    pub line: zend_ulong,
}
pub type phpdbg_breakfile_t = _phpdbg_breakfile_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_breaksymbol_t {
    pub id: ::core::ffi::c_int,
    pub type_0: uint8_t,
    pub hits: zend_ulong,
    pub disabled: bool,
    pub symbol: *const ::core::ffi::c_char,
}
pub type phpdbg_breaksymbol_t = _phpdbg_breaksymbol_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_breakmethod_t {
    pub id: ::core::ffi::c_int,
    pub type_0: uint8_t,
    pub hits: zend_ulong,
    pub disabled: bool,
    pub class_name: *const ::core::ffi::c_char,
    pub class_len: size_t,
    pub func_name: *const ::core::ffi::c_char,
    pub func_len: size_t,
}
pub type phpdbg_breakmethod_t = _phpdbg_breakmethod_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_breakopline_t {
    pub id: ::core::ffi::c_int,
    pub type_0: uint8_t,
    pub hits: zend_ulong,
    pub disabled: bool,
    pub func_name: *const ::core::ffi::c_char,
    pub func_len: size_t,
    pub class_name: *const ::core::ffi::c_char,
    pub class_len: size_t,
    pub opline_num: zend_ulong,
    pub opline: zend_ulong,
}
pub type phpdbg_breakopline_t = _phpdbg_breakopline_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_breakline_t {
    pub id: ::core::ffi::c_int,
    pub type_0: uint8_t,
    pub hits: zend_ulong,
    pub disabled: bool,
    pub name: *const ::core::ffi::c_char,
    pub opline: zend_ulong,
    pub base: *mut phpdbg_breakopline_t,
}
pub type phpdbg_breakline_t = _phpdbg_breakline_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_breakop_t {
    pub id: ::core::ffi::c_int,
    pub type_0: uint8_t,
    pub hits: zend_ulong,
    pub disabled: bool,
    pub name: *const ::core::ffi::c_char,
    pub hash: zend_ulong,
}
pub type phpdbg_breakop_t = _phpdbg_breakop_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_breakcond_t {
    pub id: ::core::ffi::c_int,
    pub type_0: uint8_t,
    pub hits: zend_ulong,
    pub disabled: bool,
    pub code: *const ::core::ffi::c_char,
    pub code_len: size_t,
    pub paramed: bool,
    pub param: phpdbg_param_t,
    pub hash: zend_ulong,
    pub ops: *mut zend_op_array,
}
pub type phpdbg_breakcond_t = _phpdbg_breakcond_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_35 {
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
    pub io: [C2RustUnnamed_35; 3],
    pub php_stdiop_write: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *const ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub err_buf: C2RustUnnamed_36,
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
pub struct C2RustUnnamed_36 {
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
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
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
pub const ZEND_ACC_VARIADIC: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 14 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_COMPILE_DEFAULT_FOR_EVAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
pub const HASH_NOMEM: *mut zval = -(1 as ::core::ffi::c_int) as *mut zval;
#[inline(always)]
unsafe extern "C" fn zend_hash_str_exists(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> bool {
    return !zend_hash_str_find(ht, str, len).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_exists(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> bool {
    return !zend_hash_index_find(ht, h).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_internal_pointer_end(mut ht: *mut HashTable) {
    zend_hash_internal_pointer_end_ex(ht, &raw mut (*ht).nInternalPointer);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_update_ptr(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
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
    zv = zend_hash_str_update(ht, str, len, &raw mut tmp);
    return (*zv).value.ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_add_mem(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = ::core::ptr::null_mut::<::core::ffi::c_void>();
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_add(ht, key, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        (*zv).value.ptr = if zval_gc_flags((*ht).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
        {
            __zend_malloc(size)
        } else if 0 != 0 {
            if size <= 8 as size_t {
                _emalloc_8()
            } else if size <= 16 as size_t {
                _emalloc_16()
            } else if size <= 24 as size_t {
                _emalloc_24()
            } else if size <= 32 as size_t {
                _emalloc_32()
            } else if size <= 40 as size_t {
                _emalloc_40()
            } else if size <= 48 as size_t {
                _emalloc_48()
            } else if size <= 56 as size_t {
                _emalloc_56()
            } else if size <= 64 as size_t {
                _emalloc_64()
            } else if size <= 80 as size_t {
                _emalloc_80()
            } else if size <= 96 as size_t {
                _emalloc_96()
            } else if size <= 112 as size_t {
                _emalloc_112()
            } else if size <= 128 as size_t {
                _emalloc_128()
            } else if size <= 160 as size_t {
                _emalloc_160()
            } else if size <= 192 as size_t {
                _emalloc_192()
            } else if size <= 224 as size_t {
                _emalloc_224()
            } else if size <= 256 as size_t {
                _emalloc_256()
            } else if size <= 320 as size_t {
                _emalloc_320()
            } else if size <= 384 as size_t {
                _emalloc_384()
            } else if size <= 448 as size_t {
                _emalloc_448()
            } else if size <= 512 as size_t {
                _emalloc_512()
            } else if size <= 640 as size_t {
                _emalloc_640()
            } else if size <= 768 as size_t {
                _emalloc_768()
            } else if size <= 896 as size_t {
                _emalloc_896()
            } else if size <= 1024 as size_t {
                _emalloc_1024()
            } else if size <= 1280 as size_t {
                _emalloc_1280()
            } else if size <= 1536 as size_t {
                _emalloc_1536()
            } else if size <= 1792 as size_t {
                _emalloc_1792()
            } else if size <= 2048 as size_t {
                _emalloc_2048()
            } else if size <= 2560 as size_t {
                _emalloc_2560()
            } else if size <= 3072 as size_t {
                _emalloc_3072()
            } else if size <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(size)
            } else {
                _emalloc_huge(size)
            }
        } else {
            _emalloc(size)
        };
        memcpy((*zv).value.ptr, pData, size);
        return (*zv).value.ptr;
    }
    return NULL;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_add_mem(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = ::core::ptr::null_mut::<::core::ffi::c_void>();
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_str_add(ht, str, len, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        (*zv).value.ptr = if zval_gc_flags((*ht).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
        {
            __zend_malloc(size)
        } else if 0 != 0 {
            if size <= 8 as size_t {
                _emalloc_8()
            } else if size <= 16 as size_t {
                _emalloc_16()
            } else if size <= 24 as size_t {
                _emalloc_24()
            } else if size <= 32 as size_t {
                _emalloc_32()
            } else if size <= 40 as size_t {
                _emalloc_40()
            } else if size <= 48 as size_t {
                _emalloc_48()
            } else if size <= 56 as size_t {
                _emalloc_56()
            } else if size <= 64 as size_t {
                _emalloc_64()
            } else if size <= 80 as size_t {
                _emalloc_80()
            } else if size <= 96 as size_t {
                _emalloc_96()
            } else if size <= 112 as size_t {
                _emalloc_112()
            } else if size <= 128 as size_t {
                _emalloc_128()
            } else if size <= 160 as size_t {
                _emalloc_160()
            } else if size <= 192 as size_t {
                _emalloc_192()
            } else if size <= 224 as size_t {
                _emalloc_224()
            } else if size <= 256 as size_t {
                _emalloc_256()
            } else if size <= 320 as size_t {
                _emalloc_320()
            } else if size <= 384 as size_t {
                _emalloc_384()
            } else if size <= 448 as size_t {
                _emalloc_448()
            } else if size <= 512 as size_t {
                _emalloc_512()
            } else if size <= 640 as size_t {
                _emalloc_640()
            } else if size <= 768 as size_t {
                _emalloc_768()
            } else if size <= 896 as size_t {
                _emalloc_896()
            } else if size <= 1024 as size_t {
                _emalloc_1024()
            } else if size <= 1280 as size_t {
                _emalloc_1280()
            } else if size <= 1536 as size_t {
                _emalloc_1536()
            } else if size <= 1792 as size_t {
                _emalloc_1792()
            } else if size <= 2048 as size_t {
                _emalloc_2048()
            } else if size <= 2560 as size_t {
                _emalloc_2560()
            } else if size <= 3072 as size_t {
                _emalloc_3072()
            } else if size <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(size)
            } else {
                _emalloc_huge(size)
            }
        } else {
            _emalloc(size)
        };
        memcpy((*zv).value.ptr, pData, size);
        return (*zv).value.ptr;
    }
    return NULL;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_update_mem(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut p: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    p = if zval_gc_flags((*ht).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
    {
        __zend_malloc(size)
    } else if 0 != 0 {
        if size <= 8 as size_t {
            _emalloc_8()
        } else if size <= 16 as size_t {
            _emalloc_16()
        } else if size <= 24 as size_t {
            _emalloc_24()
        } else if size <= 32 as size_t {
            _emalloc_32()
        } else if size <= 40 as size_t {
            _emalloc_40()
        } else if size <= 48 as size_t {
            _emalloc_48()
        } else if size <= 56 as size_t {
            _emalloc_56()
        } else if size <= 64 as size_t {
            _emalloc_64()
        } else if size <= 80 as size_t {
            _emalloc_80()
        } else if size <= 96 as size_t {
            _emalloc_96()
        } else if size <= 112 as size_t {
            _emalloc_112()
        } else if size <= 128 as size_t {
            _emalloc_128()
        } else if size <= 160 as size_t {
            _emalloc_160()
        } else if size <= 192 as size_t {
            _emalloc_192()
        } else if size <= 224 as size_t {
            _emalloc_224()
        } else if size <= 256 as size_t {
            _emalloc_256()
        } else if size <= 320 as size_t {
            _emalloc_320()
        } else if size <= 384 as size_t {
            _emalloc_384()
        } else if size <= 448 as size_t {
            _emalloc_448()
        } else if size <= 512 as size_t {
            _emalloc_512()
        } else if size <= 640 as size_t {
            _emalloc_640()
        } else if size <= 768 as size_t {
            _emalloc_768()
        } else if size <= 896 as size_t {
            _emalloc_896()
        } else if size <= 1024 as size_t {
            _emalloc_1024()
        } else if size <= 1280 as size_t {
            _emalloc_1280()
        } else if size <= 1536 as size_t {
            _emalloc_1536()
        } else if size <= 1792 as size_t {
            _emalloc_1792()
        } else if size <= 2048 as size_t {
            _emalloc_2048()
        } else if size <= 2560 as size_t {
            _emalloc_2560()
        } else if size <= 3072 as size_t {
            _emalloc_3072()
        } else if size <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(size)
        } else {
            _emalloc_huge(size)
        }
    } else {
        _emalloc(size)
    };
    memcpy(p, pData, size);
    return zend_hash_str_update_ptr(ht, str, len, p);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_fupdate_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
    mut fallible: bool,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    if fallible {
        zv = zend_hash_index_fupdate(ht, h, &raw mut tmp);
        if (zv == -(1 as ::core::ffi::c_int) as *mut zval) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return HASH_NOMEM as *mut ::core::ffi::c_void;
        }
    } else {
        zv = zend_hash_index_update(ht, h, &raw mut tmp);
    }
    return (*zv).value.ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_update_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    return zend_hash_index_fupdate_ptr(ht, h, pData, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_add_mem(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = ::core::ptr::null_mut::<::core::ffi::c_void>();
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_index_add(ht, h, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        (*zv).value.ptr = if zval_gc_flags((*ht).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
        {
            __zend_malloc(size)
        } else if 0 != 0 {
            if size <= 8 as size_t {
                _emalloc_8()
            } else if size <= 16 as size_t {
                _emalloc_16()
            } else if size <= 24 as size_t {
                _emalloc_24()
            } else if size <= 32 as size_t {
                _emalloc_32()
            } else if size <= 40 as size_t {
                _emalloc_40()
            } else if size <= 48 as size_t {
                _emalloc_48()
            } else if size <= 56 as size_t {
                _emalloc_56()
            } else if size <= 64 as size_t {
                _emalloc_64()
            } else if size <= 80 as size_t {
                _emalloc_80()
            } else if size <= 96 as size_t {
                _emalloc_96()
            } else if size <= 112 as size_t {
                _emalloc_112()
            } else if size <= 128 as size_t {
                _emalloc_128()
            } else if size <= 160 as size_t {
                _emalloc_160()
            } else if size <= 192 as size_t {
                _emalloc_192()
            } else if size <= 224 as size_t {
                _emalloc_224()
            } else if size <= 256 as size_t {
                _emalloc_256()
            } else if size <= 320 as size_t {
                _emalloc_320()
            } else if size <= 384 as size_t {
                _emalloc_384()
            } else if size <= 448 as size_t {
                _emalloc_448()
            } else if size <= 512 as size_t {
                _emalloc_512()
            } else if size <= 640 as size_t {
                _emalloc_640()
            } else if size <= 768 as size_t {
                _emalloc_768()
            } else if size <= 896 as size_t {
                _emalloc_896()
            } else if size <= 1024 as size_t {
                _emalloc_1024()
            } else if size <= 1280 as size_t {
                _emalloc_1280()
            } else if size <= 1536 as size_t {
                _emalloc_1536()
            } else if size <= 1792 as size_t {
                _emalloc_1792()
            } else if size <= 2048 as size_t {
                _emalloc_2048()
            } else if size <= 2560 as size_t {
                _emalloc_2560()
            } else if size <= 3072 as size_t {
                _emalloc_3072()
            } else if size <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(size)
            } else {
                _emalloc_huge(size)
            }
        } else {
            _emalloc(size)
        };
        memcpy((*zv).value.ptr, pData, size);
        return (*zv).value.ptr;
    }
    return NULL;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_update_mem(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut p: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    p = if zval_gc_flags((*ht).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
    {
        __zend_malloc(size)
    } else if 0 != 0 {
        if size <= 8 as size_t {
            _emalloc_8()
        } else if size <= 16 as size_t {
            _emalloc_16()
        } else if size <= 24 as size_t {
            _emalloc_24()
        } else if size <= 32 as size_t {
            _emalloc_32()
        } else if size <= 40 as size_t {
            _emalloc_40()
        } else if size <= 48 as size_t {
            _emalloc_48()
        } else if size <= 56 as size_t {
            _emalloc_56()
        } else if size <= 64 as size_t {
            _emalloc_64()
        } else if size <= 80 as size_t {
            _emalloc_80()
        } else if size <= 96 as size_t {
            _emalloc_96()
        } else if size <= 112 as size_t {
            _emalloc_112()
        } else if size <= 128 as size_t {
            _emalloc_128()
        } else if size <= 160 as size_t {
            _emalloc_160()
        } else if size <= 192 as size_t {
            _emalloc_192()
        } else if size <= 224 as size_t {
            _emalloc_224()
        } else if size <= 256 as size_t {
            _emalloc_256()
        } else if size <= 320 as size_t {
            _emalloc_320()
        } else if size <= 384 as size_t {
            _emalloc_384()
        } else if size <= 448 as size_t {
            _emalloc_448()
        } else if size <= 512 as size_t {
            _emalloc_512()
        } else if size <= 640 as size_t {
            _emalloc_640()
        } else if size <= 768 as size_t {
            _emalloc_768()
        } else if size <= 896 as size_t {
            _emalloc_896()
        } else if size <= 1024 as size_t {
            _emalloc_1024()
        } else if size <= 1280 as size_t {
            _emalloc_1280()
        } else if size <= 1536 as size_t {
            _emalloc_1536()
        } else if size <= 1792 as size_t {
            _emalloc_1792()
        } else if size <= 2048 as size_t {
            _emalloc_2048()
        } else if size <= 2560 as size_t {
            _emalloc_2560()
        } else if size <= 3072 as size_t {
            _emalloc_3072()
        } else if size <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(size)
        } else {
            _emalloc_huge(size)
        }
    } else {
        _emalloc(size)
    };
    memcpy(p, pData, size);
    return zend_hash_index_update_ptr(ht, h, p);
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
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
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
#[inline(always)]
unsafe extern "C" fn zend_hash_get_current_data_ptr_ex(
    mut ht: *const HashTable,
    mut pos: *const HashPosition,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_get_current_data_ex(ht, pos);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_string_tolower(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_tolower_ex(str, false_0 != 0);
}
pub const S_IFREG: ::core::ffi::c_int = __S_IFREG;
pub const S_IFLNK: ::core::ffi::c_int = __S_IFLNK;
pub const PHPDBG_BREAK_FILE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_FILE_PENDING: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_SYM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_OPLINE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_METHOD: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_COND: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_OPCODE: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_FUNCTION_OPLINE: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_METHOD_OPLINE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_FILE_OPLINE: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_MAP: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn _phpdbg_break_mapping(
    mut id: ::core::ffi::c_int,
    mut table: *mut HashTable,
) {
    zend_hash_index_update_ptr(
        (&raw mut phpdbg_globals.bp as *mut HashTable).offset(PHPDBG_BREAK_MAP as isize)
            as *mut HashTable,
        id as zend_ulong,
        table as *mut ::core::ffi::c_void,
    );
}
unsafe extern "C" fn phpdbg_file_breaks_dtor(mut data: *mut zval) {
    let mut bp: *mut phpdbg_breakfile_t = (*data).value.ptr as *mut phpdbg_breakfile_t;
    _efree((*bp).filename as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
    _efree(bp as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn phpdbg_class_breaks_dtor(mut data: *mut zval) {
    let mut bp: *mut phpdbg_breakmethod_t = (*data).value.ptr
        as *mut phpdbg_breakmethod_t;
    _efree((*bp).class_name as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
    _efree((*bp).func_name as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
    _efree(bp as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn phpdbg_opline_class_breaks_dtor(mut data: *mut zval) {
    zend_hash_destroy((*data).value.arr as *mut HashTable);
    _efree((*data).value.arr as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn phpdbg_opline_breaks_dtor(mut data: *mut zval) {
    let mut bp: *mut phpdbg_breakopline_t = (*data).value.ptr
        as *mut phpdbg_breakopline_t;
    if php_zend_type_core::ptr_is_present((*bp).class_name.is_null()) {
        _efree((*bp).class_name as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*bp).func_name.is_null()) {
        _efree((*bp).func_name as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
    }
    _efree(bp as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_reset_breakpoints() {
    let mut table: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut __ht: *const HashTable = (&raw mut phpdbg_globals.bp as *mut HashTable)
        .offset(10 as ::core::ffi::c_int as isize) as *mut HashTable;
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
            table = (*_z).value.ptr as *mut HashTable;
            let mut brake: *mut phpdbg_breakbase_t = ::core::ptr::null_mut::<
                phpdbg_breakbase_t,
            >();
            let mut __ht_0: *const HashTable = table;
            let mut _count_0: uint32_t = (*__ht_0).nNumUsed;
            let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                        .wrapping_mul(
                            (::core::mem::size_of::<Bucket>() as size_t)
                                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                .wrapping_div(HASH_FLAG_PACKED as size_t),
                        ),
                );
            let mut _z_0: *mut zval = (*__ht_0).c2rust_unnamed.arPacked as *mut zval;
            while php_zend_type_core::value_is_positive(_count_0) {
                if !((zval_get_type(_z_0) as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0)
                {
                    brake = (*_z_0).value.ptr as *mut phpdbg_breakbase_t;
                    (*brake).hits = 0 as zend_ulong;
                }
                _z_0 = (_z_0 as *mut ::core::ffi::c_char).offset(_size_0 as isize)
                    as *mut zval;
                _count_0 = _count_0.wrapping_sub(1);
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_export_breakpoints(mut handle: *mut FILE) {
    let mut string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    phpdbg_export_breakpoints_to_string(&raw mut string);
    fputs(string, handle);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_export_breakpoints_to_string(
    mut str: *mut *mut ::core::ffi::c_char,
) {
    let mut table: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut id: zend_ulong = 0 as zend_ulong;
    *str = b"\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    if zend_hash_num_elements(
        (&raw mut phpdbg_globals.bp as *mut HashTable).offset(PHPDBG_BREAK_MAP as isize)
            as *mut HashTable,
    ) != 0
    {
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Exporting %d breakpoints\0" as *const u8 as *const ::core::ffi::c_char,
            zend_hash_num_elements(
                (&raw mut phpdbg_globals.bp as *mut HashTable)
                    .offset(PHPDBG_BREAK_MAP as isize) as *mut HashTable,
            ),
        );
        let mut __ht: *const HashTable = (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(10 as ::core::ffi::c_int as isize) as *mut HashTable;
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
                id = __h;
                table = (*_z).value.ptr as *mut HashTable;
                let mut brake: *mut phpdbg_breakbase_t = ::core::ptr::null_mut::<
                    phpdbg_breakbase_t,
                >();
                let mut __ht_0: *const HashTable = table;
                let mut _count_0: uint32_t = (*__ht_0).nNumUsed;
                let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
                    .wrapping_add(
                        ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                            .wrapping_mul(
                                (::core::mem::size_of::<Bucket>() as size_t)
                                    .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                    .wrapping_div(HASH_FLAG_PACKED as size_t),
                            ),
                    );
                let mut _z_0: *mut zval = (*__ht_0).c2rust_unnamed.arPacked as *mut zval;
                let mut current_block_56: u64;
                while php_zend_type_core::value_is_positive(_count_0) {
                    if !((zval_get_type(_z_0) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        brake = (*_z_0).value.ptr as *mut phpdbg_breakbase_t;
                        if (*brake).id as zend_ulong == id {
                            let mut new_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            match (*brake).type_0 as ::core::ffi::c_int {
                                PHPDBG_BREAK_FILE => {
                                    current_block_56 = 3516316784207741030;
                                    match current_block_56 {
                                        18430512870553401988 => {
                                            let mut conditional: *mut phpdbg_breakcond_t = brake
                                                as *mut phpdbg_breakcond_t;
                                            if (*conditional).paramed {
                                                match (*conditional).param.type_0 as ::core::ffi::c_uint {
                                                    7 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s#%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.str_0,
                                                            (*conditional).param.num,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    8 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s::%s#%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.method.class,
                                                            (*conditional).param.method.name,
                                                            (*conditional).param.num,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    1 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at 0X%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.addr,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    5 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.str_0,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    4 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s::%s if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.method.class,
                                                            (*conditional).param.method.name,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    2 => {
                                                        let mut filename_1: *mut zend_string = php_addcslashes_str(
                                                            (*conditional).param.file.name,
                                                            strlen((*conditional).param.file.name),
                                                            b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                            3 as size_t,
                                                        );
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at \"%s\":%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            &raw mut (*filename_1).val as *mut ::core::ffi::c_char,
                                                            (*conditional).param.file.line,
                                                            (*conditional).code,
                                                        );
                                                        zend_string_release(filename_1 as *mut zend_string);
                                                    }
                                                    _ => {}
                                                }
                                            } else {
                                                _phpdbg_asprintf(
                                                    &raw mut new_str,
                                                    b"%sbreak if %s\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    str,
                                                    (*conditional).code,
                                                );
                                            }
                                        }
                                        13160052963503674419 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breaksymbol_t)).symbol,
                                            );
                                        }
                                        12014658793739013982 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s::%s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakmethod_t)).class_name,
                                                (*(brake as *mut phpdbg_breakmethod_t)).func_name,
                                            );
                                        }
                                        17814280482324191724 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s::%s#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakopline_t)).class_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).func_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                        }
                                        12030212966604939206 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakopline_t)).func_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                        }
                                        5991874440004123641 => {
                                            let mut filename_0: *mut zend_string = php_addcslashes_str(
                                                (*(brake as *mut phpdbg_breakopline_t)).class_name,
                                                strlen((*(brake as *mut phpdbg_breakopline_t)).class_name),
                                                b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                3 as size_t,
                                            );
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak \"%s\":#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                &raw mut (*filename_0).val as *mut ::core::ffi::c_char,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                            zend_string_release(filename_0 as *mut zend_string);
                                        }
                                        4361324402471606169 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakop_t)).name,
                                            );
                                        }
                                        _ => {
                                            let mut filename: *mut zend_string = php_addcslashes_str(
                                                (*(brake as *mut phpdbg_breakfile_t)).filename,
                                                strlen((*(brake as *mut phpdbg_breakfile_t)).filename),
                                                b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                3 as size_t,
                                            );
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak \"%s\":%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                &raw mut (*filename).val as *mut ::core::ffi::c_char,
                                                (*(brake as *mut phpdbg_breakfile_t)).line,
                                            );
                                            zend_string_release(filename as *mut zend_string);
                                        }
                                    }
                                    if *(*str).offset(0 as ::core::ffi::c_int as isize) != 0 {
                                        free(*str as *mut ::core::ffi::c_void);
                                    }
                                    *str = new_str;
                                }
                                PHPDBG_BREAK_SYM => {
                                    current_block_56 = 13160052963503674419;
                                    match current_block_56 {
                                        18430512870553401988 => {
                                            let mut conditional: *mut phpdbg_breakcond_t = brake
                                                as *mut phpdbg_breakcond_t;
                                            if (*conditional).paramed {
                                                match (*conditional).param.type_0 as ::core::ffi::c_uint {
                                                    7 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s#%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.str_0,
                                                            (*conditional).param.num,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    8 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s::%s#%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.method.class,
                                                            (*conditional).param.method.name,
                                                            (*conditional).param.num,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    1 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at 0X%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.addr,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    5 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.str_0,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    4 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s::%s if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.method.class,
                                                            (*conditional).param.method.name,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    2 => {
                                                        let mut filename_1: *mut zend_string = php_addcslashes_str(
                                                            (*conditional).param.file.name,
                                                            strlen((*conditional).param.file.name),
                                                            b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                            3 as size_t,
                                                        );
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at \"%s\":%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            &raw mut (*filename_1).val as *mut ::core::ffi::c_char,
                                                            (*conditional).param.file.line,
                                                            (*conditional).code,
                                                        );
                                                        zend_string_release(filename_1 as *mut zend_string);
                                                    }
                                                    _ => {}
                                                }
                                            } else {
                                                _phpdbg_asprintf(
                                                    &raw mut new_str,
                                                    b"%sbreak if %s\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    str,
                                                    (*conditional).code,
                                                );
                                            }
                                        }
                                        13160052963503674419 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breaksymbol_t)).symbol,
                                            );
                                        }
                                        12014658793739013982 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s::%s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakmethod_t)).class_name,
                                                (*(brake as *mut phpdbg_breakmethod_t)).func_name,
                                            );
                                        }
                                        17814280482324191724 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s::%s#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakopline_t)).class_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).func_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                        }
                                        12030212966604939206 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakopline_t)).func_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                        }
                                        5991874440004123641 => {
                                            let mut filename_0: *mut zend_string = php_addcslashes_str(
                                                (*(brake as *mut phpdbg_breakopline_t)).class_name,
                                                strlen((*(brake as *mut phpdbg_breakopline_t)).class_name),
                                                b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                3 as size_t,
                                            );
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak \"%s\":#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                &raw mut (*filename_0).val as *mut ::core::ffi::c_char,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                            zend_string_release(filename_0 as *mut zend_string);
                                        }
                                        4361324402471606169 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakop_t)).name,
                                            );
                                        }
                                        _ => {
                                            let mut filename: *mut zend_string = php_addcslashes_str(
                                                (*(brake as *mut phpdbg_breakfile_t)).filename,
                                                strlen((*(brake as *mut phpdbg_breakfile_t)).filename),
                                                b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                3 as size_t,
                                            );
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak \"%s\":%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                &raw mut (*filename).val as *mut ::core::ffi::c_char,
                                                (*(brake as *mut phpdbg_breakfile_t)).line,
                                            );
                                            zend_string_release(filename as *mut zend_string);
                                        }
                                    }
                                    if *(*str).offset(0 as ::core::ffi::c_int as isize) != 0 {
                                        free(*str as *mut ::core::ffi::c_void);
                                    }
                                    *str = new_str;
                                }
                                PHPDBG_BREAK_METHOD => {
                                    current_block_56 = 12014658793739013982;
                                    match current_block_56 {
                                        18430512870553401988 => {
                                            let mut conditional: *mut phpdbg_breakcond_t = brake
                                                as *mut phpdbg_breakcond_t;
                                            if (*conditional).paramed {
                                                match (*conditional).param.type_0 as ::core::ffi::c_uint {
                                                    7 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s#%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.str_0,
                                                            (*conditional).param.num,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    8 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s::%s#%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.method.class,
                                                            (*conditional).param.method.name,
                                                            (*conditional).param.num,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    1 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at 0X%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.addr,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    5 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.str_0,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    4 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s::%s if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.method.class,
                                                            (*conditional).param.method.name,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    2 => {
                                                        let mut filename_1: *mut zend_string = php_addcslashes_str(
                                                            (*conditional).param.file.name,
                                                            strlen((*conditional).param.file.name),
                                                            b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                            3 as size_t,
                                                        );
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at \"%s\":%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            &raw mut (*filename_1).val as *mut ::core::ffi::c_char,
                                                            (*conditional).param.file.line,
                                                            (*conditional).code,
                                                        );
                                                        zend_string_release(filename_1 as *mut zend_string);
                                                    }
                                                    _ => {}
                                                }
                                            } else {
                                                _phpdbg_asprintf(
                                                    &raw mut new_str,
                                                    b"%sbreak if %s\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    str,
                                                    (*conditional).code,
                                                );
                                            }
                                        }
                                        13160052963503674419 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breaksymbol_t)).symbol,
                                            );
                                        }
                                        12014658793739013982 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s::%s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakmethod_t)).class_name,
                                                (*(brake as *mut phpdbg_breakmethod_t)).func_name,
                                            );
                                        }
                                        17814280482324191724 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s::%s#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakopline_t)).class_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).func_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                        }
                                        12030212966604939206 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakopline_t)).func_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                        }
                                        5991874440004123641 => {
                                            let mut filename_0: *mut zend_string = php_addcslashes_str(
                                                (*(brake as *mut phpdbg_breakopline_t)).class_name,
                                                strlen((*(brake as *mut phpdbg_breakopline_t)).class_name),
                                                b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                3 as size_t,
                                            );
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak \"%s\":#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                &raw mut (*filename_0).val as *mut ::core::ffi::c_char,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                            zend_string_release(filename_0 as *mut zend_string);
                                        }
                                        4361324402471606169 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakop_t)).name,
                                            );
                                        }
                                        _ => {
                                            let mut filename: *mut zend_string = php_addcslashes_str(
                                                (*(brake as *mut phpdbg_breakfile_t)).filename,
                                                strlen((*(brake as *mut phpdbg_breakfile_t)).filename),
                                                b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                3 as size_t,
                                            );
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak \"%s\":%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                &raw mut (*filename).val as *mut ::core::ffi::c_char,
                                                (*(brake as *mut phpdbg_breakfile_t)).line,
                                            );
                                            zend_string_release(filename as *mut zend_string);
                                        }
                                    }
                                    if *(*str).offset(0 as ::core::ffi::c_int as isize) != 0 {
                                        free(*str as *mut ::core::ffi::c_void);
                                    }
                                    *str = new_str;
                                }
                                PHPDBG_BREAK_METHOD_OPLINE => {
                                    current_block_56 = 17814280482324191724;
                                    match current_block_56 {
                                        18430512870553401988 => {
                                            let mut conditional: *mut phpdbg_breakcond_t = brake
                                                as *mut phpdbg_breakcond_t;
                                            if (*conditional).paramed {
                                                match (*conditional).param.type_0 as ::core::ffi::c_uint {
                                                    7 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s#%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.str_0,
                                                            (*conditional).param.num,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    8 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s::%s#%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.method.class,
                                                            (*conditional).param.method.name,
                                                            (*conditional).param.num,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    1 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at 0X%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.addr,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    5 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.str_0,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    4 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s::%s if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.method.class,
                                                            (*conditional).param.method.name,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    2 => {
                                                        let mut filename_1: *mut zend_string = php_addcslashes_str(
                                                            (*conditional).param.file.name,
                                                            strlen((*conditional).param.file.name),
                                                            b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                            3 as size_t,
                                                        );
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at \"%s\":%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            &raw mut (*filename_1).val as *mut ::core::ffi::c_char,
                                                            (*conditional).param.file.line,
                                                            (*conditional).code,
                                                        );
                                                        zend_string_release(filename_1 as *mut zend_string);
                                                    }
                                                    _ => {}
                                                }
                                            } else {
                                                _phpdbg_asprintf(
                                                    &raw mut new_str,
                                                    b"%sbreak if %s\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    str,
                                                    (*conditional).code,
                                                );
                                            }
                                        }
                                        13160052963503674419 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breaksymbol_t)).symbol,
                                            );
                                        }
                                        12014658793739013982 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s::%s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakmethod_t)).class_name,
                                                (*(brake as *mut phpdbg_breakmethod_t)).func_name,
                                            );
                                        }
                                        17814280482324191724 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s::%s#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakopline_t)).class_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).func_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                        }
                                        12030212966604939206 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakopline_t)).func_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                        }
                                        5991874440004123641 => {
                                            let mut filename_0: *mut zend_string = php_addcslashes_str(
                                                (*(brake as *mut phpdbg_breakopline_t)).class_name,
                                                strlen((*(brake as *mut phpdbg_breakopline_t)).class_name),
                                                b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                3 as size_t,
                                            );
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak \"%s\":#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                &raw mut (*filename_0).val as *mut ::core::ffi::c_char,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                            zend_string_release(filename_0 as *mut zend_string);
                                        }
                                        4361324402471606169 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakop_t)).name,
                                            );
                                        }
                                        _ => {
                                            let mut filename: *mut zend_string = php_addcslashes_str(
                                                (*(brake as *mut phpdbg_breakfile_t)).filename,
                                                strlen((*(brake as *mut phpdbg_breakfile_t)).filename),
                                                b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                3 as size_t,
                                            );
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak \"%s\":%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                &raw mut (*filename).val as *mut ::core::ffi::c_char,
                                                (*(brake as *mut phpdbg_breakfile_t)).line,
                                            );
                                            zend_string_release(filename as *mut zend_string);
                                        }
                                    }
                                    if *(*str).offset(0 as ::core::ffi::c_int as isize) != 0 {
                                        free(*str as *mut ::core::ffi::c_void);
                                    }
                                    *str = new_str;
                                }
                                PHPDBG_BREAK_FUNCTION_OPLINE => {
                                    current_block_56 = 12030212966604939206;
                                    match current_block_56 {
                                        18430512870553401988 => {
                                            let mut conditional: *mut phpdbg_breakcond_t = brake
                                                as *mut phpdbg_breakcond_t;
                                            if (*conditional).paramed {
                                                match (*conditional).param.type_0 as ::core::ffi::c_uint {
                                                    7 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s#%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.str_0,
                                                            (*conditional).param.num,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    8 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s::%s#%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.method.class,
                                                            (*conditional).param.method.name,
                                                            (*conditional).param.num,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    1 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at 0X%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.addr,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    5 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.str_0,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    4 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s::%s if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.method.class,
                                                            (*conditional).param.method.name,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    2 => {
                                                        let mut filename_1: *mut zend_string = php_addcslashes_str(
                                                            (*conditional).param.file.name,
                                                            strlen((*conditional).param.file.name),
                                                            b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                            3 as size_t,
                                                        );
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at \"%s\":%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            &raw mut (*filename_1).val as *mut ::core::ffi::c_char,
                                                            (*conditional).param.file.line,
                                                            (*conditional).code,
                                                        );
                                                        zend_string_release(filename_1 as *mut zend_string);
                                                    }
                                                    _ => {}
                                                }
                                            } else {
                                                _phpdbg_asprintf(
                                                    &raw mut new_str,
                                                    b"%sbreak if %s\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    str,
                                                    (*conditional).code,
                                                );
                                            }
                                        }
                                        13160052963503674419 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breaksymbol_t)).symbol,
                                            );
                                        }
                                        12014658793739013982 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s::%s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakmethod_t)).class_name,
                                                (*(brake as *mut phpdbg_breakmethod_t)).func_name,
                                            );
                                        }
                                        17814280482324191724 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s::%s#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakopline_t)).class_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).func_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                        }
                                        12030212966604939206 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakopline_t)).func_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                        }
                                        5991874440004123641 => {
                                            let mut filename_0: *mut zend_string = php_addcslashes_str(
                                                (*(brake as *mut phpdbg_breakopline_t)).class_name,
                                                strlen((*(brake as *mut phpdbg_breakopline_t)).class_name),
                                                b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                3 as size_t,
                                            );
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak \"%s\":#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                &raw mut (*filename_0).val as *mut ::core::ffi::c_char,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                            zend_string_release(filename_0 as *mut zend_string);
                                        }
                                        4361324402471606169 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakop_t)).name,
                                            );
                                        }
                                        _ => {
                                            let mut filename: *mut zend_string = php_addcslashes_str(
                                                (*(brake as *mut phpdbg_breakfile_t)).filename,
                                                strlen((*(brake as *mut phpdbg_breakfile_t)).filename),
                                                b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                3 as size_t,
                                            );
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak \"%s\":%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                &raw mut (*filename).val as *mut ::core::ffi::c_char,
                                                (*(brake as *mut phpdbg_breakfile_t)).line,
                                            );
                                            zend_string_release(filename as *mut zend_string);
                                        }
                                    }
                                    if *(*str).offset(0 as ::core::ffi::c_int as isize) != 0 {
                                        free(*str as *mut ::core::ffi::c_void);
                                    }
                                    *str = new_str;
                                }
                                PHPDBG_BREAK_FILE_OPLINE => {
                                    current_block_56 = 5991874440004123641;
                                    match current_block_56 {
                                        18430512870553401988 => {
                                            let mut conditional: *mut phpdbg_breakcond_t = brake
                                                as *mut phpdbg_breakcond_t;
                                            if (*conditional).paramed {
                                                match (*conditional).param.type_0 as ::core::ffi::c_uint {
                                                    7 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s#%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.str_0,
                                                            (*conditional).param.num,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    8 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s::%s#%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.method.class,
                                                            (*conditional).param.method.name,
                                                            (*conditional).param.num,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    1 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at 0X%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.addr,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    5 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.str_0,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    4 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s::%s if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.method.class,
                                                            (*conditional).param.method.name,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    2 => {
                                                        let mut filename_1: *mut zend_string = php_addcslashes_str(
                                                            (*conditional).param.file.name,
                                                            strlen((*conditional).param.file.name),
                                                            b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                            3 as size_t,
                                                        );
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at \"%s\":%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            &raw mut (*filename_1).val as *mut ::core::ffi::c_char,
                                                            (*conditional).param.file.line,
                                                            (*conditional).code,
                                                        );
                                                        zend_string_release(filename_1 as *mut zend_string);
                                                    }
                                                    _ => {}
                                                }
                                            } else {
                                                _phpdbg_asprintf(
                                                    &raw mut new_str,
                                                    b"%sbreak if %s\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    str,
                                                    (*conditional).code,
                                                );
                                            }
                                        }
                                        13160052963503674419 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breaksymbol_t)).symbol,
                                            );
                                        }
                                        12014658793739013982 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s::%s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakmethod_t)).class_name,
                                                (*(brake as *mut phpdbg_breakmethod_t)).func_name,
                                            );
                                        }
                                        17814280482324191724 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s::%s#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakopline_t)).class_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).func_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                        }
                                        12030212966604939206 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakopline_t)).func_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                        }
                                        5991874440004123641 => {
                                            let mut filename_0: *mut zend_string = php_addcslashes_str(
                                                (*(brake as *mut phpdbg_breakopline_t)).class_name,
                                                strlen((*(brake as *mut phpdbg_breakopline_t)).class_name),
                                                b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                3 as size_t,
                                            );
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak \"%s\":#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                &raw mut (*filename_0).val as *mut ::core::ffi::c_char,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                            zend_string_release(filename_0 as *mut zend_string);
                                        }
                                        4361324402471606169 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakop_t)).name,
                                            );
                                        }
                                        _ => {
                                            let mut filename: *mut zend_string = php_addcslashes_str(
                                                (*(brake as *mut phpdbg_breakfile_t)).filename,
                                                strlen((*(brake as *mut phpdbg_breakfile_t)).filename),
                                                b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                3 as size_t,
                                            );
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak \"%s\":%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                &raw mut (*filename).val as *mut ::core::ffi::c_char,
                                                (*(brake as *mut phpdbg_breakfile_t)).line,
                                            );
                                            zend_string_release(filename as *mut zend_string);
                                        }
                                    }
                                    if *(*str).offset(0 as ::core::ffi::c_int as isize) != 0 {
                                        free(*str as *mut ::core::ffi::c_void);
                                    }
                                    *str = new_str;
                                }
                                PHPDBG_BREAK_OPCODE => {
                                    current_block_56 = 4361324402471606169;
                                    match current_block_56 {
                                        18430512870553401988 => {
                                            let mut conditional: *mut phpdbg_breakcond_t = brake
                                                as *mut phpdbg_breakcond_t;
                                            if (*conditional).paramed {
                                                match (*conditional).param.type_0 as ::core::ffi::c_uint {
                                                    7 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s#%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.str_0,
                                                            (*conditional).param.num,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    8 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s::%s#%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.method.class,
                                                            (*conditional).param.method.name,
                                                            (*conditional).param.num,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    1 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at 0X%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.addr,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    5 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.str_0,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    4 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s::%s if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.method.class,
                                                            (*conditional).param.method.name,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    2 => {
                                                        let mut filename_1: *mut zend_string = php_addcslashes_str(
                                                            (*conditional).param.file.name,
                                                            strlen((*conditional).param.file.name),
                                                            b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                            3 as size_t,
                                                        );
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at \"%s\":%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            &raw mut (*filename_1).val as *mut ::core::ffi::c_char,
                                                            (*conditional).param.file.line,
                                                            (*conditional).code,
                                                        );
                                                        zend_string_release(filename_1 as *mut zend_string);
                                                    }
                                                    _ => {}
                                                }
                                            } else {
                                                _phpdbg_asprintf(
                                                    &raw mut new_str,
                                                    b"%sbreak if %s\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    str,
                                                    (*conditional).code,
                                                );
                                            }
                                        }
                                        13160052963503674419 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breaksymbol_t)).symbol,
                                            );
                                        }
                                        12014658793739013982 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s::%s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakmethod_t)).class_name,
                                                (*(brake as *mut phpdbg_breakmethod_t)).func_name,
                                            );
                                        }
                                        17814280482324191724 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s::%s#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakopline_t)).class_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).func_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                        }
                                        12030212966604939206 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakopline_t)).func_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                        }
                                        5991874440004123641 => {
                                            let mut filename_0: *mut zend_string = php_addcslashes_str(
                                                (*(brake as *mut phpdbg_breakopline_t)).class_name,
                                                strlen((*(brake as *mut phpdbg_breakopline_t)).class_name),
                                                b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                3 as size_t,
                                            );
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak \"%s\":#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                &raw mut (*filename_0).val as *mut ::core::ffi::c_char,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                            zend_string_release(filename_0 as *mut zend_string);
                                        }
                                        4361324402471606169 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakop_t)).name,
                                            );
                                        }
                                        _ => {
                                            let mut filename: *mut zend_string = php_addcslashes_str(
                                                (*(brake as *mut phpdbg_breakfile_t)).filename,
                                                strlen((*(brake as *mut phpdbg_breakfile_t)).filename),
                                                b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                3 as size_t,
                                            );
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak \"%s\":%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                &raw mut (*filename).val as *mut ::core::ffi::c_char,
                                                (*(brake as *mut phpdbg_breakfile_t)).line,
                                            );
                                            zend_string_release(filename as *mut zend_string);
                                        }
                                    }
                                    if *(*str).offset(0 as ::core::ffi::c_int as isize) != 0 {
                                        free(*str as *mut ::core::ffi::c_void);
                                    }
                                    *str = new_str;
                                }
                                PHPDBG_BREAK_COND => {
                                    current_block_56 = 18430512870553401988;
                                    match current_block_56 {
                                        18430512870553401988 => {
                                            let mut conditional: *mut phpdbg_breakcond_t = brake
                                                as *mut phpdbg_breakcond_t;
                                            if (*conditional).paramed {
                                                match (*conditional).param.type_0 as ::core::ffi::c_uint {
                                                    7 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s#%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.str_0,
                                                            (*conditional).param.num,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    8 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s::%s#%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.method.class,
                                                            (*conditional).param.method.name,
                                                            (*conditional).param.num,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    1 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at 0X%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.addr,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    5 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.str_0,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    4 => {
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at %s::%s if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            (*conditional).param.method.class,
                                                            (*conditional).param.method.name,
                                                            (*conditional).code,
                                                        );
                                                    }
                                                    2 => {
                                                        let mut filename_1: *mut zend_string = php_addcslashes_str(
                                                            (*conditional).param.file.name,
                                                            strlen((*conditional).param.file.name),
                                                            b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                            3 as size_t,
                                                        );
                                                        _phpdbg_asprintf(
                                                            &raw mut new_str,
                                                            b"%sbreak at \"%s\":%lu if %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *str,
                                                            &raw mut (*filename_1).val as *mut ::core::ffi::c_char,
                                                            (*conditional).param.file.line,
                                                            (*conditional).code,
                                                        );
                                                        zend_string_release(filename_1 as *mut zend_string);
                                                    }
                                                    _ => {}
                                                }
                                            } else {
                                                _phpdbg_asprintf(
                                                    &raw mut new_str,
                                                    b"%sbreak if %s\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    str,
                                                    (*conditional).code,
                                                );
                                            }
                                        }
                                        13160052963503674419 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breaksymbol_t)).symbol,
                                            );
                                        }
                                        12014658793739013982 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s::%s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakmethod_t)).class_name,
                                                (*(brake as *mut phpdbg_breakmethod_t)).func_name,
                                            );
                                        }
                                        17814280482324191724 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s::%s#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakopline_t)).class_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).func_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                        }
                                        12030212966604939206 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakopline_t)).func_name,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                        }
                                        5991874440004123641 => {
                                            let mut filename_0: *mut zend_string = php_addcslashes_str(
                                                (*(brake as *mut phpdbg_breakopline_t)).class_name,
                                                strlen((*(brake as *mut phpdbg_breakopline_t)).class_name),
                                                b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                3 as size_t,
                                            );
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak \"%s\":#%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                &raw mut (*filename_0).val as *mut ::core::ffi::c_char,
                                                (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                                            );
                                            zend_string_release(filename_0 as *mut zend_string);
                                        }
                                        4361324402471606169 => {
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak %s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                (*(brake as *mut phpdbg_breakop_t)).name,
                                            );
                                        }
                                        _ => {
                                            let mut filename: *mut zend_string = php_addcslashes_str(
                                                (*(brake as *mut phpdbg_breakfile_t)).filename,
                                                strlen((*(brake as *mut phpdbg_breakfile_t)).filename),
                                                b"\\\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                3 as size_t,
                                            );
                                            _phpdbg_asprintf(
                                                &raw mut new_str,
                                                b"%sbreak \"%s\":%lu\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *str,
                                                &raw mut (*filename).val as *mut ::core::ffi::c_char,
                                                (*(brake as *mut phpdbg_breakfile_t)).line,
                                            );
                                            zend_string_release(filename as *mut zend_string);
                                        }
                                    }
                                    if *(*str).offset(0 as ::core::ffi::c_int as isize) != 0 {
                                        free(*str as *mut ::core::ffi::c_void);
                                    }
                                    *str = new_str;
                                }
                                _ => {}
                            }
                        }
                    }
                    _z_0 = (_z_0 as *mut ::core::ffi::c_char).offset(_size_0 as isize)
                        as *mut zval;
                    _count_0 = _count_0.wrapping_sub(1);
                }
            }
            _count = _count.wrapping_sub(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*str).is_null()) && *(*str).offset(0 as ::core::ffi::c_int as isize) == 0 {
        *str = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_set_breakpoint_file(
    mut path: *const ::core::ffi::c_char,
    mut path_len: size_t,
    mut line_num: zend_ulong,
) {
    let mut ssb: php_stream_statbuf = _php_stream_statbuf {
        sb: stat {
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
        },
    };
    let mut realpath: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut original_path: *const ::core::ffi::c_char = path;
    let mut pending: bool = 0 as ::core::ffi::c_int != 0;
    let mut path_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut broken: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut file_breaks: *mut HashTable = (&raw mut phpdbg_globals.bp as *mut HashTable)
        .offset(PHPDBG_BREAK_FILE as isize) as *mut HashTable;
    let mut new_break: phpdbg_breakfile_t = _phpdbg_breakfile_t {
        id: 0,
        type_0: 0,
        hits: 0,
        disabled: false,
        filename: ::core::ptr::null::<::core::ffi::c_char>(),
        line: 0,
    };
    if php_zend_type_core::value_is_zero(path_len) {
        if !tsrm_realpath(path, &raw mut realpath as *mut ::core::ffi::c_char).is_null()
        {
            path = &raw mut realpath as *mut ::core::ffi::c_char;
        }
    }
    path_len = strlen(path);
    if !zend_hash_str_exists(&raw mut phpdbg_globals.file_sources, path, path_len) {
        if _php_stream_stat_path(
            path,
            0 as ::core::ffi::c_int,
            &raw mut ssb,
            ::core::ptr::null_mut::<php_stream_context>(),
        ) == FAILURE as ::core::ffi::c_int
        {
            if *original_path.offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int == '/' as i32
            {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Cannot stat %s, it does not exist\0" as *const u8
                        as *const ::core::ffi::c_char,
                    original_path,
                );
                return;
            }
            file_breaks = (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_FILE_PENDING as isize) as *mut HashTable;
            path = original_path;
            path_len = strlen(path);
            pending = 1 as ::core::ffi::c_int != 0;
        } else if ssb.sb.st_mode & (S_IFREG | S_IFLNK) as __mode_t == 0 {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Cannot set breakpoint in %s, it is not a regular file\0" as *const u8
                    as *const ::core::ffi::c_char,
                path,
            );
            return;
        }
    }
    path_str = zend_string_init(path, path_len, 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
    broken = zend_hash_find_ptr(file_breaks, path_str as *mut zend_string)
        as *mut HashTable;
    if php_zend_type_core::ptr_is_absent(broken.is_null()) {
        let mut breaks: HashTable = _zend_array {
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
        };
        _zend_hash_init(
            &raw mut breaks,
            8 as uint32_t,
            Some(phpdbg_file_breaks_dtor as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
        broken = zend_hash_add_mem(
            file_breaks,
            path_str as *mut zend_string,
            &raw mut breaks as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<HashTable>() as size_t,
        ) as *mut HashTable;
    }
    if !zend_hash_index_exists(broken, line_num) {
        memset(
            &raw mut new_break as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<phpdbg_breakfile_t>() as size_t,
        );
        let fresh0 = phpdbg_globals.bp_count;
        phpdbg_globals.bp_count = phpdbg_globals.bp_count + 1;
        new_break.id = fresh0;
        new_break.type_0 = 0 as uint8_t;
        new_break.disabled = 0 as ::core::ffi::c_int != 0;
        new_break.hits = 0 as zend_ulong;
        new_break.filename = _estrndup(path, path_len);
        new_break.line = line_num;
        zend_hash_index_update_mem(
            broken,
            line_num,
            &raw mut new_break as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<phpdbg_breakfile_t>() as size_t,
        );
        _phpdbg_break_mapping(new_break.id, broken);
        if pending {
            let mut file: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut __ht: *const HashTable = &raw mut phpdbg_globals.file_sources;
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
                    file = (*_p).key as *mut zend_string;
                    let mut fileht: *mut HashTable = ::core::ptr::null_mut::<
                        HashTable,
                    >();
                    fileht = phpdbg_resolve_pending_file_break_ex(
                        &raw mut (*file).val as *mut ::core::ffi::c_char,
                        (*file).len as uint32_t,
                        path_str,
                        broken,
                    );
                    pending = php_zend_type_core::ptr_is_absent(fileht.is_null());
                    if !pending {
                        new_break = *(zend_hash_index_find_ptr(fileht, line_num)
                            as *mut phpdbg_breakfile_t);
                        break;
                    }
                }
                _p = _p.offset(1);
            }
        }
        if pending {
            phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
                | PHPDBG_HAS_PENDING_FILE_BP) as uint64_t;
            phpdbg_print(
                P_NOTICE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Pending breakpoint #%d added at %s:%lu\0" as *const u8
                    as *const ::core::ffi::c_char,
                new_break.id,
                new_break.filename,
                new_break.line,
            );
        } else {
            phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
                | PHPDBG_HAS_FILE_BP) as uint64_t;
            phpdbg_print(
                P_NOTICE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Breakpoint #%d added at %s:%lu\0" as *const u8
                    as *const ::core::ffi::c_char,
                new_break.id,
                new_break.filename,
                new_break.line,
            );
        }
    } else {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Breakpoint at %s:%lu exists\0" as *const u8 as *const ::core::ffi::c_char,
            path,
            line_num,
        );
    }
    zend_string_release(path_str as *mut zend_string);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_resolve_pending_file_break_ex(
    mut file: *const ::core::ffi::c_char,
    mut filelen: uint32_t,
    mut cur: *mut zend_string,
    mut fileht: *mut HashTable,
) -> *mut HashTable {
    if ((*cur).len < filelen as size_t
        && (*file
            .offset(
                (filelen as size_t).wrapping_sub((*cur).len).wrapping_sub(1 as size_t)
                    as isize,
            ) as ::core::ffi::c_int == '/' as i32 || php_zend_type_core::value_is_nonzero(WIN32_PATH_CHECK))
        || filelen as size_t == (*cur).len)
        && memcmp(
            file.offset(filelen as isize).offset(-((*cur).len as isize))
                as *const ::core::ffi::c_void,
            &raw mut (*cur).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            (*cur).len,
        ) == 0
    {
        let mut brake: *mut phpdbg_breakfile_t = ::core::ptr::null_mut::<
            phpdbg_breakfile_t,
        >();
        let mut new_brake: phpdbg_breakfile_t = _phpdbg_breakfile_t {
            id: 0,
            type_0: 0,
            hits: 0,
            disabled: false,
            filename: ::core::ptr::null::<::core::ffi::c_char>(),
            line: 0,
        };
        let mut master: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
        phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
            | PHPDBG_HAS_FILE_BP) as uint64_t;
        master = zend_hash_str_find_ptr(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_FILE as isize) as *mut HashTable,
            file,
            filelen as size_t,
        ) as *mut HashTable;
        if php_zend_type_core::ptr_is_absent(master.is_null()) {
            let mut new_ht: HashTable = _zend_array {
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
            };
            _zend_hash_init(
                &raw mut new_ht,
                8 as uint32_t,
                Some(phpdbg_file_breaks_dtor as unsafe extern "C" fn(*mut zval) -> ()),
                0 as ::core::ffi::c_int != 0,
            );
            master = zend_hash_str_add_mem(
                (&raw mut phpdbg_globals.bp as *mut HashTable)
                    .offset(PHPDBG_BREAK_FILE as isize) as *mut HashTable,
                file,
                filelen as size_t,
                &raw mut new_ht as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<HashTable>() as size_t,
            ) as *mut HashTable;
        }
        let mut __ht: *const HashTable = fileht;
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
                brake = (*_z).value.ptr as *mut phpdbg_breakfile_t;
                new_brake = *brake;
                new_brake.filename = _estrndup(file, filelen as size_t);
                zend_hash_index_del(
                    (&raw mut phpdbg_globals.bp as *mut HashTable)
                        .offset(PHPDBG_BREAK_MAP as isize) as *mut HashTable,
                    (*brake).id as zend_ulong,
                );
                if !zend_hash_index_add_mem(
                        master,
                        (*brake).line,
                        &raw mut new_brake as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<phpdbg_breakfile_t>() as size_t,
                    )
                    .is_null()
                {
                    _phpdbg_break_mapping((*brake).id, master);
                }
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
        zend_hash_del(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_FILE_PENDING as isize) as *mut HashTable,
            cur as *mut zend_string,
        );
        if zend_hash_num_elements(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_FILE_PENDING as isize) as *mut HashTable,
        ) == 0
        {
            phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
                & !PHPDBG_HAS_PENDING_FILE_BP) as uint64_t;
        }
        return master;
    }
    return ::core::ptr::null_mut::<HashTable>();
}
pub const WIN32_PATH_CHECK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn phpdbg_resolve_pending_file_break(
    mut file: *const ::core::ffi::c_char,
) {
    let mut fileht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut filelen: uint32_t = strlen(file) as uint32_t;
    let mut cur: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut __ht: *const HashTable = (&raw mut phpdbg_globals.bp as *mut HashTable)
        .offset(1 as ::core::ffi::c_int as isize) as *mut HashTable;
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
            cur = (*_p).key as *mut zend_string;
            fileht = (*_z).value.ptr as *mut HashTable;
            phpdbg_resolve_pending_file_break_ex(file, filelen, cur, fileht);
        }
        _p = _p.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_set_breakpoint_symbol(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
) {
    let mut lcname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if *name as ::core::ffi::c_int == '\\' as i32 {
        name = name.offset(1);
        name_len = name_len.wrapping_sub(1);
    }
    lcname = zend_str_tolower_dup(name, name_len);
    if !zend_hash_str_exists(
        (&raw mut phpdbg_globals.bp as *mut HashTable).offset(PHPDBG_BREAK_SYM as isize)
            as *mut HashTable,
        name,
        name_len,
    ) {
        let mut new_break: phpdbg_breaksymbol_t = _phpdbg_breaksymbol_t {
            id: 0,
            type_0: 0,
            hits: 0,
            disabled: false,
            symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        };
        phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
            | PHPDBG_HAS_SYM_BP) as uint64_t;
        memset(
            &raw mut new_break as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<phpdbg_breaksymbol_t>() as size_t,
        );
        let fresh1 = phpdbg_globals.bp_count;
        phpdbg_globals.bp_count = phpdbg_globals.bp_count + 1;
        new_break.id = fresh1;
        new_break.type_0 = 2 as uint8_t;
        new_break.disabled = 0 as ::core::ffi::c_int != 0;
        new_break.hits = 0 as zend_ulong;
        new_break.symbol = _estrndup(name, name_len);
        zend_hash_str_update_mem(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_SYM as isize) as *mut HashTable,
            lcname,
            name_len,
            &raw mut new_break as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<phpdbg_breaksymbol_t>() as size_t,
        );
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Breakpoint #%d added at %s\0" as *const u8 as *const ::core::ffi::c_char,
            new_break.id,
            new_break.symbol,
        );
        _phpdbg_break_mapping(
            new_break.id,
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(2 as ::core::ffi::c_int as isize) as *mut HashTable,
        );
    } else {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Breakpoint exists at %s\0" as *const u8 as *const ::core::ffi::c_char,
            name,
        );
    }
    _efree(lcname as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_set_breakpoint_method(
    mut class_name: *const ::core::ffi::c_char,
    mut func_name: *const ::core::ffi::c_char,
) {
    let mut class_breaks: HashTable = _zend_array {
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
    };
    let mut class_table: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut class_len: size_t = strlen(class_name);
    let mut func_len: size_t = strlen(func_name);
    let mut func_lcname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut class_lcname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if *class_name as ::core::ffi::c_int == '\\' as i32 {
        class_name = class_name.offset(1);
        class_len = class_len.wrapping_sub(1);
    }
    func_lcname = zend_str_tolower_dup(func_name, func_len);
    class_lcname = zend_str_tolower_dup(class_name, class_len);
    class_table = zend_hash_str_find_ptr(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_METHOD as isize) as *mut HashTable,
        class_lcname,
        class_len,
    ) as *mut HashTable;
    if php_zend_type_core::ptr_is_absent(class_table.is_null()) {
        _zend_hash_init(
            &raw mut class_breaks,
            8 as uint32_t,
            Some(phpdbg_class_breaks_dtor as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
        class_table = zend_hash_str_update_mem(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_METHOD as isize) as *mut HashTable,
            class_lcname,
            class_len,
            &raw mut class_breaks as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<HashTable>() as size_t,
        ) as *mut HashTable;
    }
    if !zend_hash_str_exists(class_table, func_lcname, func_len) {
        let mut new_break: phpdbg_breakmethod_t = _phpdbg_breakmethod_t {
            id: 0,
            type_0: 0,
            hits: 0,
            disabled: false,
            class_name: ::core::ptr::null::<::core::ffi::c_char>(),
            class_len: 0,
            func_name: ::core::ptr::null::<::core::ffi::c_char>(),
            func_len: 0,
        };
        phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
            | PHPDBG_HAS_METHOD_BP) as uint64_t;
        memset(
            &raw mut new_break as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<phpdbg_breakmethod_t>() as size_t,
        );
        let fresh2 = phpdbg_globals.bp_count;
        phpdbg_globals.bp_count = phpdbg_globals.bp_count + 1;
        new_break.id = fresh2;
        new_break.type_0 = 4 as uint8_t;
        new_break.disabled = 0 as ::core::ffi::c_int != 0;
        new_break.hits = 0 as zend_ulong;
        new_break.class_name = _estrndup(class_name, class_len);
        new_break.class_len = class_len;
        new_break.func_name = _estrndup(func_name, func_len);
        new_break.func_len = func_len;
        zend_hash_str_update_mem(
            class_table,
            func_lcname,
            func_len,
            &raw mut new_break as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<phpdbg_breakmethod_t>() as size_t,
        );
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Breakpoint #%d added at %s::%s\0" as *const u8
                as *const ::core::ffi::c_char,
            new_break.id,
            class_name,
            func_name,
        );
        _phpdbg_break_mapping(new_break.id, class_table);
    } else {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Breakpoint exists at %s::%s\0" as *const u8 as *const ::core::ffi::c_char,
            class_name,
            func_name,
        );
    }
    _efree(func_lcname as *mut ::core::ffi::c_void);
    _efree(class_lcname as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_set_breakpoint_opline(mut opline: zend_ulong) {
    if !zend_hash_index_exists(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_OPLINE as isize) as *mut HashTable,
        opline,
    ) {
        let mut new_break: phpdbg_breakline_t = _phpdbg_breakline_t {
            id: 0,
            type_0: 0,
            hits: 0,
            disabled: false,
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            opline: 0,
            base: ::core::ptr::null_mut::<phpdbg_breakopline_t>(),
        };
        phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
            | PHPDBG_HAS_OPLINE_BP) as uint64_t;
        memset(
            &raw mut new_break as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<phpdbg_breakline_t>() as size_t,
        );
        let fresh4 = phpdbg_globals.bp_count;
        phpdbg_globals.bp_count = phpdbg_globals.bp_count + 1;
        new_break.id = fresh4;
        new_break.type_0 = 3 as uint8_t;
        new_break.disabled = 0 as ::core::ffi::c_int != 0;
        new_break.hits = 0 as zend_ulong;
        new_break.name = ::core::ptr::null::<::core::ffi::c_char>();
        new_break.opline = opline;
        new_break.base = ::core::ptr::null_mut::<phpdbg_breakopline_t>();
        zend_hash_index_update_mem(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_OPLINE as isize) as *mut HashTable,
            opline,
            &raw mut new_break as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<phpdbg_breakline_t>() as size_t,
        );
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Breakpoint #%d added at #%lu\0" as *const u8 as *const ::core::ffi::c_char,
            new_break.id,
            new_break.opline,
        );
        _phpdbg_break_mapping(
            new_break.id,
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(3 as ::core::ffi::c_int as isize) as *mut HashTable,
        );
    } else {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Breakpoint exists at #%lu\0" as *const u8 as *const ::core::ffi::c_char,
            opline,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_resolve_op_array_break(
    mut brake: *mut phpdbg_breakopline_t,
    mut op_array: *mut zend_op_array,
) -> ::core::ffi::c_int {
    let mut opline_break: phpdbg_breakline_t = _phpdbg_breakline_t {
        id: 0,
        type_0: 0,
        hits: 0,
        disabled: false,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        opline: 0,
        base: ::core::ptr::null_mut::<phpdbg_breakopline_t>(),
    };
    if (*op_array).last as zend_ulong <= (*brake).opline_num {
        if php_zend_type_core::ptr_is_absent((*brake).class_name.is_null()) {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"There are only %d oplines in function %s (breaking at opline %lu impossible)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*op_array).last,
                (*brake).func_name,
                (*brake).opline_num,
            );
        } else if php_zend_type_core::ptr_is_absent((*brake).func_name.is_null()) {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"There are only %d oplines in file %s (breaking at opline %lu impossible)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*op_array).last,
                (*brake).class_name,
                (*brake).opline_num,
            );
        } else {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"There are only %d oplines in method %s::%s (breaking at opline %lu impossible)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*op_array).last,
                (*brake).class_name,
                (*brake).func_name,
                (*brake).opline_num,
            );
        }
        return FAILURE as ::core::ffi::c_int;
    }
    opline_break.disabled = 0 as ::core::ffi::c_int != 0;
    opline_break.hits = 0 as zend_ulong;
    opline_break.id = (*brake).id;
    (*brake).opline = (*op_array).opcodes.offset((*brake).opline_num as isize)
        as zend_ulong;
    opline_break.opline = (*brake).opline;
    opline_break.name = ::core::ptr::null::<::core::ffi::c_char>();
    opline_break.base = brake;
    if php_zend_type_core::ptr_is_present((*op_array).scope.is_null()) {
        opline_break.type_0 = PHPDBG_BREAK_METHOD_OPLINE as uint8_t;
    } else if php_zend_type_core::ptr_is_present((*op_array).function_name.is_null()) {
        opline_break.type_0 = PHPDBG_BREAK_FUNCTION_OPLINE as uint8_t;
    } else {
        opline_break.type_0 = PHPDBG_BREAK_FILE_OPLINE as uint8_t;
    }
    phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
        | PHPDBG_HAS_OPLINE_BP) as uint64_t;
    zend_hash_index_update_mem(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_OPLINE as isize) as *mut HashTable,
        opline_break.opline,
        &raw mut opline_break as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phpdbg_breakline_t>() as size_t,
    );
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_resolve_op_array_breaks(
    mut op_array: *mut zend_op_array,
) {
    let mut func_table: *mut HashTable = (&raw mut phpdbg_globals.bp as *mut HashTable)
        .offset(PHPDBG_BREAK_FUNCTION_OPLINE as isize) as *mut HashTable;
    let mut oplines_table: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut brake: *mut phpdbg_breakopline_t = ::core::ptr::null_mut::<
        phpdbg_breakopline_t,
    >();
    if php_zend_type_core::ptr_is_present((*op_array).scope.is_null())
        && {
            func_table = zend_hash_find_ptr(
                (&raw mut phpdbg_globals.bp as *mut HashTable)
                    .offset(PHPDBG_BREAK_METHOD_OPLINE as isize) as *mut HashTable,
                (*(*op_array).scope).name as *mut zend_string,
            ) as *mut HashTable;
            php_zend_type_core::ptr_is_absent(func_table.is_null())
        }
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent((*op_array).function_name.is_null()) {
        oplines_table = zend_hash_find_ptr(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_FILE_OPLINE as isize) as *mut HashTable,
            (*op_array).filename as *mut zend_string,
        ) as *mut HashTable;
        if php_zend_type_core::ptr_is_absent(oplines_table.is_null()) {
            return;
        }
    } else if php_zend_type_core::ptr_is_absent((*op_array).function_name.is_null())
        || {
            oplines_table = zend_hash_find_ptr(
                func_table,
                (*op_array).function_name as *mut zend_string,
            ) as *mut HashTable;
            php_zend_type_core::ptr_is_absent(oplines_table.is_null())
        }
    {
        return
    }
    let mut __ht: *const HashTable = oplines_table;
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
            brake = (*_z).value.ptr as *mut phpdbg_breakopline_t;
            if phpdbg_resolve_op_array_break(brake, op_array)
                == SUCCESS as ::core::ffi::c_int
            {
                let mut opline_break: *mut phpdbg_breakline_t = ::core::ptr::null_mut::<
                    phpdbg_breakline_t,
                >();
                zend_hash_internal_pointer_end(
                    (&raw mut phpdbg_globals.bp as *mut HashTable)
                        .offset(PHPDBG_BREAK_OPLINE as isize) as *mut HashTable,
                );
                opline_break = zend_hash_get_current_data_ptr_ex(
                    (&raw mut phpdbg_globals.bp as *mut HashTable)
                        .offset(3 as ::core::ffi::c_int as isize) as *mut HashTable,
                    &raw mut (*(&raw mut phpdbg_globals.bp as *mut HashTable)
                        .offset(3 as ::core::ffi::c_int as isize))
                        .nInternalPointer,
                ) as *mut phpdbg_breakline_t;
                phpdbg_print(
                    P_NOTICE as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Breakpoint #%d resolved at %s%s%s#%lu (opline #%lu)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*opline_break).id,
                    if php_zend_type_core::ptr_is_present((*brake).class_name.is_null()) {
                        (*brake).class_name
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if php_zend_type_core::ptr_is_present((*brake).class_name.is_null()) && php_zend_type_core::ptr_is_present((*brake).func_name.is_null()) {
                        b"::\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if php_zend_type_core::ptr_is_present((*brake).func_name.is_null()) {
                        (*brake).func_name
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    (*brake).opline_num,
                    (*opline_break).opline,
                );
            }
        }
        _p = _p.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_resolve_opline_break(
    mut new_break: *mut phpdbg_breakopline_t,
) -> ::core::ffi::c_int {
    let mut func_table: *mut HashTable = executor_globals.function_table;
    let mut func: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    if php_zend_type_core::ptr_is_absent((*new_break).func_name.is_null()) {
        if php_zend_type_core::ptr_is_absent(executor_globals.current_execute_data.is_null()) {
            if php_zend_type_core::ptr_is_present(phpdbg_globals.ops.is_null())
                && memcmp(
                    (*phpdbg_globals.ops).filename as *const ::core::ffi::c_void,
                    (*new_break).class_name as *const ::core::ffi::c_void,
                    (*new_break).class_len,
                ) == 0
            {
                if phpdbg_resolve_op_array_break(new_break, phpdbg_globals.ops)
                    == SUCCESS as ::core::ffi::c_int
                {
                    return SUCCESS as ::core::ffi::c_int
                } else {
                    return 2 as ::core::ffi::c_int
                }
            }
            return FAILURE as ::core::ffi::c_int;
        } else {
            let mut execute_data: *mut zend_execute_data = executor_globals
                .current_execute_data as *mut zend_execute_data;
            loop {
                if (*(*execute_data).func).common.type_0 as ::core::ffi::c_int
                    != ZEND_INTERNAL_FUNCTION
                {
                    let mut op_array: *mut zend_op_array = &raw mut (*(*execute_data)
                        .func)
                        .op_array;
                    if php_zend_type_core::ptr_is_absent((*op_array).function_name.is_null()) && php_zend_type_core::ptr_is_absent((*op_array).scope.is_null())
                        && (*new_break).class_len == (*(*op_array).filename).len
                        && memcmp(
                            &raw mut (*(*op_array).filename).val
                                as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                            (*new_break).class_name as *const ::core::ffi::c_void,
                            (*new_break).class_len,
                        ) == 0
                    {
                        if phpdbg_resolve_op_array_break(new_break, op_array)
                            == SUCCESS as ::core::ffi::c_int
                        {
                            return SUCCESS as ::core::ffi::c_int
                        } else {
                            return 2 as ::core::ffi::c_int
                        }
                    }
                }
                execute_data = (*execute_data).prev_execute_data;
                if php_zend_type_core::ptr_is_absent(execute_data.is_null()) {
                    break;
                }
            }
            return FAILURE as ::core::ffi::c_int;
        }
    }
    if php_zend_type_core::ptr_is_present((*new_break).class_name.is_null()) {
        let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
        ce = zend_hash_str_find_ptr_lc(
            executor_globals.class_table,
            (*new_break).class_name,
            (*new_break).class_len,
        ) as *mut zend_class_entry;
        if php_zend_type_core::ptr_is_absent(ce.is_null()) {
            return FAILURE as ::core::ffi::c_int;
        }
        func_table = &raw mut (*ce).function_table;
    }
    func = zend_hash_str_find_ptr_lc(
        func_table,
        (*new_break).func_name,
        (*new_break).func_len,
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_absent(func.is_null()) {
        if php_zend_type_core::ptr_is_present((*new_break).class_name.is_null()) && php_zend_type_core::ptr_is_present((*new_break).func_name.is_null()) {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Method %s doesn't exist in class %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*new_break).func_name,
                (*new_break).class_name,
            );
            return 2 as ::core::ffi::c_int;
        }
        return FAILURE as ::core::ffi::c_int;
    }
    if (*func).type_0 as ::core::ffi::c_int != ZEND_USER_FUNCTION {
        if php_zend_type_core::ptr_is_absent((*new_break).class_name.is_null()) {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"%s is not a user defined function, no oplines exist\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*new_break).func_name,
            );
        } else {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"%s::%s is not a user defined method, no oplines exist\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*new_break).class_name,
                (*new_break).func_name,
            );
        }
        return 2 as ::core::ffi::c_int;
    }
    if phpdbg_resolve_op_array_break(new_break, &raw mut (*func).op_array)
        == FAILURE as ::core::ffi::c_int
    {
        return 2 as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_set_breakpoint_method_opline(
    mut class: *const ::core::ffi::c_char,
    mut method: *const ::core::ffi::c_char,
    mut opline: zend_ulong,
) {
    let mut new_break: phpdbg_breakopline_t = _phpdbg_breakopline_t {
        id: 0,
        type_0: 0,
        hits: 0,
        disabled: false,
        func_name: ::core::ptr::null::<::core::ffi::c_char>(),
        func_len: 0,
        class_name: ::core::ptr::null::<::core::ffi::c_char>(),
        class_len: 0,
        opline_num: 0,
        opline: 0,
    };
    let mut class_breaks: HashTable = _zend_array {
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
    };
    let mut class_table: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut method_breaks: HashTable = _zend_array {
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
    };
    let mut method_table: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    memset(
        &raw mut new_break as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<phpdbg_breakopline_t>() as size_t,
    );
    let fresh6 = phpdbg_globals.bp_count;
    phpdbg_globals.bp_count = phpdbg_globals.bp_count + 1;
    new_break.id = fresh6;
    new_break.type_0 = 8 as uint8_t;
    new_break.disabled = 0 as ::core::ffi::c_int != 0;
    new_break.hits = 0 as zend_ulong;
    new_break.func_len = strlen(method);
    new_break.func_name = _estrndup(method, new_break.func_len);
    new_break.class_len = strlen(class);
    new_break.class_name = _estrndup(class, new_break.class_len);
    new_break.opline_num = opline;
    new_break.opline = 0 as zend_ulong;
    match phpdbg_resolve_opline_break(&raw mut new_break) {
        -1 => {
            phpdbg_print(
                P_NOTICE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Pending breakpoint #%d at %s::%s#%lu\0" as *const u8
                    as *const ::core::ffi::c_char,
                new_break.id,
                new_break.class_name,
                new_break.func_name,
                opline,
            );
        }
        0 => {
            phpdbg_print(
                P_NOTICE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Breakpoint #%d added at %s::%s#%lu\0" as *const u8
                    as *const ::core::ffi::c_char,
                new_break.id,
                new_break.class_name,
                new_break.func_name,
                opline,
            );
        }
        2 => return,
        _ => {}
    }
    class_table = zend_hash_str_find_ptr(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_METHOD_OPLINE as isize) as *mut HashTable,
        new_break.class_name,
        new_break.class_len,
    ) as *mut HashTable;
    if php_zend_type_core::ptr_is_absent(class_table.is_null()) {
        _zend_hash_init(
            &raw mut class_breaks,
            8 as uint32_t,
            Some(
                phpdbg_opline_class_breaks_dtor as unsafe extern "C" fn(*mut zval) -> (),
            ),
            0 as ::core::ffi::c_int != 0,
        );
        class_table = zend_hash_str_update_mem(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_METHOD_OPLINE as isize) as *mut HashTable,
            new_break.class_name,
            new_break.class_len,
            &raw mut class_breaks as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<HashTable>() as size_t,
        ) as *mut HashTable;
    }
    method_table = zend_hash_str_find_ptr(
        class_table,
        new_break.func_name,
        new_break.func_len,
    ) as *mut HashTable;
    if php_zend_type_core::ptr_is_absent(method_table.is_null()) {
        _zend_hash_init(
            &raw mut method_breaks,
            8 as uint32_t,
            Some(phpdbg_opline_breaks_dtor as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
        method_table = zend_hash_str_update_mem(
            class_table,
            new_break.func_name,
            new_break.func_len,
            &raw mut method_breaks as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<HashTable>() as size_t,
        ) as *mut HashTable;
    }
    if zend_hash_index_exists(method_table, opline) {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Breakpoint already exists for %s::%s#%lu\0" as *const u8
                as *const ::core::ffi::c_char,
            new_break.class_name,
            new_break.func_name,
            opline,
        );
        _efree(
            new_break.func_name as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        );
        _efree(
            new_break.class_name as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        );
        phpdbg_globals.bp_count -= 1;
        return;
    }
    phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
        | PHPDBG_HAS_METHOD_OPLINE_BP) as uint64_t;
    _phpdbg_break_mapping(new_break.id, method_table);
    zend_hash_index_update_mem(
        method_table,
        opline,
        &raw mut new_break as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phpdbg_breakopline_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_set_breakpoint_function_opline(
    mut function: *const ::core::ffi::c_char,
    mut opline: zend_ulong,
) {
    let mut new_break: phpdbg_breakopline_t = _phpdbg_breakopline_t {
        id: 0,
        type_0: 0,
        hits: 0,
        disabled: false,
        func_name: ::core::ptr::null::<::core::ffi::c_char>(),
        func_len: 0,
        class_name: ::core::ptr::null::<::core::ffi::c_char>(),
        class_len: 0,
        opline_num: 0,
        opline: 0,
    };
    let mut func_breaks: HashTable = _zend_array {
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
    };
    let mut func_table: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    memset(
        &raw mut new_break as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<phpdbg_breakopline_t>() as size_t,
    );
    let fresh7 = phpdbg_globals.bp_count;
    phpdbg_globals.bp_count = phpdbg_globals.bp_count + 1;
    new_break.id = fresh7;
    new_break.type_0 = 7 as uint8_t;
    new_break.disabled = 0 as ::core::ffi::c_int != 0;
    new_break.hits = 0 as zend_ulong;
    new_break.func_len = strlen(function);
    new_break.func_name = _estrndup(function, new_break.func_len);
    new_break.class_len = 0 as size_t;
    new_break.class_name = ::core::ptr::null::<::core::ffi::c_char>();
    new_break.opline_num = opline;
    new_break.opline = 0 as zend_ulong;
    match phpdbg_resolve_opline_break(&raw mut new_break) {
        -1 => {
            phpdbg_print(
                P_NOTICE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Pending breakpoint #%d at %s#%lu\0" as *const u8
                    as *const ::core::ffi::c_char,
                new_break.id,
                new_break.func_name,
                opline,
            );
        }
        0 => {
            phpdbg_print(
                P_NOTICE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Breakpoint #%d added at %s#%lu\0" as *const u8
                    as *const ::core::ffi::c_char,
                new_break.id,
                new_break.func_name,
                opline,
            );
        }
        2 => return,
        _ => {}
    }
    func_table = zend_hash_str_find_ptr(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_FUNCTION_OPLINE as isize) as *mut HashTable,
        new_break.func_name,
        new_break.func_len,
    ) as *mut HashTable;
    if php_zend_type_core::ptr_is_absent(func_table.is_null()) {
        _zend_hash_init(
            &raw mut func_breaks,
            8 as uint32_t,
            Some(phpdbg_opline_breaks_dtor as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
        func_table = zend_hash_str_update_mem(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_FUNCTION_OPLINE as isize) as *mut HashTable,
            new_break.func_name,
            new_break.func_len,
            &raw mut func_breaks as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<HashTable>() as size_t,
        ) as *mut HashTable;
    }
    if zend_hash_index_exists(func_table, opline) {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Breakpoint already exists for %s#%lu\0" as *const u8
                as *const ::core::ffi::c_char,
            new_break.func_name,
            opline,
        );
        _efree(
            new_break.func_name as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        );
        phpdbg_globals.bp_count -= 1;
        return;
    }
    _phpdbg_break_mapping(new_break.id, func_table);
    phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
        | PHPDBG_HAS_FUNCTION_OPLINE_BP) as uint64_t;
    zend_hash_index_update_mem(
        func_table,
        opline,
        &raw mut new_break as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phpdbg_breakopline_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_set_breakpoint_file_opline(
    mut file: *const ::core::ffi::c_char,
    mut opline: zend_ulong,
) {
    let mut new_break: phpdbg_breakopline_t = _phpdbg_breakopline_t {
        id: 0,
        type_0: 0,
        hits: 0,
        disabled: false,
        func_name: ::core::ptr::null::<::core::ffi::c_char>(),
        func_len: 0,
        class_name: ::core::ptr::null::<::core::ffi::c_char>(),
        class_len: 0,
        opline_num: 0,
        opline: 0,
    };
    let mut file_breaks: HashTable = _zend_array {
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
    };
    let mut file_table: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    memset(
        &raw mut new_break as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<phpdbg_breakopline_t>() as size_t,
    );
    let fresh8 = phpdbg_globals.bp_count;
    phpdbg_globals.bp_count = phpdbg_globals.bp_count + 1;
    new_break.id = fresh8;
    new_break.type_0 = 9 as uint8_t;
    new_break.disabled = 0 as ::core::ffi::c_int != 0;
    new_break.hits = 0 as zend_ulong;
    new_break.func_len = 0 as size_t;
    new_break.func_name = ::core::ptr::null::<::core::ffi::c_char>();
    new_break.class_len = strlen(file);
    new_break.class_name = _estrndup(file, new_break.class_len);
    new_break.opline_num = opline;
    new_break.opline = 0 as zend_ulong;
    match phpdbg_resolve_opline_break(&raw mut new_break) {
        -1 => {
            phpdbg_print(
                P_NOTICE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Pending breakpoint #%d at %s:%lu\0" as *const u8
                    as *const ::core::ffi::c_char,
                new_break.id,
                new_break.class_name,
                opline,
            );
        }
        0 => {
            phpdbg_print(
                P_NOTICE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Breakpoint #%d added at %s:%lu\0" as *const u8
                    as *const ::core::ffi::c_char,
                new_break.id,
                new_break.class_name,
                opline,
            );
        }
        2 => return,
        _ => {}
    }
    file_table = zend_hash_str_find_ptr(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_FILE_OPLINE as isize) as *mut HashTable,
        new_break.class_name,
        new_break.class_len,
    ) as *mut HashTable;
    if php_zend_type_core::ptr_is_absent(file_table.is_null()) {
        _zend_hash_init(
            &raw mut file_breaks,
            8 as uint32_t,
            Some(phpdbg_opline_breaks_dtor as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
        file_table = zend_hash_str_update_mem(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_FILE_OPLINE as isize) as *mut HashTable,
            new_break.class_name,
            new_break.class_len,
            &raw mut file_breaks as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<HashTable>() as size_t,
        ) as *mut HashTable;
    }
    if zend_hash_index_exists(file_table, opline) {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Breakpoint already exists for %s:%lu\0" as *const u8
                as *const ::core::ffi::c_char,
            new_break.class_name,
            opline,
        );
        _efree(
            new_break.class_name as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        );
        phpdbg_globals.bp_count -= 1;
        return;
    }
    _phpdbg_break_mapping(new_break.id, file_table);
    phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
        | PHPDBG_HAS_FILE_OPLINE_BP) as uint64_t;
    zend_hash_index_update_mem(
        file_table,
        opline,
        &raw mut new_break as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phpdbg_breakopline_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_set_breakpoint_opcode(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
) {
    let mut new_break: phpdbg_breakop_t = _phpdbg_breakop_t {
        id: 0,
        type_0: 0,
        hits: 0,
        disabled: false,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        hash: 0,
    };
    let mut hash: zend_ulong = zend_hash_func(name, name_len);
    if zend_hash_index_exists(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_OPCODE as isize) as *mut HashTable,
        hash,
    ) {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Breakpoint exists for %s\0" as *const u8 as *const ::core::ffi::c_char,
            name,
        );
        return;
    }
    memset(
        &raw mut new_break as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<phpdbg_breakop_t>() as size_t,
    );
    let fresh3 = phpdbg_globals.bp_count;
    phpdbg_globals.bp_count = phpdbg_globals.bp_count + 1;
    new_break.id = fresh3;
    new_break.type_0 = 6 as uint8_t;
    new_break.disabled = 0 as ::core::ffi::c_int != 0;
    new_break.hits = 0 as zend_ulong;
    new_break.hash = hash;
    new_break.name = _estrndup(name, name_len);
    zend_hash_index_update_mem(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_OPCODE as isize) as *mut HashTable,
        hash,
        &raw mut new_break as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phpdbg_breakop_t>() as size_t,
    );
    phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
        | PHPDBG_HAS_OPCODE_BP) as uint64_t;
    phpdbg_print(
        P_NOTICE as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Breakpoint #%d added at %s\0" as *const u8 as *const ::core::ffi::c_char,
        new_break.id,
        name,
    );
    _phpdbg_break_mapping(
        new_break.id,
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(6 as ::core::ffi::c_int as isize) as *mut HashTable,
    );
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_set_breakpoint_opline_ex(
    mut opline: phpdbg_opline_ptr_t,
) {
    if !zend_hash_index_exists(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_OPLINE as isize) as *mut HashTable,
        opline as zend_ulong,
    ) {
        let mut new_break: phpdbg_breakline_t = _phpdbg_breakline_t {
            id: 0,
            type_0: 0,
            hits: 0,
            disabled: false,
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            opline: 0,
            base: ::core::ptr::null_mut::<phpdbg_breakopline_t>(),
        };
        phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
            | PHPDBG_HAS_OPLINE_BP) as uint64_t;
        memset(
            &raw mut new_break as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<phpdbg_breakline_t>() as size_t,
        );
        let fresh5 = phpdbg_globals.bp_count;
        phpdbg_globals.bp_count = phpdbg_globals.bp_count + 1;
        new_break.id = fresh5;
        new_break.type_0 = 3 as uint8_t;
        new_break.disabled = 0 as ::core::ffi::c_int != 0;
        new_break.hits = 0 as zend_ulong;
        new_break.opline = opline as zend_ulong;
        new_break.base = ::core::ptr::null_mut::<phpdbg_breakopline_t>();
        zend_hash_index_update_mem(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_OPLINE as isize) as *mut HashTable,
            opline as zend_ulong,
            &raw mut new_break as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<phpdbg_breakline_t>() as size_t,
        );
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Breakpoint #%d added at #%lu\0" as *const u8 as *const ::core::ffi::c_char,
            new_break.id,
            new_break.opline,
        );
        _phpdbg_break_mapping(
            new_break.id,
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(3 as ::core::ffi::c_int as isize) as *mut HashTable,
        );
    } else {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Breakpoint exists for opline #%lu\0" as *const u8
                as *const ::core::ffi::c_char,
            opline as zend_ulong,
        );
    };
}
#[inline]
unsafe extern "C" fn phpdbg_create_conditional_break(
    mut brake: *mut phpdbg_breakcond_t,
    mut param: *const phpdbg_param_t,
    mut expr: *const ::core::ffi::c_char,
    mut expr_len: size_t,
    mut hash: zend_ulong,
) {
    let mut new_break: phpdbg_breakcond_t = _phpdbg_breakcond_t {
        id: 0,
        type_0: 0,
        hits: 0,
        disabled: false,
        code: ::core::ptr::null::<::core::ffi::c_char>(),
        code_len: 0,
        paramed: false,
        param: _phpdbg_param {
            type_0: EMPTY_PARAM,
            num: 0,
            addr: 0,
            file: C2RustUnnamed_31 {
                name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                line: 0,
            },
            method: C2RustUnnamed_30 {
                class: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            },
            str_0: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            len: 0,
            next: ::core::ptr::null_mut::<phpdbg_param_t>(),
            top: ::core::ptr::null_mut::<phpdbg_param_t>(),
        },
        hash: 0,
        ops: ::core::ptr::null_mut::<zend_op_array>(),
    };
    let mut cops: uint32_t = compiler_globals.compiler_options;
    let mut bp_code: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_present(param.is_null()) {
        match (*param).type_0 as ::core::ffi::c_uint {
            5 | 7 | 4 | 8 | 2 | 1 => {}
            _ => {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Invalid parameter type for conditional breakpoint\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
        }
    }
    memset(
        &raw mut new_break as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<phpdbg_breakcond_t>() as size_t,
    );
    let fresh9 = phpdbg_globals.bp_count;
    phpdbg_globals.bp_count = phpdbg_globals.bp_count + 1;
    new_break.id = fresh9;
    new_break.type_0 = 5 as uint8_t;
    new_break.disabled = 0 as ::core::ffi::c_int != 0;
    new_break.hits = 0 as zend_ulong;
    new_break.hash = hash;
    if php_zend_type_core::ptr_is_present(param.is_null()) {
        new_break.paramed = 1 as ::core::ffi::c_int != 0;
        phpdbg_copy_param(param, &raw mut new_break.param);
        if new_break.param.type_0 as ::core::ffi::c_uint
            == FILE_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
            || new_break.param.type_0 as ::core::ffi::c_uint
                == NUMERIC_FILE_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut realpath: [::core::ffi::c_char; 4096] = [0; 4096];
            if !tsrm_realpath(
                    new_break.param.file.name,
                    &raw mut realpath as *mut ::core::ffi::c_char,
                )
                .is_null()
            {
                _efree(new_break.param.file.name as *mut ::core::ffi::c_void);
                new_break.param.file.name = _estrdup(
                    &raw mut realpath as *mut ::core::ffi::c_char,
                );
            } else {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Invalid file for conditional break %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    new_break.param.file.name,
                );
                phpdbg_clear_param(&raw mut new_break.param);
                return;
            }
        }
    } else {
        new_break.paramed = 0 as ::core::ffi::c_int != 0;
    }
    cops = compiler_globals.compiler_options;
    compiler_globals.compiler_options = ZEND_COMPILE_DEFAULT_FOR_EVAL as uint32_t;
    new_break.code = _estrndup(expr, expr_len);
    new_break.code_len = expr_len;
    bp_code = zend_string_concat3(
        b"return \0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        expr,
        expr_len,
        b";\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_string;
    new_break.ops = zend_compile_string
        .expect(
            "non-null function pointer",
        )(
        bp_code,
        b"Conditional Breakpoint Code\0" as *const u8 as *const ::core::ffi::c_char,
        ZEND_COMPILE_POSITION_AFTER_OPEN_TAG,
    );
    zend_string_release(bp_code as *mut zend_string);
    if php_zend_type_core::ptr_is_present(new_break.ops.is_null()) {
        brake = zend_hash_index_update_mem(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_COND as isize) as *mut HashTable,
            hash,
            &raw mut new_break as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<phpdbg_breakcond_t>() as size_t,
        ) as *mut phpdbg_breakcond_t;
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Conditional breakpoint #%d added %s/%p\0" as *const u8
                as *const ::core::ffi::c_char,
            (*brake).id,
            (*brake).code,
            (*brake).ops,
        );
        phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
            | PHPDBG_HAS_COND_BP) as uint64_t;
        _phpdbg_break_mapping(
            new_break.id,
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(5 as ::core::ffi::c_int as isize) as *mut HashTable,
        );
    } else {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Failed to compile code for expression %s\0" as *const u8
                as *const ::core::ffi::c_char,
            expr,
        );
        _efree(new_break.code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
        phpdbg_globals.bp_count -= 1;
    }
    compiler_globals.compiler_options = cops;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_set_breakpoint_expression(
    mut expr: *const ::core::ffi::c_char,
    mut expr_len: size_t,
) {
    let mut expr_hash: zend_ulong = zend_hash_func(expr, expr_len);
    let mut new_break: phpdbg_breakcond_t = _phpdbg_breakcond_t {
        id: 0,
        type_0: 0,
        hits: 0,
        disabled: false,
        code: ::core::ptr::null::<::core::ffi::c_char>(),
        code_len: 0,
        paramed: false,
        param: _phpdbg_param {
            type_0: EMPTY_PARAM,
            num: 0,
            addr: 0,
            file: C2RustUnnamed_31 {
                name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                line: 0,
            },
            method: C2RustUnnamed_30 {
                class: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            },
            str_0: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            len: 0,
            next: ::core::ptr::null_mut::<phpdbg_param_t>(),
            top: ::core::ptr::null_mut::<phpdbg_param_t>(),
        },
        hash: 0,
        ops: ::core::ptr::null_mut::<zend_op_array>(),
    };
    if !zend_hash_index_exists(
        (&raw mut phpdbg_globals.bp as *mut HashTable).offset(PHPDBG_BREAK_COND as isize)
            as *mut HashTable,
        expr_hash,
    ) {
        phpdbg_create_conditional_break(
            &raw mut new_break,
            ::core::ptr::null::<phpdbg_param_t>(),
            expr,
            expr_len,
            expr_hash,
        );
    } else {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Conditional break %s exists\0" as *const u8 as *const ::core::ffi::c_char,
            expr,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_set_breakpoint_at(mut param: *const phpdbg_param_t) {
    let mut new_break: phpdbg_breakcond_t = _phpdbg_breakcond_t {
        id: 0,
        type_0: 0,
        hits: 0,
        disabled: false,
        code: ::core::ptr::null::<::core::ffi::c_char>(),
        code_len: 0,
        paramed: false,
        param: _phpdbg_param {
            type_0: EMPTY_PARAM,
            num: 0,
            addr: 0,
            file: C2RustUnnamed_31 {
                name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                line: 0,
            },
            method: C2RustUnnamed_30 {
                class: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            },
            str_0: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            len: 0,
            next: ::core::ptr::null_mut::<phpdbg_param_t>(),
            top: ::core::ptr::null_mut::<phpdbg_param_t>(),
        },
        hash: 0,
        ops: ::core::ptr::null_mut::<zend_op_array>(),
    };
    let mut condition: *mut phpdbg_param_t = ::core::ptr::null_mut::<phpdbg_param_t>();
    let mut hash: zend_ulong = 0 as zend_ulong;
    if php_zend_type_core::ptr_is_present((*param).next.is_null()) {
        condition = (*param).next;
        hash = zend_hash_func((*condition).str_0, (*condition).len);
        if !zend_hash_index_exists(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_COND as isize) as *mut HashTable,
            hash,
        ) {
            phpdbg_create_conditional_break(
                &raw mut new_break,
                param,
                (*condition).str_0,
                (*condition).len,
                hash,
            );
        } else {
            phpdbg_print(
                P_NOTICE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Conditional break %s exists at the specified location\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*condition).str_0,
            );
        }
    }
}
#[inline]
unsafe extern "C" fn phpdbg_find_breakpoint_file(
    mut op_array: *mut zend_op_array,
) -> *mut phpdbg_breakbase_t {
    let mut breaks: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut brake: *mut phpdbg_breakbase_t = ::core::ptr::null_mut::<
        phpdbg_breakbase_t,
    >();
    breaks = zend_hash_find_ptr(
        (&raw mut phpdbg_globals.bp as *mut HashTable).offset(PHPDBG_BREAK_FILE as isize)
            as *mut HashTable,
        (*op_array).filename as *mut zend_string,
    ) as *mut HashTable;
    if php_zend_type_core::ptr_is_absent(breaks.is_null()) {
        return ::core::ptr::null_mut::<phpdbg_breakbase_t>();
    }
    if php_zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
        && {
            brake = zend_hash_index_find_ptr(
                breaks,
                (*(*executor_globals.current_execute_data).opline).lineno as zend_ulong,
            ) as *mut phpdbg_breakbase_t;
            php_zend_type_core::ptr_is_present(brake.is_null())
        }
    {
        return brake;
    }
    return ::core::ptr::null_mut::<phpdbg_breakbase_t>();
}
#[inline]
unsafe extern "C" fn phpdbg_find_breakpoint_symbol(
    mut fbc: *mut zend_function,
) -> *mut phpdbg_breakbase_t {
    let mut ops: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    if (*fbc).type_0 as ::core::ffi::c_int != ZEND_USER_FUNCTION {
        return ::core::ptr::null_mut::<phpdbg_breakbase_t>();
    }
    ops = fbc as *mut zend_op_array;
    if php_zend_type_core::ptr_is_present((*ops).scope.is_null()) {
        return phpdbg_find_breakpoint_method(ops);
    }
    if php_zend_type_core::ptr_is_present((*ops).function_name.is_null()) {
        let mut brake: *mut phpdbg_breakbase_t = ::core::ptr::null_mut::<
            phpdbg_breakbase_t,
        >();
        let mut fname: *mut zend_string = zend_string_tolower((*ops).function_name);
        brake = zend_hash_find_ptr(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_SYM as isize) as *mut HashTable,
            fname as *mut zend_string,
        ) as *mut phpdbg_breakbase_t;
        zend_string_release(fname as *mut zend_string);
        return brake;
    } else {
        return zend_hash_str_find_ptr(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_SYM as isize) as *mut HashTable,
            b"main\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut phpdbg_breakbase_t
    };
}
#[inline]
unsafe extern "C" fn phpdbg_find_breakpoint_method(
    mut ops: *mut zend_op_array,
) -> *mut phpdbg_breakbase_t {
    let mut class_table: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut brake: *mut phpdbg_breakbase_t = ::core::ptr::null_mut::<
        phpdbg_breakbase_t,
    >();
    let mut class_lcname: *mut zend_string = zend_string_tolower((*(*ops).scope).name);
    class_table = zend_hash_find_ptr(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_METHOD as isize) as *mut HashTable,
        class_lcname as *mut zend_string,
    ) as *mut HashTable;
    if php_zend_type_core::ptr_is_present(class_table.is_null()) {
        let mut lcname: *mut zend_string = zend_string_tolower((*ops).function_name);
        brake = zend_hash_find_ptr(class_table, lcname as *mut zend_string)
            as *mut phpdbg_breakbase_t;
        zend_string_release(lcname as *mut zend_string);
    }
    zend_string_release(class_lcname as *mut zend_string);
    return brake;
}
#[inline]
unsafe extern "C" fn phpdbg_find_breakpoint_opline(
    mut opline: phpdbg_opline_ptr_t,
) -> *mut phpdbg_breakbase_t {
    let mut brake: *mut phpdbg_breakline_t = ::core::ptr::null_mut::<
        phpdbg_breakline_t,
    >();
    brake = zend_hash_index_find_ptr(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_OPLINE as isize) as *mut HashTable,
        opline as zend_ulong,
    ) as *mut phpdbg_breakline_t;
    if php_zend_type_core::ptr_is_present(brake.is_null()) && php_zend_type_core::ptr_is_present((*brake).base.is_null()) {
        return (*brake).base as *mut phpdbg_breakbase_t;
    }
    return brake as *mut phpdbg_breakbase_t;
}
#[inline]
unsafe extern "C" fn phpdbg_find_breakpoint_opcode(
    mut opcode: uint8_t,
) -> *mut phpdbg_breakbase_t {
    let mut opname: *const ::core::ffi::c_char = zend_get_opcode_name(opcode);
    if php_zend_type_core::ptr_is_absent(opname.is_null()) {
        return ::core::ptr::null_mut::<phpdbg_breakbase_t>();
    }
    return zend_hash_index_find_ptr(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_OPCODE as isize) as *mut HashTable,
        zend_hash_func(opname, strlen(opname)),
    ) as *mut phpdbg_breakbase_t;
}
#[inline]
unsafe extern "C" fn phpdbg_find_breakpoint_param(
    mut param: *mut phpdbg_param_t,
    mut execute_data: *mut zend_execute_data,
) -> bool {
    let mut function: *mut zend_function = (*execute_data).func;
    match (*param).type_0 as ::core::ffi::c_uint {
        7 | 5 => {
            if (*function).type_0 as ::core::ffi::c_int != ZEND_USER_FUNCTION {
                return 0 as ::core::ffi::c_int != 0;
            }
            let mut str: *const ::core::ffi::c_char = ::core::ptr::null::<
                ::core::ffi::c_char,
            >();
            let mut len: size_t = 0 as size_t;
            let mut ops: *mut zend_op_array = function as *mut zend_op_array;
            str = if php_zend_type_core::ptr_is_present((*ops).function_name.is_null()) {
                &raw mut (*(*ops).function_name).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_char
            } else {
                b"main\0" as *const u8 as *const ::core::ffi::c_char
            };
            len = if php_zend_type_core::ptr_is_present((*ops).function_name.is_null()) {
                (*(*ops).function_name).len
            } else {
                strlen(str)
            };
            if len == (*param).len
                && memcmp(
                    (*param).str_0 as *const ::core::ffi::c_void,
                    str as *const ::core::ffi::c_void,
                    len,
                ) == SUCCESS as ::core::ffi::c_int
            {
                return (*param).type_0 as ::core::ffi::c_uint
                    == STR_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
                    || (*execute_data).opline.offset_from((*ops).opcodes) as zend_long
                        == (*param).num;
            }
        }
        2 => {
            if (*param).file.line == zend_get_executed_lineno() as zend_ulong {
                let mut str_0: *const ::core::ffi::c_char = zend_get_executed_filename();
                let mut lengths: [size_t; 2] = [
                    strlen((*param).file.name),
                    strlen(str_0),
                ];
                if lengths[0 as ::core::ffi::c_int as usize]
                    == lengths[1 as ::core::ffi::c_int as usize]
                {
                    return memcmp(
                        (*param).file.name as *const ::core::ffi::c_void,
                        str_0 as *const ::core::ffi::c_void,
                        lengths[0 as ::core::ffi::c_int as usize],
                    ) == SUCCESS as ::core::ffi::c_int;
                }
            }
        }
        8 | 4 => {
            if (*function).type_0 as ::core::ffi::c_int != ZEND_USER_FUNCTION {
                return 0 as ::core::ffi::c_int != 0;
            }
            let mut ops_0: *mut zend_op_array = function as *mut zend_op_array;
            if php_zend_type_core::ptr_is_present((*ops_0).scope.is_null()) {
                let mut lengths_0: [size_t; 2] = [
                    strlen((*param).method.class),
                    (*(*(*ops_0).scope).name).len,
                ];
                if lengths_0[0 as ::core::ffi::c_int as usize]
                    == lengths_0[1 as ::core::ffi::c_int as usize]
                    && memcmp(
                        (*param).method.class as *const ::core::ffi::c_void,
                        (*(*ops_0).scope).name as *const ::core::ffi::c_void,
                        lengths_0[0 as ::core::ffi::c_int as usize],
                    ) == SUCCESS as ::core::ffi::c_int
                {
                    lengths_0[0 as ::core::ffi::c_int as usize] = strlen(
                        (*param).method.name,
                    );
                    lengths_0[1 as ::core::ffi::c_int as usize] = (*(*ops_0)
                        .function_name)
                        .len;
                    if lengths_0[0 as ::core::ffi::c_int as usize]
                        == lengths_0[1 as ::core::ffi::c_int as usize]
                        && memcmp(
                            (*param).method.name as *const ::core::ffi::c_void,
                            (*ops_0).function_name as *const ::core::ffi::c_void,
                            lengths_0[0 as ::core::ffi::c_int as usize],
                        ) == SUCCESS as ::core::ffi::c_int
                    {
                        return (*param).type_0 as ::core::ffi::c_uint
                            == METHOD_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
                            || (*execute_data).opline.offset_from((*ops_0).opcodes)
                                as zend_long == (*param).num;
                    }
                }
            }
        }
        1 => {
            return (*execute_data).opline as phpdbg_opline_ptr_t as zend_ulong
                == (*param).addr;
        }
        _ => {}
    }
    return 0 as ::core::ffi::c_int != 0;
}
#[inline]
unsafe extern "C" fn phpdbg_find_conditional_breakpoint(
    mut execute_data: *mut zend_execute_data,
) -> *mut phpdbg_breakbase_t {
    let mut bp: *mut phpdbg_breakcond_t = ::core::ptr::null_mut::<phpdbg_breakcond_t>();
    let mut breakpoint: ::core::ffi::c_int = FAILURE as ::core::ffi::c_int;
    let mut __ht: *const HashTable = (&raw mut phpdbg_globals.bp as *mut HashTable)
        .offset(5 as ::core::ffi::c_int as isize) as *mut HashTable;
    let mut _p: *mut Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end: *const Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset((*__ht).nNumUsed as isize);
    let mut current_block_24: u64;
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
            bp = (*_z).value.ptr as *mut phpdbg_breakcond_t;
            let mut retval: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut orig_opline: *const zend_op = (*executor_globals
                .current_execute_data)
                .opline;
            let mut orig_func: *mut zend_function = (*executor_globals
                .current_execute_data)
                .func;
            let mut orig_retval: *mut zval = (*executor_globals.current_execute_data)
                .return_value as *mut zval;
            if !(*(bp as *mut phpdbg_breakbase_t)).disabled {
                if (*bp).paramed {
                    if !phpdbg_find_breakpoint_param(
                        &raw mut (*bp).param,
                        execute_data,
                    ) {
                        current_block_24 = 17778012151635330486;
                    } else {
                        current_block_24 = 9606288038608642794;
                    }
                } else {
                    current_block_24 = 9606288038608642794;
                }
                match current_block_24 {
                    17778012151635330486 => {}
                    _ => {
                        executor_globals.no_extensions = 1 as ::core::ffi::c_int != 0;
                        zend_rebuild_symbol_table();
                        let mut __orig_bailout: *mut sigjmp_buf = executor_globals
                            .bailout;
                        let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
                            __jmpbuf: [0; 8],
                            __mask_was_saved: 0,
                            __saved_mask: __sigset_t { __val: [0; 16] },
                        }; 1];
                        executor_globals.bailout = &raw mut __bailout;
                        if __sigsetjmp(
                            &raw mut __bailout as *mut __jmp_buf_tag,
                            0 as ::core::ffi::c_int,
                        ) == 0 as ::core::ffi::c_int
                        {
                            phpdbg_globals.flags = (phpdbg_globals.flags
                                as ::core::ffi::c_ulonglong | PHPDBG_IN_COND_BP)
                                as uint64_t;
                            zend_execute((*bp).ops, &raw mut retval);
                            if zend_is_true(&raw mut retval) {
                                breakpoint = SUCCESS as ::core::ffi::c_int;
                            }
                        }
                        executor_globals.bailout = __orig_bailout;
                        executor_globals.no_extensions = 1 as ::core::ffi::c_int != 0;
                        (*executor_globals.current_execute_data).opline = orig_opline;
                        (*executor_globals.current_execute_data).func = orig_func;
                        (*executor_globals.current_execute_data).return_value = orig_retval
                            as *mut zval;
                        phpdbg_globals.flags = (phpdbg_globals.flags
                            as ::core::ffi::c_ulonglong & !PHPDBG_IN_COND_BP)
                            as uint64_t;
                        if breakpoint == SUCCESS as ::core::ffi::c_int {
                            break;
                        }
                    }
                }
            }
        }
        _p = _p.offset(1);
    }
    return if breakpoint == SUCCESS as ::core::ffi::c_int {
        bp as *mut phpdbg_breakbase_t
    } else {
        ::core::ptr::null_mut::<phpdbg_breakbase_t>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_find_breakpoint(
    mut execute_data: *mut zend_execute_data,
) -> *mut phpdbg_breakbase_t {
    let mut current_block: u64;
    let mut base: *mut phpdbg_breakbase_t = ::core::ptr::null_mut::<
        phpdbg_breakbase_t,
    >();
    if php_zend_type_core::flags_are_clear(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_BP_ENABLED) {
        return ::core::ptr::null_mut::<phpdbg_breakbase_t>();
    }
    if !(php_zend_type_core::flags_are_clear(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IN_EVAL)
        && php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_HAS_COND_BP)
        && {
            base = phpdbg_find_conditional_breakpoint(execute_data);
            php_zend_type_core::ptr_is_present(base.is_null())
        })
    {
        if !(php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_HAS_FILE_BP)
            && {
                base = phpdbg_find_breakpoint_file(
                    &raw mut (*(*execute_data).func).op_array,
                );
                php_zend_type_core::ptr_is_present(base.is_null())
            })
        {
            if phpdbg_globals.flags as ::core::ffi::c_ulonglong
                & (PHPDBG_HAS_METHOD_BP | PHPDBG_HAS_SYM_BP) != 0
            {
                let mut op_array: *mut zend_op_array = &raw mut (*(*execute_data).func)
                    .op_array;
                if (*execute_data).opline
                    == (*op_array)
                        .opcodes
                        .offset((*op_array).num_args as isize)
                        .offset(
                            (php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_VARIADIC as uint32_t))
                                as ::core::ffi::c_int as isize,
                        ) as *const zend_op
                {
                    base = phpdbg_find_breakpoint_symbol((*execute_data).func);
                    if php_zend_type_core::ptr_is_present(base.is_null()) {
                        current_block = 13502804720212611734;
                    } else {
                        current_block = 1394248824506584008;
                    }
                } else {
                    current_block = 1394248824506584008;
                }
            } else {
                current_block = 1394248824506584008;
            }
            match current_block {
                13502804720212611734 => {}
                _ => {
                    if !(php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_HAS_OPLINE_BP)
                        && {
                            base = phpdbg_find_breakpoint_opline(
                                (*execute_data).opline as phpdbg_opline_ptr_t,
                            );
                            php_zend_type_core::ptr_is_present(base.is_null())
                        })
                    {
                        if !(php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_HAS_OPCODE_BP)
                            && {
                                base = phpdbg_find_breakpoint_opcode(
                                    (*(*execute_data).opline).opcode,
                                );
                                php_zend_type_core::ptr_is_present(base.is_null())
                            })
                        {
                            return ::core::ptr::null_mut::<phpdbg_breakbase_t>();
                        }
                    }
                }
            }
        }
    }
    if (*base).disabled {
        return ::core::ptr::null_mut::<phpdbg_breakbase_t>();
    }
    return base;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_delete_breakpoint(mut num: zend_ulong) {
    let mut table: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut brake: *mut phpdbg_breakbase_t = ::core::ptr::null_mut::<
        phpdbg_breakbase_t,
    >();
    let mut strkey: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut numkey: zend_ulong = 0;
    brake = phpdbg_find_breakbase_ex(
        num,
        &raw mut table,
        &raw mut numkey,
        &raw mut strkey,
    );
    if php_zend_type_core::ptr_is_present(brake.is_null()) {
        let mut type_0: ::core::ffi::c_int = (*brake).type_0 as ::core::ffi::c_int;
        let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut name_len: size_t = 0 as size_t;
        match type_0 {
            PHPDBG_BREAK_FILE | PHPDBG_BREAK_METHOD => {
                if zend_hash_num_elements(table) == 1 as uint32_t {
                    name = _estrdup((*brake).name);
                    name_len = strlen(name);
                    if zend_hash_num_elements(
                        (&raw mut phpdbg_globals.bp as *mut HashTable)
                            .offset(type_0 as isize) as *mut HashTable,
                    ) == 1 as uint32_t
                    {
                        phpdbg_globals.flags = (phpdbg_globals.flags
                            as ::core::ffi::c_ulonglong
                            & !((1 as ::core::ffi::c_ulonglong)
                                << (*brake).type_0 as ::core::ffi::c_int
                                    + 1 as ::core::ffi::c_int)) as uint64_t;
                    }
                }
            }
            _ => {
                if zend_hash_num_elements(table) == 1 as uint32_t {
                    phpdbg_globals.flags = (phpdbg_globals.flags
                        as ::core::ffi::c_ulonglong
                        & !((1 as ::core::ffi::c_ulonglong)
                            << (*brake).type_0 as ::core::ffi::c_int
                                + 1 as ::core::ffi::c_int)) as uint64_t;
                }
            }
        }
        match type_0 {
            PHPDBG_BREAK_FILE_OPLINE
            | PHPDBG_BREAK_FUNCTION_OPLINE
            | PHPDBG_BREAK_METHOD_OPLINE => {
                if zend_hash_num_elements(
                    (&raw mut phpdbg_globals.bp as *mut HashTable)
                        .offset(PHPDBG_BREAK_OPLINE as isize) as *mut HashTable,
                ) == 1 as uint32_t
                {
                    phpdbg_globals.flags = (phpdbg_globals.flags
                        as ::core::ffi::c_ulonglong & PHPDBG_HAS_OPLINE_BP) as uint64_t;
                }
                zend_hash_index_del(
                    (&raw mut phpdbg_globals.bp as *mut HashTable)
                        .offset(PHPDBG_BREAK_OPLINE as isize) as *mut HashTable,
                    (*(brake as *mut phpdbg_breakopline_t)).opline,
                );
            }
            _ => {}
        }
        if php_zend_type_core::ptr_is_present(strkey.is_null()) {
            zend_hash_del(table, strkey as *mut zend_string);
        } else {
            zend_hash_index_del(table, numkey);
        }
        match type_0 {
            PHPDBG_BREAK_FILE | PHPDBG_BREAK_METHOD => {
                if php_zend_type_core::ptr_is_present(name.is_null()) {
                    zend_hash_str_del(
                        (&raw mut phpdbg_globals.bp as *mut HashTable)
                            .offset(type_0 as isize) as *mut HashTable,
                        name,
                        name_len,
                    );
                    _efree(name as *mut ::core::ffi::c_void);
                }
            }
            _ => {}
        }
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Deleted breakpoint #%lu\0" as *const u8 as *const ::core::ffi::c_char,
            num,
        );
        zend_hash_index_del(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_MAP as isize) as *mut HashTable,
            num,
        );
    } else {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Failed to find breakpoint #%lu\0" as *const u8
                as *const ::core::ffi::c_char,
            num,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_clear_breakpoints() {
    zend_hash_clean(
        (&raw mut phpdbg_globals.bp as *mut HashTable).offset(PHPDBG_BREAK_FILE as isize)
            as *mut HashTable,
    );
    zend_hash_clean(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_FILE_PENDING as isize) as *mut HashTable,
    );
    zend_hash_clean(
        (&raw mut phpdbg_globals.bp as *mut HashTable).offset(PHPDBG_BREAK_SYM as isize)
            as *mut HashTable,
    );
    zend_hash_clean(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_OPLINE as isize) as *mut HashTable,
    );
    zend_hash_clean(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_METHOD_OPLINE as isize) as *mut HashTable,
    );
    zend_hash_clean(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_FUNCTION_OPLINE as isize) as *mut HashTable,
    );
    zend_hash_clean(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_FILE_OPLINE as isize) as *mut HashTable,
    );
    zend_hash_clean(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_OPCODE as isize) as *mut HashTable,
    );
    zend_hash_clean(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_METHOD as isize) as *mut HashTable,
    );
    zend_hash_clean(
        (&raw mut phpdbg_globals.bp as *mut HashTable).offset(PHPDBG_BREAK_COND as isize)
            as *mut HashTable,
    );
    zend_hash_clean(
        (&raw mut phpdbg_globals.bp as *mut HashTable).offset(PHPDBG_BREAK_MAP as isize)
            as *mut HashTable,
    );
    phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
        & !PHPDBG_BP_MASK) as uint64_t;
    phpdbg_globals.bp_count = 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_hit_breakpoint(
    mut brake: *mut phpdbg_breakbase_t,
    mut output: bool,
) {
    (*brake).hits = (*brake).hits.wrapping_add(1);
    if output {
        phpdbg_print_breakpoint(brake);
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_print_breakpoint(mut brake: *mut phpdbg_breakbase_t) {
    let mut current_block: u64;
    if php_zend_type_core::ptr_is_absent(brake.is_null()) {
        current_block = 10754443327276485677;
    } else {
        match (*brake).type_0 as ::core::ffi::c_int {
            PHPDBG_BREAK_FILE => {
                current_block = 13422819147615701963;
                match current_block {
                    7467947165090572688 => {
                        if (*(brake as *mut phpdbg_breakcond_t)).paramed {
                            let mut param: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            phpdbg_print(
                                P_NOTICE as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"Conditional breakpoint #%d: at %s if %s at %s:%u, hits: %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(brake as *mut phpdbg_breakcond_t)).id,
                                phpdbg_param_tostring(
                                    &raw mut (*(brake as *mut phpdbg_breakcond_t)).param,
                                    &raw mut param,
                                ),
                                (*(brake as *mut phpdbg_breakcond_t)).code,
                                zend_get_executed_filename(),
                                zend_get_executed_lineno(),
                                (*(brake as *mut phpdbg_breakcond_t)).hits,
                            );
                            if php_zend_type_core::ptr_is_present(param.is_null()) {
                                free(param as *mut ::core::ffi::c_void);
                            }
                        } else {
                            phpdbg_print(
                                P_NOTICE as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"Conditional breakpoint #%d: on %s == true at %s:%u, hits: %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(brake as *mut phpdbg_breakcond_t)).id,
                                (*(brake as *mut phpdbg_breakcond_t)).code,
                                zend_get_executed_filename(),
                                zend_get_executed_lineno(),
                                (*(brake as *mut phpdbg_breakcond_t)).hits,
                            );
                        }
                    }
                    1466032923503285040 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s() at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breaksymbol_t)).id,
                            (*(brake as *mut phpdbg_breaksymbol_t)).symbol,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakfile_t)).hits,
                        );
                    }
                    859783746745366967 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in #%lu at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakline_t)).id,
                            (*(brake as *mut phpdbg_breakline_t)).opline,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakline_t)).hits,
                        );
                    }
                    15874436097542321965 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s::%s()#%lu at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).class_name,
                            (*(brake as *mut phpdbg_breakopline_t)).func_name,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    17945659679570533036 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s()#%lu at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).func_name,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    15500406506166042557 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in #%lu at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    14565604264156744237 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakop_t)).id,
                            (*(brake as *mut phpdbg_breakop_t)).name,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakop_t)).hits,
                        );
                    }
                    16000413068882137758 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s::%s() at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakmethod_t)).id,
                            (*(brake as *mut phpdbg_breakmethod_t)).class_name,
                            (*(brake as *mut phpdbg_breakmethod_t)).func_name,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakmethod_t)).hits,
                        );
                    }
                    _ => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d at %s:%lu, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakfile_t)).id,
                            (*(brake as *mut phpdbg_breakfile_t)).filename,
                            (*(brake as *mut phpdbg_breakfile_t)).line,
                            (*(brake as *mut phpdbg_breakfile_t)).hits,
                        );
                    }
                }
                current_block = 4761528863920922185;
            }
            PHPDBG_BREAK_SYM => {
                current_block = 1466032923503285040;
                match current_block {
                    7467947165090572688 => {
                        if (*(brake as *mut phpdbg_breakcond_t)).paramed {
                            let mut param: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            phpdbg_print(
                                P_NOTICE as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"Conditional breakpoint #%d: at %s if %s at %s:%u, hits: %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(brake as *mut phpdbg_breakcond_t)).id,
                                phpdbg_param_tostring(
                                    &raw mut (*(brake as *mut phpdbg_breakcond_t)).param,
                                    &raw mut param,
                                ),
                                (*(brake as *mut phpdbg_breakcond_t)).code,
                                zend_get_executed_filename(),
                                zend_get_executed_lineno(),
                                (*(brake as *mut phpdbg_breakcond_t)).hits,
                            );
                            if php_zend_type_core::ptr_is_present(param.is_null()) {
                                free(param as *mut ::core::ffi::c_void);
                            }
                        } else {
                            phpdbg_print(
                                P_NOTICE as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"Conditional breakpoint #%d: on %s == true at %s:%u, hits: %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(brake as *mut phpdbg_breakcond_t)).id,
                                (*(brake as *mut phpdbg_breakcond_t)).code,
                                zend_get_executed_filename(),
                                zend_get_executed_lineno(),
                                (*(brake as *mut phpdbg_breakcond_t)).hits,
                            );
                        }
                    }
                    1466032923503285040 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s() at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breaksymbol_t)).id,
                            (*(brake as *mut phpdbg_breaksymbol_t)).symbol,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakfile_t)).hits,
                        );
                    }
                    859783746745366967 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in #%lu at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakline_t)).id,
                            (*(brake as *mut phpdbg_breakline_t)).opline,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakline_t)).hits,
                        );
                    }
                    15874436097542321965 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s::%s()#%lu at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).class_name,
                            (*(brake as *mut phpdbg_breakopline_t)).func_name,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    17945659679570533036 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s()#%lu at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).func_name,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    15500406506166042557 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in #%lu at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    14565604264156744237 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakop_t)).id,
                            (*(brake as *mut phpdbg_breakop_t)).name,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakop_t)).hits,
                        );
                    }
                    16000413068882137758 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s::%s() at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakmethod_t)).id,
                            (*(brake as *mut phpdbg_breakmethod_t)).class_name,
                            (*(brake as *mut phpdbg_breakmethod_t)).func_name,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakmethod_t)).hits,
                        );
                    }
                    _ => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d at %s:%lu, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakfile_t)).id,
                            (*(brake as *mut phpdbg_breakfile_t)).filename,
                            (*(brake as *mut phpdbg_breakfile_t)).line,
                            (*(brake as *mut phpdbg_breakfile_t)).hits,
                        );
                    }
                }
                current_block = 4761528863920922185;
            }
            PHPDBG_BREAK_OPLINE => {
                current_block = 859783746745366967;
                match current_block {
                    7467947165090572688 => {
                        if (*(brake as *mut phpdbg_breakcond_t)).paramed {
                            let mut param: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            phpdbg_print(
                                P_NOTICE as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"Conditional breakpoint #%d: at %s if %s at %s:%u, hits: %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(brake as *mut phpdbg_breakcond_t)).id,
                                phpdbg_param_tostring(
                                    &raw mut (*(brake as *mut phpdbg_breakcond_t)).param,
                                    &raw mut param,
                                ),
                                (*(brake as *mut phpdbg_breakcond_t)).code,
                                zend_get_executed_filename(),
                                zend_get_executed_lineno(),
                                (*(brake as *mut phpdbg_breakcond_t)).hits,
                            );
                            if php_zend_type_core::ptr_is_present(param.is_null()) {
                                free(param as *mut ::core::ffi::c_void);
                            }
                        } else {
                            phpdbg_print(
                                P_NOTICE as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"Conditional breakpoint #%d: on %s == true at %s:%u, hits: %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(brake as *mut phpdbg_breakcond_t)).id,
                                (*(brake as *mut phpdbg_breakcond_t)).code,
                                zend_get_executed_filename(),
                                zend_get_executed_lineno(),
                                (*(brake as *mut phpdbg_breakcond_t)).hits,
                            );
                        }
                    }
                    1466032923503285040 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s() at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breaksymbol_t)).id,
                            (*(brake as *mut phpdbg_breaksymbol_t)).symbol,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakfile_t)).hits,
                        );
                    }
                    859783746745366967 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in #%lu at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakline_t)).id,
                            (*(brake as *mut phpdbg_breakline_t)).opline,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakline_t)).hits,
                        );
                    }
                    15874436097542321965 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s::%s()#%lu at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).class_name,
                            (*(brake as *mut phpdbg_breakopline_t)).func_name,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    17945659679570533036 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s()#%lu at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).func_name,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    15500406506166042557 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in #%lu at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    14565604264156744237 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakop_t)).id,
                            (*(brake as *mut phpdbg_breakop_t)).name,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakop_t)).hits,
                        );
                    }
                    16000413068882137758 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s::%s() at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakmethod_t)).id,
                            (*(brake as *mut phpdbg_breakmethod_t)).class_name,
                            (*(brake as *mut phpdbg_breakmethod_t)).func_name,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakmethod_t)).hits,
                        );
                    }
                    _ => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d at %s:%lu, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakfile_t)).id,
                            (*(brake as *mut phpdbg_breakfile_t)).filename,
                            (*(brake as *mut phpdbg_breakfile_t)).line,
                            (*(brake as *mut phpdbg_breakfile_t)).hits,
                        );
                    }
                }
                current_block = 4761528863920922185;
            }
            PHPDBG_BREAK_METHOD_OPLINE => {
                current_block = 15874436097542321965;
                match current_block {
                    7467947165090572688 => {
                        if (*(brake as *mut phpdbg_breakcond_t)).paramed {
                            let mut param: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            phpdbg_print(
                                P_NOTICE as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"Conditional breakpoint #%d: at %s if %s at %s:%u, hits: %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(brake as *mut phpdbg_breakcond_t)).id,
                                phpdbg_param_tostring(
                                    &raw mut (*(brake as *mut phpdbg_breakcond_t)).param,
                                    &raw mut param,
                                ),
                                (*(brake as *mut phpdbg_breakcond_t)).code,
                                zend_get_executed_filename(),
                                zend_get_executed_lineno(),
                                (*(brake as *mut phpdbg_breakcond_t)).hits,
                            );
                            if php_zend_type_core::ptr_is_present(param.is_null()) {
                                free(param as *mut ::core::ffi::c_void);
                            }
                        } else {
                            phpdbg_print(
                                P_NOTICE as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"Conditional breakpoint #%d: on %s == true at %s:%u, hits: %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(brake as *mut phpdbg_breakcond_t)).id,
                                (*(brake as *mut phpdbg_breakcond_t)).code,
                                zend_get_executed_filename(),
                                zend_get_executed_lineno(),
                                (*(brake as *mut phpdbg_breakcond_t)).hits,
                            );
                        }
                    }
                    1466032923503285040 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s() at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breaksymbol_t)).id,
                            (*(brake as *mut phpdbg_breaksymbol_t)).symbol,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakfile_t)).hits,
                        );
                    }
                    859783746745366967 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in #%lu at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakline_t)).id,
                            (*(brake as *mut phpdbg_breakline_t)).opline,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakline_t)).hits,
                        );
                    }
                    15874436097542321965 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s::%s()#%lu at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).class_name,
                            (*(brake as *mut phpdbg_breakopline_t)).func_name,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    17945659679570533036 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s()#%lu at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).func_name,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    15500406506166042557 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in #%lu at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    14565604264156744237 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakop_t)).id,
                            (*(brake as *mut phpdbg_breakop_t)).name,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakop_t)).hits,
                        );
                    }
                    16000413068882137758 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s::%s() at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakmethod_t)).id,
                            (*(brake as *mut phpdbg_breakmethod_t)).class_name,
                            (*(brake as *mut phpdbg_breakmethod_t)).func_name,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakmethod_t)).hits,
                        );
                    }
                    _ => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d at %s:%lu, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakfile_t)).id,
                            (*(brake as *mut phpdbg_breakfile_t)).filename,
                            (*(brake as *mut phpdbg_breakfile_t)).line,
                            (*(brake as *mut phpdbg_breakfile_t)).hits,
                        );
                    }
                }
                current_block = 4761528863920922185;
            }
            PHPDBG_BREAK_FUNCTION_OPLINE => {
                current_block = 17945659679570533036;
                match current_block {
                    7467947165090572688 => {
                        if (*(brake as *mut phpdbg_breakcond_t)).paramed {
                            let mut param: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            phpdbg_print(
                                P_NOTICE as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"Conditional breakpoint #%d: at %s if %s at %s:%u, hits: %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(brake as *mut phpdbg_breakcond_t)).id,
                                phpdbg_param_tostring(
                                    &raw mut (*(brake as *mut phpdbg_breakcond_t)).param,
                                    &raw mut param,
                                ),
                                (*(brake as *mut phpdbg_breakcond_t)).code,
                                zend_get_executed_filename(),
                                zend_get_executed_lineno(),
                                (*(brake as *mut phpdbg_breakcond_t)).hits,
                            );
                            if php_zend_type_core::ptr_is_present(param.is_null()) {
                                free(param as *mut ::core::ffi::c_void);
                            }
                        } else {
                            phpdbg_print(
                                P_NOTICE as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"Conditional breakpoint #%d: on %s == true at %s:%u, hits: %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(brake as *mut phpdbg_breakcond_t)).id,
                                (*(brake as *mut phpdbg_breakcond_t)).code,
                                zend_get_executed_filename(),
                                zend_get_executed_lineno(),
                                (*(brake as *mut phpdbg_breakcond_t)).hits,
                            );
                        }
                    }
                    1466032923503285040 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s() at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breaksymbol_t)).id,
                            (*(brake as *mut phpdbg_breaksymbol_t)).symbol,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakfile_t)).hits,
                        );
                    }
                    859783746745366967 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in #%lu at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakline_t)).id,
                            (*(brake as *mut phpdbg_breakline_t)).opline,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakline_t)).hits,
                        );
                    }
                    15874436097542321965 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s::%s()#%lu at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).class_name,
                            (*(brake as *mut phpdbg_breakopline_t)).func_name,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    17945659679570533036 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s()#%lu at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).func_name,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    15500406506166042557 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in #%lu at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    14565604264156744237 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakop_t)).id,
                            (*(brake as *mut phpdbg_breakop_t)).name,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakop_t)).hits,
                        );
                    }
                    16000413068882137758 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s::%s() at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakmethod_t)).id,
                            (*(brake as *mut phpdbg_breakmethod_t)).class_name,
                            (*(brake as *mut phpdbg_breakmethod_t)).func_name,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakmethod_t)).hits,
                        );
                    }
                    _ => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d at %s:%lu, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakfile_t)).id,
                            (*(brake as *mut phpdbg_breakfile_t)).filename,
                            (*(brake as *mut phpdbg_breakfile_t)).line,
                            (*(brake as *mut phpdbg_breakfile_t)).hits,
                        );
                    }
                }
                current_block = 4761528863920922185;
            }
            PHPDBG_BREAK_FILE_OPLINE => {
                current_block = 15500406506166042557;
                match current_block {
                    7467947165090572688 => {
                        if (*(brake as *mut phpdbg_breakcond_t)).paramed {
                            let mut param: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            phpdbg_print(
                                P_NOTICE as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"Conditional breakpoint #%d: at %s if %s at %s:%u, hits: %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(brake as *mut phpdbg_breakcond_t)).id,
                                phpdbg_param_tostring(
                                    &raw mut (*(brake as *mut phpdbg_breakcond_t)).param,
                                    &raw mut param,
                                ),
                                (*(brake as *mut phpdbg_breakcond_t)).code,
                                zend_get_executed_filename(),
                                zend_get_executed_lineno(),
                                (*(brake as *mut phpdbg_breakcond_t)).hits,
                            );
                            if php_zend_type_core::ptr_is_present(param.is_null()) {
                                free(param as *mut ::core::ffi::c_void);
                            }
                        } else {
                            phpdbg_print(
                                P_NOTICE as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"Conditional breakpoint #%d: on %s == true at %s:%u, hits: %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(brake as *mut phpdbg_breakcond_t)).id,
                                (*(brake as *mut phpdbg_breakcond_t)).code,
                                zend_get_executed_filename(),
                                zend_get_executed_lineno(),
                                (*(brake as *mut phpdbg_breakcond_t)).hits,
                            );
                        }
                    }
                    1466032923503285040 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s() at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breaksymbol_t)).id,
                            (*(brake as *mut phpdbg_breaksymbol_t)).symbol,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakfile_t)).hits,
                        );
                    }
                    859783746745366967 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in #%lu at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakline_t)).id,
                            (*(brake as *mut phpdbg_breakline_t)).opline,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakline_t)).hits,
                        );
                    }
                    15874436097542321965 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s::%s()#%lu at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).class_name,
                            (*(brake as *mut phpdbg_breakopline_t)).func_name,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    17945659679570533036 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s()#%lu at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).func_name,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    15500406506166042557 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in #%lu at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    14565604264156744237 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakop_t)).id,
                            (*(brake as *mut phpdbg_breakop_t)).name,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakop_t)).hits,
                        );
                    }
                    16000413068882137758 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s::%s() at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakmethod_t)).id,
                            (*(brake as *mut phpdbg_breakmethod_t)).class_name,
                            (*(brake as *mut phpdbg_breakmethod_t)).func_name,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakmethod_t)).hits,
                        );
                    }
                    _ => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d at %s:%lu, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakfile_t)).id,
                            (*(brake as *mut phpdbg_breakfile_t)).filename,
                            (*(brake as *mut phpdbg_breakfile_t)).line,
                            (*(brake as *mut phpdbg_breakfile_t)).hits,
                        );
                    }
                }
                current_block = 4761528863920922185;
            }
            PHPDBG_BREAK_OPCODE => {
                current_block = 14565604264156744237;
                match current_block {
                    7467947165090572688 => {
                        if (*(brake as *mut phpdbg_breakcond_t)).paramed {
                            let mut param: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            phpdbg_print(
                                P_NOTICE as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"Conditional breakpoint #%d: at %s if %s at %s:%u, hits: %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(brake as *mut phpdbg_breakcond_t)).id,
                                phpdbg_param_tostring(
                                    &raw mut (*(brake as *mut phpdbg_breakcond_t)).param,
                                    &raw mut param,
                                ),
                                (*(brake as *mut phpdbg_breakcond_t)).code,
                                zend_get_executed_filename(),
                                zend_get_executed_lineno(),
                                (*(brake as *mut phpdbg_breakcond_t)).hits,
                            );
                            if php_zend_type_core::ptr_is_present(param.is_null()) {
                                free(param as *mut ::core::ffi::c_void);
                            }
                        } else {
                            phpdbg_print(
                                P_NOTICE as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"Conditional breakpoint #%d: on %s == true at %s:%u, hits: %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(brake as *mut phpdbg_breakcond_t)).id,
                                (*(brake as *mut phpdbg_breakcond_t)).code,
                                zend_get_executed_filename(),
                                zend_get_executed_lineno(),
                                (*(brake as *mut phpdbg_breakcond_t)).hits,
                            );
                        }
                    }
                    1466032923503285040 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s() at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breaksymbol_t)).id,
                            (*(brake as *mut phpdbg_breaksymbol_t)).symbol,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakfile_t)).hits,
                        );
                    }
                    859783746745366967 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in #%lu at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakline_t)).id,
                            (*(brake as *mut phpdbg_breakline_t)).opline,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakline_t)).hits,
                        );
                    }
                    15874436097542321965 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s::%s()#%lu at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).class_name,
                            (*(brake as *mut phpdbg_breakopline_t)).func_name,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    17945659679570533036 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s()#%lu at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).func_name,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    15500406506166042557 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in #%lu at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    14565604264156744237 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakop_t)).id,
                            (*(brake as *mut phpdbg_breakop_t)).name,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakop_t)).hits,
                        );
                    }
                    16000413068882137758 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s::%s() at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakmethod_t)).id,
                            (*(brake as *mut phpdbg_breakmethod_t)).class_name,
                            (*(brake as *mut phpdbg_breakmethod_t)).func_name,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakmethod_t)).hits,
                        );
                    }
                    _ => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d at %s:%lu, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakfile_t)).id,
                            (*(brake as *mut phpdbg_breakfile_t)).filename,
                            (*(brake as *mut phpdbg_breakfile_t)).line,
                            (*(brake as *mut phpdbg_breakfile_t)).hits,
                        );
                    }
                }
                current_block = 4761528863920922185;
            }
            PHPDBG_BREAK_METHOD => {
                current_block = 16000413068882137758;
                match current_block {
                    7467947165090572688 => {
                        if (*(brake as *mut phpdbg_breakcond_t)).paramed {
                            let mut param: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            phpdbg_print(
                                P_NOTICE as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"Conditional breakpoint #%d: at %s if %s at %s:%u, hits: %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(brake as *mut phpdbg_breakcond_t)).id,
                                phpdbg_param_tostring(
                                    &raw mut (*(brake as *mut phpdbg_breakcond_t)).param,
                                    &raw mut param,
                                ),
                                (*(brake as *mut phpdbg_breakcond_t)).code,
                                zend_get_executed_filename(),
                                zend_get_executed_lineno(),
                                (*(brake as *mut phpdbg_breakcond_t)).hits,
                            );
                            if php_zend_type_core::ptr_is_present(param.is_null()) {
                                free(param as *mut ::core::ffi::c_void);
                            }
                        } else {
                            phpdbg_print(
                                P_NOTICE as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"Conditional breakpoint #%d: on %s == true at %s:%u, hits: %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(brake as *mut phpdbg_breakcond_t)).id,
                                (*(brake as *mut phpdbg_breakcond_t)).code,
                                zend_get_executed_filename(),
                                zend_get_executed_lineno(),
                                (*(brake as *mut phpdbg_breakcond_t)).hits,
                            );
                        }
                    }
                    1466032923503285040 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s() at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breaksymbol_t)).id,
                            (*(brake as *mut phpdbg_breaksymbol_t)).symbol,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakfile_t)).hits,
                        );
                    }
                    859783746745366967 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in #%lu at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakline_t)).id,
                            (*(brake as *mut phpdbg_breakline_t)).opline,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakline_t)).hits,
                        );
                    }
                    15874436097542321965 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s::%s()#%lu at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).class_name,
                            (*(brake as *mut phpdbg_breakopline_t)).func_name,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    17945659679570533036 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s()#%lu at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).func_name,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    15500406506166042557 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in #%lu at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    14565604264156744237 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakop_t)).id,
                            (*(brake as *mut phpdbg_breakop_t)).name,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakop_t)).hits,
                        );
                    }
                    16000413068882137758 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s::%s() at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakmethod_t)).id,
                            (*(brake as *mut phpdbg_breakmethod_t)).class_name,
                            (*(brake as *mut phpdbg_breakmethod_t)).func_name,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakmethod_t)).hits,
                        );
                    }
                    _ => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d at %s:%lu, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakfile_t)).id,
                            (*(brake as *mut phpdbg_breakfile_t)).filename,
                            (*(brake as *mut phpdbg_breakfile_t)).line,
                            (*(brake as *mut phpdbg_breakfile_t)).hits,
                        );
                    }
                }
                current_block = 4761528863920922185;
            }
            PHPDBG_BREAK_COND => {
                current_block = 7467947165090572688;
                match current_block {
                    7467947165090572688 => {
                        if (*(brake as *mut phpdbg_breakcond_t)).paramed {
                            let mut param: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            phpdbg_print(
                                P_NOTICE as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"Conditional breakpoint #%d: at %s if %s at %s:%u, hits: %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(brake as *mut phpdbg_breakcond_t)).id,
                                phpdbg_param_tostring(
                                    &raw mut (*(brake as *mut phpdbg_breakcond_t)).param,
                                    &raw mut param,
                                ),
                                (*(brake as *mut phpdbg_breakcond_t)).code,
                                zend_get_executed_filename(),
                                zend_get_executed_lineno(),
                                (*(brake as *mut phpdbg_breakcond_t)).hits,
                            );
                            if php_zend_type_core::ptr_is_present(param.is_null()) {
                                free(param as *mut ::core::ffi::c_void);
                            }
                        } else {
                            phpdbg_print(
                                P_NOTICE as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"Conditional breakpoint #%d: on %s == true at %s:%u, hits: %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(brake as *mut phpdbg_breakcond_t)).id,
                                (*(brake as *mut phpdbg_breakcond_t)).code,
                                zend_get_executed_filename(),
                                zend_get_executed_lineno(),
                                (*(brake as *mut phpdbg_breakcond_t)).hits,
                            );
                        }
                    }
                    1466032923503285040 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s() at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breaksymbol_t)).id,
                            (*(brake as *mut phpdbg_breaksymbol_t)).symbol,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakfile_t)).hits,
                        );
                    }
                    859783746745366967 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in #%lu at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakline_t)).id,
                            (*(brake as *mut phpdbg_breakline_t)).opline,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakline_t)).hits,
                        );
                    }
                    15874436097542321965 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s::%s()#%lu at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).class_name,
                            (*(brake as *mut phpdbg_breakopline_t)).func_name,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    17945659679570533036 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s()#%lu at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).func_name,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    15500406506166042557 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in #%lu at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakopline_t)).id,
                            (*(brake as *mut phpdbg_breakopline_t)).opline_num,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakopline_t)).hits,
                        );
                    }
                    14565604264156744237 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s at %s:%u, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakop_t)).id,
                            (*(brake as *mut phpdbg_breakop_t)).name,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakop_t)).hits,
                        );
                    }
                    16000413068882137758 => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d in %s::%s() at %s:%u, hits: %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakmethod_t)).id,
                            (*(brake as *mut phpdbg_breakmethod_t)).class_name,
                            (*(brake as *mut phpdbg_breakmethod_t)).func_name,
                            zend_get_executed_filename(),
                            zend_get_executed_lineno(),
                            (*(brake as *mut phpdbg_breakmethod_t)).hits,
                        );
                    }
                    _ => {
                        phpdbg_print(
                            P_NOTICE as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Breakpoint #%d at %s:%lu, hits: %lu\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(brake as *mut phpdbg_breakfile_t)).id,
                            (*(brake as *mut phpdbg_breakfile_t)).filename,
                            (*(brake as *mut phpdbg_breakfile_t)).line,
                            (*(brake as *mut phpdbg_breakfile_t)).hits,
                        );
                    }
                }
                current_block = 4761528863920922185;
            }
            _ => {
                current_block = 10754443327276485677;
            }
        }
    }
    match current_block {
        10754443327276485677 => {
            phpdbg_print(
                P_NOTICE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Unknown breakpoint at %s:%u\0" as *const u8
                    as *const ::core::ffi::c_char,
                zend_get_executed_filename(),
                zend_get_executed_lineno(),
            );
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_enable_breakpoint(mut id: zend_ulong) {
    let mut brake: *mut phpdbg_breakbase_t = phpdbg_find_breakbase(id);
    if php_zend_type_core::ptr_is_present(brake.is_null()) {
        (*brake).disabled = 0 as ::core::ffi::c_int != 0;
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_disable_breakpoint(mut id: zend_ulong) {
    let mut brake: *mut phpdbg_breakbase_t = phpdbg_find_breakbase(id);
    if php_zend_type_core::ptr_is_present(brake.is_null()) {
        (*brake).disabled = 1 as ::core::ffi::c_int != 0;
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_enable_breakpoints() {
    phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
        | PHPDBG_IS_BP_ENABLED) as uint64_t;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_disable_breakpoints() {
    phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
        & !PHPDBG_IS_BP_ENABLED) as uint64_t;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_find_breakbase(
    mut id: zend_ulong,
) -> *mut phpdbg_breakbase_t {
    let mut table: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut strkey: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut numkey: zend_ulong = 0;
    return phpdbg_find_breakbase_ex(
        id,
        &raw mut table,
        &raw mut numkey,
        &raw mut strkey,
    );
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_find_breakbase_ex(
    mut id: zend_ulong,
    mut table: *mut *mut HashTable,
    mut numkey: *mut zend_ulong,
    mut strkey: *mut *mut zend_string,
) -> *mut phpdbg_breakbase_t {
    *table = zend_hash_index_find_ptr(
        (&raw mut phpdbg_globals.bp as *mut HashTable).offset(PHPDBG_BREAK_MAP as isize)
            as *mut HashTable,
        id,
    ) as *mut HashTable;
    if php_zend_type_core::ptr_is_present((*table).is_null()) {
        let mut brake: *mut phpdbg_breakbase_t = ::core::ptr::null_mut::<
            phpdbg_breakbase_t,
        >();
        let mut __ht: *const HashTable = *table;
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
                *numkey = __h;
                *strkey = __key;
                brake = (*_z).value.ptr as *mut phpdbg_breakbase_t;
                if (*brake).id as zend_ulong == id {
                    return brake;
                }
            }
            _count = _count.wrapping_sub(1);
        }
    }
    return ::core::ptr::null_mut::<phpdbg_breakbase_t>();
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_print_breakpoints(mut type_0: zend_ulong) {
    let mut current_block: u64;
    match type_0 {
        2 => {
            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_HAS_SYM_BP)
            {
                let mut brake: *mut phpdbg_breaksymbol_t = ::core::ptr::null_mut::<
                    phpdbg_breaksymbol_t,
                >();
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"------------------------------------------------\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Function Breakpoints:\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                let mut __ht: *const HashTable = (&raw mut phpdbg_globals.bp
                    as *mut HashTable)
                    .offset(2 as ::core::ffi::c_int as isize) as *mut HashTable;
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
                        brake = (*_z).value.ptr as *mut phpdbg_breaksymbol_t;
                        phpdbg_print(
                            P_WRITELN as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"#%d\t\t%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                            (*brake).id,
                            (*brake).symbol,
                            if (*(brake as *mut phpdbg_breakbase_t)).disabled
                                as ::core::ffi::c_int != 0
                            {
                                b" [disabled]\0" as *const u8 as *const ::core::ffi::c_char
                            } else {
                                b"\0" as *const u8 as *const ::core::ffi::c_char
                            },
                        );
                    }
                    _p = _p.offset(1);
                }
            }
        }
        4 => {
            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_HAS_METHOD_BP)
            {
                let mut class_table: *mut HashTable = ::core::ptr::null_mut::<
                    HashTable,
                >();
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"------------------------------------------------\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Method Breakpoints:\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                let mut __ht_0: *const HashTable = (&raw mut phpdbg_globals.bp
                    as *mut HashTable)
                    .offset(4 as ::core::ffi::c_int as isize) as *mut HashTable;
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
                        class_table = (*_z_0).value.ptr as *mut HashTable;
                        let mut brake_0: *mut phpdbg_breakmethod_t = ::core::ptr::null_mut::<
                            phpdbg_breakmethod_t,
                        >();
                        let mut __ht_1: *const HashTable = class_table;
                        let mut _p_1: *mut Bucket = (*__ht_1)
                            .c2rust_unnamed
                            .arData
                            .offset(0 as ::core::ffi::c_int as isize);
                        let mut _end_1: *const Bucket = (*__ht_1)
                            .c2rust_unnamed
                            .arData
                            .offset((*__ht_1).nNumUsed as isize);
                        while _p_1 != _end_1 as *mut Bucket {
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
                                brake_0 = (*_z_1).value.ptr as *mut phpdbg_breakmethod_t;
                                phpdbg_print(
                                    P_WRITELN as ::core::ffi::c_int,
                                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                    b"#%d\t\t%s::%s%s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*brake_0).id,
                                    (*brake_0).class_name,
                                    (*brake_0).func_name,
                                    if (*(brake_0 as *mut phpdbg_breakbase_t)).disabled
                                        as ::core::ffi::c_int != 0
                                    {
                                        b" [disabled]\0" as *const u8 as *const ::core::ffi::c_char
                                    } else {
                                        b"\0" as *const u8 as *const ::core::ffi::c_char
                                    },
                                );
                            }
                            _p_1 = _p_1.offset(1);
                        }
                    }
                    _p_0 = _p_0.offset(1);
                }
            }
        }
        0 => {
            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_HAS_FILE_BP)
            {
                let mut points: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"------------------------------------------------\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"File Breakpoints:\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                let mut __ht_2: *const HashTable = (&raw mut phpdbg_globals.bp
                    as *mut HashTable)
                    .offset(0 as ::core::ffi::c_int as isize) as *mut HashTable;
                let mut _p_2: *mut Bucket = (*__ht_2)
                    .c2rust_unnamed
                    .arData
                    .offset(0 as ::core::ffi::c_int as isize);
                let mut _end_2: *const Bucket = (*__ht_2)
                    .c2rust_unnamed
                    .arData
                    .offset((*__ht_2).nNumUsed as isize);
                while _p_2 != _end_2 as *mut Bucket {
                    let mut _z_2: *mut zval = &raw mut (*_p_2).val;
                    if 0 as ::core::ffi::c_int != 0
                        && zval_get_type(_z_2) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z_2 = (*_z_2).value.zv as *mut zval;
                    }
                    if !((zval_get_type(_z_2) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        points = (*_z_2).value.ptr as *mut HashTable;
                        let mut brake_1: *mut phpdbg_breakfile_t = ::core::ptr::null_mut::<
                            phpdbg_breakfile_t,
                        >();
                        let mut __ht_3: *const HashTable = points;
                        let mut _p_3: *mut Bucket = (*__ht_3)
                            .c2rust_unnamed
                            .arData
                            .offset(0 as ::core::ffi::c_int as isize);
                        let mut _end_3: *const Bucket = (*__ht_3)
                            .c2rust_unnamed
                            .arData
                            .offset((*__ht_3).nNumUsed as isize);
                        while _p_3 != _end_3 as *mut Bucket {
                            let mut _z_3: *mut zval = &raw mut (*_p_3).val;
                            if 0 as ::core::ffi::c_int != 0
                                && zval_get_type(_z_3) as ::core::ffi::c_int == IS_INDIRECT
                            {
                                _z_3 = (*_z_3).value.zv as *mut zval;
                            }
                            if !((zval_get_type(_z_3) as ::core::ffi::c_int
                                == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0)
                            {
                                brake_1 = (*_z_3).value.ptr as *mut phpdbg_breakfile_t;
                                phpdbg_print(
                                    P_WRITELN as ::core::ffi::c_int,
                                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                    b"#%d\t\t%s:%lu%s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*brake_1).id,
                                    (*brake_1).filename,
                                    (*brake_1).line,
                                    if (*(brake_1 as *mut phpdbg_breakbase_t)).disabled
                                        as ::core::ffi::c_int != 0
                                    {
                                        b" [disabled]\0" as *const u8 as *const ::core::ffi::c_char
                                    } else {
                                        b"\0" as *const u8 as *const ::core::ffi::c_char
                                    },
                                );
                            }
                            _p_3 = _p_3.offset(1);
                        }
                    }
                    _p_2 = _p_2.offset(1);
                }
            }
            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_HAS_PENDING_FILE_BP)
            {
                let mut points_0: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"------------------------------------------------\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Pending File Breakpoints:\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                let mut __ht_4: *const HashTable = (&raw mut phpdbg_globals.bp
                    as *mut HashTable)
                    .offset(1 as ::core::ffi::c_int as isize) as *mut HashTable;
                let mut _p_4: *mut Bucket = (*__ht_4)
                    .c2rust_unnamed
                    .arData
                    .offset(0 as ::core::ffi::c_int as isize);
                let mut _end_4: *const Bucket = (*__ht_4)
                    .c2rust_unnamed
                    .arData
                    .offset((*__ht_4).nNumUsed as isize);
                while _p_4 != _end_4 as *mut Bucket {
                    let mut _z_4: *mut zval = &raw mut (*_p_4).val;
                    if 0 as ::core::ffi::c_int != 0
                        && zval_get_type(_z_4) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z_4 = (*_z_4).value.zv as *mut zval;
                    }
                    if !((zval_get_type(_z_4) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        points_0 = (*_z_4).value.ptr as *mut HashTable;
                        let mut brake_2: *mut phpdbg_breakfile_t = ::core::ptr::null_mut::<
                            phpdbg_breakfile_t,
                        >();
                        let mut __ht_5: *const HashTable = points_0;
                        let mut _p_5: *mut Bucket = (*__ht_5)
                            .c2rust_unnamed
                            .arData
                            .offset(0 as ::core::ffi::c_int as isize);
                        let mut _end_5: *const Bucket = (*__ht_5)
                            .c2rust_unnamed
                            .arData
                            .offset((*__ht_5).nNumUsed as isize);
                        while _p_5 != _end_5 as *mut Bucket {
                            let mut _z_5: *mut zval = &raw mut (*_p_5).val;
                            if 0 as ::core::ffi::c_int != 0
                                && zval_get_type(_z_5) as ::core::ffi::c_int == IS_INDIRECT
                            {
                                _z_5 = (*_z_5).value.zv as *mut zval;
                            }
                            if !((zval_get_type(_z_5) as ::core::ffi::c_int
                                == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0)
                            {
                                brake_2 = (*_z_5).value.ptr as *mut phpdbg_breakfile_t;
                                phpdbg_print(
                                    P_WRITELN as ::core::ffi::c_int,
                                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                    b"#%d\t\t%s:%lu%s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*brake_2).id,
                                    (*brake_2).filename,
                                    (*brake_2).line,
                                    if (*(brake_2 as *mut phpdbg_breakbase_t)).disabled
                                        as ::core::ffi::c_int != 0
                                    {
                                        b" [disabled]\0" as *const u8 as *const ::core::ffi::c_char
                                    } else {
                                        b"\0" as *const u8 as *const ::core::ffi::c_char
                                    },
                                );
                            }
                            _p_5 = _p_5.offset(1);
                        }
                    }
                    _p_4 = _p_4.offset(1);
                }
            }
        }
        3 => {
            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_HAS_OPLINE_BP)
            {
                let mut brake_3: *mut phpdbg_breakline_t = ::core::ptr::null_mut::<
                    phpdbg_breakline_t,
                >();
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"------------------------------------------------\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Opline Breakpoints:\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                let mut __ht_6: *const HashTable = (&raw mut phpdbg_globals.bp
                    as *mut HashTable)
                    .offset(3 as ::core::ffi::c_int as isize) as *mut HashTable;
                let mut _p_6: *mut Bucket = (*__ht_6)
                    .c2rust_unnamed
                    .arData
                    .offset(0 as ::core::ffi::c_int as isize);
                let mut _end_6: *const Bucket = (*__ht_6)
                    .c2rust_unnamed
                    .arData
                    .offset((*__ht_6).nNumUsed as isize);
                while _p_6 != _end_6 as *mut Bucket {
                    let mut _z_6: *mut zval = &raw mut (*_p_6).val;
                    if 0 as ::core::ffi::c_int != 0
                        && zval_get_type(_z_6) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z_6 = (*_z_6).value.zv as *mut zval;
                    }
                    if !((zval_get_type(_z_6) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        brake_3 = (*_z_6).value.ptr as *mut phpdbg_breakline_t;
                        let mut str_type: *const ::core::ffi::c_char = ::core::ptr::null::<
                            ::core::ffi::c_char,
                        >();
                        match (*brake_3).type_0 as ::core::ffi::c_int {
                            PHPDBG_BREAK_METHOD_OPLINE => {
                                str_type = b"method\0" as *const u8
                                    as *const ::core::ffi::c_char;
                                current_block = 17296160142919631481;
                            }
                            PHPDBG_BREAK_FUNCTION_OPLINE => {
                                str_type = b"function\0" as *const u8
                                    as *const ::core::ffi::c_char;
                                current_block = 17296160142919631481;
                            }
                            PHPDBG_BREAK_FILE_OPLINE => {
                                str_type = b"method\0" as *const u8
                                    as *const ::core::ffi::c_char;
                                current_block = 17296160142919631481;
                            }
                            _ => {
                                phpdbg_print(
                                    P_WRITELN as ::core::ffi::c_int,
                                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                    b"#%d\t\t#%lu%s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*brake_3).id,
                                    (*brake_3).opline,
                                    if (*(brake_3 as *mut phpdbg_breakbase_t)).disabled
                                        as ::core::ffi::c_int != 0
                                    {
                                        b" [disabled]\0" as *const u8 as *const ::core::ffi::c_char
                                    } else {
                                        b"\0" as *const u8 as *const ::core::ffi::c_char
                                    },
                                );
                                current_block = 4983594971376015098;
                            }
                        }
                        match current_block {
                            4983594971376015098 => {}
                            _ => {
                                if (*brake_3).type_0 as ::core::ffi::c_int
                                    == PHPDBG_BREAK_METHOD_OPLINE
                                {
                                    str_type = b"method\0" as *const u8
                                        as *const ::core::ffi::c_char;
                                } else if (*brake_3).type_0 as ::core::ffi::c_int
                                    == PHPDBG_BREAK_FUNCTION_OPLINE
                                {
                                    str_type = b"function\0" as *const u8
                                        as *const ::core::ffi::c_char;
                                } else if (*brake_3).type_0 as ::core::ffi::c_int
                                    == PHPDBG_BREAK_FILE_OPLINE
                                {
                                    str_type = b"file\0" as *const u8
                                        as *const ::core::ffi::c_char;
                                }
                                phpdbg_print(
                                    P_WRITELN as ::core::ffi::c_int,
                                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                    b"#%d\t\t#%lu\t\t(%s breakpoint)%s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*brake_3).id,
                                    (*brake_3).opline,
                                    str_type,
                                    if (*(brake_3 as *mut phpdbg_breakbase_t)).disabled
                                        as ::core::ffi::c_int != 0
                                    {
                                        b" [disabled]\0" as *const u8 as *const ::core::ffi::c_char
                                    } else {
                                        b"\0" as *const u8 as *const ::core::ffi::c_char
                                    },
                                );
                            }
                        }
                    }
                    _p_6 = _p_6.offset(1);
                }
            }
        }
        8 => {
            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_HAS_METHOD_OPLINE_BP)
            {
                let mut class_table_0: *mut HashTable = ::core::ptr::null_mut::<
                    HashTable,
                >();
                let mut method_table: *mut HashTable = ::core::ptr::null_mut::<
                    HashTable,
                >();
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"------------------------------------------------\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Method opline Breakpoints:\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                let mut __ht_7: *const HashTable = (&raw mut phpdbg_globals.bp
                    as *mut HashTable)
                    .offset(8 as ::core::ffi::c_int as isize) as *mut HashTable;
                let mut _p_7: *mut Bucket = (*__ht_7)
                    .c2rust_unnamed
                    .arData
                    .offset(0 as ::core::ffi::c_int as isize);
                let mut _end_7: *const Bucket = (*__ht_7)
                    .c2rust_unnamed
                    .arData
                    .offset((*__ht_7).nNumUsed as isize);
                while _p_7 != _end_7 as *mut Bucket {
                    let mut _z_7: *mut zval = &raw mut (*_p_7).val;
                    if 0 as ::core::ffi::c_int != 0
                        && zval_get_type(_z_7) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z_7 = (*_z_7).value.zv as *mut zval;
                    }
                    if !((zval_get_type(_z_7) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        class_table_0 = (*_z_7).value.ptr as *mut HashTable;
                        let mut __ht_8: *const HashTable = class_table_0;
                        let mut _p_8: *mut Bucket = (*__ht_8)
                            .c2rust_unnamed
                            .arData
                            .offset(0 as ::core::ffi::c_int as isize);
                        let mut _end_8: *const Bucket = (*__ht_8)
                            .c2rust_unnamed
                            .arData
                            .offset((*__ht_8).nNumUsed as isize);
                        while _p_8 != _end_8 as *mut Bucket {
                            let mut _z_8: *mut zval = &raw mut (*_p_8).val;
                            if 0 as ::core::ffi::c_int != 0
                                && zval_get_type(_z_8) as ::core::ffi::c_int == IS_INDIRECT
                            {
                                _z_8 = (*_z_8).value.zv as *mut zval;
                            }
                            if !((zval_get_type(_z_8) as ::core::ffi::c_int
                                == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0)
                            {
                                method_table = (*_z_8).value.ptr as *mut HashTable;
                                let mut brake_4: *mut phpdbg_breakopline_t = ::core::ptr::null_mut::<
                                    phpdbg_breakopline_t,
                                >();
                                let mut __ht_9: *const HashTable = method_table;
                                let mut _p_9: *mut Bucket = (*__ht_9)
                                    .c2rust_unnamed
                                    .arData
                                    .offset(0 as ::core::ffi::c_int as isize);
                                let mut _end_9: *const Bucket = (*__ht_9)
                                    .c2rust_unnamed
                                    .arData
                                    .offset((*__ht_9).nNumUsed as isize);
                                while _p_9 != _end_9 as *mut Bucket {
                                    let mut _z_9: *mut zval = &raw mut (*_p_9).val;
                                    if 0 as ::core::ffi::c_int != 0
                                        && zval_get_type(_z_9) as ::core::ffi::c_int == IS_INDIRECT
                                    {
                                        _z_9 = (*_z_9).value.zv as *mut zval;
                                    }
                                    if !((zval_get_type(_z_9) as ::core::ffi::c_int
                                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0)
                                    {
                                        brake_4 = (*_z_9).value.ptr as *mut phpdbg_breakopline_t;
                                        phpdbg_print(
                                            P_WRITELN as ::core::ffi::c_int,
                                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                            b"#%d\t\t%s::%s opline %lu%s\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            (*brake_4).id,
                                            (*brake_4).class_name,
                                            (*brake_4).func_name,
                                            (*brake_4).opline_num,
                                            if (*(brake_4 as *mut phpdbg_breakbase_t)).disabled
                                                as ::core::ffi::c_int != 0
                                            {
                                                b" [disabled]\0" as *const u8 as *const ::core::ffi::c_char
                                            } else {
                                                b"\0" as *const u8 as *const ::core::ffi::c_char
                                            },
                                        );
                                    }
                                    _p_9 = _p_9.offset(1);
                                }
                            }
                            _p_8 = _p_8.offset(1);
                        }
                    }
                    _p_7 = _p_7.offset(1);
                }
            }
        }
        7 => {
            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_HAS_FUNCTION_OPLINE_BP)
            {
                let mut function_table: *mut HashTable = ::core::ptr::null_mut::<
                    HashTable,
                >();
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"------------------------------------------------\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Function opline Breakpoints:\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                let mut __ht_10: *const HashTable = (&raw mut phpdbg_globals.bp
                    as *mut HashTable)
                    .offset(7 as ::core::ffi::c_int as isize) as *mut HashTable;
                let mut _p_10: *mut Bucket = (*__ht_10)
                    .c2rust_unnamed
                    .arData
                    .offset(0 as ::core::ffi::c_int as isize);
                let mut _end_10: *const Bucket = (*__ht_10)
                    .c2rust_unnamed
                    .arData
                    .offset((*__ht_10).nNumUsed as isize);
                while _p_10 != _end_10 as *mut Bucket {
                    let mut _z_10: *mut zval = &raw mut (*_p_10).val;
                    if 0 as ::core::ffi::c_int != 0
                        && zval_get_type(_z_10) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z_10 = (*_z_10).value.zv as *mut zval;
                    }
                    if !((zval_get_type(_z_10) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        function_table = (*_z_10).value.ptr as *mut HashTable;
                        let mut brake_5: *mut phpdbg_breakopline_t = ::core::ptr::null_mut::<
                            phpdbg_breakopline_t,
                        >();
                        let mut __ht_11: *const HashTable = function_table;
                        let mut _p_11: *mut Bucket = (*__ht_11)
                            .c2rust_unnamed
                            .arData
                            .offset(0 as ::core::ffi::c_int as isize);
                        let mut _end_11: *const Bucket = (*__ht_11)
                            .c2rust_unnamed
                            .arData
                            .offset((*__ht_11).nNumUsed as isize);
                        while _p_11 != _end_11 as *mut Bucket {
                            let mut _z_11: *mut zval = &raw mut (*_p_11).val;
                            if 0 as ::core::ffi::c_int != 0
                                && zval_get_type(_z_11) as ::core::ffi::c_int == IS_INDIRECT
                            {
                                _z_11 = (*_z_11).value.zv as *mut zval;
                            }
                            if !((zval_get_type(_z_11) as ::core::ffi::c_int
                                == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0)
                            {
                                brake_5 = (*_z_11).value.ptr as *mut phpdbg_breakopline_t;
                                phpdbg_print(
                                    P_WRITELN as ::core::ffi::c_int,
                                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                    b"#%d\t\t%s opline %lu%s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*brake_5).id,
                                    (*brake_5).func_name,
                                    (*brake_5).opline_num,
                                    if (*(brake_5 as *mut phpdbg_breakbase_t)).disabled
                                        as ::core::ffi::c_int != 0
                                    {
                                        b" [disabled]\0" as *const u8 as *const ::core::ffi::c_char
                                    } else {
                                        b"\0" as *const u8 as *const ::core::ffi::c_char
                                    },
                                );
                            }
                            _p_11 = _p_11.offset(1);
                        }
                    }
                    _p_10 = _p_10.offset(1);
                }
            }
        }
        9 => {
            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_HAS_FILE_OPLINE_BP)
            {
                let mut file_table: *mut HashTable = ::core::ptr::null_mut::<
                    HashTable,
                >();
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"------------------------------------------------\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"File opline Breakpoints:\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                let mut __ht_12: *const HashTable = (&raw mut phpdbg_globals.bp
                    as *mut HashTable)
                    .offset(9 as ::core::ffi::c_int as isize) as *mut HashTable;
                let mut _p_12: *mut Bucket = (*__ht_12)
                    .c2rust_unnamed
                    .arData
                    .offset(0 as ::core::ffi::c_int as isize);
                let mut _end_12: *const Bucket = (*__ht_12)
                    .c2rust_unnamed
                    .arData
                    .offset((*__ht_12).nNumUsed as isize);
                while _p_12 != _end_12 as *mut Bucket {
                    let mut _z_12: *mut zval = &raw mut (*_p_12).val;
                    if 0 as ::core::ffi::c_int != 0
                        && zval_get_type(_z_12) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z_12 = (*_z_12).value.zv as *mut zval;
                    }
                    if !((zval_get_type(_z_12) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        file_table = (*_z_12).value.ptr as *mut HashTable;
                        let mut brake_6: *mut phpdbg_breakopline_t = ::core::ptr::null_mut::<
                            phpdbg_breakopline_t,
                        >();
                        let mut __ht_13: *const HashTable = file_table;
                        let mut _p_13: *mut Bucket = (*__ht_13)
                            .c2rust_unnamed
                            .arData
                            .offset(0 as ::core::ffi::c_int as isize);
                        let mut _end_13: *const Bucket = (*__ht_13)
                            .c2rust_unnamed
                            .arData
                            .offset((*__ht_13).nNumUsed as isize);
                        while _p_13 != _end_13 as *mut Bucket {
                            let mut _z_13: *mut zval = &raw mut (*_p_13).val;
                            if 0 as ::core::ffi::c_int != 0
                                && zval_get_type(_z_13) as ::core::ffi::c_int == IS_INDIRECT
                            {
                                _z_13 = (*_z_13).value.zv as *mut zval;
                            }
                            if !((zval_get_type(_z_13) as ::core::ffi::c_int
                                == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0)
                            {
                                brake_6 = (*_z_13).value.ptr as *mut phpdbg_breakopline_t;
                                phpdbg_print(
                                    P_WRITELN as ::core::ffi::c_int,
                                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                    b"#%d\t\t%s opline %lu%s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*brake_6).id,
                                    (*brake_6).class_name,
                                    (*brake_6).opline_num,
                                    if (*(brake_6 as *mut phpdbg_breakbase_t)).disabled
                                        as ::core::ffi::c_int != 0
                                    {
                                        b" [disabled]\0" as *const u8 as *const ::core::ffi::c_char
                                    } else {
                                        b"\0" as *const u8 as *const ::core::ffi::c_char
                                    },
                                );
                            }
                            _p_13 = _p_13.offset(1);
                        }
                    }
                    _p_12 = _p_12.offset(1);
                }
            }
        }
        5 => {
            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_HAS_COND_BP)
            {
                let mut brake_7: *mut phpdbg_breakcond_t = ::core::ptr::null_mut::<
                    phpdbg_breakcond_t,
                >();
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"------------------------------------------------\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Conditional Breakpoints:\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                let mut __ht_14: *const HashTable = (&raw mut phpdbg_globals.bp
                    as *mut HashTable)
                    .offset(5 as ::core::ffi::c_int as isize) as *mut HashTable;
                let mut _p_14: *mut Bucket = (*__ht_14)
                    .c2rust_unnamed
                    .arData
                    .offset(0 as ::core::ffi::c_int as isize);
                let mut _end_14: *const Bucket = (*__ht_14)
                    .c2rust_unnamed
                    .arData
                    .offset((*__ht_14).nNumUsed as isize);
                while _p_14 != _end_14 as *mut Bucket {
                    let mut _z_14: *mut zval = &raw mut (*_p_14).val;
                    if 0 as ::core::ffi::c_int != 0
                        && zval_get_type(_z_14) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z_14 = (*_z_14).value.zv as *mut zval;
                    }
                    if !((zval_get_type(_z_14) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        brake_7 = (*_z_14).value.ptr as *mut phpdbg_breakcond_t;
                        if (*brake_7).paramed {
                            match (*brake_7).param.type_0 as ::core::ffi::c_uint {
                                5 => {
                                    phpdbg_print(
                                        P_WRITELN as ::core::ffi::c_int,
                                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                        b"#%d\t\tat %s if %s%s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        (*brake_7).id,
                                        (*brake_7).param.str_0,
                                        (*brake_7).code,
                                        if (*(brake_7 as *mut phpdbg_breakbase_t)).disabled
                                            as ::core::ffi::c_int != 0
                                        {
                                            b" [disabled]\0" as *const u8 as *const ::core::ffi::c_char
                                        } else {
                                            b"\0" as *const u8 as *const ::core::ffi::c_char
                                        },
                                    );
                                }
                                7 => {
                                    phpdbg_print(
                                        P_WRITELN as ::core::ffi::c_int,
                                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                        b"#%d\t\tat %s#%lu if %s%s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        (*brake_7).id,
                                        (*brake_7).param.str_0,
                                        (*brake_7).param.num,
                                        (*brake_7).code,
                                        if (*(brake_7 as *mut phpdbg_breakbase_t)).disabled
                                            as ::core::ffi::c_int != 0
                                        {
                                            b" [disabled]\0" as *const u8 as *const ::core::ffi::c_char
                                        } else {
                                            b"\0" as *const u8 as *const ::core::ffi::c_char
                                        },
                                    );
                                }
                                4 => {
                                    phpdbg_print(
                                        P_WRITELN as ::core::ffi::c_int,
                                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                        b"#%d\t\tat %s::%s if %s%s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        (*brake_7).id,
                                        (*brake_7).param.method.class,
                                        (*brake_7).param.method.name,
                                        (*brake_7).code,
                                        if (*(brake_7 as *mut phpdbg_breakbase_t)).disabled
                                            as ::core::ffi::c_int != 0
                                        {
                                            b" [disabled]\0" as *const u8 as *const ::core::ffi::c_char
                                        } else {
                                            b"\0" as *const u8 as *const ::core::ffi::c_char
                                        },
                                    );
                                }
                                8 => {
                                    phpdbg_print(
                                        P_WRITELN as ::core::ffi::c_int,
                                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                        b"#%d\t\tat %s::%s#%lu if %s%s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        (*brake_7).id,
                                        (*brake_7).param.method.class,
                                        (*brake_7).param.method.name,
                                        (*brake_7).param.num,
                                        (*brake_7).code,
                                        if (*(brake_7 as *mut phpdbg_breakbase_t)).disabled
                                            as ::core::ffi::c_int != 0
                                        {
                                            b" [disabled]\0" as *const u8 as *const ::core::ffi::c_char
                                        } else {
                                            b"\0" as *const u8 as *const ::core::ffi::c_char
                                        },
                                    );
                                }
                                2 => {
                                    phpdbg_print(
                                        P_WRITELN as ::core::ffi::c_int,
                                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                        b"#%d\t\tat %s:%lu if %s%s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        (*brake_7).id,
                                        (*brake_7).param.file.name,
                                        (*brake_7).param.file.line,
                                        (*brake_7).code,
                                        if (*(brake_7 as *mut phpdbg_breakbase_t)).disabled
                                            as ::core::ffi::c_int != 0
                                        {
                                            b" [disabled]\0" as *const u8 as *const ::core::ffi::c_char
                                        } else {
                                            b"\0" as *const u8 as *const ::core::ffi::c_char
                                        },
                                    );
                                }
                                1 => {
                                    phpdbg_print(
                                        P_WRITELN as ::core::ffi::c_int,
                                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                        b"#%d\t\tat #%lu if %s%s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        (*brake_7).id,
                                        (*brake_7).param.addr,
                                        (*brake_7).code,
                                        if (*(brake_7 as *mut phpdbg_breakbase_t)).disabled
                                            as ::core::ffi::c_int != 0
                                        {
                                            b" [disabled]\0" as *const u8 as *const ::core::ffi::c_char
                                        } else {
                                            b"\0" as *const u8 as *const ::core::ffi::c_char
                                        },
                                    );
                                }
                                _ => {
                                    phpdbg_print(
                                        P_ERROR as ::core::ffi::c_int,
                                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                        b"Invalid parameter type for conditional breakpoint\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    return;
                                }
                            }
                        } else {
                            phpdbg_print(
                                P_WRITELN as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"#%d\t\tif %s%s\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                (*brake_7).id,
                                (*brake_7).code,
                                if (*(brake_7 as *mut phpdbg_breakbase_t)).disabled
                                    as ::core::ffi::c_int != 0
                                {
                                    b" [disabled]\0" as *const u8 as *const ::core::ffi::c_char
                                } else {
                                    b"\0" as *const u8 as *const ::core::ffi::c_char
                                },
                            );
                        }
                    }
                    _p_14 = _p_14.offset(1);
                }
            }
        }
        6 => {
            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_HAS_OPCODE_BP)
            {
                let mut brake_8: *mut phpdbg_breakop_t = ::core::ptr::null_mut::<
                    phpdbg_breakop_t,
                >();
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"------------------------------------------------\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Opcode Breakpoints:\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                let mut __ht_15: *const HashTable = (&raw mut phpdbg_globals.bp
                    as *mut HashTable)
                    .offset(6 as ::core::ffi::c_int as isize) as *mut HashTable;
                let mut _p_15: *mut Bucket = (*__ht_15)
                    .c2rust_unnamed
                    .arData
                    .offset(0 as ::core::ffi::c_int as isize);
                let mut _end_15: *const Bucket = (*__ht_15)
                    .c2rust_unnamed
                    .arData
                    .offset((*__ht_15).nNumUsed as isize);
                while _p_15 != _end_15 as *mut Bucket {
                    let mut _z_15: *mut zval = &raw mut (*_p_15).val;
                    if 0 as ::core::ffi::c_int != 0
                        && zval_get_type(_z_15) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z_15 = (*_z_15).value.zv as *mut zval;
                    }
                    if !((zval_get_type(_z_15) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        brake_8 = (*_z_15).value.ptr as *mut phpdbg_breakop_t;
                        phpdbg_print(
                            P_WRITELN as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"#%d\t\t%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                            (*brake_8).id,
                            (*brake_8).name,
                            if (*(brake_8 as *mut phpdbg_breakbase_t)).disabled
                                as ::core::ffi::c_int != 0
                            {
                                b" [disabled]\0" as *const u8 as *const ::core::ffi::c_char
                            } else {
                                b"\0" as *const u8 as *const ::core::ffi::c_char
                            },
                        );
                    }
                    _p_15 = _p_15.offset(1);
                }
            }
        }
        _ => {}
    };
}
pub const PHPDBG_HAS_FILE_BP: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 1 as ::core::ffi::c_int;
pub const PHPDBG_HAS_PENDING_FILE_BP: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 2 as ::core::ffi::c_int;
pub const PHPDBG_HAS_SYM_BP: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 3 as ::core::ffi::c_int;
pub const PHPDBG_HAS_OPLINE_BP: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 4 as ::core::ffi::c_int;
pub const PHPDBG_HAS_METHOD_BP: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 5 as ::core::ffi::c_int;
pub const PHPDBG_HAS_COND_BP: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 6 as ::core::ffi::c_int;
pub const PHPDBG_HAS_OPCODE_BP: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 7 as ::core::ffi::c_int;
pub const PHPDBG_HAS_FUNCTION_OPLINE_BP: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 8 as ::core::ffi::c_int;
pub const PHPDBG_HAS_METHOD_OPLINE_BP: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 9 as ::core::ffi::c_int;
pub const PHPDBG_HAS_FILE_OPLINE_BP: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 10 as ::core::ffi::c_int;
pub const PHPDBG_IN_COND_BP: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 11 as ::core::ffi::c_int;
pub const PHPDBG_IN_EVAL: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 12 as ::core::ffi::c_int;
pub const PHPDBG_IS_BP_ENABLED: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 29 as ::core::ffi::c_int;
pub const PHPDBG_BP_MASK: ::core::ffi::c_ulonglong = PHPDBG_HAS_FILE_BP
    | PHPDBG_HAS_SYM_BP | PHPDBG_HAS_METHOD_BP | PHPDBG_HAS_OPLINE_BP
    | PHPDBG_HAS_COND_BP | PHPDBG_HAS_OPCODE_BP | PHPDBG_HAS_FUNCTION_OPLINE_BP
    | PHPDBG_HAS_METHOD_OPLINE_BP | PHPDBG_HAS_FILE_OPLINE_BP;
pub const PHPDBG_STDOUT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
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
pub const __S_IFREG: ::core::ffi::c_int = 0o100000 as ::core::ffi::c_int;
pub const __S_IFLNK: ::core::ffi::c_int = 0o120000 as ::core::ffi::c_int;
