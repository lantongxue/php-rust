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
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn pclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn popen(
        __command: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn time(__timer: *mut time_t) -> time_t;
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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strpbrk(
        __s: *const ::core::ffi::c_char,
        __accept: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn strsignal(__sig: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_type_error(format: *const ::core::ffi::c_char, ...);
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_ini_string_ex(
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        orig: ::core::ffi::c_int,
        exists: *mut bool,
    ) -> *mut ::core::ffi::c_char;
    fn zend_ini_str_ex(
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        orig: bool,
        exists: *mut bool,
    ) -> *mut zend_string;
    fn zend_zval_value_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_value_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
    fn zend_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn zend_get_executed_filename() -> *const ::core::ffi::c_char;
    fn zend_get_executed_lineno() -> uint32_t;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn php_syslog(_: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_write(
        stream: *mut php_stream,
        buf: *const ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    static mut core_globals: _php_core_globals;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_basename(
        s: *const ::core::ffi::c_char,
        len: size_t,
        suffix: *const ::core::ffi::c_char,
        sufflen: size_t,
    ) -> *mut zend_string;
    fn php_trim(
        str: *mut zend_string,
        what: *const ::core::ffi::c_char,
        what_len: size_t,
        mode: ::core::ffi::c_int,
    ) -> *mut zend_string;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn php_format_date(
        format: *const ::core::ffi::c_char,
        format_len: size_t,
        ts: time_t,
        localtime: bool,
    ) -> *mut zend_string;
    fn php_getuid() -> zend_long;
    fn php_escape_shell_cmd(unescaped_cmd: *const zend_string) -> *mut zend_string;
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
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed = 8;
pub const _ISpunct: C2RustUnnamed = 4;
pub const _IScntrl: C2RustUnnamed = 2;
pub const _ISblank: C2RustUnnamed = 1;
pub const _ISgraph: C2RustUnnamed = 32768;
pub const _ISprint: C2RustUnnamed = 16384;
pub const _ISspace: C2RustUnnamed = 8192;
pub const _ISxdigit: C2RustUnnamed = 4096;
pub const _ISdigit: C2RustUnnamed = 2048;
pub const _ISalpha: C2RustUnnamed = 1024;
pub const _ISlower: C2RustUnnamed = 512;
pub const _ISupper: C2RustUnnamed = 256;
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
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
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
    pub u1: C2RustUnnamed_1,
    pub u2: C2RustUnnamed_0,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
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
pub union C2RustUnnamed_1 {
    pub type_info: uint32_t,
    pub v: C2RustUnnamed_2,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_2 {
    pub type_0: uint8_t,
    pub type_flags: uint8_t,
    pub u: C2RustUnnamed_3,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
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
    pub ww: C2RustUnnamed_4,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_4 {
    pub w1: uint32_t,
    pub w2: uint32_t,
}
pub type zend_function = _zend_function;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_function {
    pub type_0: uint8_t,
    pub quick_arg_flags: uint32_t,
    pub common: C2RustUnnamed_15,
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
    pub u: C2RustUnnamed_7,
    pub nTableMask: uint32_t,
    pub c2rust_unnamed: C2RustUnnamed_5,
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
pub union C2RustUnnamed_5 {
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
    pub u: C2RustUnnamed_6,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub type_info: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_7 {
    pub v: C2RustUnnamed_8,
    pub flags: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_8 {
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
    pub c2rust_unnamed: C2RustUnnamed_14,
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
    pub c2rust_unnamed_0: C2RustUnnamed_13,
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
    pub c2rust_unnamed_1: C2RustUnnamed_12,
    pub trait_names: *mut zend_class_name,
    pub trait_aliases: *mut *mut zend_trait_alias,
    pub trait_precedences: *mut *mut zend_trait_precedence,
    pub attributes: *mut HashTable,
    pub enum_backing_type: uint32_t,
    pub backed_enum_table: *mut HashTable,
    pub doc_comment: *mut zend_string,
    pub info: C2RustUnnamed_9,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_9 {
    pub user: C2RustUnnamed_11,
    pub internal: C2RustUnnamed_10,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_10 {
    pub builtin_functions: *const _zend_function_entry,
    pub module: *mut _zend_module_entry,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_11 {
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
pub union C2RustUnnamed_12 {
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
pub union C2RustUnnamed_13 {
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
pub union C2RustUnnamed_14 {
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
pub struct C2RustUnnamed_15 {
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
pub type _zend_expected_type = ::core::ffi::c_uint;
pub const Z_EXPECTED_LAST: _zend_expected_type = 34;
pub const Z_EXPECTED_OBJECT_OR_STRING_OR_NULL: _zend_expected_type = 33;
pub const Z_EXPECTED_OBJECT_OR_STRING: _zend_expected_type = 32;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME_OR_NULL: _zend_expected_type = 31;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME: _zend_expected_type = 30;
pub const Z_EXPECTED_STRING_OR_LONG_OR_NULL: _zend_expected_type = 29;
pub const Z_EXPECTED_STRING_OR_LONG: _zend_expected_type = 28;
pub const Z_EXPECTED_ARRAY_OR_STRING_OR_NULL: _zend_expected_type = 27;
pub const Z_EXPECTED_ARRAY_OR_STRING: _zend_expected_type = 26;
pub const Z_EXPECTED_NUMBER_OR_STRING_OR_NULL: _zend_expected_type = 25;
pub const Z_EXPECTED_NUMBER_OR_STRING: _zend_expected_type = 24;
pub const Z_EXPECTED_NUMBER_OR_NULL: _zend_expected_type = 23;
pub const Z_EXPECTED_NUMBER: _zend_expected_type = 22;
pub const Z_EXPECTED_DOUBLE_OR_NULL: _zend_expected_type = 21;
pub const Z_EXPECTED_DOUBLE: _zend_expected_type = 20;
pub const Z_EXPECTED_OBJECT_OR_NULL: _zend_expected_type = 19;
pub const Z_EXPECTED_OBJECT: _zend_expected_type = 18;
pub const Z_EXPECTED_PATH_OR_NULL: _zend_expected_type = 17;
pub const Z_EXPECTED_PATH: _zend_expected_type = 16;
pub const Z_EXPECTED_RESOURCE_OR_NULL: _zend_expected_type = 15;
pub const Z_EXPECTED_RESOURCE: _zend_expected_type = 14;
pub const Z_EXPECTED_FUNC_OR_NULL: _zend_expected_type = 13;
pub const Z_EXPECTED_FUNC: _zend_expected_type = 12;
pub const Z_EXPECTED_ITERABLE_OR_NULL: _zend_expected_type = 11;
pub const Z_EXPECTED_ITERABLE: _zend_expected_type = 10;
pub const Z_EXPECTED_ARRAY_OR_LONG_OR_NULL: _zend_expected_type = 9;
pub const Z_EXPECTED_ARRAY_OR_LONG: _zend_expected_type = 8;
pub const Z_EXPECTED_ARRAY_OR_NULL: _zend_expected_type = 7;
pub const Z_EXPECTED_ARRAY: _zend_expected_type = 6;
pub const Z_EXPECTED_STRING_OR_NULL: _zend_expected_type = 5;
pub const Z_EXPECTED_STRING: _zend_expected_type = 4;
pub const Z_EXPECTED_BOOL_OR_NULL: _zend_expected_type = 3;
pub const Z_EXPECTED_BOOL: _zend_expected_type = 2;
pub const Z_EXPECTED_LONG_OR_NULL: _zend_expected_type = 1;
pub const Z_EXPECTED_LONG: _zend_expected_type = 0;
pub type zend_expected_type = _zend_expected_type;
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
pub const CONTAINS_NULL: php_mail_header_value_error_type = 4;
pub const CONTAINS_CRLF: php_mail_header_value_error_type = 3;
pub const CONTAINS_CR_ONLY: php_mail_header_value_error_type = 2;
pub const CONTAINS_LF_ONLY: php_mail_header_value_error_type = 1;
pub const NO_HEADER_ERROR: php_mail_header_value_error_type = 0;
pub type php_mail_header_value_error_type = ::core::ffi::c_uint;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    if (*p).u.type_info & GC_IMMUTABLE as uint32_t == 0 {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_str_has_nul_byte(mut str: *const zend_string) -> bool {
    return (*str).len != strlen(&raw const (*str).val as *const ::core::ffi::c_char);
}
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str_ex(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = (*arg).value.str_0 as *mut zend_string;
    } else if check_null as ::core::ffi::c_int != 0
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *dest = ::core::ptr::null_mut::<zend_string>();
    } else if frameless {
        return zend_flf_parse_arg_str_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_str_slow(arg, dest, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_str_ex(arg, dest, check_null, arg_num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_path_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if !zend_parse_arg_str(arg, dest, check_null, arg_num)
        || !(*dest).is_null()
            && zend_str_has_nul_byte(*dest) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_path(
    mut arg: *mut zval,
    mut dest: *mut *mut ::core::ffi::c_char,
    mut dest_len: *mut size_t,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if !zend_parse_arg_path_str(arg, &raw mut str, check_null, arg_num) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if check_null as ::core::ffi::c_int != 0
        && str.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<::core::ffi::c_char>();
        *dest_len = 0 as size_t;
    } else {
        *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
        *dest_len = (*str).len;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_array_ht_or_str(
    mut arg: *mut zval,
    mut dest_ht: *mut *mut HashTable,
    mut dest_str: *mut *mut zend_string,
    mut allow_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        *dest_str = (*arg).value.str_0 as *mut zend_string;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        *dest_ht = (*arg).value.arr as *mut HashTable;
        *dest_str = ::core::ptr::null_mut::<zend_string>();
    } else if allow_null as ::core::ffi::c_int != 0
        && (zval_get_type(arg) as ::core::ffi::c_int == 1 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        *dest_str = ::core::ptr::null_mut::<zend_string>();
    } else {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        return zend_parse_arg_str_slow(arg, dest_str, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
}
pub const PHP_EOL: [::core::ffi::c_char; 2] =
    unsafe { ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"\n\0") };
#[inline(always)]
unsafe extern "C" fn zend_string_free(mut s: *mut zend_string) {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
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
pub const LOG_NOTICE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int =
    PHP_STREAM_FREE_CALL_DTOR | PHP_STREAM_FREE_RELEASE_STREAM;
pub const REPORT_ERRORS: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const STREAM_DISABLE_OPEN_BASEDIR: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if (*str).s.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 14703995317599802490;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 14703995317599802490;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        14703995317599802490 => {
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
unsafe extern "C" fn smart_str_free_ex(mut str: *mut smart_str, mut persistent: bool) {
    if !(*str).s.is_null() {
        zend_string_release_ex((*str).s as *mut zend_string, persistent);
        (*str).s = ::core::ptr::null_mut::<zend_string>();
    }
    (*str).a = 0 as size_t;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free(mut str: *mut smart_str) {
    smart_str_free_ex(str, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if !(*str).s.is_null() {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char).offset((*(*str).s).len as isize) =
            '\0' as i32 as ::core::ffi::c_char;
    }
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
        return false_0 != 0;
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char).offset((*(*dest).s).len as isize)
            as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*(*dest).s).len = new_len;
    return true_0 != 0;
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    smart_str_fappendl_ex(dest, str, len, persistent, false_0 != 0);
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
unsafe extern "C" fn smart_str_appendl(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    smart_str_appendl_ex(dest, src, length, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appends(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
) {
    smart_str_appendl_ex(dest, src, strlen(src), false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_append(mut dest: *mut smart_str, mut src: *const zend_string) {
    smart_str_append_ex(dest, src, false_0 != 0);
}
unsafe extern "C" fn php_mail_build_headers_check_field_value(
    mut val: *mut zval,
) -> php_mail_header_value_error_type {
    let mut len: size_t = 0 as size_t;
    let mut value: *mut zend_string = (*val).value.str_0 as *mut zend_string;
    while len < (*value).len {
        if *(&raw mut (*value).val as *mut ::core::ffi::c_char).offset(len as isize)
            as ::core::ffi::c_int
            == '\r' as i32
        {
            if *(&raw mut (*value).val as *mut ::core::ffi::c_char)
                .offset(len as isize)
                .offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != '\n' as i32
            {
                return CONTAINS_CR_ONLY;
            }
            if (*value).len.wrapping_sub(len) >= 3 as size_t
                && (*(&raw mut (*value).val as *mut ::core::ffi::c_char)
                    .offset(len as isize)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    == ' ' as i32
                    || *(&raw mut (*value).val as *mut ::core::ffi::c_char)
                        .offset(len as isize)
                        .offset(2 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int
                        == '\t' as i32)
            {
                len = len.wrapping_add(3 as size_t);
            } else {
                return CONTAINS_CRLF;
            }
        } else if *(&raw mut (*value).val as *mut ::core::ffi::c_char).offset(len as isize)
            as ::core::ffi::c_int
            == '\n' as i32
        {
            if (*value).len.wrapping_sub(len) >= 2 as size_t
                && (*(&raw mut (*value).val as *mut ::core::ffi::c_char)
                    .offset(len as isize)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    == ' ' as i32
                    || *(&raw mut (*value).val as *mut ::core::ffi::c_char)
                        .offset(len as isize)
                        .offset(1 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int
                        == '\t' as i32)
            {
                len = len.wrapping_add(2 as size_t);
            } else {
                return CONTAINS_LF_ONLY;
            }
        } else {
            if *(&raw mut (*value).val as *mut ::core::ffi::c_char).offset(len as isize)
                as ::core::ffi::c_int
                == '\0' as i32
            {
                return CONTAINS_NULL;
            }
            len = len.wrapping_add(1);
        }
    }
    return NO_HEADER_ERROR;
}
unsafe extern "C" fn php_mail_build_headers_check_field_name(mut key: *mut zend_string) -> bool {
    let mut len: size_t = 0 as size_t;
    while len < (*key).len {
        if (*(&raw mut (*key).val as *mut ::core::ffi::c_char).offset(len as isize)
            as ::core::ffi::c_int)
            < 33 as ::core::ffi::c_int
            || *(&raw mut (*key).val as *mut ::core::ffi::c_char).offset(len as isize)
                as ::core::ffi::c_int
                > 126 as ::core::ffi::c_int
            || *(&raw mut (*key).val as *mut ::core::ffi::c_char).offset(len as isize)
                as ::core::ffi::c_int
                == ':' as i32
        {
            return FAILURE as ::core::ffi::c_int != 0;
        }
        len = len.wrapping_add(1);
    }
    return SUCCESS as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn php_mail_build_headers_elem(
    mut s: *mut smart_str,
    mut key: *mut zend_string,
    mut val: *mut zval,
) {
    let mut error_type: php_mail_header_value_error_type = NO_HEADER_ERROR;
    match zval_get_type(val) as ::core::ffi::c_int {
        IS_STRING => {
            if php_mail_build_headers_check_field_name(key) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int
            {
                zend_value_error(
                    b"Header name \"%s\" contains invalid characters\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                );
                return;
            }
            error_type = php_mail_build_headers_check_field_value(val);
            match error_type as ::core::ffi::c_uint {
                0 => {}
                1 => {
                    zend_value_error(
                        b"Header \"%s\" contains LF character that is not allowed in the header\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                    );
                    return;
                }
                2 => {
                    zend_value_error(
                        b"Header \"%s\" contains CR character that is not allowed in the header\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                    );
                    return;
                }
                3 => {
                    zend_value_error(
                        b"Header \"%s\" contains CRLF characters that are used as a line separator and are not allowed in the header\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                    );
                    return;
                }
                4 => {
                    zend_value_error(
                        b"Header \"%s\" contains NULL character that is not allowed in the header\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                    );
                    return;
                }
                _ => {
                    zend_value_error(
                        b"Header \"%s\" has invalid format, or contains invalid characters\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                    );
                    return;
                }
            }
            smart_str_append(s, key);
            smart_str_appendl(
                s,
                b": \0" as *const u8 as *const ::core::ffi::c_char,
                2 as size_t,
            );
            smart_str_appends(
                s,
                &raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char,
            );
            smart_str_appendl(
                s,
                b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                2 as size_t,
            );
        }
        IS_ARRAY => {
            php_mail_build_headers_elems(s, key, val);
        }
        _ => {
            zend_type_error(
                b"Header \"%s\" must be of type array|string, %s given\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*key).val as *mut ::core::ffi::c_char,
                zend_zval_value_name(val),
            );
        }
    };
}
unsafe extern "C" fn php_mail_build_headers_elems(
    mut s: *mut smart_str,
    mut key: *mut zend_string,
    mut val: *mut zval,
) {
    let mut tmp_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut tmp_val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut __ht: *const HashTable = (*val).value.arr;
    let mut __h: zend_ulong = 0;
    let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut _idx: uint32_t = 0 as uint32_t;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
        ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
            (::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                .wrapping_div(HASH_FLAG_PACKED as size_t),
        ),
    );
    let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize)
        as *mut zval;
    let mut _count: uint32_t = ((*__ht).nNumUsed as uint32_t).wrapping_sub(_idx);
    while _count > 0 as uint32_t {
        let mut _z: *mut zval = __z;
        if (*__ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
            __z = __z.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z as *mut Bucket;
            __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
            __h = (*_p).h;
            __key = (*_p).key as *mut zend_string;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
        }
        if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            tmp_key = __key;
            tmp_val = _z;
            if !tmp_key.is_null() {
                zend_type_error(
                    b"Header \"%s\" must only contain numeric keys, \"%s\" found\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                    &raw mut (*tmp_key).val as *mut ::core::ffi::c_char,
                );
                break;
            } else {
                if (zval_get_type(tmp_val) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    tmp_val = &raw mut (*(*tmp_val).value.ref_0).val as *mut zval;
                }
                if zval_get_type(tmp_val) as ::core::ffi::c_int != IS_STRING {
                    zend_type_error(
                        b"Header \"%s\" must only contain values of type string, %s found\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        zend_zval_value_name(tmp_val),
                    );
                    break;
                } else {
                    php_mail_build_headers_elem(s, key, tmp_val);
                }
            }
        }
        _count = _count.wrapping_sub(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_mail_build_headers(mut headers: *mut HashTable) -> *mut zend_string {
    let mut idx: zend_ulong = 0;
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut s: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut __ht: *const HashTable = headers;
    let mut __h: zend_ulong = 0;
    let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut _idx: uint32_t = 0 as uint32_t;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
        ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
            (::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                .wrapping_div(HASH_FLAG_PACKED as size_t),
        ),
    );
    let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize)
        as *mut zval;
    let mut _count: uint32_t = ((*__ht).nNumUsed as uint32_t).wrapping_sub(_idx);
    while _count > 0 as uint32_t {
        let mut _z: *mut zval = __z;
        if (*__ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
            __z = __z.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z as *mut Bucket;
            __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
            __h = (*_p).h;
            __key = (*_p).key as *mut zend_string;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
        }
        if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            idx = __h;
            key = __key;
            val = _z;
            if key.is_null() {
                zend_type_error(
                    b"Header name cannot be numeric, %ld given\0" as *const u8
                        as *const ::core::ffi::c_char,
                    idx,
                );
                smart_str_free(&raw mut s);
                return ::core::ptr::null_mut::<zend_string>();
            }
            if (zval_get_type(val) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                val = &raw mut (*(*val).value.ref_0).val as *mut zval;
            }
            if (*key).len
                == (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                && zend_binary_strcasecmp(
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                    (*key).len,
                    b"orig-date\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0
            {
                if zval_get_type(val) as ::core::ffi::c_int == IS_STRING {
                    php_mail_build_headers_elem(&raw mut s, key, val);
                } else if zval_get_type(val) as ::core::ffi::c_int == IS_ARRAY {
                    if (*key).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*key).val as *mut ::core::ffi::c_char,
                            (*key).len,
                            b"orig-date\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                    {
                        zend_type_error(
                            b"Header \"%s\" must be of type string, array given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"orig-date\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    } else {
                        php_mail_build_headers_elems(&raw mut s, key, val);
                    }
                } else {
                    zend_type_error(
                        b"Header \"%s\" must be of type array|string, %s given\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        zend_zval_value_name(val),
                    );
                }
            } else if (*key).len
                == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                    .wrapping_sub(1 as usize)
                && zend_binary_strcasecmp(
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                    (*key).len,
                    b"from\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0
            {
                if zval_get_type(val) as ::core::ffi::c_int == IS_STRING {
                    php_mail_build_headers_elem(&raw mut s, key, val);
                } else if zval_get_type(val) as ::core::ffi::c_int == IS_ARRAY {
                    if (*key).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*key).val as *mut ::core::ffi::c_char,
                            (*key).len,
                            b"from\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                    {
                        zend_type_error(
                            b"Header \"%s\" must be of type string, array given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"from\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    } else {
                        php_mail_build_headers_elems(&raw mut s, key, val);
                    }
                } else {
                    zend_type_error(
                        b"Header \"%s\" must be of type array|string, %s given\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        zend_zval_value_name(val),
                    );
                }
            } else if (*key).len
                == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                    .wrapping_sub(1 as usize)
                && zend_binary_strcasecmp(
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                    (*key).len,
                    b"sender\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0
            {
                if zval_get_type(val) as ::core::ffi::c_int == IS_STRING {
                    php_mail_build_headers_elem(&raw mut s, key, val);
                } else if zval_get_type(val) as ::core::ffi::c_int == IS_ARRAY {
                    if (*key).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*key).val as *mut ::core::ffi::c_char,
                            (*key).len,
                            b"sender\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                    {
                        zend_type_error(
                            b"Header \"%s\" must be of type string, array given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"sender\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    } else {
                        php_mail_build_headers_elems(&raw mut s, key, val);
                    }
                } else {
                    zend_type_error(
                        b"Header \"%s\" must be of type array|string, %s given\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        zend_zval_value_name(val),
                    );
                }
            } else if (*key).len
                == (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                    .wrapping_sub(1 as usize)
                && zend_binary_strcasecmp(
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                    (*key).len,
                    b"reply-to\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0
            {
                if zval_get_type(val) as ::core::ffi::c_int == IS_STRING {
                    php_mail_build_headers_elem(&raw mut s, key, val);
                } else if zval_get_type(val) as ::core::ffi::c_int == IS_ARRAY {
                    if (*key).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*key).val as *mut ::core::ffi::c_char,
                            (*key).len,
                            b"reply-to\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                    {
                        zend_type_error(
                            b"Header \"%s\" must be of type string, array given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"reply-to\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    } else {
                        php_mail_build_headers_elems(&raw mut s, key, val);
                    }
                } else {
                    zend_type_error(
                        b"Header \"%s\" must be of type array|string, %s given\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        zend_zval_value_name(val),
                    );
                }
            } else if (*key).len
                == (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                    .wrapping_sub(1 as usize)
                && zend_binary_strcasecmp(
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                    (*key).len,
                    b"to\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0
            {
                zend_value_error(
                    b"The additional headers cannot contain the \"To\" header\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            } else if (*key).len
                == (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                    .wrapping_sub(1 as usize)
                && zend_binary_strcasecmp(
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                    (*key).len,
                    b"cc\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0
            {
                if zval_get_type(val) as ::core::ffi::c_int == IS_STRING {
                    php_mail_build_headers_elem(&raw mut s, key, val);
                } else if zval_get_type(val) as ::core::ffi::c_int == IS_ARRAY {
                    if (*key).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*key).val as *mut ::core::ffi::c_char,
                            (*key).len,
                            b"cc\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                    {
                        zend_type_error(
                            b"Header \"%s\" must be of type string, array given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"cc\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    } else {
                        php_mail_build_headers_elems(&raw mut s, key, val);
                    }
                } else {
                    zend_type_error(
                        b"Header \"%s\" must be of type array|string, %s given\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        zend_zval_value_name(val),
                    );
                }
            } else if (*key).len
                == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                    .wrapping_sub(1 as usize)
                && zend_binary_strcasecmp(
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                    (*key).len,
                    b"bcc\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0
            {
                if zval_get_type(val) as ::core::ffi::c_int == IS_STRING {
                    php_mail_build_headers_elem(&raw mut s, key, val);
                } else if zval_get_type(val) as ::core::ffi::c_int == IS_ARRAY {
                    if (*key).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*key).val as *mut ::core::ffi::c_char,
                            (*key).len,
                            b"bcc\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                    {
                        zend_type_error(
                            b"Header \"%s\" must be of type string, array given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"bcc\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    } else {
                        php_mail_build_headers_elems(&raw mut s, key, val);
                    }
                } else {
                    zend_type_error(
                        b"Header \"%s\" must be of type array|string, %s given\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        zend_zval_value_name(val),
                    );
                }
            } else if (*key).len
                == (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                    .wrapping_sub(1 as usize)
                && zend_binary_strcasecmp(
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                    (*key).len,
                    b"message-id\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0
            {
                if zval_get_type(val) as ::core::ffi::c_int == IS_STRING {
                    php_mail_build_headers_elem(&raw mut s, key, val);
                } else if zval_get_type(val) as ::core::ffi::c_int == IS_ARRAY {
                    if (*key).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*key).val as *mut ::core::ffi::c_char,
                            (*key).len,
                            b"message-id\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                    {
                        zend_type_error(
                            b"Header \"%s\" must be of type string, array given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"message-id\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    } else {
                        php_mail_build_headers_elems(&raw mut s, key, val);
                    }
                } else {
                    zend_type_error(
                        b"Header \"%s\" must be of type array|string, %s given\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        zend_zval_value_name(val),
                    );
                }
            } else if (*key).len
                == (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                    .wrapping_sub(1 as usize)
                && zend_binary_strcasecmp(
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                    (*key).len,
                    b"references\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0
            {
                if zval_get_type(val) as ::core::ffi::c_int == IS_STRING {
                    php_mail_build_headers_elem(&raw mut s, key, val);
                } else if zval_get_type(val) as ::core::ffi::c_int == IS_ARRAY {
                    if (*key).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*key).val as *mut ::core::ffi::c_char,
                            (*key).len,
                            b"references\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                    {
                        zend_type_error(
                            b"Header \"%s\" must be of type string, array given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"references\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    } else {
                        php_mail_build_headers_elems(&raw mut s, key, val);
                    }
                } else {
                    zend_type_error(
                        b"Header \"%s\" must be of type array|string, %s given\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        zend_zval_value_name(val),
                    );
                }
            } else if (*key).len
                == (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                    .wrapping_sub(1 as usize)
                && zend_binary_strcasecmp(
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                    (*key).len,
                    b"in-reply-to\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0
            {
                if zval_get_type(val) as ::core::ffi::c_int == IS_STRING {
                    php_mail_build_headers_elem(&raw mut s, key, val);
                } else if zval_get_type(val) as ::core::ffi::c_int == IS_ARRAY {
                    if (*key).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*key).val as *mut ::core::ffi::c_char,
                            (*key).len,
                            b"in-reply-to\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                    {
                        zend_type_error(
                            b"Header \"%s\" must be of type string, array given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"in-reply-to\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    } else {
                        php_mail_build_headers_elems(&raw mut s, key, val);
                    }
                } else {
                    zend_type_error(
                        b"Header \"%s\" must be of type array|string, %s given\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        zend_zval_value_name(val),
                    );
                }
            } else if (*key).len
                == (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                    .wrapping_sub(1 as usize)
                && zend_binary_strcasecmp(
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                    (*key).len,
                    b"subject\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0
            {
                zend_value_error(
                    b"The additional headers cannot contain the \"Subject\" header\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            } else if zval_get_type(val) as ::core::ffi::c_int == IS_STRING {
                php_mail_build_headers_elem(&raw mut s, key, val);
            } else if zval_get_type(val) as ::core::ffi::c_int == IS_ARRAY {
                php_mail_build_headers_elems(&raw mut s, key, val);
            } else {
                zend_type_error(
                    b"Header \"%s\" must be of type array|string, %s given\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                    zend_zval_value_name(val),
                );
            }
            if !executor_globals.exception.is_null() {
                smart_str_free(&raw mut s);
                return ::core::ptr::null_mut::<zend_string>();
            }
        }
        _count = _count.wrapping_sub(1);
    }
    if !s.s.is_null() {
        (*s.s).len = (*s.s).len.wrapping_sub(2 as size_t);
    }
    smart_str_0(&raw mut s);
    return s.s;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mail(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut to: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut message: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut subject: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut extra_cmd: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut headers_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut headers_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut to_len: size_t = 0;
    let mut message_len: size_t = 0;
    let mut subject_len: size_t = 0;
    let mut i: size_t = 0;
    let mut to_r: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut subject_r: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 3 as uint32_t;
    let mut _max_num_args: uint32_t = 5 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args as uint32_t;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_159: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args as uint32_t, _max_num_args as uint32_t);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_159 = 11226769033371074123;
            } else {
                current_block_159 = 18317007320854588510;
            }
        } else {
            current_block_159 = 18317007320854588510;
        }
        match current_block_159 {
            11226769033371074123 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut to,
                    &raw mut to_len,
                    0 as ::core::ffi::c_int != 0,
                    _i as uint32_t,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_159 = 11226769033371074123;
                        } else {
                            current_block_159 = 5141539773904409130;
                        }
                    } else {
                        current_block_159 = 5141539773904409130;
                    }
                    match current_block_159 {
                        11226769033371074123 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_path(
                                _arg,
                                &raw mut subject,
                                &raw mut subject_len,
                                0 as ::core::ffi::c_int != 0,
                                _i as uint32_t,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_PATH as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_159 = 11226769033371074123;
                                    } else {
                                        current_block_159 = 16108440464692313034;
                                    }
                                } else {
                                    current_block_159 = 16108440464692313034;
                                }
                                match current_block_159 {
                                    11226769033371074123 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_path(
                                            _arg,
                                            &raw mut message,
                                            &raw mut message_len,
                                            0 as ::core::ffi::c_int != 0,
                                            _i as uint32_t,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_PATH as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _optional = 1 as ::core::ffi::c_int != 0;
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    current_block_159 = 11226769033371074123;
                                                } else {
                                                    current_block_159 = 2432552683059077439;
                                                }
                                            } else {
                                                current_block_159 = 2432552683059077439;
                                            }
                                            match current_block_159 {
                                                11226769033371074123 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_array_ht_or_str(
                                                        _arg,
                                                        &raw mut headers_ht,
                                                        &raw mut headers_str,
                                                        0 as ::core::ffi::c_int != 0,
                                                        _i as uint32_t,
                                                    )
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        _expected_type =
                                                            (if 0 as ::core::ffi::c_int != 0 {
                                                                Z_EXPECTED_ARRAY_OR_STRING_OR_NULL
                                                                    as ::core::ffi::c_int
                                                            } else {
                                                                Z_EXPECTED_ARRAY_OR_STRING
                                                                    as ::core::ffi::c_int
                                                            })
                                                                as zend_expected_type;
                                                        _error_code = ZPP_ERROR_WRONG_ARG;
                                                    } else {
                                                        _i = _i.wrapping_add(1);
                                                        if _optional {
                                                            if (_i > _num_args)
                                                                as ::core::ffi::c_int
                                                                as ::core::ffi::c_long
                                                                != 0
                                                            {
                                                                current_block_159 =
                                                                    11226769033371074123;
                                                            } else {
                                                                current_block_159 =
                                                                    5431927413890720344;
                                                            }
                                                        } else {
                                                            current_block_159 = 5431927413890720344;
                                                        }
                                                        match current_block_159 {
                                                            11226769033371074123 => {}
                                                            _ => {
                                                                _real_arg = _real_arg.offset(1);
                                                                _arg = _real_arg;
                                                                if !zend_parse_arg_path_str(
                                                                    _arg,
                                                                    &raw mut extra_cmd,
                                                                    0 as ::core::ffi::c_int != 0,
                                                                    _i as uint32_t,
                                                                )
                                                                    as ::core::ffi::c_int
                                                                    as ::core::ffi::c_long
                                                                    != 0
                                                                {
                                                                    _expected_type = (if 0
                                                                        as ::core::ffi::c_int
                                                                        != 0
                                                                    {
                                                                        Z_EXPECTED_PATH_OR_NULL
                                                                            as ::core::ffi::c_int
                                                                    } else {
                                                                        Z_EXPECTED_PATH
                                                                            as ::core::ffi::c_int
                                                                    })
                                                                        as zend_expected_type;
                                                                    _error_code =
                                                                        ZPP_ERROR_WRONG_ARG;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i as uint32_t, _error, _expected_type, _arg);
        }
        return;
    }
    if !headers_str.is_null() {
        if zend_str_has_nul_byte(headers_str) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_argument_value_error(
                4 as uint32_t,
                b"must not contain any null bytes\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        headers_str = php_trim(
            headers_str,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            2 as ::core::ffi::c_int,
        );
    } else if !headers_ht.is_null() {
        headers_str = php_mail_build_headers(headers_ht);
        if !executor_globals.exception.is_null() {
            return;
        }
    }
    if to_len > 0 as size_t {
        to_r = _estrndup(to, to_len);
        while to_len != 0 {
            if *(*__ctype_b_loc())
                .offset(*to_r.offset(to_len.wrapping_sub(1 as size_t) as isize)
                    as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                == 0
            {
                break;
            }
            *to_r.offset(to_len.wrapping_sub(1 as size_t) as isize) =
                '\0' as i32 as ::core::ffi::c_char;
            to_len = to_len.wrapping_sub(1);
        }
        i = 0 as size_t;
        while *to_r.offset(i as isize) != 0 {
            if *(*__ctype_b_loc()).offset(
                *to_r.offset(i as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int as isize
            ) as ::core::ffi::c_int
                & _IScntrl as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                != 0
            {
                if *to_r.offset(i as isize) as ::core::ffi::c_int == '\r' as i32
                    && *to_r.offset(i.wrapping_add(1 as size_t) as isize) as ::core::ffi::c_int
                        == '\n' as i32
                    && (*to_r.offset(i.wrapping_add(2 as size_t) as isize) as ::core::ffi::c_int
                        == ' ' as i32
                        || *to_r.offset(i.wrapping_add(2 as size_t) as isize) as ::core::ffi::c_int
                            == '\t' as i32)
                {
                    i = i.wrapping_add(2 as size_t);
                    while *to_r.offset(i.wrapping_add(1 as size_t) as isize) as ::core::ffi::c_int
                        == ' ' as i32
                        || *to_r.offset(i.wrapping_add(1 as size_t) as isize) as ::core::ffi::c_int
                            == '\t' as i32
                    {
                        i = i.wrapping_add(1);
                    }
                } else {
                    *to_r.offset(i as isize) = ' ' as i32 as ::core::ffi::c_char;
                }
            }
            i = i.wrapping_add(1);
        }
    } else {
        to_r = to;
    }
    if subject_len > 0 as size_t {
        subject_r = _estrndup(subject, subject_len);
        while subject_len != 0 {
            if *(*__ctype_b_loc()).offset(
                *subject_r.offset(subject_len.wrapping_sub(1 as size_t) as isize)
                    as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
            ) as ::core::ffi::c_int
                & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                == 0
            {
                break;
            }
            *subject_r.offset(subject_len.wrapping_sub(1 as size_t) as isize) =
                '\0' as i32 as ::core::ffi::c_char;
            subject_len = subject_len.wrapping_sub(1);
        }
        i = 0 as size_t;
        while *subject_r.offset(i as isize) != 0 {
            if *(*__ctype_b_loc()).offset(*subject_r.offset(i as isize) as ::core::ffi::c_uchar
                as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & _IScntrl as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                != 0
            {
                if *subject_r.offset(i as isize) as ::core::ffi::c_int == '\r' as i32
                    && *subject_r.offset(i.wrapping_add(1 as size_t) as isize) as ::core::ffi::c_int
                        == '\n' as i32
                    && (*subject_r.offset(i.wrapping_add(2 as size_t) as isize)
                        as ::core::ffi::c_int
                        == ' ' as i32
                        || *subject_r.offset(i.wrapping_add(2 as size_t) as isize)
                            as ::core::ffi::c_int
                            == '\t' as i32)
                {
                    i = i.wrapping_add(2 as size_t);
                    while *subject_r.offset(i.wrapping_add(1 as size_t) as isize)
                        as ::core::ffi::c_int
                        == ' ' as i32
                        || *subject_r.offset(i.wrapping_add(1 as size_t) as isize)
                            as ::core::ffi::c_int
                            == '\t' as i32
                    {
                        i = i.wrapping_add(1);
                    }
                } else {
                    *subject_r.offset(i as isize) = ' ' as i32 as ::core::ffi::c_char;
                }
            }
            i = i.wrapping_add(1);
        }
    } else {
        subject_r = subject;
    }
    let mut force_extra_parameters: *mut zend_string = zend_ini_str_ex(
        b"mail.force_extra_parameters\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"mail.force_extra_parameters\0" as *const u8 as *const ::core::ffi::c_char),
        false_0 != 0,
        ::core::ptr::null_mut::<bool>(),
    );
    if !force_extra_parameters.is_null() {
        extra_cmd = php_escape_shell_cmd(force_extra_parameters);
    } else if !extra_cmd.is_null() {
        extra_cmd = php_escape_shell_cmd(extra_cmd);
    }
    if php_mail(
        to_r,
        subject_r,
        message,
        if !headers_str.is_null() && (*headers_str).len != 0 {
            &raw mut (*headers_str).val as *mut ::core::ffi::c_char
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_char>()
        },
        if !extra_cmd.is_null() {
            &raw mut (*extra_cmd).val as *mut ::core::ffi::c_char
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_char>()
        },
    ) {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    }
    if !headers_str.is_null() {
        zend_string_release_ex(
            headers_str as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
    if !extra_cmd.is_null() {
        zend_string_release_ex(extra_cmd as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
    if to_r != to {
        _efree(to_r as *mut ::core::ffi::c_void);
    }
    if subject_r != subject {
        _efree(subject_r as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn php_mail_log_crlf_to_spaces(mut message: *mut ::core::ffi::c_char) {
    let mut p: *mut ::core::ffi::c_char = message;
    loop {
        p = strpbrk(p, b"\r\n\0" as *const u8 as *const ::core::ffi::c_char);
        if p.is_null() {
            break;
        }
        *p = ' ' as i32 as ::core::ffi::c_char;
    }
}
unsafe extern "C" fn php_mail_log_to_syslog(mut message: *mut ::core::ffi::c_char) {
    php_syslog(
        LOG_NOTICE,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        message,
    );
}
unsafe extern "C" fn php_mail_log_to_file(
    mut filename: *mut ::core::ffi::c_char,
    mut message: *mut ::core::ffi::c_char,
    mut message_size: size_t,
) {
    let mut flags: uint32_t = (REPORT_ERRORS | STREAM_DISABLE_OPEN_BASEDIR) as uint32_t;
    let mut stream: *mut php_stream = _php_stream_open_wrapper_ex(
        filename,
        b"a\0" as *const u8 as *const ::core::ffi::c_char,
        flags as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<php_stream_context>(),
    );
    if !stream.is_null() {
        _php_stream_write(stream, message, message_size);
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
    }
}
unsafe extern "C" fn php_mail_detect_multiple_crlf(
    mut hdr: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if hdr.is_null() || strlen(hdr) == 0 {
        return 0 as ::core::ffi::c_int;
    }
    if (*hdr as ::core::ffi::c_int) < 33 as ::core::ffi::c_int
        || *hdr as ::core::ffi::c_int > 126 as ::core::ffi::c_int
        || *hdr as ::core::ffi::c_int == ':' as i32
    {
        return 1 as ::core::ffi::c_int;
    }
    while *hdr != 0 {
        if *hdr as ::core::ffi::c_int == '\r' as i32 {
            if *hdr.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '\0' as i32
                || *hdr.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '\r' as i32
                || *hdr.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '\n' as i32
                    && (*hdr.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == '\0' as i32
                        || *hdr.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                            == '\n' as i32
                        || *hdr.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                            == '\r' as i32)
            {
                return 1 as ::core::ffi::c_int;
            } else {
                hdr = hdr.offset(2 as ::core::ffi::c_int as isize);
            }
        } else if *hdr as ::core::ffi::c_int == '\n' as i32 {
            if *hdr.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '\0' as i32
                || *hdr.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '\r' as i32
                || *hdr.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '\n' as i32
            {
                return 1 as ::core::ffi::c_int;
            } else {
                hdr = hdr.offset(2 as ::core::ffi::c_int as isize);
            }
        } else {
            hdr = hdr.offset(1);
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_mail(
    mut to: *const ::core::ffi::c_char,
    mut subject: *const ::core::ffi::c_char,
    mut message: *const ::core::ffi::c_char,
    mut headers: *const ::core::ffi::c_char,
    mut extra_cmd: *const ::core::ffi::c_char,
) -> bool {
    let mut sendmail: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut sendmail_path: *mut ::core::ffi::c_char = zend_ini_string_ex(
        b"sendmail_path\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"sendmail_path\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<bool>(),
    );
    let mut sendmail_cmd: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut mail_log: *mut ::core::ffi::c_char = zend_ini_string_ex(
        b"mail.log\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"mail.log\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<bool>(),
    );
    let mut hdr: *const ::core::ffi::c_char = headers;
    let mut ahdr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if !mail_log.is_null() && *mail_log as ::core::ffi::c_int != 0 {
        let mut logline: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        zend_spprintf(
            &raw mut logline,
            0 as size_t,
            b"mail() on [%s:%d]: To: %s -- Headers: %s -- Subject: %s\0" as *const u8
                as *const ::core::ffi::c_char,
            zend_get_executed_filename(),
            zend_get_executed_lineno(),
            to,
            if !hdr.is_null() {
                hdr
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
            subject,
        );
        if !hdr.is_null() {
            php_mail_log_crlf_to_spaces(logline);
        }
        if strcmp(
            mail_log,
            b"syslog\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
        {
            php_mail_log_to_syslog(logline);
        } else {
            let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut curtime: time_t = 0;
            let mut date_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut len: size_t = 0;
            time(&raw mut curtime);
            date_str = php_format_date(
                b"d-M-Y H:i:s e\0" as *const u8 as *const ::core::ffi::c_char,
                13 as size_t,
                curtime,
                1 as ::core::ffi::c_int != 0,
            );
            len = zend_spprintf(
                &raw mut tmp,
                0 as size_t,
                b"[%s] %s%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*date_str).val as *mut ::core::ffi::c_char,
                logline,
                PHP_EOL.as_ptr(),
            );
            php_mail_log_to_file(mail_log, tmp, len);
            zend_string_free(date_str as *mut zend_string);
            _efree(tmp as *mut ::core::ffi::c_void);
        }
        _efree(logline as *mut ::core::ffi::c_void);
    }
    if !executor_globals.exception.is_null() {
        if !ahdr.is_null() {
            _efree(ahdr as *mut ::core::ffi::c_void);
        }
        return 0 as ::core::ffi::c_int != 0;
    }
    let mut line_sep: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut cr_lf_mode: *mut zend_string = core_globals.mail_cr_lf_mode;
    if !cr_lf_mode.is_null()
        && !zend_string_equals_cstr(
            cr_lf_mode,
            b"crlf\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        )
    {
        if zend_string_equals_cstr(
            cr_lf_mode,
            b"lf\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            line_sep =
                b"\n\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        } else if zend_string_equals_cstr(
            cr_lf_mode,
            b"mixed\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            line_sep =
                b"\n\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        } else if zend_string_equals_cstr(
            cr_lf_mode,
            b"os\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            line_sep =
                b"\n\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
    } else {
        line_sep = (if core_globals.mail_mixed_lf_and_crlf as ::core::ffi::c_int != 0 {
            b"\n\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\r\n\0" as *const u8 as *const ::core::ffi::c_char
        }) as *mut ::core::ffi::c_char;
    }
    if core_globals.mail_x_header {
        let mut tmp_0: *const ::core::ffi::c_char = zend_get_executed_filename();
        let mut f: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        f = php_basename(
            tmp_0,
            strlen(tmp_0),
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
        if !headers.is_null() && *headers as ::core::ffi::c_int != 0 {
            zend_spprintf(
                &raw mut ahdr,
                0 as size_t,
                b"X-PHP-Originating-Script: %ld:%s%s%s\0" as *const u8
                    as *const ::core::ffi::c_char,
                php_getuid(),
                &raw mut (*f).val as *mut ::core::ffi::c_char,
                line_sep,
                headers,
            );
        } else {
            zend_spprintf(
                &raw mut ahdr,
                0 as size_t,
                b"X-PHP-Originating-Script: %ld:%s\0" as *const u8 as *const ::core::ffi::c_char,
                php_getuid(),
                &raw mut (*f).val as *mut ::core::ffi::c_char,
            );
        }
        hdr = ahdr;
        zend_string_release_ex(f as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
    if !hdr.is_null() && php_mail_detect_multiple_crlf(hdr) != 0 {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Multiple or malformed newlines found in additional_header\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        if !ahdr.is_null() {
            _efree(ahdr as *mut ::core::ffi::c_void);
        }
        return 0 as ::core::ffi::c_int != 0;
    }
    if sendmail_path.is_null() {
        if !ahdr.is_null() {
            _efree(ahdr as *mut ::core::ffi::c_void);
        }
        return 0 as ::core::ffi::c_int != 0;
    }
    if !extra_cmd.is_null() {
        zend_spprintf(
            &raw mut sendmail_cmd,
            0 as size_t,
            b"%s %s\0" as *const u8 as *const ::core::ffi::c_char,
            sendmail_path,
            extra_cmd,
        );
    } else {
        sendmail_cmd = sendmail_path;
    }
    *__errno_location() = 0 as ::core::ffi::c_int;
    sendmail = popen(
        sendmail_cmd,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if !extra_cmd.is_null() {
        _efree(sendmail_cmd as *mut ::core::ffi::c_void);
    }
    if !sendmail.is_null() {
        let mut ret: ::core::ffi::c_int = 0;
        if EACCES == *__errno_location() {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Permission denied: unable to execute shell to run mail delivery binary '%s'\0"
                    as *const u8 as *const ::core::ffi::c_char,
                sendmail_path,
            );
            pclose(sendmail);
            if !ahdr.is_null() {
                _efree(ahdr as *mut ::core::ffi::c_void);
            }
            return 0 as ::core::ffi::c_int != 0;
        }
        fprintf(
            sendmail,
            b"To: %s%s\0" as *const u8 as *const ::core::ffi::c_char,
            to,
            line_sep,
        );
        fprintf(
            sendmail,
            b"Subject: %s%s\0" as *const u8 as *const ::core::ffi::c_char,
            subject,
            line_sep,
        );
        if !hdr.is_null() {
            fprintf(
                sendmail,
                b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                hdr,
                line_sep,
            );
        }
        fprintf(
            sendmail,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            line_sep,
        );
        if !cr_lf_mode.is_null()
            && zend_string_equals_cstr(
                cr_lf_mode,
                b"lf\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as ::core::ffi::c_int
                != 0
        {
            let mut converted_message: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut msg_len: size_t = strlen(message);
            let mut new_len: size_t = 0 as size_t;
            if msg_len > 0 as size_t {
                let mut i: size_t = 0 as size_t;
                while i < msg_len.wrapping_sub(1 as size_t) {
                    if *message.offset(i as isize) as ::core::ffi::c_int == '\r' as i32
                        && *message.offset(i.wrapping_add(1 as size_t) as isize)
                            as ::core::ffi::c_int
                            == '\n' as i32
                    {
                        new_len = new_len.wrapping_add(1);
                    }
                    i = i.wrapping_add(1);
                }
                if new_len == 0 as size_t {
                    fprintf(
                        sendmail,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        message,
                    );
                } else {
                    converted_message = (if 0 != 0 {
                        if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t) <= 8 as size_t {
                            _emalloc_8()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 16 as size_t
                        {
                            _emalloc_16()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 24 as size_t
                        {
                            _emalloc_24()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 32 as size_t
                        {
                            _emalloc_32()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 40 as size_t
                        {
                            _emalloc_40()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 48 as size_t
                        {
                            _emalloc_48()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 56 as size_t
                        {
                            _emalloc_56()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 64 as size_t
                        {
                            _emalloc_64()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 80 as size_t
                        {
                            _emalloc_80()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 96 as size_t
                        {
                            _emalloc_96()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 112 as size_t
                        {
                            _emalloc_112()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 128 as size_t
                        {
                            _emalloc_128()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 160 as size_t
                        {
                            _emalloc_160()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 192 as size_t
                        {
                            _emalloc_192()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 224 as size_t
                        {
                            _emalloc_224()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 256 as size_t
                        {
                            _emalloc_256()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 320 as size_t
                        {
                            _emalloc_320()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 384 as size_t
                        {
                            _emalloc_384()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 448 as size_t
                        {
                            _emalloc_448()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 512 as size_t
                        {
                            _emalloc_512()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 640 as size_t
                        {
                            _emalloc_640()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 768 as size_t
                        {
                            _emalloc_768()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 896 as size_t
                        {
                            _emalloc_896()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 1024 as size_t
                        {
                            _emalloc_1024()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 1280 as size_t
                        {
                            _emalloc_1280()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 1536 as size_t
                        {
                            _emalloc_1536()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 1792 as size_t
                        {
                            _emalloc_1792()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 2048 as size_t
                        {
                            _emalloc_2048()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 2560 as size_t
                        {
                            _emalloc_2560()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= 3072 as size_t
                        {
                            _emalloc_3072()
                        } else if msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t)
                            <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large(msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t))
                        } else {
                            _emalloc_huge(msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t))
                        }
                    } else {
                        _emalloc(msg_len.wrapping_sub(new_len).wrapping_add(1 as size_t))
                    }) as *mut ::core::ffi::c_char;
                    let mut j: size_t = 0 as size_t;
                    let mut i_0: size_t = 0 as size_t;
                    while i_0 < msg_len {
                        if i_0 < msg_len.wrapping_sub(1 as size_t)
                            && *message.offset(i_0 as isize) as ::core::ffi::c_int == '\r' as i32
                            && *message.offset(i_0.wrapping_add(1 as size_t) as isize)
                                as ::core::ffi::c_int
                                == '\n' as i32
                        {
                            let fresh0 = j;
                            j = j.wrapping_add(1);
                            *converted_message.offset(fresh0 as isize) =
                                '\n' as i32 as ::core::ffi::c_char;
                            i_0 = i_0.wrapping_add(1);
                        } else {
                            let fresh1 = j;
                            j = j.wrapping_add(1);
                            *converted_message.offset(fresh1 as isize) =
                                *message.offset(i_0 as isize);
                        }
                        i_0 = i_0.wrapping_add(1);
                    }
                    *converted_message.offset(j as isize) = '\0' as i32 as ::core::ffi::c_char;
                    fprintf(
                        sendmail,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        converted_message,
                    );
                    _efree(converted_message as *mut ::core::ffi::c_void);
                }
            }
        } else {
            fprintf(
                sendmail,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                message,
            );
        }
        fprintf(
            sendmail,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            line_sep,
        );
        let mut wstatus: ::core::ffi::c_int = pclose(sendmail);
        if wstatus == -(1 as ::core::ffi::c_int) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Sendmail pclose failed %d (%s)\0" as *const u8 as *const ::core::ffi::c_char,
                *__errno_location(),
                strerror(*__errno_location()),
            );
            if !ahdr.is_null() {
                _efree(ahdr as *mut ::core::ffi::c_void);
            }
            return 0 as ::core::ffi::c_int != 0;
        } else if ((wstatus & 0x7f as ::core::ffi::c_int) + 1 as ::core::ffi::c_int)
            as ::core::ffi::c_schar as ::core::ffi::c_int
            >> 1 as ::core::ffi::c_int
            > 0 as ::core::ffi::c_int
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Sendmail killed by signal %d (%s)\0" as *const u8 as *const ::core::ffi::c_char,
                wstatus & 0x7f as ::core::ffi::c_int,
                strsignal(wstatus & 0x7f as ::core::ffi::c_int),
            );
            if !ahdr.is_null() {
                _efree(ahdr as *mut ::core::ffi::c_void);
            }
            return 0 as ::core::ffi::c_int != 0;
        } else if wstatus & 0x7f as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            ret = (wstatus & 0xff00 as ::core::ffi::c_int) >> 8 as ::core::ffi::c_int;
        } else {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Sendmail did not exit\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if !ahdr.is_null() {
                _efree(ahdr as *mut ::core::ffi::c_void);
            }
            return 0 as ::core::ffi::c_int != 0;
        }
        if ret != EX_OK && ret != EX_TEMPFAIL {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Sendmail exited with non-zero exit code %d\0" as *const u8
                    as *const ::core::ffi::c_char,
                ret,
            );
            if !ahdr.is_null() {
                _efree(ahdr as *mut ::core::ffi::c_void);
            }
            return 0 as ::core::ffi::c_int != 0;
        } else {
            if !ahdr.is_null() {
                _efree(ahdr as *mut ::core::ffi::c_void);
            }
            return 1 as ::core::ffi::c_int != 0;
        }
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Could not execute mail delivery program '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            sendmail_path,
        );
        if !ahdr.is_null() {
            _efree(ahdr as *mut ::core::ffi::c_void);
        }
        return 0 as ::core::ffi::c_int != 0;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zm_info_mail(mut zend_module: *mut zend_module_entry) {
    let mut sendmail_path: *mut ::core::ffi::c_char = zend_ini_string_ex(
        b"sendmail_path\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"sendmail_path\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<bool>(),
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Path to sendmail\0" as *const u8 as *const ::core::ffi::c_char,
        sendmail_path,
    );
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const EX_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EX_TEMPFAIL: ::core::ffi::c_int = 75 as ::core::ffi::c_int;
pub const EACCES: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
