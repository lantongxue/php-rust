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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static mut stdout: *mut FILE;
    static mut stderr: *mut FILE;
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn zend_get_compiled_filename() -> *mut zend_string;
    fn zend_get_compiled_lineno() -> ::core::ffi::c_int;
    fn zend_is_compiling() -> bool;
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
    );
    fn add_assoc_str_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *mut zend_string,
    );
    fn add_next_index_str(arg: *mut zval, str: *mut zend_string) -> zend_result;
    fn zend_fcall_info_init(
        callable: *mut zval,
        check_flags: uint32_t,
        fci: *mut zend_fcall_info,
        fcc: *mut zend_fcall_info_cache,
        callable_name: *mut *mut zend_string,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn zend_call_function(
        fci: *mut zend_fcall_info,
        fci_cache: *mut zend_fcall_info_cache,
    ) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    static mut zend_empty_string: *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_update(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn _convert_to_string(op: *mut zval);
    static mut executor_globals: zend_executor_globals;
    fn zend_stack_init(stack: *mut zend_stack, size: ::core::ffi::c_int);
    fn zend_stack_push(
        stack: *mut zend_stack,
        element: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn zend_stack_top(stack: *const zend_stack) -> *mut ::core::ffi::c_void;
    fn zend_stack_del_top(stack: *mut zend_stack);
    fn zend_stack_destroy(stack: *mut zend_stack);
    fn zend_stack_base(stack: *const zend_stack) -> *mut ::core::ffi::c_void;
    fn zend_stack_count(stack: *const zend_stack) -> ::core::ffi::c_int;
    fn zend_stack_apply_with_argument(
        stack: *mut zend_stack,
        type_0: zend_stack_apply_direction,
        apply_function: Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *mut ::core::ffi::c_void,
            ) -> ::core::ffi::c_int,
        >,
        arg: *mut ::core::ffi::c_void,
    );
    fn zend_get_executed_filename_ex() -> *mut zend_string;
    fn zend_get_executed_lineno() -> uint32_t;
    fn zend_is_executing() -> bool;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn php_header() -> bool;
    fn php_url_scanner_add_var(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        value: *const ::core::ffi::c_char,
        value_len: size_t,
        encode: bool,
    ) -> zend_result;
    fn php_url_scanner_reset_vars() -> zend_result;
    static mut sapi_module: sapi_module_struct;
    static mut sapi_globals: sapi_globals_struct;
    fn sapi_flush() -> ::core::ffi::c_int;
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
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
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
pub type zend_string_init_interned_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string>;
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
pub struct _zend_fcall_info {
    pub size: size_t,
    pub function_name: zval,
    pub retval: *mut zval,
    pub params: *mut zval,
    pub object: *mut zend_object,
    pub param_count: uint32_t,
    pub named_params: *mut HashTable,
}
pub type zend_fcall_info = _zend_fcall_info;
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
pub type zend_stack_apply_direction = ::core::ffi::c_uint;
pub const ZEND_STACK_APPLY_BOTTOMUP: zend_stack_apply_direction = 1;
pub const ZEND_STACK_APPLY_TOPDOWN: zend_stack_apply_direction = 0;
pub type zend_function_entry = _zend_function_entry;
pub type _php_output_handler_status_t = ::core::ffi::c_uint;
pub const PHP_OUTPUT_HANDLER_NO_DATA: _php_output_handler_status_t = 2;
pub const PHP_OUTPUT_HANDLER_SUCCESS: _php_output_handler_status_t = 1;
pub const PHP_OUTPUT_HANDLER_FAILURE: _php_output_handler_status_t = 0;
pub type php_output_handler_status_t = _php_output_handler_status_t;
pub type _php_output_handler_hook_t = ::core::ffi::c_uint;
pub const PHP_OUTPUT_HANDLER_HOOK_LAST: _php_output_handler_hook_t = 5;
pub const PHP_OUTPUT_HANDLER_HOOK_DISABLE: _php_output_handler_hook_t = 4;
pub const PHP_OUTPUT_HANDLER_HOOK_IMMUTABLE: _php_output_handler_hook_t = 3;
pub const PHP_OUTPUT_HANDLER_HOOK_GET_LEVEL: _php_output_handler_hook_t = 2;
pub const PHP_OUTPUT_HANDLER_HOOK_GET_FLAGS: _php_output_handler_hook_t = 1;
pub const PHP_OUTPUT_HANDLER_HOOK_GET_OPAQ: _php_output_handler_hook_t = 0;
pub type php_output_handler_hook_t = _php_output_handler_hook_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_output_buffer {
    pub data: *mut ::core::ffi::c_char,
    pub size: size_t,
    pub used: size_t,
    pub free__reserved: [u8; 4],
    pub c2rust_padding: [u8; 4],
}

// Hand-written bitfield accessors (round 9): the c2rust-bitfields
// derive was dropped (the crate is not a dependency). Bit layout
// mirrors main/php_output.h; the storage field holds the u32
// little-endian, `free` is bit 0.
impl _php_output_buffer {
    pub fn free(&self) -> u32 {
        u32::from_le_bytes(self.free__reserved) & 1
    }
    pub fn set_free(&mut self, value: u32) {
        let mut bits = u32::from_le_bytes(self.free__reserved);
        bits = (bits & !1) | (value & 1);
        self.free__reserved = bits.to_le_bytes();
    }
}
pub type php_output_buffer = _php_output_buffer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_output_context {
    pub op: ::core::ffi::c_int,
    pub in_0: php_output_buffer,
    pub out: php_output_buffer,
}
pub type php_output_context = _php_output_context;
pub type php_output_handler_func_t = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_char,
        size_t,
        *mut *mut ::core::ffi::c_char,
        *mut size_t,
        ::core::ffi::c_int,
    ) -> (),
>;
pub type php_output_handler_context_func_t = Option<
    unsafe extern "C" fn(*mut *mut ::core::ffi::c_void, *mut php_output_context) -> zend_result,
>;
pub type php_output_handler_conflict_check_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> zend_result>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_output_handler {
    pub name: *mut zend_string,
    pub flags: ::core::ffi::c_int,
    pub level: ::core::ffi::c_int,
    pub size: size_t,
    pub buffer: php_output_buffer,
    pub opaq: *mut ::core::ffi::c_void,
    pub dtor: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub func: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub user: *mut php_output_handler_user_func_t,
    pub internal: php_output_handler_context_func_t,
}
pub type php_output_handler_user_func_t = _php_output_handler_user_func_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_output_handler_user_func_t {
    pub fci: zend_fcall_info,
    pub fcc: zend_fcall_info_cache,
    pub zoh: zval,
}
pub type php_output_handler_alias_ctor_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_char,
        size_t,
        size_t,
        ::core::ffi::c_int,
    ) -> *mut _php_output_handler,
>;
pub type php_output_handler = _php_output_handler;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_output_globals {
    pub handlers: zend_stack,
    pub active: *mut php_output_handler,
    pub running: *mut php_output_handler,
    pub output_start_filename: *mut zend_string,
    pub output_start_lineno: ::core::ffi::c_int,
    pub flags: ::core::ffi::c_int,
}
pub type zend_output_globals = _zend_output_globals;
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
    pub options_cache: [C2RustUnnamed_16; 5],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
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
    pub post_handler:
        Option<unsafe extern "C" fn(*mut ::core::ffi::c_char, *mut ::core::ffi::c_void) -> ()>,
}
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
pub type sapi_module_struct = _sapi_module_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_module_struct {
    pub name: *mut ::core::ffi::c_char,
    pub pretty_name: *mut ::core::ffi::c_char,
    pub startup: Option<unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int>,
    pub shutdown: Option<unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int>,
    pub activate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub deactivate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub ub_write: Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t>,
    pub flush: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub get_stat: Option<unsafe extern "C" fn() -> *mut zend_stat_t>,
    pub getenv: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> *mut ::core::ffi::c_char,
    >,
    pub sapi_error:
        Option<unsafe extern "C" fn(::core::ffi::c_int, *const ::core::ffi::c_char, ...) -> ()>,
    pub header_handler: Option<
        unsafe extern "C" fn(
            *mut sapi_header_struct,
            sapi_header_op_enum,
            *mut sapi_headers_struct,
        ) -> ::core::ffi::c_int,
    >,
    pub send_headers: Option<unsafe extern "C" fn(*mut sapi_headers_struct) -> ::core::ffi::c_int>,
    pub send_header:
        Option<unsafe extern "C" fn(*mut sapi_header_struct, *mut ::core::ffi::c_void) -> ()>,
    pub read_post: Option<unsafe extern "C" fn(*mut ::core::ffi::c_char, size_t) -> size_t>,
    pub read_cookies: Option<unsafe extern "C" fn() -> *mut ::core::ffi::c_char>,
    pub register_server_variables: Option<unsafe extern "C" fn(*mut zval) -> ()>,
    pub log_message:
        Option<unsafe extern "C" fn(*const ::core::ffi::c_char, ::core::ffi::c_int) -> ()>,
    pub get_request_time: Option<unsafe extern "C" fn(*mut ::core::ffi::c_double) -> zend_result>,
    pub terminate_process: Option<unsafe extern "C" fn() -> ()>,
    pub php_ini_path_override: *mut ::core::ffi::c_char,
    pub default_post_reader: Option<unsafe extern "C" fn() -> ()>,
    pub treat_data:
        Option<unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_char, *mut zval) -> ()>,
    pub executable_location: *mut ::core::ffi::c_char,
    pub php_ini_ignore: ::core::ffi::c_int,
    pub php_ini_ignore_cwd: ::core::ffi::c_int,
    pub get_fd: Option<unsafe extern "C" fn(*mut ::core::ffi::c_int) -> ::core::ffi::c_int>,
    pub force_http_10: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub get_target_uid: Option<unsafe extern "C" fn(*mut uid_t) -> ::core::ffi::c_int>,
    pub get_target_gid: Option<unsafe extern "C" fn(*mut gid_t) -> ::core::ffi::c_int>,
    pub input_filter: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *const ::core::ffi::c_char,
            *mut *mut ::core::ffi::c_char,
            size_t,
            *mut size_t,
        ) -> ::core::ffi::c_uint,
    >,
    pub ini_defaults: Option<unsafe extern "C" fn(*mut HashTable) -> ()>,
    pub phpinfo_as_text: ::core::ffi::c_int,
    pub ini_entries: *const ::core::ffi::c_char,
    pub additional_functions: *const zend_function_entry,
    pub input_filter_init: Option<unsafe extern "C" fn() -> ::core::ffi::c_uint>,
    pub pre_request_init: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_header_struct {
    pub header: *mut ::core::ffi::c_char,
    pub header_len: size_t,
}
pub type sapi_header_op_enum = ::core::ffi::c_uint;
pub const SAPI_HEADER_SET_STATUS: sapi_header_op_enum = 5;
pub const SAPI_HEADER_DELETE_ALL: sapi_header_op_enum = 4;
pub const SAPI_HEADER_DELETE_PREFIX: sapi_header_op_enum = 3;
pub const SAPI_HEADER_DELETE: sapi_header_op_enum = 2;
pub const SAPI_HEADER_ADD: sapi_header_op_enum = 1;
pub const SAPI_HEADER_REPLACE: sapi_header_op_enum = 0;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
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
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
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
#[inline(always)]
unsafe extern "C" fn add_assoc_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    add_assoc_long_ex(arg, key, strlen(key), n);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_str(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *mut zend_string,
) {
    add_assoc_str_ex(arg, key, strlen(key), str);
}
#[inline(always)]
unsafe extern "C" fn add_next_index_zval(mut arg: *mut zval, mut value: *mut zval) -> zend_result {
    return (if !zend_hash_next_index_insert((*arg).value.arr as *mut HashTable, value as *mut zval)
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[inline(always)]
unsafe extern "C" fn zend_string_addref(mut s: *mut zend_string) -> uint32_t {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return zend_gc_addref(&raw mut (*s).gc);
    }
    return 1 as uint32_t;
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
unsafe extern "C" fn zend_string_equals_cstr(
    mut s1: *const zend_string,
    mut s2: *const ::core::ffi::c_char,
    mut s2_length: size_t,
) -> bool {
    return (*s1).len == s2_length
        && memcmp(
            &raw const (*s1).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0;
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
unsafe extern "C" fn zend_hash_update_mem(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut p: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    p = if zval_gc_flags((*ht).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
        != 0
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
    return zend_hash_update_ptr(ht, key, p);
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
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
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
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
pub const PHP_OUTPUT_HANDLER_WRITE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_OUTPUT_HANDLER_START: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PHP_OUTPUT_HANDLER_CLEAN: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const PHP_OUTPUT_HANDLER_FLUSH: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const PHP_OUTPUT_HANDLER_FINAL: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const PHP_OUTPUT_HANDLER_INTERNAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_OUTPUT_HANDLER_USER: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PHP_OUTPUT_HANDLER_CLEANABLE: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const PHP_OUTPUT_HANDLER_FLUSHABLE: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const PHP_OUTPUT_HANDLER_REMOVABLE: ::core::ffi::c_int = 0x40 as ::core::ffi::c_int;
pub const PHP_OUTPUT_HANDLER_STDFLAGS: ::core::ffi::c_int = 0x70 as ::core::ffi::c_int;
pub const PHP_OUTPUT_HANDLER_STARTED: ::core::ffi::c_int = 0x1000 as ::core::ffi::c_int;
pub const PHP_OUTPUT_HANDLER_DISABLED: ::core::ffi::c_int = 0x2000 as ::core::ffi::c_int;
pub const PHP_OUTPUT_HANDLER_PROCESSED: ::core::ffi::c_int = 0x4000 as ::core::ffi::c_int;
pub const PHP_OUTPUT_HANDLER_PRODUCED_OUTPUT: ::core::ffi::c_int = 0x8000 as ::core::ffi::c_int;
pub const PHP_OUTPUT_POP_TRY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_OUTPUT_POP_FORCE: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PHP_OUTPUT_POP_DISCARD: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const PHP_OUTPUT_POP_SILENT: ::core::ffi::c_int = 0x100 as ::core::ffi::c_int;
pub const PHP_OUTPUT_IMPLICITFLUSH: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PHP_OUTPUT_DISABLED: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const PHP_OUTPUT_WRITTEN: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const PHP_OUTPUT_SENT: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const PHP_OUTPUT_ACTIVE: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const PHP_OUTPUT_LOCKED: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const PHP_OUTPUT_ACTIVATED: ::core::ffi::c_int = 0x100000 as ::core::ffi::c_int;
pub const PHP_OUTPUT_HANDLER_DEFAULT_SIZE: ::core::ffi::c_int = 0x4000 as ::core::ffi::c_int;
#[no_mangle]
pub static mut output_globals: zend_output_globals = _zend_output_globals {
    handlers: _zend_stack {
        size: 0,
        top: 0,
        max: 0,
        elements: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    },
    active: ::core::ptr::null::<php_output_handler>() as *mut php_output_handler,
    running: ::core::ptr::null::<php_output_handler>() as *mut php_output_handler,
    output_start_filename: ::core::ptr::null::<zend_string>() as *mut zend_string,
    output_start_lineno: 0,
    flags: 0,
};
#[no_mangle]
pub static mut php_output_default_handler_name: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"default output handler\0")
};
#[no_mangle]
pub static mut php_output_devnull_handler_name: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"null output handler\0")
};
static mut php_output_handler_aliases: HashTable = _zend_array {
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
static mut php_output_handler_conflicts: HashTable = _zend_array {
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
static mut php_output_handler_reverse_conflicts: HashTable = _zend_array {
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
#[inline]
unsafe extern "C" fn php_output_init_globals(mut G: *mut zend_output_globals) {
    memset(
        G as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_output_globals>() as size_t,
    );
}
unsafe extern "C" fn php_output_stdout(
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
) -> size_t {
    fwrite(
        str as *const ::core::ffi::c_void,
        1 as size_t,
        str_len,
        stdout,
    );
    return str_len;
}
unsafe extern "C" fn php_output_stderr(
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
) -> size_t {
    fwrite(
        str as *const ::core::ffi::c_void,
        1 as size_t,
        str_len,
        stderr,
    );
    return str_len;
}
pub static mut php_output_direct: Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
> = unsafe {
    Some(php_output_stderr as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t)
};
unsafe extern "C" fn php_output_header() {
    if php_zend_type_core::value_is_zero(sapi_globals.headers_sent) {
        if php_zend_type_core::ptr_is_absent(output_globals.output_start_filename.is_null()) {
            if zend_is_compiling() {
                output_globals.output_start_filename = zend_get_compiled_filename();
                output_globals.output_start_lineno = zend_get_compiled_lineno();
            } else if zend_is_executing() {
                output_globals.output_start_filename = zend_get_executed_filename_ex();
                output_globals.output_start_lineno =
                    zend_get_executed_lineno() as ::core::ffi::c_int;
            }
            if php_zend_type_core::ptr_is_present(output_globals.output_start_filename.is_null()) {
                zend_string_addref(output_globals.output_start_filename as *mut zend_string);
            }
        }
        if !php_header() {
            output_globals.flags |= PHP_OUTPUT_DISABLED;
        }
    }
}
unsafe extern "C" fn reverse_conflict_dtor(mut zv: *mut zval) {
    let mut ht: *mut HashTable = (*zv).value.ptr as *mut HashTable;
    zend_hash_destroy(ht);
}
#[no_mangle]
pub unsafe extern "C" fn php_output_startup() {
    php_output_init_globals(&raw mut output_globals);
    _zend_hash_init(
        &raw mut php_output_handler_aliases,
        8 as uint32_t,
        None,
        1 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut php_output_handler_conflicts,
        8 as uint32_t,
        None,
        1 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut php_output_handler_reverse_conflicts,
        8 as uint32_t,
        Some(reverse_conflict_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
    php_output_direct = Some(
        php_output_stdout as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
    )
        as Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t>;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_shutdown() {
    php_output_direct = Some(
        php_output_stderr as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
    )
        as Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t>;
    zend_hash_destroy(&raw mut php_output_handler_aliases);
    zend_hash_destroy(&raw mut php_output_handler_conflicts);
    zend_hash_destroy(&raw mut php_output_handler_reverse_conflicts);
}
#[no_mangle]
pub unsafe extern "C" fn php_output_activate() -> ::core::ffi::c_int {
    memset(
        &raw mut output_globals as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_output_globals>() as size_t,
    );
    zend_stack_init(
        &raw mut output_globals.handlers,
        ::core::mem::size_of::<*mut php_output_handler>() as ::core::ffi::c_int,
    );
    output_globals.flags |= PHP_OUTPUT_ACTIVATED;
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_deactivate() {
    let mut handler: *mut *mut php_output_handler =
        ::core::ptr::null_mut::<*mut php_output_handler>();
    if php_zend_type_core::flags_any_set(output_globals.flags, PHP_OUTPUT_ACTIVATED) {
        php_output_header();
        output_globals.flags ^= PHP_OUTPUT_ACTIVATED;
        output_globals.active = ::core::ptr::null_mut::<php_output_handler>();
        output_globals.running = ::core::ptr::null_mut::<php_output_handler>();
        if php_zend_type_core::ptr_is_present(output_globals.handlers.elements.is_null()) {
            loop {
                handler = zend_stack_top(&raw mut output_globals.handlers)
                    as *mut *mut php_output_handler;
                if php_zend_type_core::ptr_is_absent(handler.is_null()) {
                    break;
                }
                zend_stack_del_top(&raw mut output_globals.handlers);
                output_globals.active = ::core::ptr::null_mut::<php_output_handler>();
                php_output_handler_free(handler);
            }
        }
        zend_stack_destroy(&raw mut output_globals.handlers);
    }
    if php_zend_type_core::ptr_is_present(output_globals.output_start_filename.is_null()) {
        zend_string_release(output_globals.output_start_filename as *mut zend_string);
        output_globals.output_start_filename = ::core::ptr::null_mut::<zend_string>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_output_set_status(mut status: ::core::ffi::c_int) {
    output_globals.flags =
        output_globals.flags & !(0xf as ::core::ffi::c_int) | status & 0xf as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_get_status() -> ::core::ffi::c_int {
    return (output_globals.flags
        | (if php_zend_type_core::ptr_is_present(output_globals.active.is_null()) {
            PHP_OUTPUT_ACTIVE
        } else {
            0 as ::core::ffi::c_int
        })
        | (if php_zend_type_core::ptr_is_present(output_globals.running.is_null()) {
            PHP_OUTPUT_LOCKED
        } else {
            0 as ::core::ffi::c_int
        }))
        & 0xff as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_write_unbuffered(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> size_t {
    if php_zend_type_core::flags_any_set(output_globals.flags, PHP_OUTPUT_ACTIVATED) {
        return sapi_module.ub_write.expect("non-null function pointer")(str, len);
    }
    return php_output_direct.expect("non-null function pointer")(str, len);
}
#[no_mangle]
pub unsafe extern "C" fn php_output_write(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> size_t {
    if php_zend_type_core::flags_any_set(output_globals.flags, PHP_OUTPUT_ACTIVATED) {
        php_output_op(PHP_OUTPUT_HANDLER_WRITE, str, len);
        return len;
    }
    if php_zend_type_core::flags_any_set(output_globals.flags, PHP_OUTPUT_DISABLED) {
        return 0 as size_t;
    }
    return php_output_direct.expect("non-null function pointer")(str, len);
}
#[no_mangle]
pub unsafe extern "C" fn php_output_flush() -> zend_result {
    let mut context: php_output_context = _php_output_context {
        op: 0,
        in_0: _php_output_buffer {
            data: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
            used: 0,
            free__reserved: [0; 4],
            c2rust_padding: [0; 4],
        },
        out: _php_output_buffer {
            data: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
            used: 0,
            free__reserved: [0; 4],
            c2rust_padding: [0; 4],
        },
    };
    if php_zend_type_core::ptr_is_present(output_globals.active.is_null())
        && php_zend_type_core::flags_any_set((*output_globals.active).flags, PHP_OUTPUT_HANDLER_FLUSHABLE)
    {
        php_output_context_init(&raw mut context, PHP_OUTPUT_HANDLER_FLUSH);
        php_output_handler_op(output_globals.active, &raw mut context);
        if php_zend_type_core::ptr_is_present(context.out.data.is_null()) && php_zend_type_core::value_is_nonzero(context.out.used) {
            zend_stack_del_top(&raw mut output_globals.handlers);
            php_output_write(context.out.data, context.out.used);
            zend_stack_push(
                &raw mut output_globals.handlers,
                &raw mut output_globals.active as *const ::core::ffi::c_void,
            );
        }
        php_output_context_dtor(&raw mut context);
        return SUCCESS;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_flush_all() {
    if php_zend_type_core::ptr_is_present(output_globals.active.is_null()) {
        php_output_op(
            PHP_OUTPUT_HANDLER_FLUSH,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_output_clean() -> zend_result {
    let mut context: php_output_context = _php_output_context {
        op: 0,
        in_0: _php_output_buffer {
            data: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
            used: 0,
            free__reserved: [0; 4],
            c2rust_padding: [0; 4],
        },
        out: _php_output_buffer {
            data: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
            used: 0,
            free__reserved: [0; 4],
            c2rust_padding: [0; 4],
        },
    };
    if php_zend_type_core::ptr_is_present(output_globals.active.is_null())
        && php_zend_type_core::flags_any_set((*output_globals.active).flags, PHP_OUTPUT_HANDLER_CLEANABLE)
    {
        php_output_context_init(&raw mut context, PHP_OUTPUT_HANDLER_CLEAN);
        php_output_handler_op(output_globals.active, &raw mut context);
        php_output_context_dtor(&raw mut context);
        return SUCCESS;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_clean_all() {
    let mut context: php_output_context = _php_output_context {
        op: 0,
        in_0: _php_output_buffer {
            data: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
            used: 0,
            free__reserved: [0; 4],
            c2rust_padding: [0; 4],
        },
        out: _php_output_buffer {
            data: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
            used: 0,
            free__reserved: [0; 4],
            c2rust_padding: [0; 4],
        },
    };
    if php_zend_type_core::ptr_is_present(output_globals.active.is_null()) {
        php_output_context_init(&raw mut context, PHP_OUTPUT_HANDLER_CLEAN);
        zend_stack_apply_with_argument(
            &raw mut output_globals.handlers,
            ZEND_STACK_APPLY_TOPDOWN,
            Some(
                php_output_stack_apply_clean
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
            &raw mut context as *mut ::core::ffi::c_void,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_output_end() -> zend_result {
    if php_output_stack_pop(PHP_OUTPUT_POP_TRY) != 0 {
        return SUCCESS;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_end_all() {
    while php_zend_type_core::ptr_is_present(output_globals.active.is_null()) && php_output_stack_pop(PHP_OUTPUT_POP_FORCE) != 0 {}
}
#[no_mangle]
pub unsafe extern "C" fn php_output_discard() -> zend_result {
    if php_output_stack_pop(PHP_OUTPUT_POP_DISCARD | PHP_OUTPUT_POP_TRY) != 0 {
        return SUCCESS;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_discard_all() {
    while php_zend_type_core::ptr_is_present(output_globals.active.is_null()) {
        php_output_stack_pop(PHP_OUTPUT_POP_DISCARD | PHP_OUTPUT_POP_FORCE);
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_output_get_level() -> ::core::ffi::c_int {
    return if php_zend_type_core::ptr_is_present(output_globals.active.is_null()) {
        zend_stack_count(&raw mut output_globals.handlers)
    } else {
        0 as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_output_get_contents(mut p: *mut zval) -> zend_result {
    if php_zend_type_core::ptr_is_present(output_globals.active.is_null()) {
        if php_zend_type_core::value_is_nonzero((*output_globals.active).buffer.used) {
            let mut __z: *mut zval = p;
            let mut __s: *mut zend_string = zend_string_init(
                (*output_globals.active).buffer.data,
                (*output_globals.active).buffer.used,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        } else {
            let mut __z_0: *mut zval = p;
            let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        }
        return SUCCESS;
    } else {
        (*p).u1.type_info = IS_NULL as uint32_t;
        return FAILURE;
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_output_get_length(mut p: *mut zval) -> zend_result {
    if php_zend_type_core::ptr_is_present(output_globals.active.is_null()) {
        let mut __z: *mut zval = p;
        (*__z).value.lval = (*output_globals.active).buffer.used as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return SUCCESS;
    } else {
        (*p).u1.type_info = IS_NULL as uint32_t;
        return FAILURE;
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_output_get_active_handler() -> *mut php_output_handler {
    return output_globals.active;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_start_default() -> zend_result {
    let mut handler: *mut php_output_handler = ::core::ptr::null_mut::<php_output_handler>();
    handler = php_output_handler_create_internal(
        &raw const php_output_default_handler_name as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t).wrapping_sub(1 as size_t),
        Some(
            php_output_handler_default_func
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *mut php_output_context,
                ) -> zend_result,
        ),
        0 as size_t,
        PHP_OUTPUT_HANDLER_STDFLAGS,
    );
    if SUCCESS as ::core::ffi::c_int == php_output_handler_start(handler) as ::core::ffi::c_int {
        return SUCCESS;
    }
    php_output_handler_free(&raw mut handler);
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_start_devnull() -> zend_result {
    let mut handler: *mut php_output_handler = ::core::ptr::null_mut::<php_output_handler>();
    handler = php_output_handler_create_internal(
        &raw const php_output_devnull_handler_name as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t).wrapping_sub(1 as size_t),
        Some(
            php_output_handler_devnull_func
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *mut php_output_context,
                ) -> zend_result,
        ),
        PHP_OUTPUT_HANDLER_DEFAULT_SIZE as size_t,
        0 as ::core::ffi::c_int,
    );
    if SUCCESS as ::core::ffi::c_int == php_output_handler_start(handler) as ::core::ffi::c_int {
        return SUCCESS;
    }
    php_output_handler_free(&raw mut handler);
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_start_user(
    mut output_handler: *mut zval,
    mut chunk_size: size_t,
    mut flags: ::core::ffi::c_int,
) -> zend_result {
    let mut handler: *mut php_output_handler = ::core::ptr::null_mut::<php_output_handler>();
    if php_zend_type_core::ptr_is_present(output_handler.is_null()) {
        handler = php_output_handler_create_user(output_handler, chunk_size, flags);
    } else {
        handler = php_output_handler_create_internal(
            &raw const php_output_default_handler_name as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                .wrapping_sub(1 as size_t),
            Some(
                php_output_handler_default_func
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_void,
                        *mut php_output_context,
                    ) -> zend_result,
            ),
            chunk_size,
            flags,
        );
    }
    if SUCCESS as ::core::ffi::c_int == php_output_handler_start(handler) as ::core::ffi::c_int {
        return SUCCESS;
    }
    php_output_handler_free(&raw mut handler);
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_start_internal(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
    mut output_handler: php_output_handler_func_t,
    mut chunk_size: size_t,
    mut flags: ::core::ffi::c_int,
) -> zend_result {
    let mut handler: *mut php_output_handler = ::core::ptr::null_mut::<php_output_handler>();
    handler = php_output_handler_create_internal(
        name,
        name_len,
        Some(
            php_output_handler_compat_func
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *mut php_output_context,
                ) -> zend_result,
        ),
        chunk_size,
        flags,
    );
    php_output_handler_set_context(
        handler,
        ::core::mem::transmute::<php_output_handler_func_t, *mut ::core::ffi::c_void>(
            output_handler,
        ),
        None,
    );
    if SUCCESS as ::core::ffi::c_int == php_output_handler_start(handler) as ::core::ffi::c_int {
        return SUCCESS;
    }
    php_output_handler_free(&raw mut handler);
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_handler_create_user(
    mut output_handler: *mut zval,
    mut chunk_size: size_t,
    mut flags: ::core::ffi::c_int,
) -> *mut php_output_handler {
    let mut handler_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut handler: *mut php_output_handler = ::core::ptr::null_mut::<php_output_handler>();
    let mut alias: php_output_handler_alias_ctor_t = None;
    let mut user: *mut php_output_handler_user_func_t =
        ::core::ptr::null_mut::<php_output_handler_user_func_t>();
    let mut current_block_25: u64;
    match zval_get_type(output_handler) as ::core::ffi::c_int {
        IS_NULL => {
            handler = php_output_handler_create_internal(
                &raw const php_output_default_handler_name as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                    .wrapping_sub(1 as size_t),
                Some(
                    php_output_handler_default_func
                        as unsafe extern "C" fn(
                            *mut *mut ::core::ffi::c_void,
                            *mut php_output_context,
                        ) -> zend_result,
                ),
                chunk_size,
                flags,
            );
            current_block_25 = 15925075030174552612;
        }
        IS_STRING => {
            if (*(*output_handler).value.str_0).len != 0 && {
                alias = php_output_handler_alias(
                    &raw mut (*(*output_handler).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*output_handler).value.str_0).len,
                );
                alias.is_some()
            } {
                handler = alias.expect("non-null function pointer")(
                    &raw mut (*(*output_handler).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*output_handler).value.str_0).len,
                    chunk_size,
                    flags,
                ) as *mut php_output_handler;
                current_block_25 = 15925075030174552612;
            } else {
                current_block_25 = 2878796242487177133;
            }
        }
        _ => {
            current_block_25 = 2878796242487177133;
        }
    }
    match current_block_25 {
        2878796242487177133 => {
            user = _ecalloc(
                1 as size_t,
                ::core::mem::size_of::<php_output_handler_user_func_t>() as size_t,
            ) as *mut php_output_handler_user_func_t;
            if SUCCESS as ::core::ffi::c_int
                == zend_fcall_info_init(
                    output_handler,
                    0 as uint32_t,
                    &raw mut (*user).fci,
                    &raw mut (*user).fcc,
                    &raw mut handler_name,
                    &raw mut error,
                ) as ::core::ffi::c_int
            {
                handler = php_output_handler_init(
                    handler_name,
                    chunk_size,
                    flags & !(0xf00f as ::core::ffi::c_int) | PHP_OUTPUT_HANDLER_USER,
                );
                let mut _z1: *mut zval = &raw mut (*user).zoh;
                let mut _z2: *const zval = output_handler;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc).gc);
                }
                (*handler).func.user = user;
            } else {
                _efree(user as *mut ::core::ffi::c_void);
            }
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                php_error_docref(
                    b"ref.outcontrol\0" as *const u8 as *const ::core::ffi::c_char,
                    E_WARNING,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    error,
                );
                _efree(error as *mut ::core::ffi::c_void);
            }
            if php_zend_type_core::ptr_is_present(handler_name.is_null()) {
                zend_string_release_ex(
                    handler_name as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
            }
        }
        _ => {}
    }
    return handler;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_handler_create_internal(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
    mut output_handler: php_output_handler_context_func_t,
    mut chunk_size: size_t,
    mut flags: ::core::ffi::c_int,
) -> *mut php_output_handler {
    let mut handler: *mut php_output_handler = ::core::ptr::null_mut::<php_output_handler>();
    let mut str: *mut zend_string =
        zend_string_init(name, name_len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    handler = php_output_handler_init(
        str,
        chunk_size,
        flags & !(0xf00f as ::core::ffi::c_int) | PHP_OUTPUT_HANDLER_INTERNAL,
    );
    (*handler).func.internal = output_handler;
    zend_string_release_ex(str as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    return handler;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_handler_set_context(
    mut handler: *mut php_output_handler,
    mut opaq: *mut ::core::ffi::c_void,
    mut dtor: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
) {
    if (*handler).dtor.is_some() && php_zend_type_core::ptr_is_present((*handler).opaq.is_null()) {
        (*handler).dtor.expect("non-null function pointer")((*handler).opaq);
    }
    (*handler).dtor = dtor;
    (*handler).opaq = opaq;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_handler_start(
    mut handler: *mut php_output_handler,
) -> zend_result {
    let mut rconflicts: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut conflict: php_output_handler_conflict_check_t = None;
    if php_zend_type_core::flags_are_clear(output_globals.flags, PHP_OUTPUT_ACTIVATED) {
        return FAILURE;
    }
    if php_zend_type_core::value_is_nonzero(php_output_lock_error(PHP_OUTPUT_HANDLER_START) as ::core::ffi::c_int)
        || php_zend_type_core::ptr_is_absent(handler.is_null())
    {
        return FAILURE;
    }
    conflict = ::core::mem::transmute::<
        *mut ::core::ffi::c_void,
        php_output_handler_conflict_check_t,
    >(zend_hash_find_ptr(
        &raw mut php_output_handler_conflicts,
        (*handler).name as *mut zend_string,
    ));
    if conflict.is_some() {
        if SUCCESS as ::core::ffi::c_int
            != conflict.expect("non-null function pointer")(
                &raw mut (*(*handler).name).val as *mut ::core::ffi::c_char,
                (*(*handler).name).len,
            ) as ::core::ffi::c_int
        {
            return FAILURE;
        }
    }
    rconflicts = zend_hash_find_ptr(
        &raw mut php_output_handler_reverse_conflicts,
        (*handler).name as *mut zend_string,
    ) as *mut HashTable;
    if php_zend_type_core::ptr_is_present(rconflicts.is_null()) {
        let mut __ht: *const HashTable = rconflicts;
        let mut _idx: zend_ulong = 0 as zend_ulong;
        let mut _z: *mut zval = (*__ht)
            .c2rust_unnamed
            .arPacked
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *mut zval = (*__ht)
            .c2rust_unnamed
            .arPacked
            .offset((*__ht).nNumUsed as isize);
        while _z != _end {
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                conflict = ::core::mem::transmute::<
                    *mut ::core::ffi::c_void,
                    php_output_handler_conflict_check_t,
                >((*_z).value.ptr);
                if SUCCESS as ::core::ffi::c_int
                    != conflict.expect("non-null function pointer")(
                        &raw mut (*(*handler).name).val as *mut ::core::ffi::c_char,
                        (*(*handler).name).len,
                    ) as ::core::ffi::c_int
                {
                    return FAILURE;
                }
            }
            _z = _z.offset(1);
            _idx = _idx.wrapping_add(1);
        }
    }
    (*handler).level = zend_stack_push(
        &raw mut output_globals.handlers,
        &raw mut handler as *const ::core::ffi::c_void,
    );
    output_globals.active = handler;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_handler_started(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
) -> bool {
    let mut handlers: *mut *mut php_output_handler =
        ::core::ptr::null_mut::<*mut php_output_handler>();
    let mut i: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = php_output_get_level();
    if php_zend_type_core::value_is_nonzero(count) {
        handlers =
            zend_stack_base(&raw mut output_globals.handlers) as *mut *mut php_output_handler;
        i = 0 as ::core::ffi::c_int;
        while i < count {
            if zend_string_equals_cstr((**handlers.offset(i as isize)).name, name, name_len) {
                return true_0 != 0;
            }
            i += 1;
        }
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_handler_conflict(
    mut handler_new: *const ::core::ffi::c_char,
    mut handler_new_len: size_t,
    mut handler_set: *const ::core::ffi::c_char,
    mut handler_set_len: size_t,
) -> bool {
    if php_output_handler_started(handler_set, handler_set_len) {
        if handler_new_len != handler_set_len
            || memcmp(
                handler_new as *const ::core::ffi::c_void,
                handler_set as *const ::core::ffi::c_void,
                handler_set_len,
            ) != 0
        {
            php_error_docref(
                b"ref.outcontrol\0" as *const u8 as *const ::core::ffi::c_char,
                E_WARNING,
                b"Output handler '%s' conflicts with '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                handler_new,
                handler_set,
            );
        } else {
            php_error_docref(
                b"ref.outcontrol\0" as *const u8 as *const ::core::ffi::c_char,
                E_WARNING,
                b"Output handler '%s' cannot be used twice\0" as *const u8
                    as *const ::core::ffi::c_char,
                handler_new,
            );
        }
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_handler_conflict_register(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
    mut check_func: php_output_handler_conflict_check_t,
) -> zend_result {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_absent(executor_globals.current_module.is_null()) {
        zend_error_noreturn(
            E_ERROR,
            b"Cannot register an output handler conflict outside of MINIT\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    str = zend_string_init_interned.expect("non-null function pointer")(
        name,
        name_len,
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_hash_update_ptr(
        &raw mut php_output_handler_conflicts,
        str as *mut zend_string,
        ::core::mem::transmute::<php_output_handler_conflict_check_t, *mut ::core::ffi::c_void>(
            check_func,
        ),
    );
    zend_string_release_ex(str as *mut zend_string, 1 as ::core::ffi::c_int != 0);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_handler_reverse_conflict_register(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
    mut check_func: php_output_handler_conflict_check_t,
) -> zend_result {
    let mut rev: HashTable = _zend_array {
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
    let mut rev_ptr: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    if php_zend_type_core::ptr_is_absent(executor_globals.current_module.is_null()) {
        zend_error_noreturn(
            E_ERROR,
            b"Cannot register a reverse output handler conflict outside of MINIT\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    rev_ptr = zend_hash_str_find_ptr(
        &raw mut php_output_handler_reverse_conflicts,
        name,
        name_len,
    ) as *mut HashTable;
    if php_zend_type_core::ptr_is_present(rev_ptr.is_null()) {
        return (if !zend_hash_next_index_insert_ptr(
            rev_ptr,
            ::core::mem::transmute::<php_output_handler_conflict_check_t, *mut ::core::ffi::c_void>(
                check_func,
            ),
        )
        .is_null()
        {
            SUCCESS as ::core::ffi::c_int
        } else {
            FAILURE as ::core::ffi::c_int
        }) as zend_result;
    } else {
        let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        _zend_hash_init(
            &raw mut rev,
            8 as uint32_t,
            None,
            1 as ::core::ffi::c_int != 0,
        );
        if zend_hash_next_index_insert_ptr(
            &raw mut rev,
            ::core::mem::transmute::<php_output_handler_conflict_check_t, *mut ::core::ffi::c_void>(
                check_func,
            ),
        )
        .is_null()
        {
            zend_hash_destroy(&raw mut rev);
            return FAILURE;
        }
        str = zend_string_init_interned.expect("non-null function pointer")(
            name,
            name_len,
            1 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        zend_hash_update_mem(
            &raw mut php_output_handler_reverse_conflicts,
            str as *mut zend_string,
            &raw mut rev as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<HashTable>() as size_t,
        );
        zend_string_release_ex(str as *mut zend_string, 1 as ::core::ffi::c_int != 0);
        return SUCCESS;
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_output_handler_alias(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
) -> php_output_handler_alias_ctor_t {
    return ::core::mem::transmute::<*mut ::core::ffi::c_void, php_output_handler_alias_ctor_t>(
        zend_hash_str_find_ptr(&raw mut php_output_handler_aliases, name, name_len),
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_output_handler_alias_register(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
    mut func: php_output_handler_alias_ctor_t,
) -> zend_result {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_absent(executor_globals.current_module.is_null()) {
        zend_error_noreturn(
            E_ERROR,
            b"Cannot register an output handler alias outside of MINIT\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    str = zend_string_init_interned.expect("non-null function pointer")(
        name,
        name_len,
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_hash_update_ptr(
        &raw mut php_output_handler_aliases,
        str as *mut zend_string,
        ::core::mem::transmute::<php_output_handler_alias_ctor_t, *mut ::core::ffi::c_void>(func),
    );
    zend_string_release_ex(str as *mut zend_string, 1 as ::core::ffi::c_int != 0);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_handler_hook(
    mut type_0: php_output_handler_hook_t,
    mut arg: *mut ::core::ffi::c_void,
) -> zend_result {
    if php_zend_type_core::ptr_is_present(output_globals.running.is_null()) {
        match type_0 as ::core::ffi::c_uint {
            0 => {
                let ref mut fresh0 = *(arg as *mut *mut *mut ::core::ffi::c_void);
                *fresh0 = &raw mut (*output_globals.running).opaq;
                return SUCCESS;
            }
            1 => {
                *(arg as *mut ::core::ffi::c_int) = (*output_globals.running).flags;
                return SUCCESS;
            }
            2 => {
                *(arg as *mut ::core::ffi::c_int) = (*output_globals.running).level;
                return SUCCESS;
            }
            3 => {
                (*output_globals.running).flags &=
                    !(PHP_OUTPUT_HANDLER_REMOVABLE | PHP_OUTPUT_HANDLER_CLEANABLE);
                return SUCCESS;
            }
            4 => {
                (*output_globals.running).flags |= PHP_OUTPUT_HANDLER_DISABLED;
                return SUCCESS;
            }
            _ => {}
        }
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn php_output_handler_dtor(mut handler: *mut php_output_handler) {
    if php_zend_type_core::ptr_is_present((*handler).name.is_null()) {
        zend_string_release_ex(
            (*handler).name as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
    if php_zend_type_core::ptr_is_present((*handler).buffer.data.is_null()) {
        _efree((*handler).buffer.data as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::flags_any_set((*handler).flags, PHP_OUTPUT_HANDLER_USER) {
        zval_ptr_dtor(&raw mut (*(*handler).func.user).zoh);
        _efree((*handler).func.user as *mut ::core::ffi::c_void);
    }
    if (*handler).dtor.is_some() && php_zend_type_core::ptr_is_present((*handler).opaq.is_null()) {
        (*handler).dtor.expect("non-null function pointer")((*handler).opaq);
    }
    memset(
        handler as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_output_handler>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_output_handler_free(mut h: *mut *mut php_output_handler) {
    let mut handler: *mut php_output_handler = *h;
    if php_zend_type_core::ptr_is_present(handler.is_null()) {
        *h = ::core::ptr::null_mut::<php_output_handler>();
        php_output_handler_dtor(handler);
        _efree(handler as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_output_set_implicit_flush(mut flush: ::core::ffi::c_int) {
    if php_zend_type_core::value_is_nonzero(flush) {
        output_globals.flags |= PHP_OUTPUT_IMPLICITFLUSH;
    } else {
        output_globals.flags &= !PHP_OUTPUT_IMPLICITFLUSH;
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_output_get_start_filename() -> *const ::core::ffi::c_char {
    return if php_zend_type_core::ptr_is_present(output_globals.output_start_filename.is_null()) {
        &raw mut (*output_globals.output_start_filename).val as *mut ::core::ffi::c_char
    } else {
        ::core::ptr::null_mut::<::core::ffi::c_char>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_output_get_start_lineno() -> ::core::ffi::c_int {
    return output_globals.output_start_lineno;
}
#[inline]
unsafe extern "C" fn php_output_lock_error(mut op: ::core::ffi::c_int) -> bool {
    if php_zend_type_core::value_is_nonzero(op) && php_zend_type_core::ptr_is_present(output_globals.active.is_null()) && php_zend_type_core::ptr_is_present(output_globals.running.is_null()) {
        php_output_deactivate();
        php_error_docref(
            b"ref.outcontrol\0" as *const u8 as *const ::core::ffi::c_char,
            E_ERROR,
            b"Cannot use output buffering in output buffering display handlers\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[inline]
unsafe extern "C" fn php_output_context_init(
    mut context: *mut php_output_context,
    mut op: ::core::ffi::c_int,
) {
    memset(
        context as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_output_context>() as size_t,
    );
    (*context).op = op;
}
#[inline]
unsafe extern "C" fn php_output_context_reset(mut context: *mut php_output_context) {
    let mut op: ::core::ffi::c_int = (*context).op;
    php_output_context_dtor(context);
    memset(
        context as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_output_context>() as size_t,
    );
    (*context).op = op;
}
#[inline]
unsafe extern "C" fn php_output_context_feed(
    mut context: *mut php_output_context,
    mut data: *mut ::core::ffi::c_char,
    mut size: size_t,
    mut used: size_t,
    mut free_0: bool,
) {
    if php_zend_type_core::value_is_nonzero((*context).in_0.free() as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present((*context).in_0.data.is_null()) {
        _efree((*context).in_0.data as *mut ::core::ffi::c_void);
    }
    (*context).in_0.data = data;
    (*context).in_0.used = used;
    (*context).in_0.set_free(free_0 as uint32_t as uint32_t);
    (*context).in_0.size = size;
}
#[inline]
unsafe extern "C" fn php_output_context_swap(mut context: *mut php_output_context) {
    if php_zend_type_core::value_is_nonzero((*context).in_0.free() as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present((*context).in_0.data.is_null()) {
        _efree((*context).in_0.data as *mut ::core::ffi::c_void);
    }
    (*context).in_0.data = (*context).out.data;
    (*context).in_0.used = (*context).out.used;
    (*context).in_0.set_free((*context).out.free() as uint32_t);
    (*context).in_0.size = (*context).out.size;
    (*context).out.data = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*context).out.used = 0 as size_t;
    (*context).out.set_free(0 as uint32_t as uint32_t);
    (*context).out.size = 0 as size_t;
}
#[inline]
unsafe extern "C" fn php_output_context_pass(mut context: *mut php_output_context) {
    (*context).out.data = (*context).in_0.data;
    (*context).out.used = (*context).in_0.used;
    (*context).out.size = (*context).in_0.size;
    (*context).out.set_free((*context).in_0.free() as uint32_t);
    (*context).in_0.data = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*context).in_0.used = 0 as size_t;
    (*context).in_0.set_free(0 as uint32_t as uint32_t);
    (*context).in_0.size = 0 as size_t;
}
#[inline]
unsafe extern "C" fn php_output_context_dtor(mut context: *mut php_output_context) {
    if php_zend_type_core::value_is_nonzero((*context).in_0.free() as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present((*context).in_0.data.is_null()) {
        _efree((*context).in_0.data as *mut ::core::ffi::c_void);
        (*context).in_0.data = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::value_is_nonzero((*context).out.free() as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present((*context).out.data.is_null()) {
        _efree((*context).out.data as *mut ::core::ffi::c_void);
        (*context).out.data = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
}
#[inline]
unsafe extern "C" fn php_output_handler_init(
    mut name: *mut zend_string,
    mut chunk_size: size_t,
    mut flags: ::core::ffi::c_int,
) -> *mut php_output_handler {
    let mut handler: *mut php_output_handler = ::core::ptr::null_mut::<php_output_handler>();
    handler = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<php_output_handler>() as size_t,
    ) as *mut php_output_handler;
    (*handler).name = zend_string_copy(name as *mut zend_string) as *mut zend_string;
    (*handler).size = chunk_size;
    (*handler).flags = flags;
    (*handler).buffer.size = if php_zend_type_core::value_is_positive(chunk_size) {
        chunk_size.wrapping_add((0x1000 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
            & !(0x1000 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
    } else {
        PHP_OUTPUT_HANDLER_DEFAULT_SIZE as size_t
    };
    (*handler).buffer.data = (if 0 != 0 {
        if (*handler).buffer.size <= 8 as size_t {
            _emalloc_8()
        } else if (*handler).buffer.size <= 16 as size_t {
            _emalloc_16()
        } else if (*handler).buffer.size <= 24 as size_t {
            _emalloc_24()
        } else if (*handler).buffer.size <= 32 as size_t {
            _emalloc_32()
        } else if (*handler).buffer.size <= 40 as size_t {
            _emalloc_40()
        } else if (*handler).buffer.size <= 48 as size_t {
            _emalloc_48()
        } else if (*handler).buffer.size <= 56 as size_t {
            _emalloc_56()
        } else if (*handler).buffer.size <= 64 as size_t {
            _emalloc_64()
        } else if (*handler).buffer.size <= 80 as size_t {
            _emalloc_80()
        } else if (*handler).buffer.size <= 96 as size_t {
            _emalloc_96()
        } else if (*handler).buffer.size <= 112 as size_t {
            _emalloc_112()
        } else if (*handler).buffer.size <= 128 as size_t {
            _emalloc_128()
        } else if (*handler).buffer.size <= 160 as size_t {
            _emalloc_160()
        } else if (*handler).buffer.size <= 192 as size_t {
            _emalloc_192()
        } else if (*handler).buffer.size <= 224 as size_t {
            _emalloc_224()
        } else if (*handler).buffer.size <= 256 as size_t {
            _emalloc_256()
        } else if (*handler).buffer.size <= 320 as size_t {
            _emalloc_320()
        } else if (*handler).buffer.size <= 384 as size_t {
            _emalloc_384()
        } else if (*handler).buffer.size <= 448 as size_t {
            _emalloc_448()
        } else if (*handler).buffer.size <= 512 as size_t {
            _emalloc_512()
        } else if (*handler).buffer.size <= 640 as size_t {
            _emalloc_640()
        } else if (*handler).buffer.size <= 768 as size_t {
            _emalloc_768()
        } else if (*handler).buffer.size <= 896 as size_t {
            _emalloc_896()
        } else if (*handler).buffer.size <= 1024 as size_t {
            _emalloc_1024()
        } else if (*handler).buffer.size <= 1280 as size_t {
            _emalloc_1280()
        } else if (*handler).buffer.size <= 1536 as size_t {
            _emalloc_1536()
        } else if (*handler).buffer.size <= 1792 as size_t {
            _emalloc_1792()
        } else if (*handler).buffer.size <= 2048 as size_t {
            _emalloc_2048()
        } else if (*handler).buffer.size <= 2560 as size_t {
            _emalloc_2560()
        } else if (*handler).buffer.size <= 3072 as size_t {
            _emalloc_3072()
        } else if (*handler).buffer.size <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large((*handler).buffer.size)
        } else {
            _emalloc_huge((*handler).buffer.size)
        }
    } else {
        _emalloc((*handler).buffer.size)
    }) as *mut ::core::ffi::c_char;
    return handler;
}
#[inline]
unsafe extern "C" fn php_output_handler_append(
    mut handler: *mut php_output_handler,
    mut buf: *const php_output_buffer,
) -> bool {
    if php_zend_type_core::value_is_nonzero((*buf).used) {
        output_globals.flags |= PHP_OUTPUT_WRITTEN;
        if (*handler).buffer.size.wrapping_sub((*handler).buffer.used) <= (*buf).used {
            let mut grow_int: size_t = if php_zend_type_core::value_is_positive((*handler).size) {
                (*handler).size.wrapping_add(
                    (0x1000 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                ) & !(0x1000 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
            } else {
                PHP_OUTPUT_HANDLER_DEFAULT_SIZE as size_t
            };
            let mut grow_buf: size_t = if (*buf)
                .used
                .wrapping_sub((*handler).buffer.size.wrapping_sub((*handler).buffer.used))
                > 0 as size_t
            {
                (*buf)
                    .used
                    .wrapping_sub((*handler).buffer.size.wrapping_sub((*handler).buffer.used))
                    .wrapping_add(
                        (0x1000 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                    )
                    & !(0x1000 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
            } else {
                PHP_OUTPUT_HANDLER_DEFAULT_SIZE as size_t
            };
            let mut grow_max: size_t = if grow_int > grow_buf {
                grow_int
            } else {
                grow_buf
            };
            (*handler).buffer.data = _safe_erealloc(
                (*handler).buffer.data as *mut ::core::ffi::c_void,
                1 as size_t,
                (*handler).buffer.size,
                grow_max,
            ) as *mut ::core::ffi::c_char;
            (*handler).buffer.size = (*handler).buffer.size.wrapping_add(grow_max);
        }
        memcpy(
            (*handler)
                .buffer
                .data
                .offset((*handler).buffer.used as isize) as *mut ::core::ffi::c_void,
            (*buf).data as *const ::core::ffi::c_void,
            (*buf).used,
        );
        (*handler).buffer.used = (*handler).buffer.used.wrapping_add((*buf).used);
        if php_zend_type_core::value_is_nonzero((*handler).size) && (*handler).buffer.used >= (*handler).size {
            return if php_zend_type_core::ptr_is_present(output_globals.running.is_null()) {
                true_0
            } else {
                false_0
            } != 0;
        }
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn php_output_handler_op(
    mut handler: *mut php_output_handler,
    mut context: *mut php_output_context,
) -> php_output_handler_status_t {
    let mut status: php_output_handler_status_t = PHP_OUTPUT_HANDLER_FAILURE;
    let mut original_op: ::core::ffi::c_int = (*context).op;
    if php_zend_type_core::flags_any_set((*handler).flags, PHP_OUTPUT_HANDLER_DISABLED) {
        return PHP_OUTPUT_HANDLER_FAILURE;
    }
    if php_output_lock_error((*context).op) {
        return PHP_OUTPUT_HANDLER_FAILURE;
    }
    if (*context).op == PHP_OUTPUT_HANDLER_WRITE
        && php_zend_type_core::ptr_is_present(output_globals.active.is_null())
        && php_zend_type_core::ptr_is_present(output_globals.running.is_null())
    {
        (*handler).flags |= PHP_OUTPUT_HANDLER_PRODUCED_OUTPUT;
    }
    let mut still_have_handler: bool = true_0 != 0;
    if php_zend_type_core::value_is_nonzero(php_output_handler_append(handler, &raw mut (*context).in_0) as ::core::ffi::c_int)
        && php_zend_type_core::value_is_zero((*context).op)
    {
        (*context).op = original_op;
        return PHP_OUTPUT_HANDLER_NO_DATA;
    } else {
        if php_zend_type_core::flags_are_clear((*handler).flags, PHP_OUTPUT_HANDLER_STARTED) {
            (*context).op |= PHP_OUTPUT_HANDLER_START;
        }
        output_globals.running = handler;
        if php_zend_type_core::flags_any_set((*handler).flags, PHP_OUTPUT_HANDLER_USER) {
            let mut ob_args: [zval; 2] = [_zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            }; 2];
            let mut retval: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut __z: *mut zval = (&raw mut ob_args as *mut zval)
                .offset(0 as ::core::ffi::c_int as isize)
                as *mut zval;
            let mut __s: *mut zend_string = zend_string_init(
                (*handler).buffer.data,
                (*handler).buffer.used,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            let mut __z_0: *mut zval = (&raw mut ob_args as *mut zval)
                .offset(1 as ::core::ffi::c_int as isize)
                as *mut zval;
            (*__z_0).value.lval = (*context).op as zend_long;
            (*__z_0).u1.type_info = IS_LONG as uint32_t;
            (*(*handler).func.user).fci.param_count = 2 as uint32_t;
            (*(*handler).func.user).fci.params = &raw mut ob_args as *mut zval;
            (*(*handler).func.user).fci.retval = &raw mut retval;
            if SUCCESS as ::core::ffi::c_int
                == zend_call_function(
                    &raw mut (*(*handler).func.user).fci,
                    &raw mut (*(*handler).func.user).fcc,
                ) as ::core::ffi::c_int
                && zval_get_type(&raw mut retval) as ::core::ffi::c_int != IS_UNDEF
            {
                if php_zend_type_core::flags_any_set((*handler).flags, PHP_OUTPUT_HANDLER_PRODUCED_OUTPUT) {
                    (*handler).flags |= PHP_OUTPUT_HANDLER_DISABLED;
                    if php_zend_type_core::flags_any_set((*handler).flags, PHP_OUTPUT_HANDLER_PRODUCED_OUTPUT) {
                        (*handler).flags &= !PHP_OUTPUT_HANDLER_PRODUCED_OUTPUT;
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_DEPRECATED,
                            b"Producing output from user output handler %s is deprecated\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*(*handler).name).val as *mut ::core::ffi::c_char,
                        );
                    }
                    still_have_handler = false_0 != 0;
                    let mut handler_count: ::core::ffi::c_int = php_output_get_level();
                    if php_zend_type_core::value_is_nonzero(handler_count) {
                        let mut handlers: *mut *mut php_output_handler =
                            zend_stack_base(&raw mut output_globals.handlers)
                                as *mut *mut php_output_handler;
                        let mut handler_num: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                        while handler_num < handler_count {
                            let mut curr_handler: *mut php_output_handler =
                                *handlers.offset(handler_num as isize);
                            if curr_handler == handler {
                                (*handler).flags &= !PHP_OUTPUT_HANDLER_DISABLED;
                                still_have_handler = true_0 != 0;
                                break;
                            } else {
                                handler_num += 1;
                            }
                        }
                    }
                }
                if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_FALSE {
                    status = PHP_OUTPUT_HANDLER_FAILURE;
                } else {
                    status = PHP_OUTPUT_HANDLER_NO_DATA;
                    if zval_get_type(&raw mut retval) as ::core::ffi::c_int != IS_FALSE
                        && zval_get_type(&raw mut retval) as ::core::ffi::c_int != IS_TRUE
                    {
                        if zval_get_type(&raw mut retval) as ::core::ffi::c_int != IS_STRING {
                            _convert_to_string(&raw mut retval);
                        }
                        if php_zend_type_core::value_is_nonzero((*retval.value.str_0).len) {
                            (*context).out.data = _estrndup(
                                &raw mut (*retval.value.str_0).val as *mut ::core::ffi::c_char,
                                (*retval.value.str_0).len,
                            );
                            (*context).out.used = (*retval.value.str_0).len;
                            (*context).out.set_free(1 as uint32_t as uint32_t);
                            status = PHP_OUTPUT_HANDLER_SUCCESS;
                        }
                    }
                }
            } else {
                status = PHP_OUTPUT_HANDLER_FAILURE;
            }
            zval_ptr_dtor(
                (&raw mut ob_args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
                    as *mut zval,
            );
            zval_ptr_dtor(
                (&raw mut ob_args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
                    as *mut zval,
            );
            zval_ptr_dtor(&raw mut retval);
        } else {
            php_output_context_feed(
                context,
                (*handler).buffer.data,
                (*handler).buffer.size,
                (*handler).buffer.used,
                0 as ::core::ffi::c_int != 0,
            );
            if SUCCESS as ::core::ffi::c_int
                == (*handler).func.internal.expect("non-null function pointer")(
                    &raw mut (*handler).opaq,
                    context,
                ) as ::core::ffi::c_int
            {
                if php_zend_type_core::value_is_nonzero((*context).out.used) {
                    status = PHP_OUTPUT_HANDLER_SUCCESS;
                } else {
                    status = PHP_OUTPUT_HANDLER_NO_DATA;
                }
            } else {
                status = PHP_OUTPUT_HANDLER_FAILURE;
            }
        }
        if still_have_handler {
            (*handler).flags |= PHP_OUTPUT_HANDLER_STARTED;
        }
        output_globals.running = ::core::ptr::null_mut::<php_output_handler>();
    }
    if !still_have_handler {
        return status;
    }
    let mut current_block_101: u64;
    match status as ::core::ffi::c_uint {
        0 => {
            (*handler).flags |= PHP_OUTPUT_HANDLER_DISABLED;
            if php_zend_type_core::ptr_is_present((*context).out.data.is_null()) && php_zend_type_core::value_is_nonzero((*context).out.free() as ::core::ffi::c_int) {
                _efree((*context).out.data as *mut ::core::ffi::c_void);
            }
            (*context).out.data = (*handler).buffer.data;
            (*context).out.used = (*handler).buffer.used;
            (*context).out.set_free(1 as uint32_t as uint32_t);
            (*handler).buffer.data = ::core::ptr::null_mut::<::core::ffi::c_char>();
            (*handler).buffer.used = 0 as size_t;
            (*handler).buffer.size = 0 as size_t;
            current_block_101 = 8062065914618164218;
        }
        2 => {
            php_output_context_reset(context);
            current_block_101 = 12672518555281645392;
        }
        1 => {
            current_block_101 = 12672518555281645392;
        }
        _ => {
            current_block_101 = 8062065914618164218;
        }
    }
    match current_block_101 {
        12672518555281645392 => {
            (*handler).buffer.used = 0 as size_t;
            (*handler).flags |= PHP_OUTPUT_HANDLER_PROCESSED;
        }
        _ => {}
    }
    (*context).op = original_op;
    return status;
}
#[inline]
unsafe extern "C" fn php_output_op(
    mut op: ::core::ffi::c_int,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) {
    let mut context: php_output_context = _php_output_context {
        op: 0,
        in_0: _php_output_buffer {
            data: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
            used: 0,
            free__reserved: [0; 4],
            c2rust_padding: [0; 4],
        },
        out: _php_output_buffer {
            data: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
            used: 0,
            free__reserved: [0; 4],
            c2rust_padding: [0; 4],
        },
    };
    let mut active: *mut *mut php_output_handler =
        ::core::ptr::null_mut::<*mut php_output_handler>();
    let mut obh_cnt: ::core::ffi::c_int = 0;
    if php_output_lock_error(op) {
        return;
    }
    php_output_context_init(&raw mut context, op);
    if php_zend_type_core::ptr_is_present(output_globals.active.is_null()) && {
        obh_cnt = zend_stack_count(&raw mut output_globals.handlers);
        php_zend_type_core::value_is_nonzero(obh_cnt)
    } {
        context.in_0.data = str as *mut ::core::ffi::c_char;
        context.in_0.used = len;
        if obh_cnt > 1 as ::core::ffi::c_int {
            zend_stack_apply_with_argument(
                &raw mut output_globals.handlers,
                ZEND_STACK_APPLY_TOPDOWN,
                Some(
                    php_output_stack_apply_op
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut ::core::ffi::c_void,
                        ) -> ::core::ffi::c_int,
                ),
                &raw mut context as *mut ::core::ffi::c_void,
            );
        } else {
            active =
                zend_stack_top(&raw mut output_globals.handlers) as *mut *mut php_output_handler;
            if php_zend_type_core::ptr_is_present(active.is_null()) && (**active).flags & PHP_OUTPUT_HANDLER_DISABLED == 0 {
                php_output_handler_op(*active, &raw mut context);
            } else {
                php_output_context_pass(&raw mut context);
            }
        }
    } else {
        context.out.data = str as *mut ::core::ffi::c_char;
        context.out.used = len;
    }
    if php_zend_type_core::ptr_is_present(context.out.data.is_null()) && php_zend_type_core::value_is_nonzero(context.out.used) {
        php_output_header();
        if php_zend_type_core::flags_are_clear(output_globals.flags, PHP_OUTPUT_DISABLED) {
            sapi_module.ub_write.expect("non-null function pointer")(
                context.out.data,
                context.out.used,
            );
            if php_zend_type_core::flags_any_set(output_globals.flags, PHP_OUTPUT_IMPLICITFLUSH) {
                sapi_flush();
            }
            output_globals.flags |= PHP_OUTPUT_SENT;
        }
    }
    php_output_context_dtor(&raw mut context);
}
unsafe extern "C" fn php_output_stack_apply_op(
    mut h: *mut ::core::ffi::c_void,
    mut c: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut was_disabled: ::core::ffi::c_int = 0;
    let mut status: php_output_handler_status_t = PHP_OUTPUT_HANDLER_FAILURE;
    let mut handler: *mut php_output_handler = *(h as *mut *mut php_output_handler);
    let mut context: *mut php_output_context = c as *mut php_output_context;
    was_disabled = (*handler).flags & PHP_OUTPUT_HANDLER_DISABLED;
    if php_zend_type_core::value_is_nonzero(was_disabled) {
        status = PHP_OUTPUT_HANDLER_FAILURE;
    } else {
        status = php_output_handler_op(handler, context);
    }
    match status as ::core::ffi::c_uint {
        2 => return 1 as ::core::ffi::c_int,
        1 => {
            if php_zend_type_core::value_is_nonzero((*handler).level) {
                php_output_context_swap(context);
            }
            return 0 as ::core::ffi::c_int;
        }
        0 | _ => {
            if php_zend_type_core::value_is_nonzero(was_disabled) {
                if php_zend_type_core::value_is_zero((*handler).level) {
                    php_output_context_pass(context);
                }
            } else if php_zend_type_core::value_is_nonzero((*handler).level) {
                php_output_context_swap(context);
            }
            return 0 as ::core::ffi::c_int;
        }
    };
}
unsafe extern "C" fn php_output_stack_apply_clean(
    mut h: *mut ::core::ffi::c_void,
    mut c: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut handler: *mut php_output_handler = *(h as *mut *mut php_output_handler);
    let mut context: *mut php_output_context = c as *mut php_output_context;
    (*handler).buffer.used = 0 as size_t;
    php_output_handler_op(handler, context);
    php_output_context_reset(context);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_output_stack_apply_list(
    mut h: *mut ::core::ffi::c_void,
    mut z: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut handler: *mut php_output_handler = *(h as *mut *mut php_output_handler);
    let mut array: *mut zval = z as *mut zval;
    add_next_index_str(
        array,
        zend_string_copy((*handler).name as *mut zend_string) as *mut zend_string,
    );
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_output_stack_apply_status(
    mut h: *mut ::core::ffi::c_void,
    mut z: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut handler: *mut php_output_handler = *(h as *mut *mut php_output_handler);
    let mut arr: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut array: *mut zval = z as *mut zval;
    add_next_index_zval(array, php_output_handler_status(handler, &raw mut arr));
    return 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn php_output_handler_status(
    mut handler: *mut php_output_handler,
    mut entry: *mut zval,
) -> *mut zval {
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = entry;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_str(
        entry,
        b"name\0" as *const u8 as *const ::core::ffi::c_char,
        zend_string_copy((*handler).name as *mut zend_string) as *mut zend_string,
    );
    add_assoc_long(
        entry,
        b"type\0" as *const u8 as *const ::core::ffi::c_char,
        ((*handler).flags & 0xf as ::core::ffi::c_int) as zend_long,
    );
    add_assoc_long(
        entry,
        b"flags\0" as *const u8 as *const ::core::ffi::c_char,
        (*handler).flags as zend_long,
    );
    add_assoc_long(
        entry,
        b"level\0" as *const u8 as *const ::core::ffi::c_char,
        (*handler).level as zend_long,
    );
    add_assoc_long(
        entry,
        b"chunk_size\0" as *const u8 as *const ::core::ffi::c_char,
        (*handler).size as zend_long,
    );
    add_assoc_long(
        entry,
        b"buffer_size\0" as *const u8 as *const ::core::ffi::c_char,
        (*handler).buffer.size as zend_long,
    );
    add_assoc_long(
        entry,
        b"buffer_used\0" as *const u8 as *const ::core::ffi::c_char,
        (*handler).buffer.used as zend_long,
    );
    return entry;
}
unsafe extern "C" fn php_output_stack_pop(mut flags: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut context: php_output_context = _php_output_context {
        op: 0,
        in_0: _php_output_buffer {
            data: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
            used: 0,
            free__reserved: [0; 4],
            c2rust_padding: [0; 4],
        },
        out: _php_output_buffer {
            data: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
            used: 0,
            free__reserved: [0; 4],
            c2rust_padding: [0; 4],
        },
    };
    let mut current: *mut *mut php_output_handler =
        ::core::ptr::null_mut::<*mut php_output_handler>();
    let mut orphan: *mut php_output_handler = output_globals.active;
    if php_zend_type_core::ptr_is_absent(orphan.is_null()) {
        if php_zend_type_core::flags_are_clear(flags, PHP_OUTPUT_POP_SILENT) {
            php_error_docref(
                b"ref.outcontrol\0" as *const u8 as *const ::core::ffi::c_char,
                E_NOTICE,
                b"Failed to %s buffer. No buffer to %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                if php_zend_type_core::flags_any_set(flags, PHP_OUTPUT_POP_DISCARD) {
                    b"discard\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"send\0" as *const u8 as *const ::core::ffi::c_char
                },
                if php_zend_type_core::flags_any_set(flags, PHP_OUTPUT_POP_DISCARD) {
                    b"discard\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"send\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        return 0 as ::core::ffi::c_int;
    } else if php_zend_type_core::flags_are_clear(flags, PHP_OUTPUT_POP_FORCE)
        && php_zend_type_core::flags_are_clear((*orphan).flags, PHP_OUTPUT_HANDLER_REMOVABLE)
    {
        if php_zend_type_core::flags_are_clear(flags, PHP_OUTPUT_POP_SILENT) {
            php_error_docref(
                b"ref.outcontrol\0" as *const u8 as *const ::core::ffi::c_char,
                E_NOTICE,
                b"Failed to %s buffer of %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
                if php_zend_type_core::flags_any_set(flags, PHP_OUTPUT_POP_DISCARD) {
                    b"discard\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"send\0" as *const u8 as *const ::core::ffi::c_char
                },
                &raw mut (*(*orphan).name).val as *mut ::core::ffi::c_char,
                (*orphan).level,
            );
        }
        return 0 as ::core::ffi::c_int;
    } else {
        php_output_context_init(&raw mut context, PHP_OUTPUT_HANDLER_FINAL);
        if php_zend_type_core::flags_are_clear((*orphan).flags, PHP_OUTPUT_HANDLER_DISABLED) {
            if php_zend_type_core::flags_are_clear((*orphan).flags, PHP_OUTPUT_HANDLER_STARTED) {
                context.op |= PHP_OUTPUT_HANDLER_START;
            }
            if php_zend_type_core::flags_any_set(flags, PHP_OUTPUT_POP_DISCARD) {
                context.op |= PHP_OUTPUT_HANDLER_CLEAN;
            }
            php_output_handler_op(orphan, &raw mut context);
        }
        let mut still_have_handler: bool = false_0 != 0;
        let mut handler_count: ::core::ffi::c_int = php_output_get_level();
        if php_zend_type_core::value_is_nonzero(handler_count) {
            let mut handlers: *mut *mut php_output_handler =
                zend_stack_base(&raw mut output_globals.handlers) as *mut *mut php_output_handler;
            let mut handler_num: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while handler_num < handler_count {
                let mut curr_handler: *mut php_output_handler =
                    *handlers.offset(handler_num as isize);
                if curr_handler == orphan {
                    still_have_handler = true_0 != 0;
                    break;
                } else {
                    handler_num += 1;
                }
            }
        }
        zend_stack_del_top(&raw mut output_globals.handlers);
        current = zend_stack_top(&raw mut output_globals.handlers) as *mut *mut php_output_handler;
        if php_zend_type_core::ptr_is_present(current.is_null()) {
            output_globals.active = *current;
        } else {
            output_globals.active = ::core::ptr::null_mut::<php_output_handler>();
        }
        if php_zend_type_core::ptr_is_present(context.out.data.is_null())
            && php_zend_type_core::value_is_nonzero(context.out.used)
            && php_zend_type_core::flags_are_clear(flags, PHP_OUTPUT_POP_DISCARD)
        {
            php_output_write(context.out.data, context.out.used);
        }
        if still_have_handler {
            php_output_handler_free(&raw mut orphan);
        }
        php_output_context_dtor(&raw mut context);
        return 1 as ::core::ffi::c_int;
    };
}
unsafe extern "C" fn php_output_handler_compat_func(
    mut handler_context: *mut *mut ::core::ffi::c_void,
    mut output_context: *mut php_output_context,
) -> zend_result {
    let mut func: php_output_handler_func_t = *(handler_context as *mut php_output_handler_func_t);
    if func.is_some() {
        let mut out_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut out_len: size_t = 0 as size_t;
        func.expect("non-null function pointer")(
            (*output_context).in_0.data,
            (*output_context).in_0.used,
            &raw mut out_str,
            &raw mut out_len,
            (*output_context).op,
        );
        if php_zend_type_core::ptr_is_present(out_str.is_null()) {
            (*output_context).out.data = out_str;
            (*output_context).out.used = out_len;
            (*output_context).out.set_free(1 as uint32_t as uint32_t);
        } else {
            php_output_context_pass(output_context);
        }
        return SUCCESS;
    }
    return FAILURE;
}
unsafe extern "C" fn php_output_handler_default_func(
    mut handler_context: *mut *mut ::core::ffi::c_void,
    mut output_context: *mut php_output_context,
) -> zend_result {
    php_output_context_pass(output_context);
    return SUCCESS;
}
unsafe extern "C" fn php_output_handler_devnull_func(
    mut handler_context: *mut *mut ::core::ffi::c_void,
    mut output_context: *mut php_output_context,
) -> zend_result {
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ob_start(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut output_handler: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut chunk_size: zend_long = 0 as zend_long;
    let mut flags: zend_long = PHP_OUTPUT_HANDLER_STDFLAGS as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|zll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut output_handler,
        &raw mut chunk_size,
        &raw mut flags,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_negative(chunk_size) {
        chunk_size = 0 as zend_long;
    }
    if php_output_start_user(
        output_handler,
        chunk_size as size_t,
        flags as ::core::ffi::c_int,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        php_error_docref(
            b"ref.outcontrol\0" as *const u8 as *const ::core::ffi::c_char,
            E_NOTICE,
            b"Failed to create buffer\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ob_flush(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(output_globals.active.is_null()) {
        php_error_docref(
            b"ref.outcontrol\0" as *const u8 as *const ::core::ffi::c_char,
            E_NOTICE,
            b"Failed to flush buffer. No buffer to flush\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if SUCCESS as ::core::ffi::c_int != php_output_flush() as ::core::ffi::c_int {
        php_error_docref(
            b"ref.outcontrol\0" as *const u8 as *const ::core::ffi::c_char,
            E_NOTICE,
            b"Failed to flush buffer of %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*output_globals.active).name).val as *mut ::core::ffi::c_char,
            (*output_globals.active).level,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ob_clean(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(output_globals.active.is_null()) {
        php_error_docref(
            b"ref.outcontrol\0" as *const u8 as *const ::core::ffi::c_char,
            E_NOTICE,
            b"Failed to delete buffer. No buffer to delete\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if SUCCESS as ::core::ffi::c_int != php_output_clean() as ::core::ffi::c_int {
        php_error_docref(
            b"ref.outcontrol\0" as *const u8 as *const ::core::ffi::c_char,
            E_NOTICE,
            b"Failed to delete buffer of %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*output_globals.active).name).val as *mut ::core::ffi::c_char,
            (*output_globals.active).level,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ob_end_flush(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(output_globals.active.is_null()) {
        php_error_docref(
            b"ref.outcontrol\0" as *const u8 as *const ::core::ffi::c_char,
            E_NOTICE,
            b"Failed to delete and flush buffer. No buffer to delete or flush\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info =
        (if SUCCESS as ::core::ffi::c_int == php_output_end() as ::core::ffi::c_int {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ob_end_clean(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(output_globals.active.is_null()) {
        php_error_docref(
            b"ref.outcontrol\0" as *const u8 as *const ::core::ffi::c_char,
            E_NOTICE,
            b"Failed to delete buffer. No buffer to delete\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info =
        (if SUCCESS as ::core::ffi::c_int == php_output_discard() as ::core::ffi::c_int {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ob_get_flush(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_output_get_contents(return_value) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        php_error_docref(
            b"ref.outcontrol\0" as *const u8 as *const ::core::ffi::c_char,
            E_NOTICE,
            b"Failed to delete and flush buffer. No buffer to delete or flush\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if SUCCESS as ::core::ffi::c_int != php_output_end() as ::core::ffi::c_int {
        php_error_docref(
            b"ref.outcontrol\0" as *const u8 as *const ::core::ffi::c_char,
            E_NOTICE,
            b"Failed to delete buffer of %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*output_globals.active).name).val as *mut ::core::ffi::c_char,
            (*output_globals.active).level,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_ob_get_clean(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(output_globals.active.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_output_get_contents(return_value) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        php_error_docref(
            b"ref.outcontrol\0" as *const u8 as *const ::core::ffi::c_char,
            E_NOTICE,
            b"Failed to delete buffer. No buffer to delete\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if SUCCESS as ::core::ffi::c_int != php_output_discard() as ::core::ffi::c_int {
        php_error_docref(
            b"ref.outcontrol\0" as *const u8 as *const ::core::ffi::c_char,
            E_NOTICE,
            b"Failed to delete buffer of %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*output_globals.active).name).val as *mut ::core::ffi::c_char,
            (*output_globals.active).level,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_ob_get_contents(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_output_get_contents(return_value) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_ob_get_level(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = php_output_get_level() as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ob_get_length(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_output_get_length(return_value) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_ob_list_handlers(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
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
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    if php_zend_type_core::ptr_is_absent(output_globals.active.is_null()) {
        return;
    }
    zend_stack_apply_with_argument(
        &raw mut output_globals.handlers,
        ZEND_STACK_APPLY_BOTTOMUP,
        Some(
            php_output_stack_apply_list
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        return_value as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_ob_get_status(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut full_status: bool = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut full_status,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(output_globals.active.is_null()) {
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z: *mut zval = return_value;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        return;
    }
    if full_status {
        let mut __arr_0: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_0: *mut zval = return_value;
        (*__z_0).value.arr = __arr_0 as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
        zend_stack_apply_with_argument(
            &raw mut output_globals.handlers,
            ZEND_STACK_APPLY_BOTTOMUP,
            Some(
                php_output_stack_apply_status
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
            return_value as *mut ::core::ffi::c_void,
        );
    } else {
        php_output_handler_status(output_globals.active, return_value);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_ob_implicit_flush(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut flag: zend_long = 1 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut flag,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    php_output_set_implicit_flush(flag as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_output_reset_rewrite_vars(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_url_scanner_reset_vars() as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_output_add_rewrite_var(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut name_len: size_t = 0;
    let mut value_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ss\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
        &raw mut value,
        &raw mut value_len,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_url_scanner_add_var(
        name,
        name_len,
        value,
        value_len,
        1 as ::core::ffi::c_int != 0,
    ) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
