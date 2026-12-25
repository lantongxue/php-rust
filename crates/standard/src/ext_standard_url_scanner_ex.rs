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

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct php_unserialize_data {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct php_serialize_data {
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
    fn memmove(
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
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strtok_r(
        __s: *mut ::core::ffi::c_char,
        __delim: *const ::core::ffi::c_char,
        __save_ptr: *mut *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_register_ini_entries_ex(
        ini_entry: *const zend_ini_entry_def,
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_unregister_ini_entries_ex(
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    );
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_known_strings: *mut *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_clean(ht: *mut HashTable);
    fn zend_hash_add(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_add_empty_element(ht: *mut HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_memnstr_ex(
        haystack: *const ::core::ffi::c_char,
        needle: *const ::core::ffi::c_char,
        needle_len: size_t,
        end: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn zend_string_tolower_ex(str: *mut zend_string, persistent: bool) -> *mut zend_string;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn __ctype_tolower_loc() -> *mut *const __int32_t;
    fn php_output_start_internal(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        output_handler: php_output_handler_func_t,
        chunk_size: size_t,
        flags: ::core::ffi::c_int,
    ) -> zend_result;
    static mut core_globals: _php_core_globals;
    static mut sapi_globals: sapi_globals_struct;
    static mut basic_globals: php_basic_globals;
    fn php_escape_html_entities_ex(
        old: *const ::core::ffi::c_uchar,
        oldlen: size_t,
        all: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        hint_charset: *const ::core::ffi::c_char,
        double_encode: bool,
        quiet: bool,
    ) -> *mut zend_string;
    fn php_url_free(theurl: *mut php_url);
    fn php_url_parse_ex(str: *const ::core::ffi::c_char, length: size_t) -> *mut php_url;
    fn php_raw_url_encode(s: *const ::core::ffi::c_char, len: size_t) -> *mut zend_string;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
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
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type ssize_t = isize;
pub type time_t = __time_t;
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
pub type zend_stat_t = stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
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
pub type php_output_handler_func_t = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_char,
        size_t,
        *mut *mut ::core::ffi::c_char,
        *mut size_t,
        ::core::ffi::c_int,
    ) -> (),
>;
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
pub struct _sapi_post_entry {
    pub content_type: *mut ::core::ffi::c_char,
    pub content_type_len: uint32_t,
    pub post_reader: Option<unsafe extern "C" fn() -> ()>,
    pub post_handler:
        Option<unsafe extern "C" fn(*mut ::core::ffi::c_char, *mut ::core::ffi::c_void) -> ()>,
}
pub type sapi_post_entry = _sapi_post_entry;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_request_parse_body_context {
    pub throw_exceptions: bool,
    pub options_cache: [C2RustUnnamed_15; 5],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub set: bool,
    pub value: zend_long,
}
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
pub type sapi_globals_struct = _sapi_globals_struct;
pub type php_basic_globals = _php_basic_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_basic_globals {
    pub user_shutdown_function_names: *mut HashTable,
    pub putenv_ht: HashTable,
    pub strtok_string: *mut zend_string,
    pub ctype_string: *mut zend_string,
    pub locale_changed: bool,
    pub strtok_last: *mut ::core::ffi::c_char,
    pub strtok_table: [::core::ffi::c_char; 256],
    pub strtok_len: size_t,
    pub user_compare_fci: zend_fcall_info,
    pub user_compare_fci_cache: zend_fcall_info_cache,
    pub user_tick_functions: *mut zend_llist,
    pub active_ini_file_section: zval,
    pub last_http_headers: zval,
    pub page_uid: zend_long,
    pub page_gid: zend_long,
    pub page_inode: zend_long,
    pub page_mtime: time_t,
    pub CurrentStatFile: *mut zend_string,
    pub CurrentLStatFile: *mut zend_string,
    pub ssb: php_stream_statbuf,
    pub lssb: php_stream_statbuf,
    pub syslog_device: *mut ::core::ffi::c_char,
    pub serialize_lock: ::core::ffi::c_uint,
    pub serialize: C2RustUnnamed_17,
    pub unserialize: C2RustUnnamed_16,
    pub url_adapt_session_ex: url_adapt_state_ex_t,
    pub url_adapt_session_hosts_ht: HashTable,
    pub url_adapt_output_ex: url_adapt_state_ex_t,
    pub url_adapt_output_hosts_ht: HashTable,
    pub user_filter_map: *mut HashTable,
    pub umask: ::core::ffi::c_int,
    pub unserialize_max_depth: zend_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct url_adapt_state_ex_t {
    pub tag: smart_str,
    pub arg: smart_str,
    pub val: smart_str,
    pub buf: smart_str,
    pub result: smart_str,
    pub form_app: smart_str,
    pub url_app: smart_str,
    pub active: ::core::ffi::c_int,
    pub lookup_data: *mut ::core::ffi::c_char,
    pub state: ::core::ffi::c_int,
    pub type_0: ::core::ffi::c_int,
    pub attr_val: smart_str,
    pub tag_type: ::core::ffi::c_int,
    pub attr_type: ::core::ffi::c_int,
    pub tags: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub data: *mut php_unserialize_data,
    pub level: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub data: *mut php_serialize_data,
    pub level: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_url {
    pub scheme: *mut zend_string,
    pub user: *mut zend_string,
    pub pass: *mut zend_string,
    pub host: *mut zend_string,
    pub port: ::core::ffi::c_ushort,
    pub path: *mut zend_string,
    pub query: *mut zend_string,
    pub fragment: *mut zend_string,
}
pub const STATE_NEXT_ARG: C2RustUnnamed_20 = 2;
pub const ATTR_ACTION: C2RustUnnamed_19 = 1;
pub const TAG_FORM: C2RustUnnamed_18 = 1;
pub const STATE_VAL: C2RustUnnamed_20 = 5;
pub const STATE_BEFORE_VAL: C2RustUnnamed_20 = 4;
pub const ATTR_NORMAL: C2RustUnnamed_19 = 0;
pub const STATE_ARG: C2RustUnnamed_20 = 3;
pub const STATE_PLAIN: C2RustUnnamed_20 = 0;
pub const TAG_NORMAL: C2RustUnnamed_18 = 0;
pub const STATE_TAG: C2RustUnnamed_20 = 1;
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
pub type C2RustUnnamed_19 = ::core::ffi::c_uint;
pub type C2RustUnnamed_20 = ::core::ffi::c_uint;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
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
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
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
    return zend_string_falloc(len, persistent, php_zend_type_core::value_is_nonzero(false_0));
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
unsafe extern "C" fn zend_string_starts_with_cstr(
    mut str: *const zend_string,
    mut prefix: *const ::core::ffi::c_char,
    mut prefix_length: size_t,
) -> bool {
    return (*str).len >= prefix_length
        && memcmp(
            &raw const (*str).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            prefix as *const ::core::ffi::c_void,
            prefix_length,
        ) == 0;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_exists(mut ht: *const HashTable, mut key: *mut zend_string) -> bool {
    return !zend_hash_find(ht, key).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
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
        memcpy((*zv).value.ptr, pData, size);
        return (*zv).value.ptr;
    }
    return NULL;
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
#[inline(always)]
unsafe extern "C" fn zend_memnstr(
    mut haystack: *const ::core::ffi::c_char,
    mut needle: *const ::core::ffi::c_char,
    mut needle_len: size_t,
    mut end: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut p: *const ::core::ffi::c_char = haystack;
    let mut off_s: size_t = 0;
    if php_zend_type_core::value_is_one(needle_len) {
        return memchr(
            p as *const ::core::ffi::c_void,
            *needle as ::core::ffi::c_int,
            end.offset_from(p) as ::core::ffi::c_long as size_t,
        ) as *const ::core::ffi::c_char;
    } else if (php_zend_type_core::value_is_zero(needle_len)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return p;
    }
    off_s = end.offset_from(p) as ::core::ffi::c_long as size_t;
    if needle_len > off_s {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if (off_s < 1024 as size_t || needle_len < 9 as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let ne: ::core::ffi::c_char = *needle.offset(needle_len.wrapping_sub(1 as size_t) as isize);
        end = end.offset(-(needle_len as isize));
        while p <= end {
            p = memchr(
                p as *const ::core::ffi::c_void,
                *needle as ::core::ffi::c_int,
                (end.offset_from(p) as ::core::ffi::c_long + 1 as ::core::ffi::c_long) as size_t,
            ) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_present(p.is_null()) {
                if ne as ::core::ffi::c_int
                    == *p.offset(needle_len.wrapping_sub(1 as size_t) as isize)
                        as ::core::ffi::c_int
                    && memcmp(
                        needle.offset(1 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void,
                        p.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
                        needle_len.wrapping_sub(2 as size_t),
                    ) == 0
                {
                    return p;
                }
            } else {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            p = p.offset(1);
        }
        return ::core::ptr::null::<::core::ffi::c_char>();
    } else {
        return zend_memnstr_ex(haystack, needle, needle_len, end);
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_tolower(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_tolower_ex(str, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn zend_print_ulong_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_ulong,
) -> *mut ::core::ffi::c_char {
    // pure-Rust line: logic in forbid php-zend-numeric-core.
    let (buf_digits, start) = php_zend_numeric_core::print_ulong_to_buf(num);
    let len = 21 - start;
    let res = buf.offset(-((len - 1) as isize));
    ::core::ptr::copy_nonoverlapping(buf_digits[start..].as_ptr(), res as *mut u8, len);
    return res;
}
#[inline]
unsafe extern "C" fn tolower(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if __c >= -(128 as ::core::ffi::c_int) && __c < 256 as ::core::ffi::c_int {
        *(*__ctype_tolower_loc()).offset(__c as isize) as ::core::ffi::c_int
    } else {
        __c
    };
}
pub const PHP_OUTPUT_HANDLER_WRITE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_OUTPUT_HANDLER_FLUSH: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const PHP_OUTPUT_HANDLER_FINAL: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const PHP_OUTPUT_HANDLER_CONT: ::core::ffi::c_int = PHP_OUTPUT_HANDLER_WRITE;
pub const PHP_OUTPUT_HANDLER_END: ::core::ffi::c_int = PHP_OUTPUT_HANDLER_FINAL;
pub const PHP_OUTPUT_HANDLER_STDFLAGS: ::core::ffi::c_int = 0x70 as ::core::ffi::c_int;
unsafe extern "C" fn tag_dtor(mut zv: *mut zval) {
    free((*zv).value.ptr);
}
unsafe extern "C" fn php_ini_on_update_tags(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
    mut is_session: bool,
) -> zend_result {
    let mut ctx: *mut url_adapt_state_ex_t = ::core::ptr::null_mut::<url_adapt_state_ex_t>();
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut lasts: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if is_session {
        ctx = &raw mut basic_globals.url_adapt_session_ex;
    } else {
        ctx = &raw mut basic_globals.url_adapt_output_ex;
    }
    tmp = _estrndup(
        &raw mut (*new_value).val as *mut ::core::ffi::c_char,
        (*new_value).len,
    );
    if php_zend_type_core::ptr_is_present((*ctx).tags.is_null()) {
        zend_hash_destroy((*ctx).tags);
    } else {
        (*ctx).tags = malloc(::core::mem::size_of::<HashTable>() as size_t) as *mut HashTable;
        if php_zend_type_core::ptr_is_absent((*ctx).tags.is_null()) {
            _efree(tmp as *mut ::core::ffi::c_void);
            return FAILURE;
        }
    }
    _zend_hash_init(
        (*ctx).tags,
        0 as uint32_t,
        Some(tag_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
    key = strtok_r(
        tmp,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut lasts,
    );
    while php_zend_type_core::ptr_is_present(key.is_null()) {
        let mut val: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        val = strchr(key, '=' as i32);
        if php_zend_type_core::ptr_is_present(val.is_null()) {
            let mut q: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut keylen: size_t = 0;
            let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let fresh0 = val;
            val = val.offset(1);
            *fresh0 = '\0' as i32 as ::core::ffi::c_char;
            q = key;
            while *q != 0 {
                *q = ({
                    let mut __res: ::core::ffi::c_int = 0;
                    if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize {
                        if 0 != 0 {
                            let mut __c: ::core::ffi::c_int =
                                *q as ::core::ffi::c_uchar as ::core::ffi::c_int;
                            __res = (if __c < -(128 as ::core::ffi::c_int)
                                || __c > 255 as ::core::ffi::c_int
                            {
                                __c as __int32_t
                            } else {
                                *(*__ctype_tolower_loc()).offset(__c as isize)
                            }) as ::core::ffi::c_int;
                        } else {
                            __res = tolower(*q as ::core::ffi::c_uchar as ::core::ffi::c_int);
                        }
                    } else {
                        __res = *(*__ctype_tolower_loc())
                            .offset(*q as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int;
                    }
                    __res
                }) as ::core::ffi::c_char;
                q = q.offset(1);
            }
            keylen = q.offset_from(key) as ::core::ffi::c_long as size_t;
            str = zend_string_init(key, keylen, 1 as ::core::ffi::c_int != 0) as *mut zend_string;
            zend_hash_add_mem(
                (*ctx).tags,
                str as *mut zend_string,
                val as *mut ::core::ffi::c_void,
                strlen(val).wrapping_add(1 as size_t),
            );
            zend_string_release_ex(str as *mut zend_string, 1 as ::core::ffi::c_int != 0);
        }
        key = strtok_r(
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            b",\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut lasts,
        );
    }
    _efree(tmp as *mut ::core::ffi::c_void);
    return SUCCESS;
}
unsafe extern "C" fn OnUpdateSessionTags(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if !zend_string_starts_with_cstr(
        new_value,
        b"a=href,area=href,frame=src,form=\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"a=href,area=href,frame=src,form=\0" as *const u8 as *const ::core::ffi::c_char),
    ) {
        php_error_docref(
            b"session.configuration\0" as *const u8 as *const ::core::ffi::c_char,
            E_DEPRECATED,
            b"Usage of session.trans_sid_tags INI setting is deprecated\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    return php_ini_on_update_tags(
        entry,
        new_value,
        mh_arg1,
        mh_arg2,
        mh_arg3,
        stage,
        php_zend_type_core::value_is_nonzero(true_0),
    ) as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateOutputTags(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return php_ini_on_update_tags(
        entry,
        new_value,
        mh_arg1,
        mh_arg2,
        mh_arg3,
        stage,
        php_zend_type_core::value_is_nonzero(false_0),
    ) as ::core::ffi::c_int;
}
unsafe extern "C" fn php_ini_on_update_hosts(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
    mut is_session: bool,
) -> zend_result {
    let mut hosts: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut lasts: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if is_session {
        hosts = &raw mut basic_globals.url_adapt_session_hosts_ht;
    } else {
        hosts = &raw mut basic_globals.url_adapt_output_hosts_ht;
    }
    zend_hash_clean(hosts);
    tmp = _estrndup(
        &raw mut (*new_value).val as *mut ::core::ffi::c_char,
        (*new_value).len,
    );
    key = strtok_r(
        tmp,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut lasts,
    );
    while php_zend_type_core::ptr_is_present(key.is_null()) {
        let mut keylen: size_t = 0;
        let mut tmp_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut q: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        q = key;
        while *q != 0 {
            *q = ({
                let mut __res: ::core::ffi::c_int = 0;
                if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize {
                    if 0 != 0 {
                        let mut __c: ::core::ffi::c_int =
                            *q as ::core::ffi::c_uchar as ::core::ffi::c_int;
                        __res = (if __c < -(128 as ::core::ffi::c_int)
                            || __c > 255 as ::core::ffi::c_int
                        {
                            __c as __int32_t
                        } else {
                            *(*__ctype_tolower_loc()).offset(__c as isize)
                        }) as ::core::ffi::c_int;
                    } else {
                        __res = tolower(*q as ::core::ffi::c_uchar as ::core::ffi::c_int);
                    }
                } else {
                    __res = *(*__ctype_tolower_loc())
                        .offset(*q as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int;
                }
                __res
            }) as ::core::ffi::c_char;
            q = q.offset(1);
        }
        keylen = q.offset_from(key) as ::core::ffi::c_long as size_t;
        if php_zend_type_core::value_is_positive(keylen) {
            tmp_key = zend_string_init(key, keylen, php_zend_type_core::value_is_nonzero(true_0)) as *mut zend_string;
            zend_hash_add_empty_element(hosts, tmp_key as *mut zend_string);
            zend_string_release_ex(tmp_key as *mut zend_string, php_zend_type_core::value_is_nonzero(true_0));
        }
        key = strtok_r(
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            b",\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut lasts,
        );
    }
    _efree(tmp as *mut ::core::ffi::c_void);
    return SUCCESS;
}
unsafe extern "C" fn OnUpdateSessionHosts(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero((*new_value).len) {
        php_error_docref(
            b"session.configuration\0" as *const u8 as *const ::core::ffi::c_char,
            E_DEPRECATED,
            b"Usage of session.trans_sid_hosts INI setting is deprecated\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    return php_ini_on_update_hosts(
        entry,
        new_value,
        mh_arg1,
        mh_arg2,
        mh_arg3,
        stage,
        php_zend_type_core::value_is_nonzero(true_0),
    ) as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateOutputHosts(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return php_ini_on_update_hosts(
        entry,
        new_value,
        mh_arg1,
        mh_arg2,
        mh_arg3,
        stage,
        php_zend_type_core::value_is_nonzero(false_0),
    ) as ::core::ffi::c_int;
}
static mut ini_entries: [zend_ini_entry_def; 5] = [_zend_ini_entry_def {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    on_modify: None,
    mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    value: ::core::ptr::null::<::core::ffi::c_char>(),
    displayer: None,
    value_length: 0,
    name_length: 0,
    modifiable: 0,
}; 5];
#[inline]
unsafe extern "C" fn append_modified_url(
    mut url: *mut smart_str,
    mut dest: *mut smart_str,
    mut url_app: *mut smart_str,
    mut separator: *const zend_string,
    mut type_0: ::core::ffi::c_int,
) {
    let mut url_parts: *mut php_url = ::core::ptr::null_mut::<php_url>();
    smart_str_0(url);
    url_parts = php_url_parse_ex(
        &raw mut (*(*url).s).val as *mut ::core::ffi::c_char,
        (*(*url).s).len,
    );
    if php_zend_type_core::ptr_is_absent(url_parts.is_null()) {
        smart_str_append_smart_str(dest, url);
        return;
    }
    if php_zend_type_core::ptr_is_present((*url_parts).fragment.is_null())
        && '#' as i32
            == *(&raw mut (*(*url).s).val as *mut ::core::ffi::c_char)
                .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
    {
        smart_str_append_smart_str(dest, url);
        php_url_free(url_parts);
        return;
    }
    if php_zend_type_core::ptr_is_present((*url_parts).scheme.is_null())
        && !((*(*url_parts).scheme).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*(*url_parts).scheme).val as *mut ::core::ffi::c_char,
                (*(*url_parts).scheme).len,
                b"http\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0)
        && !((*(*url_parts).scheme).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*(*url_parts).scheme).val as *mut ::core::ffi::c_char,
                (*(*url_parts).scheme).len,
                b"https\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0)
    {
        smart_str_append_smart_str(dest, url);
        php_url_free(url_parts);
        return;
    }
    if php_zend_type_core::ptr_is_present((*url_parts).host.is_null()) {
        let mut tmp: *mut zend_string = zend_string_tolower((*url_parts).host);
        let mut allowed_hosts: *mut HashTable = if php_zend_type_core::value_is_nonzero(type_0) {
            &raw mut basic_globals.url_adapt_session_hosts_ht
        } else {
            &raw mut basic_globals.url_adapt_output_hosts_ht
        };
        if !zend_hash_exists(allowed_hosts, tmp as *mut zend_string) {
            zend_string_release_ex(tmp as *mut zend_string, 0 as ::core::ffi::c_int != 0);
            smart_str_append_smart_str(dest, url);
            php_url_free(url_parts);
            return;
        }
        zend_string_release_ex(tmp as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
    if php_zend_type_core::ptr_is_absent((*url_parts).path.is_null())
        && php_zend_type_core::ptr_is_absent((*url_parts).query.is_null())
        && php_zend_type_core::ptr_is_absent((*url_parts).fragment.is_null())
    {
        smart_str_append_smart_str(dest, url);
        smart_str_appendc(dest, '/' as i32 as ::core::ffi::c_char);
        smart_str_appendc(dest, '?' as i32 as ::core::ffi::c_char);
        smart_str_append_smart_str(dest, url_app);
        php_url_free(url_parts);
        return;
    }
    if php_zend_type_core::ptr_is_present((*url_parts).scheme.is_null()) {
        smart_str_appends(
            dest,
            &raw mut (*(*url_parts).scheme).val as *mut ::core::ffi::c_char,
        );
        smart_str_appends(dest, b"://\0" as *const u8 as *const ::core::ffi::c_char);
    } else if *(&raw mut (*(*url).s).val as *mut ::core::ffi::c_char) as ::core::ffi::c_int
        == '/' as i32
        && *(&raw mut (*(*url).s).val as *mut ::core::ffi::c_char)
            .offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32
    {
        smart_str_appends(dest, b"//\0" as *const u8 as *const ::core::ffi::c_char);
    }
    if php_zend_type_core::ptr_is_present((*url_parts).user.is_null()) {
        smart_str_appends(
            dest,
            &raw mut (*(*url_parts).user).val as *mut ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present((*url_parts).pass.is_null()) {
            smart_str_appends(
                dest,
                &raw mut (*(*url_parts).pass).val as *mut ::core::ffi::c_char,
            );
            smart_str_appendc(dest, ':' as i32 as ::core::ffi::c_char);
        }
        smart_str_appendc(dest, '@' as i32 as ::core::ffi::c_char);
    }
    if php_zend_type_core::ptr_is_present((*url_parts).host.is_null()) {
        smart_str_appends(
            dest,
            &raw mut (*(*url_parts).host).val as *mut ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::value_is_nonzero((*url_parts).port) {
        smart_str_appendc(dest, ':' as i32 as ::core::ffi::c_char);
        smart_str_append_unsigned(dest, (*url_parts).port as ::core::ffi::c_long as zend_ulong);
    }
    if php_zend_type_core::ptr_is_present((*url_parts).path.is_null()) {
        smart_str_appends(
            dest,
            &raw mut (*(*url_parts).path).val as *mut ::core::ffi::c_char,
        );
    }
    smart_str_appendc(dest, '?' as i32 as ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_present((*url_parts).query.is_null()) {
        smart_str_appends(
            dest,
            &raw mut (*(*url_parts).query).val as *mut ::core::ffi::c_char,
        );
        smart_str_append(dest, separator);
        smart_str_append_smart_str(dest, url_app);
    } else {
        smart_str_append_smart_str(dest, url_app);
    }
    if php_zend_type_core::ptr_is_present((*url_parts).fragment.is_null()) {
        smart_str_appendc(dest, '#' as i32 as ::core::ffi::c_char);
        smart_str_appends(
            dest,
            &raw mut (*(*url_parts).fragment).val as *mut ::core::ffi::c_char,
        );
    }
    php_url_free(url_parts);
}
#[inline]
unsafe extern "C" fn tag_arg(
    mut ctx: *mut url_adapt_state_ex_t,
    mut quotes: ::core::ffi::c_char,
    mut type_0: ::core::ffi::c_char,
) {
    let mut f: ::core::ffi::c_char = 0 as ::core::ffi::c_char;
    *(&raw mut (*(*ctx).arg.s).val as *mut ::core::ffi::c_char)
        .offset((*(*ctx).arg.s).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    if strcasecmp(
        &raw mut (*(*ctx).arg.s).val as *mut ::core::ffi::c_char,
        (*ctx).lookup_data,
    ) == 0
    {
        f = 1 as ::core::ffi::c_char;
    }
    if php_zend_type_core::value_is_nonzero(quotes) {
        smart_str_appendc(&raw mut (*ctx).result, type_0);
    }
    if php_zend_type_core::value_is_nonzero(f) {
        append_modified_url(
            &raw mut (*ctx).val,
            &raw mut (*ctx).result,
            &raw mut (*ctx).url_app,
            core_globals.arg_separator.output,
            (*ctx).type_0,
        );
    } else {
        smart_str_append_smart_str(&raw mut (*ctx).result, &raw mut (*ctx).val);
    }
    if php_zend_type_core::value_is_nonzero(quotes) {
        smart_str_appendc(&raw mut (*ctx).result, type_0);
    }
}
#[inline]
unsafe extern "C" fn passthru(
    mut ctx: *mut url_adapt_state_ex_t,
    mut start: *mut ::core::ffi::c_char,
    mut xp: *mut ::core::ffi::c_char,
) {
    smart_str_appendl(
        &raw mut (*ctx).result,
        start,
        xp.offset_from(start) as ::core::ffi::c_long as size_t,
    );
}
unsafe extern "C" fn check_http_host(mut target: *mut ::core::ffi::c_char) -> zend_result {
    let mut host: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut host_tmp: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut colon: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    tmp = zend_hash_find(
        &raw mut executor_globals.symbol_table,
        *zend_known_strings.offset(ZEND_STR_AUTOGLOBAL_SERVER as ::core::ffi::c_int as isize),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(tmp.is_null())
        && zval_get_type(tmp) as ::core::ffi::c_int == IS_ARRAY
        && {
            host = zend_hash_str_find(
                (*tmp).value.arr,
                b"HTTP_HOST\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            php_zend_type_core::ptr_is_present(host.is_null())
        }
        && zval_get_type(host) as ::core::ffi::c_int == IS_STRING
    {
        host_tmp = zend_string_init(
            &raw mut (*(*host).value.str_0).val as *mut ::core::ffi::c_char,
            (*(*host).value.str_0).len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        colon = strchr(
            &raw mut (*host_tmp).val as *mut ::core::ffi::c_char,
            ':' as i32,
        );
        if php_zend_type_core::ptr_is_present(colon.is_null()) {
            (*host_tmp).len = colon
                .offset_from(&raw mut (*host_tmp).val as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as size_t;
            *(&raw mut (*host_tmp).val as *mut ::core::ffi::c_char)
                .offset((*host_tmp).len as isize) = '\0' as i32 as ::core::ffi::c_char;
        }
        if strcasecmp(&raw mut (*host_tmp).val as *mut ::core::ffi::c_char, target) == 0 {
            zend_string_release_ex(host_tmp as *mut zend_string, 0 as ::core::ffi::c_int != 0);
            return SUCCESS;
        }
        zend_string_release_ex(host_tmp as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
    return FAILURE;
}
unsafe extern "C" fn check_host_whitelist(mut ctx: *mut url_adapt_state_ex_t) -> zend_result {
    let mut url_parts: *mut php_url = ::core::ptr::null_mut::<php_url>();
    let mut allowed_hosts: *mut HashTable = if php_zend_type_core::value_is_nonzero((*ctx).type_0) {
        &raw mut basic_globals.url_adapt_session_hosts_ht
    } else {
        &raw mut basic_globals.url_adapt_output_hosts_ht
    };
    if php_zend_type_core::ptr_is_present((*ctx).attr_val.s.is_null()) && (*(*ctx).attr_val.s).len != 0 {
        url_parts = php_url_parse_ex(
            &raw mut (*(*ctx).attr_val.s).val as *mut ::core::ffi::c_char,
            (*(*ctx).attr_val.s).len,
        );
    } else {
        return SUCCESS;
    }
    if php_zend_type_core::ptr_is_absent(url_parts.is_null()) {
        return FAILURE;
    }
    if php_zend_type_core::ptr_is_present((*url_parts).scheme.is_null()) {
        if !((*(*url_parts).scheme).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*(*url_parts).scheme).val as *mut ::core::ffi::c_char,
                (*(*url_parts).scheme).len,
                b"http\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0)
            && !((*(*url_parts).scheme).len
                == (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                    .wrapping_sub(1 as usize)
                && zend_binary_strcasecmp(
                    &raw mut (*(*url_parts).scheme).val as *mut ::core::ffi::c_char,
                    (*(*url_parts).scheme).len,
                    b"https\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0)
        {
            php_url_free(url_parts);
            return FAILURE;
        }
    }
    if php_zend_type_core::ptr_is_absent((*url_parts).host.is_null()) {
        php_url_free(url_parts);
        return SUCCESS;
    }
    if zend_hash_num_elements(allowed_hosts) == 0
        && check_http_host(&raw mut (*(*url_parts).host).val as *mut ::core::ffi::c_char)
            as ::core::ffi::c_int
            == SUCCESS as ::core::ffi::c_int
    {
        php_url_free(url_parts);
        return SUCCESS;
    }
    if zend_hash_find(allowed_hosts, (*url_parts).host as *mut zend_string).is_null() {
        php_url_free(url_parts);
        return FAILURE;
    }
    php_url_free(url_parts);
    return SUCCESS;
}
unsafe extern "C" fn handle_form(
    mut ctx: *mut url_adapt_state_ex_t,
    mut start: *mut ::core::ffi::c_char,
    mut xp: *mut ::core::ffi::c_char,
) {
    let mut doit: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if (*(*ctx).form_app.s).len > 0 as size_t {
        match (*(*ctx).tag.s).len {
            4 => {
                if strncasecmp(
                    &raw mut (*(*ctx).tag.s).val as *mut ::core::ffi::c_char,
                    b"form\0" as *const u8 as *const ::core::ffi::c_char,
                    (*(*ctx).tag.s).len,
                ) == 0
                    && check_host_whitelist(ctx) as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int
                {
                    doit = 1 as ::core::ffi::c_int;
                }
            }
            _ => {}
        }
    }
    if php_zend_type_core::value_is_nonzero(doit) {
        smart_str_append_smart_str(&raw mut (*ctx).result, &raw mut (*ctx).form_app);
    }
}
#[inline]
unsafe extern "C" fn handle_tag(
    mut ctx: *mut url_adapt_state_ex_t,
    mut start: *mut ::core::ffi::c_char,
    mut xp: *mut ::core::ffi::c_char,
) {
    let mut ok: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_uint = 0;
    if php_zend_type_core::ptr_is_present((*ctx).tag.s.is_null()) {
        (*(*ctx).tag.s).len = 0 as size_t;
    }
    smart_str_appendl(
        &raw mut (*ctx).tag,
        start,
        xp.offset_from(start) as ::core::ffi::c_long as size_t,
    );
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*(*ctx).tag.s).len {
        *(&raw mut (*(*ctx).tag.s).val as *mut ::core::ffi::c_char).offset(i as isize) = ({
            let mut __res: ::core::ffi::c_int = 0;
            if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize {
                if 0 != 0 {
                    let mut __c: ::core::ffi::c_int =
                        *(&raw mut (*(*ctx).tag.s).val as *mut ::core::ffi::c_char)
                            .offset(i as isize) as ::core::ffi::c_uchar
                            as ::core::ffi::c_int;
                    __res =
                        (if __c < -(128 as ::core::ffi::c_int) || __c > 255 as ::core::ffi::c_int {
                            __c as __int32_t
                        } else {
                            *(*__ctype_tolower_loc()).offset(__c as isize)
                        }) as ::core::ffi::c_int;
                } else {
                    __res = tolower(
                        *(&raw mut (*(*ctx).tag.s).val as *mut ::core::ffi::c_char)
                            .offset(i as isize) as ::core::ffi::c_uchar
                            as ::core::ffi::c_int,
                    );
                }
            } else {
                __res = *(*__ctype_tolower_loc()).offset(
                    *(&raw mut (*(*ctx).tag.s).val as *mut ::core::ffi::c_char).offset(i as isize)
                        as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                ) as ::core::ffi::c_int;
            }
            __res
        })
            as ::core::ffi::c_char;
        i = i.wrapping_add(1);
    }
    (*ctx).lookup_data = zend_hash_str_find_ptr(
        (*ctx).tags,
        &raw mut (*(*ctx).tag.s).val as *mut ::core::ffi::c_char,
        (*(*ctx).tag.s).len,
    ) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present((*ctx).lookup_data.is_null()) {
        ok = 1 as ::core::ffi::c_int;
        if (*(*ctx).tag.s).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize)
            && strncasecmp(
                &raw mut (*(*ctx).tag.s).val as *mut ::core::ffi::c_char,
                b"form\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*ctx).tag.s).len,
            ) == 0
        {
            (*ctx).tag_type = TAG_FORM as ::core::ffi::c_int;
        } else {
            (*ctx).tag_type = TAG_NORMAL as ::core::ffi::c_int;
        }
    }
    (*ctx).state = if php_zend_type_core::value_is_nonzero(ok) {
        STATE_NEXT_ARG as ::core::ffi::c_int
    } else {
        STATE_PLAIN as ::core::ffi::c_int
    };
}
#[inline]
unsafe extern "C" fn handle_arg(
    mut ctx: *mut url_adapt_state_ex_t,
    mut start: *mut ::core::ffi::c_char,
    mut xp: *mut ::core::ffi::c_char,
) {
    if php_zend_type_core::ptr_is_present((*ctx).arg.s.is_null()) {
        (*(*ctx).arg.s).len = 0 as size_t;
    }
    smart_str_appendl(
        &raw mut (*ctx).arg,
        start,
        xp.offset_from(start) as ::core::ffi::c_long as size_t,
    );
    if (*ctx).tag_type == TAG_FORM as ::core::ffi::c_int
        && strncasecmp(
            &raw mut (*(*ctx).arg.s).val as *mut ::core::ffi::c_char,
            b"action\0" as *const u8 as *const ::core::ffi::c_char,
            (*(*ctx).arg.s).len,
        ) == 0 as ::core::ffi::c_int
    {
        (*ctx).attr_type = ATTR_ACTION as ::core::ffi::c_int;
    } else {
        (*ctx).attr_type = ATTR_NORMAL as ::core::ffi::c_int;
    };
}
#[inline]
unsafe extern "C" fn handle_val(
    mut ctx: *mut url_adapt_state_ex_t,
    mut start: *mut ::core::ffi::c_char,
    mut xp: *mut ::core::ffi::c_char,
    mut quotes: ::core::ffi::c_char,
    mut type_0: ::core::ffi::c_char,
) {
    smart_str_setl(
        &raw mut (*ctx).val,
        start.offset(quotes as ::core::ffi::c_int as isize),
        (xp.offset_from(start) as ::core::ffi::c_long
            - (quotes as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as ::core::ffi::c_long)
            as size_t,
    );
    if (*ctx).tag_type == TAG_FORM as ::core::ffi::c_int
        && (*ctx).attr_type == ATTR_ACTION as ::core::ffi::c_int
    {
        smart_str_setl(
            &raw mut (*ctx).attr_val,
            start.offset(quotes as ::core::ffi::c_int as isize),
            (xp.offset_from(start) as ::core::ffi::c_long
                - (quotes as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as ::core::ffi::c_long)
                as size_t,
        );
    }
    tag_arg(ctx, quotes, type_0);
}
#[inline]
unsafe extern "C" fn xx_mainloop(
    mut ctx: *mut url_adapt_state_ex_t,
    mut newdata: *const ::core::ffi::c_char,
    mut newlen: size_t,
) {
    let mut current_block: u64;
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut q: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut xp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut start: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut rest: size_t = 0;
    smart_str_appendl(&raw mut (*ctx).buf, newdata, newlen);
    xp = &raw mut (*(*ctx).buf.s).val as *mut ::core::ffi::c_char;
    end = (&raw mut (*(*ctx).buf.s).val as *mut ::core::ffi::c_char)
        .offset((*(*ctx).buf.s).len as isize);
    match (*ctx).state {
        0 => {
            current_block = 6323853937642322574;
        }
        1 => {
            current_block = 1972192835606065978;
        }
        2 => {
            current_block = 5385736284885552985;
        }
        3 => {
            current_block = 8422678990547607061;
        }
        4 => {
            current_block = 14605391761684890006;
        }
        5 => {
            current_block = 7022015846353910793;
        }
        _ => {
            current_block = 17442059202901048203;
        }
    }
    '_state_plain: loop {
        match current_block {
            17442059202901048203 => {
                (*ctx).state = STATE_PLAIN as ::core::ffi::c_int;
                current_block = 6323853937642322574;
                continue;
            }
            14605391761684890006 => {
                start = xp;
                let mut yych_3: ::core::ffi::c_uchar = 0;
                static mut yybm_3: [::core::ffi::c_uchar; 256] = [
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                ];
                if (end.offset_from(xp) as ::core::ffi::c_long) < 2 as ::core::ffi::c_long {
                    break;
                }
                yych_3 = *xp as ::core::ffi::c_uchar;
                if yych_3 as ::core::ffi::c_int == ' ' as i32 {
                    xp = xp.offset(1);
                    q = xp;
                    yych_3 = *q as ::core::ffi::c_uchar;
                    if yych_3 as ::core::ffi::c_int == ' ' as i32 {
                        loop {
                            xp = xp.offset(1);
                            if end <= xp {
                                break '_state_plain;
                            }
                            yych_3 = *xp as ::core::ffi::c_uchar;
                            if !(yych_3 as ::core::ffi::c_int == ' ' as i32) {
                                break;
                            }
                        }
                        if yych_3 as ::core::ffi::c_int == '=' as i32 {
                            current_block = 6095432618491043283;
                        } else {
                            xp = q;
                            current_block = 8723848109087415604;
                        }
                    } else if yych_3 as ::core::ffi::c_int != '=' as i32 {
                        current_block = 8723848109087415604;
                    } else {
                        current_block = 6095432618491043283;
                    }
                } else if yych_3 as ::core::ffi::c_int == '=' as i32 {
                    current_block = 6095432618491043283;
                } else {
                    xp = xp.offset(1);
                    current_block = 8723848109087415604;
                }
                match current_block {
                    8723848109087415604 => {
                        xp = xp.offset(-1);
                    }
                    _ => {
                        loop {
                            xp = xp.offset(1);
                            if end <= xp {
                                break '_state_plain;
                            }
                            yych_3 = *xp as ::core::ffi::c_uchar;
                            if !(yybm_3
                                [(0 as ::core::ffi::c_int + yych_3 as ::core::ffi::c_int) as usize]
                                as ::core::ffi::c_int
                                & 128 as ::core::ffi::c_int
                                != 0)
                            {
                                break;
                            }
                        }
                        passthru(ctx, start, xp);
                        (*ctx).state = STATE_VAL as ::core::ffi::c_int;
                        current_block = 7022015846353910793;
                        continue;
                    }
                }
            }
            8422678990547607061 => {
                start = xp;
                let mut yych_2: ::core::ffi::c_uchar = 0;
                static mut yybm_2: [::core::ffi::c_uchar; 256] = [
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                ];
                if end <= xp {
                    break;
                }
                yych_2 = *xp as ::core::ffi::c_uchar;
                if !(yych_2 as ::core::ffi::c_int <= '@' as i32) {
                    if yych_2 as ::core::ffi::c_int <= 'Z' as i32 {
                        current_block = 14909499248204308680;
                    } else if yych_2 as ::core::ffi::c_int <= '`' as i32 {
                        current_block = 18285914797958567451;
                    } else if yych_2 as ::core::ffi::c_int <= 'z' as i32 {
                        current_block = 14909499248204308680;
                    } else {
                        current_block = 18285914797958567451;
                    }
                    match current_block {
                        18285914797958567451 => {}
                        _ => {
                            loop {
                                xp = xp.offset(1);
                                if end <= xp {
                                    break '_state_plain;
                                }
                                yych_2 = *xp as ::core::ffi::c_uchar;
                                if !(yybm_2[(0 as ::core::ffi::c_int + yych_2 as ::core::ffi::c_int)
                                    as usize]
                                    as ::core::ffi::c_int
                                    & 128 as ::core::ffi::c_int
                                    != 0)
                                {
                                    break;
                                }
                            }
                            passthru(ctx, start, xp);
                            handle_arg(ctx, start, xp);
                            (*ctx).state = STATE_BEFORE_VAL as ::core::ffi::c_int;
                            current_block = 14605391761684890006;
                            continue;
                        }
                    }
                }
                xp = xp.offset(1);
                passthru(ctx, start, xp);
                (*ctx).state = STATE_NEXT_ARG as ::core::ffi::c_int;
                current_block = 5385736284885552985;
                continue;
            }
            5385736284885552985 => {
                start = xp;
                let mut yych_1: ::core::ffi::c_uchar = 0;
                static mut yybm_1: [::core::ffi::c_uchar; 256] = [
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                ];
                if (end.offset_from(xp) as ::core::ffi::c_long) < 2 as ::core::ffi::c_long {
                    break;
                }
                yych_1 = *xp as ::core::ffi::c_uchar;
                if yybm_1[(0 as ::core::ffi::c_int + yych_1 as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int
                    & 128 as ::core::ffi::c_int
                    != 0
                {
                    loop {
                        xp = xp.offset(1);
                        if end <= xp {
                            break '_state_plain;
                        }
                        yych_1 = *xp as ::core::ffi::c_uchar;
                        if !(yybm_1
                            [(0 as ::core::ffi::c_int + yych_1 as ::core::ffi::c_int) as usize]
                            as ::core::ffi::c_int
                            & 128 as ::core::ffi::c_int
                            != 0)
                        {
                            break;
                        }
                    }
                    passthru(ctx, start, xp);
                    current_block = 5385736284885552985;
                    continue;
                } else {
                    if yych_1 as ::core::ffi::c_int <= '>' as i32 {
                        if yych_1 as ::core::ffi::c_int == '/' as i32 {
                            xp = xp.offset(1);
                            yych_1 = *xp as ::core::ffi::c_uchar;
                            if yych_1 as ::core::ffi::c_int != '>' as i32 {
                                current_block = 1854459640724737493;
                            } else {
                                current_block = 9351954132714643713;
                            }
                        } else if yych_1 as ::core::ffi::c_int >= '>' as i32 {
                            current_block = 9351954132714643713;
                        } else {
                            current_block = 7145311775867351734;
                        }
                        match current_block {
                            7145311775867351734 => {}
                            1854459640724737493 => {}
                            _ => {
                                xp = xp.offset(1);
                                passthru(ctx, start, xp);
                                handle_form(ctx, start, xp);
                                current_block = 17442059202901048203;
                                continue;
                            }
                        }
                    } else {
                        if yych_1 as ::core::ffi::c_int <= 'Z' as i32 {
                            if yych_1 as ::core::ffi::c_int >= 'A' as i32 {
                                current_block = 10432204174909985427;
                            } else {
                                current_block = 7145311775867351734;
                            }
                        } else if yych_1 as ::core::ffi::c_int <= '`' as i32 {
                            current_block = 7145311775867351734;
                        } else if yych_1 as ::core::ffi::c_int <= 'z' as i32 {
                            current_block = 10432204174909985427;
                        } else {
                            current_block = 7145311775867351734;
                        }
                        match current_block {
                            7145311775867351734 => {}
                            _ => {
                                xp = xp.offset(1);
                                xp = xp.offset(-1);
                                (*ctx).state = STATE_ARG as ::core::ffi::c_int;
                                current_block = 8422678990547607061;
                                continue;
                            }
                        }
                    }
                    match current_block {
                        7145311775867351734 => {
                            xp = xp.offset(1);
                        }
                        _ => {}
                    }
                    passthru(ctx, start, xp);
                    current_block = 17442059202901048203;
                    continue;
                }
            }
            1972192835606065978 => {
                start = xp;
                let mut yych_0: ::core::ffi::c_uchar = 0;
                static mut yybm_0: [::core::ffi::c_uchar; 256] = [
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                ];
                if end <= xp {
                    break;
                }
                yych_0 = *xp as ::core::ffi::c_uchar;
                if yybm_0[(0 as ::core::ffi::c_int + yych_0 as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int
                    & 128 as ::core::ffi::c_int
                    != 0
                {
                    loop {
                        xp = xp.offset(1);
                        if end <= xp {
                            break '_state_plain;
                        }
                        yych_0 = *xp as ::core::ffi::c_uchar;
                        if !(yybm_0
                            [(0 as ::core::ffi::c_int + yych_0 as ::core::ffi::c_int) as usize]
                            as ::core::ffi::c_int
                            & 128 as ::core::ffi::c_int
                            != 0)
                        {
                            break;
                        }
                    }
                    handle_tag(ctx, start, xp);
                    passthru(ctx, start, xp);
                    if (*ctx).state == STATE_PLAIN as ::core::ffi::c_int {
                        current_block = 6323853937642322574;
                        continue;
                    } else {
                        current_block = 5385736284885552985;
                        continue;
                    }
                } else {
                    xp = xp.offset(1);
                    passthru(ctx, start, xp);
                    current_block = 17442059202901048203;
                    continue;
                }
            }
            6323853937642322574 => {
                start = xp;
                let mut yych: ::core::ffi::c_uchar = 0;
                static mut yybm: [::core::ffi::c_uchar; 256] = [
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                ];
                if end <= xp {
                    break;
                }
                yych = *xp as ::core::ffi::c_uchar;
                if yybm[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int
                    & 128 as ::core::ffi::c_int
                    != 0
                {
                    loop {
                        xp = xp.offset(1);
                        if end <= xp {
                            break '_state_plain;
                        }
                        yych = *xp as ::core::ffi::c_uchar;
                        if !(yybm[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int) as usize]
                            as ::core::ffi::c_int
                            & 128 as ::core::ffi::c_int
                            != 0)
                        {
                            break;
                        }
                    }
                    passthru(ctx, start, xp);
                    current_block = 6323853937642322574;
                    continue;
                } else {
                    xp = xp.offset(1);
                    passthru(ctx, start, xp);
                    (*ctx).state = STATE_TAG as ::core::ffi::c_int;
                    current_block = 1972192835606065978;
                    continue;
                }
            }
            _ => {
                start = xp;
                let mut yych_4: ::core::ffi::c_uchar = 0;
                static mut yybm_4: [::core::ffi::c_uchar; 256] = [
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    192 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    192 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    192 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    192 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                ];
                if (end.offset_from(xp) as ::core::ffi::c_long) < 2 as ::core::ffi::c_long {
                    break;
                }
                yych_4 = *xp as ::core::ffi::c_uchar;
                if yybm_4[(0 as ::core::ffi::c_int + yych_4 as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int
                    & 32 as ::core::ffi::c_int
                    != 0
                {
                    loop {
                        xp = xp.offset(1);
                        if end <= xp {
                            break '_state_plain;
                        }
                        yych_4 = *xp as ::core::ffi::c_uchar;
                        if !(yybm_4
                            [(0 as ::core::ffi::c_int + yych_4 as ::core::ffi::c_int) as usize]
                            as ::core::ffi::c_int
                            & 32 as ::core::ffi::c_int
                            != 0)
                        {
                            break;
                        }
                    }
                    handle_val(
                        ctx,
                        start,
                        xp,
                        0 as ::core::ffi::c_char,
                        ' ' as i32 as ::core::ffi::c_char,
                    );
                } else {
                    if yych_4 as ::core::ffi::c_int <= ' ' as i32 {
                        current_block = 11150561696939692558;
                    } else {
                        if yych_4 as ::core::ffi::c_int <= '"' as i32 {
                            xp = xp.offset(1);
                            q = xp;
                            yych_4 = *q as ::core::ffi::c_uchar;
                            if yych_4 as ::core::ffi::c_int == '>' as i32 {
                                current_block = 16696653877814833746;
                            } else {
                                while yybm_4[(0 as ::core::ffi::c_int
                                    + yych_4 as ::core::ffi::c_int)
                                    as usize]
                                    as ::core::ffi::c_int
                                    & 64 as ::core::ffi::c_int
                                    != 0
                                {
                                    xp = xp.offset(1);
                                    if end <= xp {
                                        break '_state_plain;
                                    }
                                    yych_4 = *xp as ::core::ffi::c_uchar;
                                }
                                if yych_4 as ::core::ffi::c_int <= '"' as i32 {
                                    xp = xp.offset(1);
                                    handle_val(
                                        ctx,
                                        start,
                                        xp,
                                        1 as ::core::ffi::c_char,
                                        '"' as i32 as ::core::ffi::c_char,
                                    );
                                    current_block = 6856112316233699267;
                                } else {
                                    current_block = 485642359366386605;
                                }
                            }
                        } else if yych_4 as ::core::ffi::c_int <= '\'' as i32 {
                            xp = xp.offset(1);
                            q = xp;
                            yych_4 = *q as ::core::ffi::c_uchar;
                            if yych_4 as ::core::ffi::c_int == '>' as i32 {
                                current_block = 16696653877814833746;
                            } else {
                                while yybm_4[(0 as ::core::ffi::c_int
                                    + yych_4 as ::core::ffi::c_int)
                                    as usize]
                                    as ::core::ffi::c_int
                                    & 128 as ::core::ffi::c_int
                                    != 0
                                {
                                    xp = xp.offset(1);
                                    if end <= xp {
                                        break '_state_plain;
                                    }
                                    yych_4 = *xp as ::core::ffi::c_uchar;
                                }
                                if yych_4 as ::core::ffi::c_int >= '(' as i32 {
                                    current_block = 485642359366386605;
                                } else {
                                    xp = xp.offset(1);
                                    handle_val(
                                        ctx,
                                        start,
                                        xp,
                                        1 as ::core::ffi::c_char,
                                        '\'' as i32 as ::core::ffi::c_char,
                                    );
                                    current_block = 6856112316233699267;
                                }
                            }
                        } else {
                            current_block = 11150561696939692558;
                        }
                        match current_block {
                            6856112316233699267 => {}
                            16696653877814833746 => {}
                            11150561696939692558 => {}
                            _ => {
                                xp = q;
                                current_block = 16696653877814833746;
                            }
                        }
                    }
                    match current_block {
                        6856112316233699267 => {}
                        _ => {
                            match current_block {
                                11150561696939692558 => {
                                    xp = xp.offset(1);
                                }
                                _ => {}
                            }
                            passthru(ctx, start, xp);
                        }
                    }
                }
            }
        }
        (*ctx).state = STATE_NEXT_ARG as ::core::ffi::c_int;
        current_block = 5385736284885552985;
    }
    if end < start {
        rest = 0 as size_t;
    } else {
        rest = end.offset_from(start) as ::core::ffi::c_long as size_t;
    }
    if php_zend_type_core::value_is_nonzero(rest) {
        memmove(
            &raw mut (*(*ctx).buf.s).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            start as *const ::core::ffi::c_void,
            rest,
        );
    }
    (*(*ctx).buf.s).len = rest;
}
#[no_mangle]
pub unsafe extern "C" fn php_url_scanner_adapt_single_url(
    mut url: *const ::core::ffi::c_char,
    mut urllen: size_t,
    mut name: *const ::core::ffi::c_char,
    mut value: *const ::core::ffi::c_char,
    mut newlen: *mut size_t,
    mut encode: bool,
) -> *mut ::core::ffi::c_char {
    let mut result: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut surl: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut url_app: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut encoded: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    smart_str_appendl(&raw mut surl, url, urllen);
    if encode {
        encoded = php_raw_url_encode(name, strlen(name));
        smart_str_appendl(
            &raw mut url_app,
            &raw mut (*encoded).val as *mut ::core::ffi::c_char,
            (*encoded).len,
        );
        zend_string_free(encoded as *mut zend_string);
    } else {
        smart_str_appends(&raw mut url_app, name);
    }
    smart_str_appendc(&raw mut url_app, '=' as i32 as ::core::ffi::c_char);
    if encode {
        encoded = php_raw_url_encode(value, strlen(value));
        smart_str_appendl(
            &raw mut url_app,
            &raw mut (*encoded).val as *mut ::core::ffi::c_char,
            (*encoded).len,
        );
        zend_string_free(encoded as *mut zend_string);
    } else {
        smart_str_appends(&raw mut url_app, value);
    }
    append_modified_url(
        &raw mut surl,
        &raw mut buf,
        &raw mut url_app,
        core_globals.arg_separator.output,
        1 as ::core::ffi::c_int,
    );
    smart_str_0(&raw mut buf);
    if php_zend_type_core::ptr_is_present(newlen.is_null()) {
        *newlen = (*buf.s).len;
    }
    result = _estrndup(
        &raw mut (*buf.s).val as *mut ::core::ffi::c_char,
        (*buf.s).len,
    );
    smart_str_free(&raw mut url_app);
    smart_str_free(&raw mut buf);
    return result;
}
unsafe extern "C" fn url_adapt_ext(
    mut src: *const ::core::ffi::c_char,
    mut srclen: size_t,
    mut newlen: *mut size_t,
    mut do_flush: bool,
    mut ctx: *mut url_adapt_state_ex_t,
) -> *mut ::core::ffi::c_char {
    let mut retval: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    xx_mainloop(ctx, src, srclen);
    if php_zend_type_core::ptr_is_absent((*ctx).result.s.is_null()) {
        smart_str_appendl(
            &raw mut (*ctx).result,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            0 as size_t,
        );
        *newlen = 0 as size_t;
    } else {
        *newlen = (*(*ctx).result.s).len;
    }
    smart_str_0(&raw mut (*ctx).result);
    if do_flush {
        smart_str_append(&raw mut (*ctx).result, (*ctx).buf.s);
        *newlen = (*newlen).wrapping_add((*(*ctx).buf.s).len);
        smart_str_free(&raw mut (*ctx).buf);
        smart_str_free(&raw mut (*ctx).val);
        smart_str_free(&raw mut (*ctx).attr_val);
    }
    retval = _estrndup(
        &raw mut (*(*ctx).result.s).val as *mut ::core::ffi::c_char,
        (*(*ctx).result.s).len,
    );
    smart_str_free(&raw mut (*ctx).result);
    return retval;
}
unsafe extern "C" fn php_url_scanner_ex_activate(mut is_session: bool) {
    let mut ctx: *mut url_adapt_state_ex_t = ::core::ptr::null_mut::<url_adapt_state_ex_t>();
    if is_session {
        ctx = &raw mut basic_globals.url_adapt_session_ex;
    } else {
        ctx = &raw mut basic_globals.url_adapt_output_ex;
    }
    memset(
        ctx as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        160 as size_t,
    );
}
unsafe extern "C" fn php_url_scanner_ex_deactivate(mut is_session: bool) {
    let mut ctx: *mut url_adapt_state_ex_t = ::core::ptr::null_mut::<url_adapt_state_ex_t>();
    if is_session {
        ctx = &raw mut basic_globals.url_adapt_session_ex;
    } else {
        ctx = &raw mut basic_globals.url_adapt_output_ex;
    }
    smart_str_free(&raw mut (*ctx).result);
    smart_str_free(&raw mut (*ctx).buf);
    smart_str_free(&raw mut (*ctx).tag);
    smart_str_free(&raw mut (*ctx).arg);
    smart_str_free(&raw mut (*ctx).attr_val);
}
#[no_mangle]
pub unsafe extern "C" fn php_url_scanner_early_rinit() {
    php_url_scanner_ex_activate(1 as ::core::ffi::c_int != 0);
    php_url_scanner_ex_activate(0 as ::core::ffi::c_int != 0);
}
#[inline]
unsafe extern "C" fn php_url_scanner_session_handler_impl(
    mut output: *mut ::core::ffi::c_char,
    mut output_len: size_t,
    mut handled_output: *mut *mut ::core::ffi::c_char,
    mut handled_output_len: *mut size_t,
    mut mode: ::core::ffi::c_int,
    mut is_session: bool,
) {
    let mut len: size_t = 0;
    let mut url_state: *mut url_adapt_state_ex_t = ::core::ptr::null_mut::<url_adapt_state_ex_t>();
    if is_session {
        url_state = &raw mut basic_globals.url_adapt_session_ex;
    } else {
        url_state = &raw mut basic_globals.url_adapt_output_ex;
    }
    if (*(*url_state).url_app.s).len != 0 as size_t {
        *handled_output = url_adapt_ext(
            output,
            output_len,
            &raw mut len,
            if mode
                & (PHP_OUTPUT_HANDLER_END
                    | PHP_OUTPUT_HANDLER_CONT
                    | PHP_OUTPUT_HANDLER_FLUSH
                    | PHP_OUTPUT_HANDLER_FINAL)
                != 0
            {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            } != 0,
            url_state,
        );
        if (::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            < ::core::mem::size_of::<size_t>() as usize
        {
            if len > UINT_MAX as size_t {
                len = UINT_MAX as size_t;
            }
        }
        *handled_output_len = len;
    } else {
        let mut ctx: *mut url_adapt_state_ex_t = url_state;
        if php_zend_type_core::ptr_is_present((*ctx).buf.s.is_null()) && (*(*ctx).buf.s).len != 0 {
            smart_str_append(&raw mut (*ctx).result, (*ctx).buf.s);
            smart_str_appendl(&raw mut (*ctx).result, output, output_len);
            *handled_output = _estrndup(
                &raw mut (*(*ctx).result.s).val as *mut ::core::ffi::c_char,
                (*(*ctx).result.s).len,
            );
            *handled_output_len = (*(*ctx).buf.s).len.wrapping_add(output_len);
            smart_str_free(&raw mut (*ctx).buf);
            smart_str_free(&raw mut (*ctx).result);
        } else {
            *handled_output_len = output_len;
            *handled_output = _estrndup(output, *handled_output_len);
        }
    };
}
unsafe extern "C" fn php_url_scanner_session_handler(
    mut output: *mut ::core::ffi::c_char,
    mut output_len: size_t,
    mut handled_output: *mut *mut ::core::ffi::c_char,
    mut handled_output_len: *mut size_t,
    mut mode: ::core::ffi::c_int,
) {
    php_url_scanner_session_handler_impl(
        output,
        output_len,
        handled_output,
        handled_output_len,
        mode,
        php_zend_type_core::value_is_nonzero(true_0),
    );
}
unsafe extern "C" fn php_url_scanner_output_handler(
    mut output: *mut ::core::ffi::c_char,
    mut output_len: size_t,
    mut handled_output: *mut *mut ::core::ffi::c_char,
    mut handled_output_len: *mut size_t,
    mut mode: ::core::ffi::c_int,
) {
    php_url_scanner_session_handler_impl(
        output,
        output_len,
        handled_output,
        handled_output_len,
        mode,
        php_zend_type_core::value_is_nonzero(false_0),
    );
}
#[inline]
unsafe extern "C" fn php_url_scanner_add_var_impl(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
    mut value: *const ::core::ffi::c_char,
    mut value_len: size_t,
    mut encode: bool,
    mut is_session: bool,
) {
    let mut sname: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut svalue: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut hname: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut hvalue: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut encoded: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut url_state: *mut url_adapt_state_ex_t = ::core::ptr::null_mut::<url_adapt_state_ex_t>();
    let mut handler: php_output_handler_func_t = None;
    let mut should_start: bool = php_zend_type_core::value_is_nonzero(false_0);
    if is_session {
        url_state = &raw mut basic_globals.url_adapt_session_ex;
        handler = Some(
            php_url_scanner_session_handler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_char,
                    size_t,
                    *mut *mut ::core::ffi::c_char,
                    *mut size_t,
                    ::core::ffi::c_int,
                ) -> (),
        ) as php_output_handler_func_t;
    } else {
        url_state = &raw mut basic_globals.url_adapt_output_ex;
        handler = Some(
            php_url_scanner_output_handler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_char,
                    size_t,
                    *mut *mut ::core::ffi::c_char,
                    *mut size_t,
                    ::core::ffi::c_int,
                ) -> (),
        ) as php_output_handler_func_t;
    }
    if php_zend_type_core::value_is_zero((*url_state).active) {
        php_url_scanner_ex_activate(is_session);
        should_start = php_zend_type_core::value_is_nonzero(true_0);
        (*url_state).active = 1 as ::core::ffi::c_int;
        (*url_state).type_0 = is_session as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present((*url_state).url_app.s.is_null()) && (*(*url_state).url_app.s).len != 0 as size_t {
        smart_str_append(
            &raw mut (*url_state).url_app,
            core_globals.arg_separator.output,
        );
    }
    if encode {
        encoded = php_raw_url_encode(name, name_len);
        smart_str_appendl(
            &raw mut sname,
            &raw mut (*encoded).val as *mut ::core::ffi::c_char,
            (*encoded).len,
        );
        zend_string_free(encoded as *mut zend_string);
        encoded = php_raw_url_encode(value, value_len);
        smart_str_appendl(
            &raw mut svalue,
            &raw mut (*encoded).val as *mut ::core::ffi::c_char,
            (*encoded).len,
        );
        zend_string_free(encoded as *mut zend_string);
        encoded = php_escape_html_entities_ex(
            name as *const ::core::ffi::c_uchar,
            name_len,
            0 as ::core::ffi::c_int,
            ENT_QUOTES | ENT_SUBSTITUTE,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as ::core::ffi::c_int != 0,
            1 as ::core::ffi::c_int != 0,
        );
        smart_str_appendl(
            &raw mut hname,
            &raw mut (*encoded).val as *mut ::core::ffi::c_char,
            (*encoded).len,
        );
        zend_string_free(encoded as *mut zend_string);
        encoded = php_escape_html_entities_ex(
            value as *const ::core::ffi::c_uchar,
            value_len,
            0 as ::core::ffi::c_int,
            ENT_QUOTES | ENT_SUBSTITUTE,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as ::core::ffi::c_int != 0,
            1 as ::core::ffi::c_int != 0,
        );
        smart_str_appendl(
            &raw mut hvalue,
            &raw mut (*encoded).val as *mut ::core::ffi::c_char,
            (*encoded).len,
        );
        zend_string_free(encoded as *mut zend_string);
    } else {
        smart_str_appendl(&raw mut sname, name, name_len);
        smart_str_appendl(&raw mut svalue, value, value_len);
        smart_str_appendl(&raw mut hname, name, name_len);
        smart_str_appendl(&raw mut hvalue, value, value_len);
    }
    smart_str_append_smart_str(&raw mut (*url_state).url_app, &raw mut sname);
    smart_str_appendc(
        &raw mut (*url_state).url_app,
        '=' as i32 as ::core::ffi::c_char,
    );
    smart_str_append_smart_str(&raw mut (*url_state).url_app, &raw mut svalue);
    smart_str_appends(
        &raw mut (*url_state).form_app,
        b"<input type=\"hidden\" name=\"\0" as *const u8 as *const ::core::ffi::c_char,
    );
    smart_str_append_smart_str(&raw mut (*url_state).form_app, &raw mut hname);
    smart_str_appends(
        &raw mut (*url_state).form_app,
        b"\" value=\"\0" as *const u8 as *const ::core::ffi::c_char,
    );
    smart_str_append_smart_str(&raw mut (*url_state).form_app, &raw mut hvalue);
    smart_str_appends(
        &raw mut (*url_state).form_app,
        b"\" />\0" as *const u8 as *const ::core::ffi::c_char,
    );
    smart_str_free(&raw mut sname);
    smart_str_free(&raw mut svalue);
    smart_str_free(&raw mut hname);
    smart_str_free(&raw mut hvalue);
    if should_start {
        php_output_start_internal(
            b"URL-Rewriter\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                .wrapping_sub(1 as size_t),
            handler,
            0 as size_t,
            PHP_OUTPUT_HANDLER_STDFLAGS,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_url_scanner_add_session_var(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
    mut value: *const ::core::ffi::c_char,
    mut value_len: size_t,
    mut encode: bool,
) -> zend_result {
    php_url_scanner_add_var_impl(name, name_len, value, value_len, encode, php_zend_type_core::value_is_nonzero(true_0));
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_url_scanner_add_var(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
    mut value: *const ::core::ffi::c_char,
    mut value_len: size_t,
    mut encode: bool,
) -> zend_result {
    php_url_scanner_add_var_impl(name, name_len, value, value_len, encode, php_zend_type_core::value_is_nonzero(false_0));
    return SUCCESS;
}
#[inline]
unsafe extern "C" fn php_url_scanner_reset_vars_impl(mut is_session: bool) {
    let mut url_state: *mut url_adapt_state_ex_t = ::core::ptr::null_mut::<url_adapt_state_ex_t>();
    if is_session {
        url_state = &raw mut basic_globals.url_adapt_session_ex;
    } else {
        url_state = &raw mut basic_globals.url_adapt_output_ex;
    }
    if php_zend_type_core::ptr_is_present((*url_state).form_app.s.is_null()) {
        (*(*url_state).form_app.s).len = 0 as size_t;
    }
    if php_zend_type_core::ptr_is_present((*url_state).url_app.s.is_null()) {
        (*(*url_state).url_app.s).len = 0 as size_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_url_scanner_reset_session_vars() -> zend_result {
    php_url_scanner_reset_vars_impl(php_zend_type_core::value_is_nonzero(true_0));
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_url_scanner_reset_vars() -> zend_result {
    php_url_scanner_reset_vars_impl(php_zend_type_core::value_is_nonzero(false_0));
    return SUCCESS;
}
#[inline]
unsafe extern "C" fn php_url_scanner_reset_var_impl(
    mut name: *mut zend_string,
    mut encode: ::core::ffi::c_int,
    mut is_session: bool,
) -> zend_result {
    let mut start: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut limit: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut separator_len: size_t = 0;
    let mut sname: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut hname: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut url_app: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut form_app: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut encoded: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ret: ::core::ffi::c_int = SUCCESS as ::core::ffi::c_int;
    let mut sep_removed: bool = 0 as ::core::ffi::c_int != 0;
    let mut url_state: *mut url_adapt_state_ex_t = ::core::ptr::null_mut::<url_adapt_state_ex_t>();
    if is_session {
        url_state = &raw mut basic_globals.url_adapt_session_ex;
    } else {
        url_state = &raw mut basic_globals.url_adapt_output_ex;
    }
    if php_zend_type_core::ptr_is_absent((*url_state).url_app.s.is_null()) || (*(*url_state).url_app.s).len == 0 {
        return SUCCESS;
    }
    if php_zend_type_core::value_is_nonzero(encode) {
        encoded = php_raw_url_encode(
            &raw mut (*name).val as *mut ::core::ffi::c_char,
            (*name).len,
        );
        smart_str_appendl(
            &raw mut sname,
            &raw mut (*encoded).val as *mut ::core::ffi::c_char,
            (*encoded).len,
        );
        zend_string_free(encoded as *mut zend_string);
        encoded = php_escape_html_entities_ex(
            &raw mut (*name).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_uchar,
            (*name).len,
            0 as ::core::ffi::c_int,
            ENT_QUOTES | ENT_SUBSTITUTE,
            sapi_globals.default_charset,
            0 as ::core::ffi::c_int != 0,
            1 as ::core::ffi::c_int != 0,
        );
        smart_str_appendl(
            &raw mut hname,
            &raw mut (*encoded).val as *mut ::core::ffi::c_char,
            (*encoded).len,
        );
        zend_string_free(encoded as *mut zend_string);
    } else {
        smart_str_appendl(
            &raw mut sname,
            &raw mut (*name).val as *mut ::core::ffi::c_char,
            (*name).len,
        );
        smart_str_appendl(
            &raw mut hname,
            &raw mut (*name).val as *mut ::core::ffi::c_char,
            (*name).len,
        );
    }
    smart_str_0(&raw mut sname);
    smart_str_0(&raw mut hname);
    smart_str_append_smart_str(&raw mut url_app, &raw mut sname);
    smart_str_appendc(&raw mut url_app, '=' as i32 as ::core::ffi::c_char);
    smart_str_0(&raw mut url_app);
    smart_str_appends(
        &raw mut form_app,
        b"<input type=\"hidden\" name=\"\0" as *const u8 as *const ::core::ffi::c_char,
    );
    smart_str_append_smart_str(&raw mut form_app, &raw mut hname);
    smart_str_appends(
        &raw mut form_app,
        b"\" value=\"\0" as *const u8 as *const ::core::ffi::c_char,
    );
    smart_str_0(&raw mut form_app);
    start = zend_memnstr(
        &raw mut (*(*url_state).url_app.s).val as *mut ::core::ffi::c_char,
        &raw mut (*url_app.s).val as *mut ::core::ffi::c_char,
        (*url_app.s).len,
        (&raw mut (*(*url_state).url_app.s).val as *mut ::core::ffi::c_char)
            .offset((*(*url_state).url_app.s).len as isize),
    ) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(start.is_null()) {
        ret = FAILURE as ::core::ffi::c_int;
    } else {
        limit = (&raw mut (*(*url_state).url_app.s).val as *mut ::core::ffi::c_char)
            .offset((*(*url_state).url_app.s).len as isize);
        end = start.offset((*url_app.s).len as isize);
        separator_len = (*core_globals.arg_separator.output).len;
        while end < limit {
            if memcmp(
                end as *const ::core::ffi::c_void,
                &raw mut (*core_globals.arg_separator.output).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                separator_len,
            ) == 0
            {
                end = end.offset(separator_len as isize);
                sep_removed = 1 as ::core::ffi::c_int != 0;
                break;
            } else {
                end = end.offset(1);
            }
        }
        if (*(*url_state).url_app.s).len == end.offset_from(start) as ::core::ffi::c_long as size_t
        {
            php_url_scanner_reset_vars_impl(is_session);
        } else {
            if !sep_removed
                && start.offset_from(
                    &raw mut (*core_globals.arg_separator.output).val as *mut ::core::ffi::c_char,
                ) as ::core::ffi::c_long as size_t
                    >= separator_len
                && memcmp(
                    start.offset(-(separator_len as isize)) as *const ::core::ffi::c_void,
                    &raw mut (*core_globals.arg_separator.output).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    separator_len,
                ) == 0
            {
                start = start.offset(-(separator_len as isize));
            }
            memmove(
                start as *mut ::core::ffi::c_void,
                end as *const ::core::ffi::c_void,
                (*(*url_state).url_app.s).len.wrapping_sub(
                    end.offset_from(
                        &raw mut (*(*url_state).url_app.s).val as *mut ::core::ffi::c_char,
                    ) as ::core::ffi::c_long as size_t,
                ),
            );
            (*(*url_state).url_app.s).len = (*(*url_state).url_app.s)
                .len
                .wrapping_sub(end.offset_from(start) as ::core::ffi::c_long as size_t);
            *(&raw mut (*(*url_state).url_app.s).val as *mut ::core::ffi::c_char)
                .offset((*(*url_state).url_app.s).len as isize) =
                '\0' as i32 as ::core::ffi::c_char;
            start = zend_memnstr(
                &raw mut (*(*url_state).form_app.s).val as *mut ::core::ffi::c_char,
                &raw mut (*form_app.s).val as *mut ::core::ffi::c_char,
                (*form_app.s).len,
                (&raw mut (*(*url_state).form_app.s).val as *mut ::core::ffi::c_char)
                    .offset((*(*url_state).form_app.s).len as isize),
            ) as *mut ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_absent(start.is_null()) {
                ret = FAILURE as ::core::ffi::c_int;
                php_url_scanner_reset_vars_impl(is_session);
            } else {
                limit = (&raw mut (*(*url_state).form_app.s).val as *mut ::core::ffi::c_char)
                    .offset((*(*url_state).form_app.s).len as isize);
                end = start.offset((*form_app.s).len as isize);
                while end < limit {
                    if *end as ::core::ffi::c_int == '>' as i32 {
                        end = end.offset(1 as ::core::ffi::c_int as isize);
                        break;
                    } else {
                        end = end.offset(1);
                    }
                }
                memmove(
                    start as *mut ::core::ffi::c_void,
                    end as *const ::core::ffi::c_void,
                    (*(*url_state).form_app.s).len.wrapping_sub(end.offset_from(
                        &raw mut (*(*url_state).form_app.s).val as *mut ::core::ffi::c_char,
                    )
                        as ::core::ffi::c_long
                        as size_t),
                );
                (*(*url_state).form_app.s).len = (*(*url_state).form_app.s)
                    .len
                    .wrapping_sub(end.offset_from(start) as ::core::ffi::c_long as size_t);
                *(&raw mut (*(*url_state).form_app.s).val as *mut ::core::ffi::c_char)
                    .offset((*(*url_state).form_app.s).len as isize) =
                    '\0' as i32 as ::core::ffi::c_char;
            }
        }
    }
    smart_str_free(&raw mut url_app);
    smart_str_free(&raw mut form_app);
    smart_str_free(&raw mut sname);
    smart_str_free(&raw mut hname);
    return ret as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn php_url_scanner_reset_session_var(
    mut name: *mut zend_string,
    mut encode: ::core::ffi::c_int,
) -> zend_result {
    return php_url_scanner_reset_var_impl(name, encode, php_zend_type_core::value_is_nonzero(true_0));
}
#[no_mangle]
pub unsafe extern "C" fn php_url_scanner_reset_var(
    mut name: *mut zend_string,
    mut encode: ::core::ffi::c_int,
) -> zend_result {
    return php_url_scanner_reset_var_impl(name, encode, php_zend_type_core::value_is_nonzero(false_0));
}
#[no_mangle]
pub unsafe extern "C" fn zm_startup_url_scanner_ex(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    zend_register_ini_entries_ex(
        &raw const ini_entries as *const zend_ini_entry_def,
        module_number,
        type_0,
    );
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_shutdown_url_scanner_ex(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    zend_unregister_ini_entries_ex(module_number, type_0);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_activate_url_scanner_ex(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    basic_globals.url_adapt_session_ex.active = 0 as ::core::ffi::c_int;
    basic_globals.url_adapt_session_ex.tag_type = 0 as ::core::ffi::c_int;
    basic_globals.url_adapt_session_ex.attr_type = 0 as ::core::ffi::c_int;
    basic_globals.url_adapt_output_ex.active = 0 as ::core::ffi::c_int;
    basic_globals.url_adapt_output_ex.tag_type = 0 as ::core::ffi::c_int;
    basic_globals.url_adapt_output_ex.attr_type = 0 as ::core::ffi::c_int;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_deactivate_url_scanner_ex(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    if php_zend_type_core::value_is_nonzero(basic_globals.url_adapt_session_ex.active) {
        php_url_scanner_ex_deactivate(php_zend_type_core::value_is_nonzero(true_0));
        basic_globals.url_adapt_session_ex.active = 0 as ::core::ffi::c_int;
        basic_globals.url_adapt_session_ex.tag_type = 0 as ::core::ffi::c_int;
        basic_globals.url_adapt_session_ex.attr_type = 0 as ::core::ffi::c_int;
    }
    smart_str_free(&raw mut basic_globals.url_adapt_session_ex.form_app);
    smart_str_free(&raw mut basic_globals.url_adapt_session_ex.url_app);
    if php_zend_type_core::value_is_nonzero(basic_globals.url_adapt_output_ex.active) {
        php_url_scanner_ex_deactivate(php_zend_type_core::value_is_nonzero(false_0));
        basic_globals.url_adapt_output_ex.active = 0 as ::core::ffi::c_int;
        basic_globals.url_adapt_output_ex.tag_type = 0 as ::core::ffi::c_int;
        basic_globals.url_adapt_output_ex.attr_type = 0 as ::core::ffi::c_int;
    }
    smart_str_free(&raw mut basic_globals.url_adapt_output_ex.form_app);
    smart_str_free(&raw mut basic_globals.url_adapt_output_ex.url_app);
    return SUCCESS;
}
pub const ENT_HTML_QUOTE_SINGLE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ENT_HTML_QUOTE_DOUBLE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ENT_HTML_SUBSTITUTE_ERRORS: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const ENT_QUOTES: ::core::ffi::c_int = ENT_HTML_QUOTE_DOUBLE | ENT_HTML_QUOTE_SINGLE;
pub const ENT_SUBSTITUTE: ::core::ffi::c_int = ENT_HTML_SUBSTITUTE_ERRORS;
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 2690685445673764968;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 2690685445673764968;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        2690685445673764968 => {
            if persistent {
                let mut success: bool = smart_str_frealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0
                    && !success
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut success_0: bool = smart_str_ferealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0
                    && !success_0
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            }
        }
        _ => {}
    }
    return len;
}
#[inline(always)]
unsafe extern "C" fn smart_str_alloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
) -> size_t {
    let mut result: size_t = smart_str_falloc(str, len, persistent, php_zend_type_core::value_is_nonzero(false_0));
    return result;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free_ex(mut str: *mut smart_str, mut persistent: bool) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        zend_string_release_ex((*str).s as *mut zend_string, persistent);
        (*str).s = ::core::ptr::null_mut::<zend_string>();
    }
    (*str).a = 0 as size_t;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free(mut str: *mut smart_str) {
    smart_str_free_ex(str, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char).offset((*(*str).s).len as isize) =
            '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc_ex(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
    mut persistent: bool,
) {
    let mut new_len: size_t = smart_str_alloc(dest, 1 as size_t, persistent);
    *(&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
        .offset(new_len.wrapping_sub(1 as size_t) as isize) = ch;
    (*(*dest).s).len = new_len;
}
#[inline(always)]
unsafe extern "C" fn smart_str_fappendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> bool {
    let mut new_len: size_t = smart_str_falloc(dest, len, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return php_zend_type_core::value_is_nonzero(false_0);
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char).offset((*(*dest).s).len as isize)
            as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*(*dest).s).len = new_len;
    return php_zend_type_core::value_is_nonzero(true_0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    smart_str_fappendl_ex(dest, str, len, persistent, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_ex(
    mut dest: *mut smart_str,
    mut src: *const zend_string,
    mut persistent: bool,
) {
    smart_str_appendl_ex(
        dest,
        &raw const (*src).val as *const ::core::ffi::c_char,
        (*src).len,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_smart_str_ex(
    mut dest: *mut smart_str,
    mut src: *const smart_str,
    mut persistent: bool,
) {
    if php_zend_type_core::ptr_is_present((*src).s.is_null()) && (*(*src).s).len != 0 {
        smart_str_append_ex(dest, (*src).s, persistent);
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_unsigned_ex(
    mut dest: *mut smart_str,
    mut num: zend_ulong,
    mut persistent: bool,
) {
    let mut buf: [::core::ffi::c_char; 32] = [0; 32];
    let mut result: *mut ::core::ffi::c_char = zend_print_ulong_to_buf(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize)
            .offset(-(1 as ::core::ffi::c_int as isize)),
        num,
    );
    smart_str_appendl_ex(
        dest,
        result,
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize)
            .offset(-(1 as ::core::ffi::c_int as isize))
            .offset_from(result) as ::core::ffi::c_long as size_t,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_unsigned(mut dest: *mut smart_str, mut num: zend_ulong) {
    smart_str_append_unsigned_ex(dest, num, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    smart_str_appendl_ex(dest, src, length, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_appends(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
) {
    smart_str_appendl_ex(dest, src, strlen(src), php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_append(mut dest: *mut smart_str, mut src: *const zend_string) {
    smart_str_append_ex(dest, src, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(mut dest: *mut smart_str, mut ch: ::core::ffi::c_char) {
    smart_str_appendc_ex(dest, ch, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_smart_str(
    mut dest: *mut smart_str,
    mut src: *const smart_str,
) {
    smart_str_append_smart_str_ex(dest, src, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_setl(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
    mut len: size_t,
) {
    smart_str_free(dest);
    smart_str_appendl(dest, src, len);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const UINT_MAX: ::core::ffi::c_uint = (__INT_MAX__ as ::core::ffi::c_uint)
    .wrapping_mul(2 as ::core::ffi::c_uint)
    .wrapping_add(1 as ::core::ffi::c_uint);
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
unsafe extern "C" fn run_static_initializers() {
    ini_entries = [
        _zend_ini_entry_def {
            name: b"session.trans_sid_tags\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateSessionTags
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 888 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut basic_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"a=href,area=href,frame=src,form=\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"session.trans_sid_hosts\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateSessionHosts
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 1056 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut basic_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"url_rewriter.tags\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateOutputTags
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 888 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut basic_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"form=\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"url_rewriter.hosts\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateOutputHosts
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 1056 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut basic_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            on_modify: None,
            mh_arg1: NULL_0,
            mh_arg2: NULL_0,
            mh_arg3: NULL_0,
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: 0 as uint32_t,
            name_length: 0 as uint16_t,
            modifiable: 0 as uint8_t,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
