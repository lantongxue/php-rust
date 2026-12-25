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
pub struct pcre2_real_match_context_8 {
    _private: [u8; 0],
}
#[repr(C)]
pub struct pcre2_real_code_8 {
    _private: [u8; 0],
}
#[repr(C)]
pub struct pcre2_real_match_data_8 {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _pcre_cache_entry {
    _private: [u8; 0],
}
extern "C" {
    fn strtoull(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_ulonglong;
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
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strcspn(
        __s: *const ::core::ffi::c_char,
        __reject: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_ulong;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fputc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn zend_memnstr_ex(
        haystack: *const ::core::ffi::c_char,
        needle: *const ::core::ffi::c_char,
        needle_len: size_t,
        end: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn __ctype_tolower_loc() -> *mut *const __int32_t;
    fn __ctype_toupper_loc() -> *mut *const __int32_t;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    #[link_name = "pcre2_match_8"]
    fn php_pcre2_match(
        _: *const pcre2_code_8,
        _: PCRE2_SPTR8,
        _: size_t,
        _: size_t,
        _: uint32_t,
        _: *mut pcre2_match_data_8,
        _: *mut pcre2_match_context_8,
    ) -> ::core::ffi::c_int;
    fn pcre_get_compiled_regex_cache(regex: *mut zend_string) -> *mut pcre_cache_entry;
    fn pcre_get_compiled_regex_cache_ex(
        regex: *mut zend_string,
        locale_aware: bool,
    ) -> *mut pcre_cache_entry;
    fn php_pcre_match_impl(
        pce: *mut pcre_cache_entry,
        subject_str: *mut zend_string,
        return_value: *mut zval,
        subpats: *mut zval,
        global: bool,
        flags: zend_long,
        start_offset: zend_off_t,
    );
    fn php_pcre_mctx() -> *mut pcre2_match_context_8;
    fn php_pcre_pce_re(_: *mut pcre_cache_entry) -> *mut pcre2_code_8;
    fn php_pcre_create_match_data(
        _: uint32_t,
        _: *mut pcre2_code_8,
    ) -> *mut pcre2_match_data_8;
    fn php_pcre_free_match_data(_: *mut pcre2_match_data_8);
    fn convert_libmagic_pattern(
        val: *const ::core::ffi::c_char,
        len: size_t,
        options: uint32_t,
    ) -> *mut zend_string;
    fn file_fmtdatetime(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: uint64_t,
        _: ::core::ffi::c_int,
    ) -> *const ::core::ffi::c_char;
    fn file_fmtdate(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: uint16_t,
    ) -> *const ::core::ffi::c_char;
    fn file_fmttime(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: uint16_t,
    ) -> *const ::core::ffi::c_char;
    fn file_fmtnum(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        _: ::core::ffi::c_int,
    ) -> *const ::core::ffi::c_char;
    fn file_separator(_: *mut magic_set) -> ::core::ffi::c_int;
    fn file_print_guid(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const uint64_t,
    ) -> ::core::ffi::c_int;
    fn file_printf(
        _: *mut magic_set,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn file_magic_strength(_: *const magic, _: size_t) -> size_t;
    fn file_magicfind(
        _: *mut magic_set,
        _: *const ::core::ffi::c_char,
        _: *mut mlist,
    ) -> ::core::ffi::c_int;
    fn file_signextend(_: *mut magic_set, _: *mut magic, _: uint64_t) -> uint64_t;
    fn file_oomem(_: *mut magic_set, _: size_t);
    fn file_error(
        _: *mut magic_set,
        _: ::core::ffi::c_int,
        _: *const ::core::ffi::c_char,
        ...
    );
    fn file_magerror(_: *mut magic_set, _: *const ::core::ffi::c_char, ...);
    fn file_mdump(_: *mut magic);
    fn file_showstr(_: *mut FILE, _: *const ::core::ffi::c_char, _: size_t);
    fn file_check_mem(_: *mut magic_set, _: ::core::ffi::c_uint) -> ::core::ffi::c_int;
    fn file_pstring_length_size(_: *mut magic_set, _: *const magic) -> size_t;
    fn file_pstring_get_length(
        _: *mut magic_set,
        _: *const magic,
        _: *const ::core::ffi::c_char,
    ) -> size_t;
    fn file_printable(
        _: *mut magic_set,
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        _: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn file_strtrim(_: *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn buffer_init(
        _: *mut buffer,
        _: ::core::ffi::c_int,
        _: *const zend_stat_t,
        _: *const ::core::ffi::c_void,
        _: size_t,
    );
    fn buffer_fini(_: *mut buffer);
    fn buffer_fill(_: *const buffer) -> ::core::ffi::c_int;
    fn file_push_buffer(_: *mut magic_set) -> *mut file_pushbuf_t;
    fn file_pop_buffer(
        _: *mut magic_set,
        _: *mut file_pushbuf_t,
    ) -> *mut ::core::ffi::c_char;
    fn der_offs(_: *mut magic_set, _: *mut magic, _: size_t) -> ::core::ffi::c_int;
    fn der_cmp(_: *mut magic_set, _: *mut magic) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __int8_t = i8;
pub type __uint8_t = u8;
pub type __int16_t = i16;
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
pub type mode_t = __mode_t;
pub type int8_t = __int8_t;
pub type int16_t = __int16_t;
pub type int32_t = __int32_t;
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
pub type intmax_t = i64;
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
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_15 = 8;
pub const _ISpunct: C2RustUnnamed_15 = 4;
pub const _IScntrl: C2RustUnnamed_15 = 2;
pub const _ISblank: C2RustUnnamed_15 = 1;
pub const _ISgraph: C2RustUnnamed_15 = 32768;
pub const _ISprint: C2RustUnnamed_15 = 16384;
pub const _ISspace: C2RustUnnamed_15 = 8192;
pub const _ISxdigit: C2RustUnnamed_15 = 4096;
pub const _ISdigit: C2RustUnnamed_15 = 2048;
pub const _ISalpha: C2RustUnnamed_15 = 1024;
pub const _ISlower: C2RustUnnamed_15 = 512;
pub const _ISupper: C2RustUnnamed_15 = 256;
pub type PCRE2_UCHAR8 = uint8_t;
pub type PCRE2_SPTR8 = *const PCRE2_UCHAR8;
pub type pcre2_match_context_8 = pcre2_real_match_context_8;
pub type pcre2_code_8 = pcre2_real_code_8;
pub type pcre2_match_data_8 = pcre2_real_match_data_8;
pub type pcre_cache_entry = _pcre_cache_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct buffer {
    pub fd: ::core::ffi::c_int,
    pub st: zend_stat_t,
    pub fbuf: *const ::core::ffi::c_void,
    pub flen: size_t,
    pub eoff: zend_off_t,
    pub ebuf: *mut ::core::ffi::c_void,
    pub elen: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union VALUETYPE {
    pub b: uint8_t,
    pub h: uint16_t,
    pub l: uint32_t,
    pub q: uint64_t,
    pub hs: [uint8_t; 2],
    pub hl: [uint8_t; 4],
    pub hq: [uint8_t; 8],
    pub s: [::core::ffi::c_char; 128],
    pub us: [::core::ffi::c_uchar; 128],
    pub guid: [uint64_t; 2],
    pub f: ::core::ffi::c_float,
    pub d: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct magic {
    pub cont_level: uint16_t,
    pub flag: uint8_t,
    pub factor: uint8_t,
    pub reln: uint8_t,
    pub vallen: uint8_t,
    pub type_0: uint8_t,
    pub in_type: uint8_t,
    pub in_op: uint8_t,
    pub mask_op: uint8_t,
    pub cond: uint8_t,
    pub factor_op: uint8_t,
    pub offset: int32_t,
    pub in_offset: int32_t,
    pub lineno: uint32_t,
    pub _u: C2RustUnnamed_16,
    pub value: VALUETYPE,
    pub desc: [::core::ffi::c_char; 64],
    pub mimetype: [::core::ffi::c_char; 80],
    pub apple: [::core::ffi::c_char; 8],
    pub ext: [::core::ffi::c_char; 120],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
    pub _mask: uint64_t,
    pub _s: C2RustUnnamed_17,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub _count: uint32_t,
    pub _flags: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mlist {
    pub magic: *mut magic,
    pub nmagic: size_t,
    pub map: *mut ::core::ffi::c_void,
    pub next: *mut mlist,
    pub prev: *mut mlist,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct level_info {
    pub off: int32_t,
    pub got_match: ::core::ffi::c_int,
    pub last_match: ::core::ffi::c_int,
    pub last_cond: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cont {
    pub len: size_t,
    pub li: *mut level_info,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct magic_set {
    pub mlist: [*mut mlist; 2],
    pub c: cont,
    pub o: out,
    pub offset: uint32_t,
    pub eoffset: uint32_t,
    pub error: ::core::ffi::c_int,
    pub flags: ::core::ffi::c_int,
    pub event_flags: ::core::ffi::c_int,
    pub file: *const ::core::ffi::c_char,
    pub line: size_t,
    pub mode: mode_t,
    pub magwarn: uint16_t,
    pub search: C2RustUnnamed_18,
    pub ms_value: VALUETYPE,
    pub indir_max: uint16_t,
    pub name_max: uint16_t,
    pub elf_shnum_max: uint16_t,
    pub elf_phnum_max: uint16_t,
    pub elf_notes_max: uint16_t,
    pub regex_max: uint16_t,
    pub magwarn_max: uint16_t,
    pub bytes_max: size_t,
    pub encoding_max: size_t,
    pub elf_shsize_max: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub s: *const ::core::ffi::c_char,
    pub s_len: size_t,
    pub offset: size_t,
    pub rm_len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct out {
    pub buf: *mut ::core::ffi::c_char,
    pub blen: size_t,
    pub pbuf: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct file_pushbuf_t {
    pub buf: *mut ::core::ffi::c_char,
    pub blen: size_t,
    pub offset: uint32_t,
}
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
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
unsafe extern "C" fn zend_string_release_ex(
    mut s: *mut zend_string,
    mut persistent: bool,
) {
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
        ) as *const ::core::ffi::c_char
    } else if (php_zend_type_core::value_is_zero(needle_len)) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return p
    }
    off_s = end.offset_from(p) as ::core::ffi::c_long as size_t;
    if needle_len > off_s {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if (off_s < 1024 as size_t || needle_len < 9 as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        let ne: ::core::ffi::c_char = *needle
            .offset(needle_len.wrapping_sub(1 as size_t) as isize);
        end = end.offset(-(needle_len as isize));
        while p <= end {
            p = memchr(
                p as *const ::core::ffi::c_void,
                *needle as ::core::ffi::c_int,
                (end.offset_from(p) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
                    as size_t,
            ) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_present(p.is_null()) {
                if ne as ::core::ffi::c_int
                    == *p.offset(needle_len.wrapping_sub(1 as size_t) as isize)
                        as ::core::ffi::c_int
                    && memcmp(
                        needle.offset(1 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void,
                        p.offset(1 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void,
                        needle_len.wrapping_sub(2 as size_t),
                    ) == 0
                {
                    return p;
                }
            } else {
                return ::core::ptr::null::<::core::ffi::c_char>()
            }
            p = p.offset(1);
        }
        return ::core::ptr::null::<::core::ffi::c_char>();
    } else {
        return zend_memnstr_ex(haystack, needle, needle_len, end)
    };
}
#[inline]
unsafe extern "C" fn tolower(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if __c >= -(128 as ::core::ffi::c_int) && __c < 256 as ::core::ffi::c_int {
        *(*__ctype_tolower_loc()).offset(__c as isize) as ::core::ffi::c_int
    } else {
        __c
    };
}
#[inline]
unsafe extern "C" fn toupper(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if __c >= -(128 as ::core::ffi::c_int) && __c < 256 as ::core::ffi::c_int {
        *(*__ctype_toupper_loc()).offset(__c as isize) as ::core::ffi::c_int
    } else {
        __c
    };
}
pub const PCRE2_CASELESS: ::core::ffi::c_uint = 0x8 as ::core::ffi::c_uint;
pub const PCRE2_MULTILINE: ::core::ffi::c_uint = 0x400 as ::core::ffi::c_uint;
pub const PREG_OFFSET_CAPTURE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 8 as ::core::ffi::c_int;
pub const FILE_BADSIZE: size_t = !(0 as ::core::ffi::c_ulong) as size_t;
pub const INDIR: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const OFFADD: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const INDIROFFADD: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const UNSIGNED: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const NOSPACE: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const BINTEST: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const OFFNEGATIVE: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const FILE_BYTE: ::core::ffi::c_int = 1;
pub const FILE_SHORT: ::core::ffi::c_int = 2;
pub const FILE_DEFAULT: ::core::ffi::c_int = 3;
pub const FILE_LONG: ::core::ffi::c_int = 4;
pub const FILE_STRING: ::core::ffi::c_int = 5;
pub const FILE_DATE: ::core::ffi::c_int = 6;
pub const FILE_BESHORT: ::core::ffi::c_int = 7;
pub const FILE_BELONG: ::core::ffi::c_int = 8;
pub const FILE_BEDATE: ::core::ffi::c_int = 9;
pub const FILE_LESHORT: ::core::ffi::c_int = 10;
pub const FILE_LELONG: ::core::ffi::c_int = 11;
pub const FILE_LEDATE: ::core::ffi::c_int = 12;
pub const FILE_PSTRING: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const FILE_LDATE: ::core::ffi::c_int = 14;
pub const FILE_BELDATE: ::core::ffi::c_int = 15;
pub const FILE_LELDATE: ::core::ffi::c_int = 16;
pub const FILE_REGEX: ::core::ffi::c_int = 17;
pub const FILE_BESTRING16: ::core::ffi::c_int = 18;
pub const FILE_LESTRING16: ::core::ffi::c_int = 19;
pub const FILE_SEARCH: ::core::ffi::c_int = 20;
pub const FILE_MEDATE: ::core::ffi::c_int = 21;
pub const FILE_MELDATE: ::core::ffi::c_int = 22;
pub const FILE_MELONG: ::core::ffi::c_int = 23;
pub const FILE_QUAD: ::core::ffi::c_int = 24;
pub const FILE_LEQUAD: ::core::ffi::c_int = 25;
pub const FILE_BEQUAD: ::core::ffi::c_int = 26;
pub const FILE_QDATE: ::core::ffi::c_int = 27;
pub const FILE_LEQDATE: ::core::ffi::c_int = 28;
pub const FILE_BEQDATE: ::core::ffi::c_int = 29;
pub const FILE_QLDATE: ::core::ffi::c_int = 30;
pub const FILE_LEQLDATE: ::core::ffi::c_int = 31;
pub const FILE_BEQLDATE: ::core::ffi::c_int = 32;
pub const FILE_FLOAT: ::core::ffi::c_int = 33;
pub const FILE_BEFLOAT: ::core::ffi::c_int = 34;
pub const FILE_LEFLOAT: ::core::ffi::c_int = 35;
pub const FILE_DOUBLE: ::core::ffi::c_int = 36;
pub const FILE_BEDOUBLE: ::core::ffi::c_int = 37;
pub const FILE_LEDOUBLE: ::core::ffi::c_int = 38;
pub const FILE_BEID3: ::core::ffi::c_int = 39 as ::core::ffi::c_int;
pub const FILE_LEID3: ::core::ffi::c_int = 40 as ::core::ffi::c_int;
pub const FILE_INDIRECT: ::core::ffi::c_int = 41;
pub const FILE_QWDATE: ::core::ffi::c_int = 42;
pub const FILE_LEQWDATE: ::core::ffi::c_int = 43;
pub const FILE_BEQWDATE: ::core::ffi::c_int = 44;
pub const FILE_NAME: ::core::ffi::c_int = 45;
pub const FILE_USE: ::core::ffi::c_int = 46;
pub const FILE_CLEAR: ::core::ffi::c_int = 47;
pub const FILE_DER: ::core::ffi::c_int = 48;
pub const FILE_GUID: ::core::ffi::c_int = 49;
pub const FILE_OFFSET: ::core::ffi::c_int = 50;
pub const FILE_MSDOSDATE: ::core::ffi::c_int = 53;
pub const FILE_LEMSDOSDATE: ::core::ffi::c_int = 54;
pub const FILE_BEMSDOSDATE: ::core::ffi::c_int = 55;
pub const FILE_MSDOSTIME: ::core::ffi::c_int = 56;
pub const FILE_LEMSDOSTIME: ::core::ffi::c_int = 57;
pub const FILE_BEMSDOSTIME: ::core::ffi::c_int = 58;
pub const FILE_OCTAL: ::core::ffi::c_int = 59;
pub const FILE_OPAND: ::core::ffi::c_int = 0;
pub const FILE_OPOR: ::core::ffi::c_int = 1;
pub const FILE_OPXOR: ::core::ffi::c_int = 2;
pub const FILE_OPADD: ::core::ffi::c_int = 3;
pub const FILE_OPMINUS: ::core::ffi::c_int = 4;
pub const FILE_OPMULTIPLY: ::core::ffi::c_int = 5;
pub const FILE_OPDIVIDE: ::core::ffi::c_int = 6;
pub const FILE_OPMODULO: ::core::ffi::c_int = 7;
pub const FILE_OPS_MASK: ::core::ffi::c_int = 0x7 as ::core::ffi::c_int;
pub const FILE_OPSIGNED: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const FILE_OPINVERSE: ::core::ffi::c_int = 0x40 as ::core::ffi::c_int;
pub const FILE_OPINDIRECT: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const COND_ELIF: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const COND_ELSE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const STRING_COMPACT_WHITESPACE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const STRING_COMPACT_OPTIONAL_WHITESPACE: ::core::ffi::c_int = (1
    as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const STRING_IGNORE_LOWERCASE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const STRING_IGNORE_UPPERCASE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const REGEX_OFFSET_START: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const STRING_TEXTTEST: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 5 as ::core::ffi::c_int;
pub const STRING_BINTEST: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const REGEX_LINE_COUNT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 11 as ::core::ffi::c_int;
pub const STRING_TRIM: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_int;
pub const STRING_FULL_WORD: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 14 as ::core::ffi::c_int;
pub const STRING_IGNORE_CASE: ::core::ffi::c_int = STRING_IGNORE_LOWERCASE
    | STRING_IGNORE_UPPERCASE;
pub const INDIRECT_RELATIVE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const EVENT_HAD_ERR: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const FILE_T_LOCAL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const FILE_T_WINDOWS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
#[used]
static mut rcsid: [::core::ffi::c_char; 66] = unsafe {
    ::core::mem::transmute::<
        [u8; 66],
        [::core::ffi::c_char; 66],
    >(*b"@(#)$File: softmagic.c,v 1.349 2024/11/10 18:33:17 christos Exp $\0")
};
#[no_mangle]
pub unsafe extern "C" fn file_softmagic(
    mut ms: *mut magic_set,
    mut b: *const buffer,
    mut indir_count: *mut uint16_t,
    mut name_count: *mut uint16_t,
    mut mode: ::core::ffi::c_int,
    mut text: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ml: *mut mlist = ::core::ptr::null_mut::<mlist>();
    let mut rv: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut printed_something: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut need_separator: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut firstline: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut nc: uint16_t = 0;
    let mut ic: uint16_t = 0;
    if php_zend_type_core::ptr_is_absent(name_count.is_null()) {
        nc = 0 as uint16_t;
        name_count = &raw mut nc;
    }
    if php_zend_type_core::ptr_is_absent(indir_count.is_null()) {
        ic = 0 as uint16_t;
        indir_count = &raw mut ic;
    }
    ml = (*(*ms).mlist[0 as ::core::ffi::c_int as usize]).next;
    while ml != (*ms).mlist[0 as ::core::ffi::c_int as usize] {
        let mut ret: ::core::ffi::c_int = match_0(
            ms,
            (*ml).magic,
            (*ml).nmagic,
            b,
            0 as size_t,
            mode,
            text,
            0 as ::core::ffi::c_int,
            indir_count,
            name_count,
            &raw mut printed_something,
            &raw mut need_separator,
            &raw mut firstline,
            ::core::ptr::null_mut::<::core::ffi::c_int>(),
            ::core::ptr::null_mut::<::core::ffi::c_int>(),
        );
        match ret {
            -1 => return ret,
            0 => {}
            _ => {
                if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_CONTINUE) {
                    return ret;
                }
                rv = ret;
            }
        }
        ml = (*ml).next;
    }
    return rv;
}
unsafe extern "C" fn match_0(
    mut ms: *mut magic_set,
    mut magic: *mut magic,
    mut nmagic: size_t,
    mut b: *const buffer,
    mut offset: size_t,
    mut mode: ::core::ffi::c_int,
    mut text: ::core::ffi::c_int,
    mut flip: ::core::ffi::c_int,
    mut indir_count: *mut uint16_t,
    mut name_count: *mut uint16_t,
    mut printed_something: *mut ::core::ffi::c_int,
    mut need_separator: *mut ::core::ffi::c_int,
    mut firstline: *mut ::core::ffi::c_int,
    mut returnval: *mut ::core::ffi::c_int,
    mut found_match: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut magindex: uint32_t = 0 as uint32_t;
    let mut cont_level: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut found_matchv: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut returnvalv: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut e: ::core::ffi::c_int = 0;
    let mut bb: buffer = buffer {
        fd: 0,
        st: stat {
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
        fbuf: ::core::ptr::null::<::core::ffi::c_void>(),
        flen: 0,
        eoff: 0,
        ebuf: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        elen: 0,
    };
    let mut print: ::core::ffi::c_int = (php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_NODESC)) as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_absent(returnval.is_null()) {
        returnval = &raw mut returnvalv;
    }
    if php_zend_type_core::ptr_is_absent(found_match.is_null()) {
        found_match = &raw mut found_matchv;
    }
    if file_check_mem(ms, cont_level) == -(1 as ::core::ffi::c_int) {
        return -(1 as ::core::ffi::c_int);
    }
    magindex = 0 as uint32_t;
    while (magindex as size_t) < nmagic {
        let mut flush: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut m: *mut magic = magic.offset(magindex as isize) as *mut magic;
        if (*m).type_0 as ::core::ffi::c_int != FILE_NAME {
            if ((*m).type_0 as ::core::ffi::c_int == FILE_STRING
                || (*m).type_0 as ::core::ffi::c_int == FILE_PSTRING
                || (*m).type_0 as ::core::ffi::c_int == FILE_BESTRING16
                || (*m).type_0 as ::core::ffi::c_int == FILE_LESTRING16
                || (*m).type_0 as ::core::ffi::c_int == FILE_REGEX
                || (*m).type_0 as ::core::ffi::c_int == FILE_SEARCH
                || (*m).type_0 as ::core::ffi::c_int == FILE_INDIRECT
                || (*m).type_0 as ::core::ffi::c_int == FILE_NAME
                || (*m).type_0 as ::core::ffi::c_int == FILE_USE
                || (*m).type_0 as ::core::ffi::c_int == FILE_OCTAL)
                && (php_zend_type_core::value_is_nonzero(text)
                    && (*m)._u._s._flags & FLT as uint32_t == STRING_BINTEST as uint32_t
                    || php_zend_type_core::value_is_zero(text)
                        && (*m)._u._s._flags & FLT as uint32_t
                            == STRING_TEXTTEST as uint32_t)
                || (*m).flag as ::core::ffi::c_int & mode != mode
            {
                current_block = 16565465828239813723;
            } else {
                current_block = 12349973810996921269;
            }
        } else {
            current_block = 12349973810996921269;
        }
        match current_block {
            12349973810996921269 => {
                if msetoffset(ms, m, &raw mut bb, b, offset, cont_level)
                    == -(1 as ::core::ffi::c_int)
                {
                    current_block = 16565465828239813723;
                } else {
                    (*ms).line = (*m).lineno as size_t;
                    match mget(
                        ms,
                        m,
                        b,
                        bb.fbuf as *const ::core::ffi::c_uchar,
                        bb.flen,
                        offset,
                        cont_level,
                        mode,
                        text,
                        flip,
                        indir_count,
                        name_count,
                        printed_something,
                        need_separator,
                        firstline,
                        returnval,
                        found_match,
                    ) {
                        -1 => return -(1 as ::core::ffi::c_int),
                        0 => {
                            flush = ((*m).reln as ::core::ffi::c_int != '!' as i32)
                                as ::core::ffi::c_int;
                        }
                        _ => {
                            if (*m).type_0 as ::core::ffi::c_int == FILE_INDIRECT {
                                *found_match = 1 as ::core::ffi::c_int;
                                *returnval = 1 as ::core::ffi::c_int;
                            }
                            match magiccheck(ms, m) {
                                -1 => return -(1 as ::core::ffi::c_int),
                                0 => {
                                    flush += 1;
                                }
                                _ => {
                                    flush = 0 as ::core::ffi::c_int;
                                }
                            }
                        }
                    }
                    if php_zend_type_core::value_is_nonzero(flush) {
                        current_block = 16565465828239813723;
                    } else {
                        e = handle_annotation(ms, m, *firstline);
                        if e != 0 as ::core::ffi::c_int {
                            *found_match = 1 as ::core::ffi::c_int;
                            *need_separator = 1 as ::core::ffi::c_int;
                            *printed_something = 1 as ::core::ffi::c_int;
                            *returnval = 1 as ::core::ffi::c_int;
                            *firstline = 0 as ::core::ffi::c_int;
                            return e;
                        }
                        if *(&raw mut (*m).desc as *mut ::core::ffi::c_char) != 0 {
                            *found_match = 1 as ::core::ffi::c_int;
                            if php_zend_type_core::value_is_nonzero(print) {
                                *returnval = 1 as ::core::ffi::c_int;
                                *need_separator = 1 as ::core::ffi::c_int;
                                *printed_something = 1 as ::core::ffi::c_int;
                                if print_sep(ms, *firstline) == -(1 as ::core::ffi::c_int) {
                                    return -(1 as ::core::ffi::c_int);
                                }
                                if mprint(ms, m) == -(1 as ::core::ffi::c_int) {
                                    return -(1 as ::core::ffi::c_int);
                                }
                            }
                        }
                        match moffset(
                            ms,
                            m,
                            &raw mut bb,
                            offset,
                            &raw mut (*(*ms).c.li.offset(cont_level as isize)).off,
                        ) {
                            -1 | 0 => {
                                current_block = 16565465828239813723;
                            }
                            _ => {
                                cont_level = cont_level.wrapping_add(1);
                                if file_check_mem(ms, cont_level)
                                    == -(1 as ::core::ffi::c_int)
                                {
                                    return -(1 as ::core::ffi::c_int);
                                }
                                loop {
                                    if !((magindex.wrapping_add(1 as uint32_t) as size_t)
                                        < nmagic
                                        && (*magic
                                            .offset(magindex.wrapping_add(1 as uint32_t) as isize))
                                            .cont_level as ::core::ffi::c_int
                                            != 0 as ::core::ffi::c_int)
                                    {
                                        current_block = 2793352396589381719;
                                        break;
                                    }
                                    magindex = magindex.wrapping_add(1);
                                    m = magic.offset(magindex as isize) as *mut magic;
                                    (*ms).line = (*m).lineno as size_t;
                                    if cont_level < (*m).cont_level as ::core::ffi::c_uint {
                                        continue;
                                    }
                                    if cont_level > (*m).cont_level as ::core::ffi::c_uint {
                                        cont_level = (*m).cont_level as ::core::ffi::c_uint;
                                    }
                                    if msetoffset(ms, m, &raw mut bb, b, offset, cont_level)
                                        == -(1 as ::core::ffi::c_int)
                                    {
                                        current_block = 16565465828239813723;
                                        break;
                                    }
                                    if php_zend_type_core::flags_any_set((*m).flag as ::core::ffi::c_int, OFFADD) {
                                        if cont_level == 0 as ::core::ffi::c_uint {
                                            if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                                                fprintf(
                                                    stderr,
                                                    b"direct *zero* cont_level\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                            }
                                            return 0 as ::core::ffi::c_int;
                                        }
                                        (*ms).offset = (*ms)
                                            .offset
                                            .wrapping_add(
                                                (*(*ms)
                                                    .c
                                                    .li
                                                    .offset(
                                                        cont_level.wrapping_sub(1 as ::core::ffi::c_uint) as isize,
                                                    ))
                                                    .off as uint32_t,
                                            );
                                    }
                                    if (*m).cond as ::core::ffi::c_int == COND_ELSE
                                        || (*m).cond as ::core::ffi::c_int == COND_ELIF
                                    {
                                        if (*(*ms).c.li.offset(cont_level as isize)).last_match
                                            == 1 as ::core::ffi::c_int
                                        {
                                            continue;
                                        }
                                    }
                                    match mget(
                                        ms,
                                        m,
                                        b,
                                        bb.fbuf as *const ::core::ffi::c_uchar,
                                        bb.flen,
                                        offset,
                                        cont_level,
                                        mode,
                                        text,
                                        flip,
                                        indir_count,
                                        name_count,
                                        printed_something,
                                        need_separator,
                                        firstline,
                                        returnval,
                                        found_match,
                                    ) {
                                        -1 => return -(1 as ::core::ffi::c_int),
                                        0 => {
                                            if (*m).reln as ::core::ffi::c_int != '!' as i32 {
                                                continue;
                                            }
                                            flush = 1 as ::core::ffi::c_int;
                                        }
                                        _ => {
                                            if (*m).type_0 as ::core::ffi::c_int == FILE_INDIRECT {
                                                *found_match = 1 as ::core::ffi::c_int;
                                                *returnval = 1 as ::core::ffi::c_int;
                                            }
                                            flush = 0 as ::core::ffi::c_int;
                                        }
                                    }
                                    let mut current_block_97: u64;
                                    match if php_zend_type_core::value_is_nonzero(flush) {
                                        1 as ::core::ffi::c_int
                                    } else {
                                        magiccheck(ms, m)
                                    } {
                                        -1 => return -(1 as ::core::ffi::c_int),
                                        0 => {
                                            (*(*ms).c.li.offset(cont_level as isize)).last_match = 0
                                                as ::core::ffi::c_int;
                                        }
                                        _ => {
                                            (*(*ms).c.li.offset(cont_level as isize)).last_match = 1
                                                as ::core::ffi::c_int;
                                            if (*m).type_0 as ::core::ffi::c_int == FILE_CLEAR {
                                                (*(*ms).c.li.offset(cont_level as isize)).got_match = 0
                                                    as ::core::ffi::c_int;
                                                current_block_97 = 6033931424626438518;
                                            } else if (*(*ms).c.li.offset(cont_level as isize))
                                                .got_match != 0
                                            {
                                                if (*m).type_0 as ::core::ffi::c_int == FILE_DEFAULT {
                                                    current_block_97 = 3217137713928741134;
                                                } else {
                                                    current_block_97 = 6033931424626438518;
                                                }
                                            } else {
                                                (*(*ms).c.li.offset(cont_level as isize)).got_match = 1
                                                    as ::core::ffi::c_int;
                                                current_block_97 = 6033931424626438518;
                                            }
                                            match current_block_97 {
                                                3217137713928741134 => {}
                                                _ => {
                                                    e = handle_annotation(ms, m, *firstline);
                                                    if e != 0 as ::core::ffi::c_int {
                                                        *found_match = 1 as ::core::ffi::c_int;
                                                        *need_separator = 1 as ::core::ffi::c_int;
                                                        *printed_something = 1 as ::core::ffi::c_int;
                                                        *returnval = 1 as ::core::ffi::c_int;
                                                        return e;
                                                    }
                                                    if *(&raw mut (*m).desc as *mut ::core::ffi::c_char) != 0 {
                                                        *found_match = 1 as ::core::ffi::c_int;
                                                    }
                                                    if php_zend_type_core::value_is_nonzero(print)
                                                        && *(&raw mut (*m).desc as *mut ::core::ffi::c_char)
                                                            as ::core::ffi::c_int != 0
                                                    {
                                                        *returnval = 1 as ::core::ffi::c_int;
                                                        if *printed_something == 0 {
                                                            *printed_something = 1 as ::core::ffi::c_int;
                                                            if print_sep(ms, *firstline) == -(1 as ::core::ffi::c_int) {
                                                                return -(1 as ::core::ffi::c_int);
                                                            }
                                                        }
                                                        if *need_separator != 0
                                                            && php_zend_type_core::flags_are_clear((*m).flag as ::core::ffi::c_int, NOSPACE)
                                                        {
                                                            if file_printf(
                                                                ms,
                                                                b" \0" as *const u8 as *const ::core::ffi::c_char,
                                                            ) == -(1 as ::core::ffi::c_int)
                                                            {
                                                                return -(1 as ::core::ffi::c_int);
                                                            }
                                                        }
                                                        if mprint(ms, m) == -(1 as ::core::ffi::c_int) {
                                                            return -(1 as ::core::ffi::c_int);
                                                        }
                                                        *need_separator = 1 as ::core::ffi::c_int;
                                                    }
                                                    match moffset(
                                                        ms,
                                                        m,
                                                        &raw mut bb,
                                                        offset,
                                                        &raw mut (*(*ms).c.li.offset(cont_level as isize)).off,
                                                    ) {
                                                        -1 | 0 => {
                                                            cont_level = cont_level.wrapping_sub(1);
                                                        }
                                                        _ => {}
                                                    }
                                                    cont_level = cont_level.wrapping_add(1);
                                                    if file_check_mem(ms, cont_level)
                                                        == -(1 as ::core::ffi::c_int)
                                                    {
                                                        return -(1 as ::core::ffi::c_int);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                match current_block {
                                    16565465828239813723 => {}
                                    _ => {
                                        if *printed_something != 0 {
                                            *firstline = 0 as ::core::ffi::c_int;
                                        }
                                        if *found_match != 0 {
                                            if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_CONTINUE) {
                                                return *returnval;
                                            }
                                            *printed_something = 0 as ::core::ffi::c_int;
                                            *firstline = 0 as ::core::ffi::c_int;
                                        }
                                        cont_level = 0 as ::core::ffi::c_uint;
                                        current_block = 7815301370352969686;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        match current_block {
            16565465828239813723 => {
                while (magindex as size_t) < nmagic.wrapping_sub(1 as size_t)
                    && (*magic.offset(magindex.wrapping_add(1 as uint32_t) as isize))
                        .cont_level as ::core::ffi::c_int != 0 as ::core::ffi::c_int
                {
                    magindex = magindex.wrapping_add(1);
                }
                cont_level = 0 as ::core::ffi::c_uint;
            }
            _ => {}
        }
        magindex = magindex.wrapping_add(1);
    }
    return *returnval;
}
pub const FLT: ::core::ffi::c_int = STRING_BINTEST | STRING_TEXTTEST;
unsafe extern "C" fn check_fmt(
    mut ms: *mut magic_set,
    mut fmt: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut pce: *mut pcre_cache_entry = ::core::ptr::null_mut::<pcre_cache_entry>();
    let mut rv: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut pattern: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if strchr(fmt, '%' as i32).is_null() {
        return 0 as ::core::ffi::c_int;
    }
    pattern = zend_string_init(
        b"~%[-0-9\\.]*s~\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"~%[-0-9\\.]*s~\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    pce = pcre_get_compiled_regex_cache_ex(pattern, 0 as ::core::ffi::c_int != 0);
    if php_zend_type_core::ptr_is_absent(pce.is_null()) {
        rv = -(1 as ::core::ffi::c_int);
    } else {
        let mut re: *mut pcre2_code_8 = php_pcre_pce_re(pce);
        let mut match_data: *mut pcre2_match_data_8 = php_pcre_create_match_data(
            0 as uint32_t,
            re,
        );
        if php_zend_type_core::ptr_is_present(match_data.is_null()) {
            rv = (php_pcre2_match(
                re,
                fmt as PCRE2_SPTR8,
                strlen(fmt),
                0 as size_t,
                0 as uint32_t,
                match_data,
                php_pcre_mctx(),
            ) > 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
            php_pcre_free_match_data(match_data);
        }
    }
    zend_string_release_ex(pattern as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    return rv;
}
unsafe extern "C" fn varexpand(
    mut ms: *mut magic_set,
    mut buf: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut str: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut sptr: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut e: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut t: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut ee: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut et: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut l: size_t = 0;
    sptr = str;
    loop {
        ptr = strstr(sptr, b"${\0" as *const u8 as *const ::core::ffi::c_char);
        if php_zend_type_core::ptr_is_absent(ptr.is_null()) {
            break;
        }
        l = ptr.offset_from(sptr) as ::core::ffi::c_long as size_t;
        if l >= len {
            return -(1 as ::core::ffi::c_int);
        }
        memcpy(buf as *mut ::core::ffi::c_void, sptr as *const ::core::ffi::c_void, l);
        buf = buf.offset(l as isize);
        len = len.wrapping_sub(l);
        ptr = ptr.offset(2 as ::core::ffi::c_int as isize);
        if *ptr == 0
            || *ptr.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != '?' as i32
        {
            return -(1 as ::core::ffi::c_int);
        }
        t = ptr.offset(2 as ::core::ffi::c_int as isize);
        et = t;
        while php_zend_type_core::value_is_nonzero(*et as ::core::ffi::c_int) && *et as ::core::ffi::c_int != ':' as i32 {
            et = et.offset(1);
        }
        if *et as ::core::ffi::c_int != ':' as i32 {
            return -(1 as ::core::ffi::c_int);
        }
        e = et.offset(1 as ::core::ffi::c_int as isize);
        ee = e;
        while php_zend_type_core::value_is_nonzero(*ee as ::core::ffi::c_int) && *ee as ::core::ffi::c_int != '}' as i32 {
            ee = ee.offset(1);
        }
        if *ee as ::core::ffi::c_int != '}' as i32 {
            return -(1 as ::core::ffi::c_int);
        }
        match *ptr as ::core::ffi::c_int {
            120 => {
                if (*ms).mode & 0o111 as mode_t != 0 {
                    ptr = t;
                    l = et.offset_from(t) as ::core::ffi::c_long as size_t;
                } else {
                    ptr = e;
                    l = ee.offset_from(e) as ::core::ffi::c_long as size_t;
                }
            }
            _ => return -(1 as ::core::ffi::c_int),
        }
        if l >= len {
            return -(1 as ::core::ffi::c_int);
        }
        memcpy(buf as *mut ::core::ffi::c_void, ptr as *const ::core::ffi::c_void, l);
        buf = buf.offset(l as isize);
        len = len.wrapping_sub(l);
        sptr = ee.offset(1 as ::core::ffi::c_int as isize);
    }
    l = strlen(sptr);
    if l >= len {
        return -(1 as ::core::ffi::c_int);
    }
    memcpy(buf as *mut ::core::ffi::c_void, sptr as *const ::core::ffi::c_void, l);
    *buf.offset(l as isize) = '\0' as i32 as ::core::ffi::c_char;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn mprint(
    mut ms: *mut magic_set,
    mut m: *mut magic,
) -> ::core::ffi::c_int {
    let mut v: uint64_t = 0;
    let mut vf: ::core::ffi::c_float = 0.;
    let mut vd: ::core::ffi::c_double = 0.;
    let mut buf: [::core::ffi::c_char; 128] = [0; 128];
    let mut tbuf: [::core::ffi::c_char; 26] = [0; 26];
    let mut sbuf: [::core::ffi::c_char; 512] = [0; 512];
    let mut ebuf: [::core::ffi::c_char; 512] = [0; 512];
    let mut desc: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut p: *mut VALUETYPE = &raw mut (*ms).ms_value;
    if varexpand(
        ms,
        &raw mut ebuf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
        &raw mut (*m).desc as *mut ::core::ffi::c_char,
    ) == -(1 as ::core::ffi::c_int)
    {
        desc = &raw mut (*m).desc as *mut ::core::ffi::c_char;
    } else {
        desc = &raw mut ebuf as *mut ::core::ffi::c_char;
    }
    match (*m).type_0 as ::core::ffi::c_int {
        FILE_BYTE => {
            v = file_signextend(ms, m, (*p).b as uint64_t);
            match check_fmt(ms, desc) {
                -1 => return -(1 as ::core::ffi::c_int),
                1 => {
                    if php_zend_type_core::flags_any_set((*m).flag as ::core::ffi::c_int, UNSIGNED) {
                        ap_php_snprintf(
                            &raw mut buf as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 128]>()
                                as size_t,
                            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                            v as uint8_t as ::core::ffi::c_int,
                        );
                    } else {
                        ap_php_snprintf(
                            &raw mut buf as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 128]>()
                                as size_t,
                            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                            v as int8_t as ::core::ffi::c_int,
                        );
                    }
                    if file_printf(ms, desc, &raw mut buf as *mut ::core::ffi::c_char)
                        == -(1 as ::core::ffi::c_int)
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                }
                _ => {
                    if php_zend_type_core::flags_any_set((*m).flag as ::core::ffi::c_int, UNSIGNED) {
                        if file_printf(ms, desc, v as uint8_t as ::core::ffi::c_int)
                            == -(1 as ::core::ffi::c_int)
                        {
                            return -(1 as ::core::ffi::c_int);
                        }
                    } else if file_printf(ms, desc, v as int8_t as ::core::ffi::c_int)
                        == -(1 as ::core::ffi::c_int)
                    {
                        return -(1 as ::core::ffi::c_int)
                    }
                }
            }
        }
        FILE_SHORT | FILE_BESHORT | FILE_LESHORT => {
            v = file_signextend(ms, m, (*p).h as uint64_t);
            match check_fmt(ms, desc) {
                -1 => return -(1 as ::core::ffi::c_int),
                1 => {
                    if php_zend_type_core::flags_any_set((*m).flag as ::core::ffi::c_int, UNSIGNED) {
                        ap_php_snprintf(
                            &raw mut buf as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 128]>()
                                as size_t,
                            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                            v as uint16_t as ::core::ffi::c_int,
                        );
                    } else {
                        ap_php_snprintf(
                            &raw mut buf as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 128]>()
                                as size_t,
                            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                            v as int16_t as ::core::ffi::c_int,
                        );
                    }
                    if file_printf(ms, desc, &raw mut buf as *mut ::core::ffi::c_char)
                        == -(1 as ::core::ffi::c_int)
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                }
                _ => {
                    if php_zend_type_core::flags_any_set((*m).flag as ::core::ffi::c_int, UNSIGNED) {
                        if file_printf(ms, desc, v as uint16_t as ::core::ffi::c_int)
                            == -(1 as ::core::ffi::c_int)
                        {
                            return -(1 as ::core::ffi::c_int);
                        }
                    } else if file_printf(ms, desc, v as int16_t as ::core::ffi::c_int)
                        == -(1 as ::core::ffi::c_int)
                    {
                        return -(1 as ::core::ffi::c_int)
                    }
                }
            }
        }
        FILE_LONG | FILE_BELONG | FILE_LELONG | FILE_MELONG => {
            v = file_signextend(ms, m, (*p).l as uint64_t);
            match check_fmt(ms, desc) {
                -1 => return -(1 as ::core::ffi::c_int),
                1 => {
                    if php_zend_type_core::flags_any_set((*m).flag as ::core::ffi::c_int, UNSIGNED) {
                        ap_php_snprintf(
                            &raw mut buf as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 128]>()
                                as size_t,
                            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                            v as uint32_t,
                        );
                    } else {
                        ap_php_snprintf(
                            &raw mut buf as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 128]>()
                                as size_t,
                            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                            v as int32_t,
                        );
                    }
                    if file_printf(ms, desc, &raw mut buf as *mut ::core::ffi::c_char)
                        == -(1 as ::core::ffi::c_int)
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                }
                _ => {
                    if php_zend_type_core::flags_any_set((*m).flag as ::core::ffi::c_int, UNSIGNED) {
                        if file_printf(ms, desc, v as uint32_t)
                            == -(1 as ::core::ffi::c_int)
                        {
                            return -(1 as ::core::ffi::c_int);
                        }
                    } else if file_printf(ms, desc, v as int32_t)
                        == -(1 as ::core::ffi::c_int)
                    {
                        return -(1 as ::core::ffi::c_int)
                    }
                }
            }
        }
        FILE_QUAD | FILE_BEQUAD | FILE_LEQUAD | FILE_OFFSET => {
            v = file_signextend(ms, m, (*p).q);
            match check_fmt(ms, desc) {
                -1 => return -(1 as ::core::ffi::c_int),
                1 => {
                    if php_zend_type_core::flags_any_set((*m).flag as ::core::ffi::c_int, UNSIGNED) {
                        ap_php_snprintf(
                            &raw mut buf as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 128]>()
                                as size_t,
                            b"%llu\0" as *const u8 as *const ::core::ffi::c_char,
                            v as ::core::ffi::c_ulonglong,
                        );
                    } else {
                        ap_php_snprintf(
                            &raw mut buf as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 128]>()
                                as size_t,
                            b"%lld\0" as *const u8 as *const ::core::ffi::c_char,
                            v as ::core::ffi::c_longlong,
                        );
                    }
                    if file_printf(ms, desc, &raw mut buf as *mut ::core::ffi::c_char)
                        == -(1 as ::core::ffi::c_int)
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                }
                _ => {
                    if php_zend_type_core::flags_any_set((*m).flag as ::core::ffi::c_int, UNSIGNED) {
                        if file_printf(ms, desc, v as ::core::ffi::c_ulonglong)
                            == -(1 as ::core::ffi::c_int)
                        {
                            return -(1 as ::core::ffi::c_int);
                        }
                    } else if file_printf(ms, desc, v as ::core::ffi::c_longlong)
                        == -(1 as ::core::ffi::c_int)
                    {
                        return -(1 as ::core::ffi::c_int)
                    }
                }
            }
        }
        FILE_STRING | FILE_PSTRING | FILE_BESTRING16 | FILE_LESTRING16 => {
            if (*m).reln as ::core::ffi::c_int == '=' as i32
                || (*m).reln as ::core::ffi::c_int == '!' as i32
            {
                if file_printf(
                    ms,
                    desc,
                    file_printable(
                        ms,
                        &raw mut sbuf as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
                        &raw mut (*m).value.s as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as size_t,
                    ),
                ) == -(1 as ::core::ffi::c_int)
                {
                    return -(1 as ::core::ffi::c_int);
                }
            } else {
                let mut str: *mut ::core::ffi::c_char = &raw mut (*p).s
                    as *mut ::core::ffi::c_char;
                if *(&raw mut (*m).value.s as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_int == '\0' as i32
                {
                    *str
                        .offset(
                            strcspn(
                                str,
                                b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                            ) as isize,
                        ) = '\0' as i32 as ::core::ffi::c_char;
                }
                if php_zend_type_core::flags_any_set((*m)._u._s._flags, STRING_TRIM as uint32_t) {
                    str = file_strtrim(str);
                }
                if file_printf(
                    ms,
                    desc,
                    file_printable(
                        ms,
                        &raw mut sbuf as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
                        str,
                        (::core::mem::size_of::<[::core::ffi::c_char; 128]>() as size_t)
                            .wrapping_sub(
                                str.offset_from(&raw mut (*p).s as *mut ::core::ffi::c_char)
                                    as ::core::ffi::c_long as size_t,
                            ),
                    ),
                ) == -(1 as ::core::ffi::c_int)
                {
                    return -(1 as ::core::ffi::c_int);
                }
                if (*m).type_0 as ::core::ffi::c_int == FILE_PSTRING {
                    let mut l: size_t = file_pstring_length_size(ms, m);
                    if l == FILE_BADSIZE {
                        return -(1 as ::core::ffi::c_int);
                    }
                }
            }
        }
        FILE_DATE | FILE_BEDATE | FILE_LEDATE | FILE_MEDATE => {
            if file_printf(
                ms,
                desc,
                file_fmtdatetime(
                    &raw mut tbuf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t,
                    (*p).l as uint64_t,
                    0 as ::core::ffi::c_int,
                ),
            ) == -(1 as ::core::ffi::c_int)
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        FILE_LDATE | FILE_BELDATE | FILE_LELDATE | FILE_MELDATE => {
            if file_printf(
                ms,
                desc,
                file_fmtdatetime(
                    &raw mut tbuf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t,
                    (*p).l as uint64_t,
                    FILE_T_LOCAL,
                ),
            ) == -(1 as ::core::ffi::c_int)
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        FILE_QDATE | FILE_BEQDATE | FILE_LEQDATE => {
            if file_printf(
                ms,
                desc,
                file_fmtdatetime(
                    &raw mut tbuf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t,
                    (*p).q,
                    0 as ::core::ffi::c_int,
                ),
            ) == -(1 as ::core::ffi::c_int)
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        FILE_QLDATE | FILE_BEQLDATE | FILE_LEQLDATE => {
            if file_printf(
                ms,
                desc,
                file_fmtdatetime(
                    &raw mut tbuf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t,
                    (*p).q,
                    FILE_T_LOCAL,
                ),
            ) == -(1 as ::core::ffi::c_int)
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        FILE_QWDATE | FILE_BEQWDATE | FILE_LEQWDATE => {
            if file_printf(
                ms,
                desc,
                file_fmtdatetime(
                    &raw mut tbuf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t,
                    (*p).q,
                    FILE_T_WINDOWS,
                ),
            ) == -(1 as ::core::ffi::c_int)
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        FILE_FLOAT | FILE_BEFLOAT | FILE_LEFLOAT => {
            vf = (*p).f;
            match check_fmt(ms, desc) {
                -1 => return -(1 as ::core::ffi::c_int),
                1 => {
                    ap_php_snprintf(
                        &raw mut buf as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as size_t,
                        b"%g\0" as *const u8 as *const ::core::ffi::c_char,
                        vf as ::core::ffi::c_double,
                    );
                    if file_printf(ms, desc, &raw mut buf as *mut ::core::ffi::c_char)
                        == -(1 as ::core::ffi::c_int)
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                }
                _ => {
                    if file_printf(ms, desc, vf as ::core::ffi::c_double)
                        == -(1 as ::core::ffi::c_int)
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                }
            }
        }
        FILE_DOUBLE | FILE_BEDOUBLE | FILE_LEDOUBLE => {
            vd = (*p).d;
            match check_fmt(ms, desc) {
                -1 => return -(1 as ::core::ffi::c_int),
                1 => {
                    ap_php_snprintf(
                        &raw mut buf as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as size_t,
                        b"%g\0" as *const u8 as *const ::core::ffi::c_char,
                        vd,
                    );
                    if file_printf(ms, desc, &raw mut buf as *mut ::core::ffi::c_char)
                        == -(1 as ::core::ffi::c_int)
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                }
                _ => {
                    if file_printf(ms, desc, vd) == -(1 as ::core::ffi::c_int) {
                        return -(1 as ::core::ffi::c_int);
                    }
                }
            }
        }
        FILE_SEARCH | FILE_REGEX => {
            let mut cp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut scp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut rval: ::core::ffi::c_int = 0;
            cp = _estrndup(
                (*ms).search.s as uintptr_t as *const ::core::ffi::c_char,
                (*ms).search.rm_len,
            );
            if php_zend_type_core::ptr_is_absent(cp.is_null()) {
                file_oomem(ms, (*ms).search.rm_len);
                return -(1 as ::core::ffi::c_int);
            }
            scp = if php_zend_type_core::flags_any_set((*m)._u._s._flags, STRING_TRIM as uint32_t) {
                file_strtrim(cp)
            } else {
                cp
            };
            rval = file_printf(
                ms,
                desc,
                file_printable(
                    ms,
                    &raw mut sbuf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
                    scp,
                    (*ms).search.rm_len,
                ),
            );
            _efree(cp as *mut ::core::ffi::c_void);
            if rval == -(1 as ::core::ffi::c_int) {
                return -(1 as ::core::ffi::c_int);
            }
        }
        FILE_DEFAULT | FILE_CLEAR => {
            if file_printf(
                ms,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*m).desc as *mut ::core::ffi::c_char,
            ) == -(1 as ::core::ffi::c_int)
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        FILE_INDIRECT | FILE_USE | FILE_NAME => {}
        FILE_DER => {
            if file_printf(
                ms,
                desc,
                file_printable(
                    ms,
                    &raw mut sbuf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
                    &raw mut (*ms).ms_value.s as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as size_t,
                ),
            ) == -(1 as ::core::ffi::c_int)
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        FILE_GUID => {
            file_print_guid(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as size_t,
                &raw mut (*ms).ms_value.guid as *mut uint64_t,
            );
            if file_printf(ms, desc, &raw mut buf as *mut ::core::ffi::c_char)
                == -(1 as ::core::ffi::c_int)
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        FILE_MSDOSDATE | FILE_BEMSDOSDATE | FILE_LEMSDOSDATE => {
            if file_printf(
                ms,
                desc,
                file_fmtdate(
                    &raw mut tbuf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t,
                    (*p).h,
                ),
            ) == -(1 as ::core::ffi::c_int)
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        FILE_MSDOSTIME | FILE_BEMSDOSTIME | FILE_LEMSDOSTIME => {
            if file_printf(
                ms,
                desc,
                file_fmttime(
                    &raw mut tbuf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t,
                    (*p).h,
                ),
            ) == -(1 as ::core::ffi::c_int)
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        FILE_OCTAL => {
            file_fmtnum(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as size_t,
                &raw mut (*m).value.s as *mut ::core::ffi::c_char,
                8 as ::core::ffi::c_int,
            );
            if file_printf(ms, desc, &raw mut buf as *mut ::core::ffi::c_char)
                == -(1 as ::core::ffi::c_int)
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        _ => {
            file_magerror(
                ms,
                b"invalid m->type (%d) in mprint()\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*m).type_0 as ::core::ffi::c_int,
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn moffset(
    mut ms: *mut magic_set,
    mut m: *mut magic,
    mut b: *const buffer,
    mut offset: size_t,
    mut op: *mut int32_t,
) -> ::core::ffi::c_int {
    let mut nbytes: size_t = (*b).flen;
    let mut o: int32_t = 0;
    match (*m).type_0 as ::core::ffi::c_int {
        FILE_BYTE => {
            o = ((*ms).offset as usize)
                .wrapping_add(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as int32_t;
        }
        FILE_SHORT
        | FILE_BESHORT
        | FILE_LESHORT
        | FILE_MSDOSDATE
        | FILE_LEMSDOSDATE
        | FILE_BEMSDOSDATE
        | FILE_MSDOSTIME
        | FILE_LEMSDOSTIME
        | FILE_BEMSDOSTIME => {
            o = ((*ms).offset as usize)
                .wrapping_add(::core::mem::size_of::<::core::ffi::c_short>() as usize)
                as int32_t;
        }
        FILE_LONG | FILE_BELONG | FILE_LELONG | FILE_MELONG => {
            o = ((*ms).offset as usize)
                .wrapping_add(::core::mem::size_of::<int32_t>() as usize) as int32_t;
        }
        FILE_QUAD | FILE_BEQUAD | FILE_LEQUAD => {
            o = ((*ms).offset as usize)
                .wrapping_add(::core::mem::size_of::<int64_t>() as usize) as int32_t;
        }
        FILE_STRING | FILE_PSTRING | FILE_BESTRING16 | FILE_LESTRING16 | FILE_OCTAL => {
            if (*m).reln as ::core::ffi::c_int == '=' as i32
                || (*m).reln as ::core::ffi::c_int == '!' as i32
            {
                o = (*ms).offset.wrapping_add((*m).vallen as uint32_t) as int32_t;
            } else {
                let mut p: *mut VALUETYPE = &raw mut (*ms).ms_value;
                if *(&raw mut (*m).value.s as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_int == '\0' as i32
                {
                    (*p)
                        .s[strcspn(
                        &raw mut (*p).s as *mut ::core::ffi::c_char,
                        b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as usize] = '\0' as i32 as ::core::ffi::c_char;
                }
                o = ((*ms).offset as size_t)
                    .wrapping_add(strlen(&raw mut (*p).s as *mut ::core::ffi::c_char))
                    as uint32_t as int32_t;
                if (*m).type_0 as ::core::ffi::c_int == FILE_PSTRING {
                    let mut l: size_t = file_pstring_length_size(ms, m);
                    if l == FILE_BADSIZE {
                        return -(1 as ::core::ffi::c_int);
                    }
                    o = (o as uint32_t).wrapping_add(l as uint32_t) as int32_t
                        as int32_t;
                }
            }
        }
        FILE_DATE | FILE_BEDATE | FILE_LEDATE | FILE_MEDATE => {
            o = ((*ms).offset as usize)
                .wrapping_add(::core::mem::size_of::<uint32_t>() as usize) as int32_t;
        }
        FILE_LDATE | FILE_BELDATE | FILE_LELDATE | FILE_MELDATE => {
            o = ((*ms).offset as usize)
                .wrapping_add(::core::mem::size_of::<uint32_t>() as usize) as int32_t;
        }
        FILE_QDATE | FILE_BEQDATE | FILE_LEQDATE => {
            o = ((*ms).offset as usize)
                .wrapping_add(::core::mem::size_of::<uint64_t>() as usize) as int32_t;
        }
        FILE_QLDATE | FILE_BEQLDATE | FILE_LEQLDATE => {
            o = ((*ms).offset as usize)
                .wrapping_add(::core::mem::size_of::<uint64_t>() as usize) as int32_t;
        }
        FILE_FLOAT | FILE_BEFLOAT | FILE_LEFLOAT => {
            o = ((*ms).offset as usize)
                .wrapping_add(::core::mem::size_of::<::core::ffi::c_float>() as usize)
                as int32_t;
        }
        FILE_DOUBLE | FILE_BEDOUBLE | FILE_LEDOUBLE => {
            o = ((*ms).offset as usize)
                .wrapping_add(::core::mem::size_of::<::core::ffi::c_double>() as usize)
                as int32_t;
        }
        FILE_REGEX => {
            if php_zend_type_core::flags_any_set((*m)._u._s._flags, REGEX_OFFSET_START as uint32_t) {
                o = (*ms).search.offset.wrapping_sub(offset) as int32_t;
            } else {
                o = (*ms)
                    .search
                    .offset
                    .wrapping_add((*ms).search.rm_len)
                    .wrapping_sub(offset) as int32_t;
            }
        }
        FILE_SEARCH => {
            if php_zend_type_core::flags_any_set((*m)._u._s._flags, REGEX_OFFSET_START as uint32_t) {
                o = (*ms).search.offset.wrapping_sub(offset) as int32_t;
            } else {
                o = (*ms)
                    .search
                    .offset
                    .wrapping_add((*m).vallen as size_t)
                    .wrapping_sub(offset) as int32_t;
            }
        }
        FILE_CLEAR | FILE_DEFAULT | FILE_INDIRECT | FILE_OFFSET | FILE_USE => {
            o = (*ms).offset as int32_t;
        }
        FILE_DER => {
            o = der_offs(ms, m, nbytes) as int32_t;
            if o == -(1 as int32_t) || o as size_t > nbytes {
                if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                    fprintf(
                        stderr,
                        b"Bad DER offset %d nbytes=%zu\0" as *const u8
                            as *const ::core::ffi::c_char,
                        o,
                        nbytes,
                    );
                }
                *op = 0 as ::core::ffi::c_int as int32_t;
                return 0 as ::core::ffi::c_int;
            }
        }
        FILE_GUID => {
            o = ((*ms).offset as usize)
                .wrapping_add(
                    (2 as usize)
                        .wrapping_mul(::core::mem::size_of::<uint64_t>() as usize),
                ) as int32_t;
        }
        _ => {
            o = 0 as ::core::ffi::c_int as int32_t;
        }
    }
    if o as size_t > nbytes {
        return -(1 as ::core::ffi::c_int);
    }
    *op = o;
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn cvt_id3(mut ms: *mut magic_set, mut v: uint32_t) -> uint32_t {
    v = (v >> 0 as ::core::ffi::c_int & 0x7f as uint32_t) << 0 as ::core::ffi::c_int
        | (v >> 8 as ::core::ffi::c_int & 0x7f as uint32_t) << 7 as ::core::ffi::c_int
        | (v >> 16 as ::core::ffi::c_int & 0x7f as uint32_t) << 14 as ::core::ffi::c_int
        | (v >> 24 as ::core::ffi::c_int & 0x7f as uint32_t) << 21 as ::core::ffi::c_int;
    if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
        fprintf(
            stderr,
            b"id3 offs=%u\n\0" as *const u8 as *const ::core::ffi::c_char,
            v,
        );
    }
    return v;
}
unsafe extern "C" fn cvt_flip(
    mut type_0: ::core::ffi::c_int,
    mut flip: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if flip == 0 as ::core::ffi::c_int {
        return type_0;
    }
    match type_0 {
        FILE_BESHORT => return FILE_LESHORT,
        FILE_BELONG => return FILE_LELONG,
        FILE_BEDATE => return FILE_LEDATE,
        FILE_BELDATE => return FILE_LELDATE,
        FILE_BEQUAD => return FILE_LEQUAD,
        FILE_BEQDATE => return FILE_LEQDATE,
        FILE_BEQLDATE => return FILE_LEQLDATE,
        FILE_BEQWDATE => return FILE_LEQWDATE,
        FILE_LESHORT => return FILE_BESHORT,
        FILE_LELONG => return FILE_BELONG,
        FILE_LEDATE => return FILE_BEDATE,
        FILE_LELDATE => return FILE_BELDATE,
        FILE_LEQUAD => return FILE_BEQUAD,
        FILE_LEQDATE => return FILE_BEQDATE,
        FILE_LEQLDATE => return FILE_BEQLDATE,
        FILE_LEQWDATE => return FILE_BEQWDATE,
        FILE_BEFLOAT => return FILE_LEFLOAT,
        FILE_LEFLOAT => return FILE_BEFLOAT,
        FILE_BEDOUBLE => return FILE_LEDOUBLE,
        FILE_LEDOUBLE => return FILE_BEDOUBLE,
        _ => return type_0,
    };
}
unsafe extern "C" fn cvt_8(
    mut p: *mut VALUETYPE,
    mut m: *const magic,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero((*m)._u._mask) {
        match (*m).mask_op as ::core::ffi::c_int & FILE_OPS_MASK {
            FILE_OPAND => {
                (*p).b = ((*p).b as ::core::ffi::c_int
                    & (*m)._u._mask as uint8_t as ::core::ffi::c_int) as uint8_t;
            }
            FILE_OPOR => {
                (*p).b = ((*p).b as ::core::ffi::c_int
                    | (*m)._u._mask as uint8_t as ::core::ffi::c_int) as uint8_t;
            }
            FILE_OPXOR => {
                (*p).b = ((*p).b as ::core::ffi::c_int
                    ^ (*m)._u._mask as uint8_t as ::core::ffi::c_int) as uint8_t;
            }
            FILE_OPADD => {
                (*p).b = ((*p).b as ::core::ffi::c_int
                    + (*m)._u._mask as uint8_t as ::core::ffi::c_int) as uint8_t;
            }
            FILE_OPMINUS => {
                (*p).b = ((*p).b as ::core::ffi::c_int
                    - (*m)._u._mask as uint8_t as ::core::ffi::c_int) as uint8_t;
            }
            FILE_OPMULTIPLY => {
                (*p).b = ((*p).b as ::core::ffi::c_int
                    * (*m)._u._mask as uint8_t as ::core::ffi::c_int) as uint8_t;
            }
            FILE_OPDIVIDE => {
                if (*m)._u._mask as uint8_t as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
                (*p).b = ((*p).b as ::core::ffi::c_int
                    / (*m)._u._mask as uint8_t as ::core::ffi::c_int) as uint8_t;
            }
            FILE_OPMODULO => {
                if (*m)._u._mask as uint8_t as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
                (*p).b = ((*p).b as ::core::ffi::c_int
                    % (*m)._u._mask as uint8_t as ::core::ffi::c_int) as uint8_t;
            }
            _ => {}
        }
    }
    if php_zend_type_core::flags_any_set((*m).mask_op as ::core::ffi::c_int, FILE_OPINVERSE) {
        (*p).b = !((*p).b as ::core::ffi::c_int) as uint8_t;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn cvt_16(
    mut p: *mut VALUETYPE,
    mut m: *const magic,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero((*m)._u._mask) {
        match (*m).mask_op as ::core::ffi::c_int & FILE_OPS_MASK {
            FILE_OPAND => {
                (*p).h = ((*p).h as ::core::ffi::c_int
                    & (*m)._u._mask as uint16_t as ::core::ffi::c_int) as uint16_t;
            }
            FILE_OPOR => {
                (*p).h = ((*p).h as ::core::ffi::c_int
                    | (*m)._u._mask as uint16_t as ::core::ffi::c_int) as uint16_t;
            }
            FILE_OPXOR => {
                (*p).h = ((*p).h as ::core::ffi::c_int
                    ^ (*m)._u._mask as uint16_t as ::core::ffi::c_int) as uint16_t;
            }
            FILE_OPADD => {
                (*p).h = ((*p).h as ::core::ffi::c_int
                    + (*m)._u._mask as uint16_t as ::core::ffi::c_int) as uint16_t;
            }
            FILE_OPMINUS => {
                (*p).h = ((*p).h as ::core::ffi::c_int
                    - (*m)._u._mask as uint16_t as ::core::ffi::c_int) as uint16_t;
            }
            FILE_OPMULTIPLY => {
                (*p).h = ((*p).h as ::core::ffi::c_int
                    * (*m)._u._mask as uint16_t as ::core::ffi::c_int) as uint16_t;
            }
            FILE_OPDIVIDE => {
                if (*m)._u._mask as uint16_t as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
                (*p).h = ((*p).h as ::core::ffi::c_int
                    / (*m)._u._mask as uint16_t as ::core::ffi::c_int) as uint16_t;
            }
            FILE_OPMODULO => {
                if (*m)._u._mask as uint16_t as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
                (*p).h = ((*p).h as ::core::ffi::c_int
                    % (*m)._u._mask as uint16_t as ::core::ffi::c_int) as uint16_t;
            }
            _ => {}
        }
    }
    if php_zend_type_core::flags_any_set((*m).mask_op as ::core::ffi::c_int, FILE_OPINVERSE) {
        (*p).h = !((*p).h as ::core::ffi::c_int) as uint16_t;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn cvt_32(
    mut p: *mut VALUETYPE,
    mut m: *const magic,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero((*m)._u._mask) {
        match (*m).mask_op as ::core::ffi::c_int & FILE_OPS_MASK {
            FILE_OPAND => {
                (*p).l &= (*m)._u._mask as uint32_t;
            }
            FILE_OPOR => {
                (*p).l |= (*m)._u._mask as uint32_t;
            }
            FILE_OPXOR => {
                (*p).l ^= (*m)._u._mask as uint32_t;
            }
            FILE_OPADD => {
                (*p).l = (*p).l.wrapping_add((*m)._u._mask as uint32_t);
            }
            FILE_OPMINUS => {
                (*p).l = (*p).l.wrapping_sub((*m)._u._mask as uint32_t);
            }
            FILE_OPMULTIPLY => {
                (*p).l = (*p).l.wrapping_mul((*m)._u._mask as uint32_t);
            }
            FILE_OPDIVIDE => {
                if php_zend_type_core::value_is_zero((*m)._u._mask as uint32_t) {
                    return -(1 as ::core::ffi::c_int);
                }
                (*p).l = (*p).l.wrapping_div((*m)._u._mask as uint32_t);
            }
            FILE_OPMODULO => {
                if php_zend_type_core::value_is_zero((*m)._u._mask as uint32_t) {
                    return -(1 as ::core::ffi::c_int);
                }
                (*p).l = (*p).l.wrapping_rem((*m)._u._mask as uint32_t);
            }
            _ => {}
        }
    }
    if php_zend_type_core::flags_any_set((*m).mask_op as ::core::ffi::c_int, FILE_OPINVERSE) {
        (*p).l = !(*p).l;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn cvt_64(
    mut p: *mut VALUETYPE,
    mut m: *const magic,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero((*m)._u._mask) {
        match (*m).mask_op as ::core::ffi::c_int & FILE_OPS_MASK {
            FILE_OPAND => {
                (*p).q &= (*m)._u._mask;
            }
            FILE_OPOR => {
                (*p).q |= (*m)._u._mask;
            }
            FILE_OPXOR => {
                (*p).q ^= (*m)._u._mask;
            }
            FILE_OPADD => {
                (*p).q = (*p).q.wrapping_add((*m)._u._mask);
            }
            FILE_OPMINUS => {
                (*p).q = (*p).q.wrapping_sub((*m)._u._mask);
            }
            FILE_OPMULTIPLY => {
                (*p).q = (*p).q.wrapping_mul((*m)._u._mask);
            }
            FILE_OPDIVIDE => {
                if php_zend_type_core::value_is_zero((*m)._u._mask) {
                    return -(1 as ::core::ffi::c_int);
                }
                (*p).q = (*p).q.wrapping_div((*m)._u._mask);
            }
            FILE_OPMODULO => {
                if php_zend_type_core::value_is_zero((*m)._u._mask) {
                    return -(1 as ::core::ffi::c_int);
                }
                (*p).q = (*p).q.wrapping_rem((*m)._u._mask);
            }
            _ => {}
        }
    }
    if php_zend_type_core::flags_any_set((*m).mask_op as ::core::ffi::c_int, FILE_OPINVERSE) {
        (*p).q = !(*p).q;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn cvt_float(
    mut p: *mut VALUETYPE,
    mut m: *const magic,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero((*m)._u._mask) {
        match (*m).mask_op as ::core::ffi::c_int & FILE_OPS_MASK {
            FILE_OPADD => {
                (*p).f += (*m)._u._mask as ::core::ffi::c_float;
            }
            FILE_OPMINUS => {
                (*p).f -= (*m)._u._mask as ::core::ffi::c_float;
            }
            FILE_OPMULTIPLY => {
                (*p).f *= (*m)._u._mask as ::core::ffi::c_float;
            }
            FILE_OPDIVIDE => {
                if (*m)._u._mask as ::core::ffi::c_float
                    == 0 as ::core::ffi::c_int as ::core::ffi::c_float
                {
                    return -(1 as ::core::ffi::c_int);
                }
                (*p).f /= (*m)._u._mask as ::core::ffi::c_float;
            }
            _ => {}
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn cvt_double(
    mut p: *mut VALUETYPE,
    mut m: *const magic,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero((*m)._u._mask) {
        match (*m).mask_op as ::core::ffi::c_int & FILE_OPS_MASK {
            FILE_OPADD => {
                (*p).d += (*m)._u._mask as ::core::ffi::c_double;
            }
            FILE_OPMINUS => {
                (*p).d -= (*m)._u._mask as ::core::ffi::c_double;
            }
            FILE_OPMULTIPLY => {
                (*p).d *= (*m)._u._mask as ::core::ffi::c_double;
            }
            FILE_OPDIVIDE => {
                if (*m)._u._mask as ::core::ffi::c_double
                    == 0 as ::core::ffi::c_int as ::core::ffi::c_double
                {
                    return -(1 as ::core::ffi::c_int);
                }
                (*p).d /= (*m)._u._mask as ::core::ffi::c_double;
            }
            _ => {}
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn mconvert(
    mut ms: *mut magic_set,
    mut m: *mut magic,
    mut flip: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut p: *mut VALUETYPE = &raw mut (*ms).ms_value;
    match cvt_flip((*m).type_0 as ::core::ffi::c_int, flip) {
        FILE_BYTE => {
            if !(cvt_8(p, m) == -(1 as ::core::ffi::c_int)) {
                return 1 as ::core::ffi::c_int;
            }
        }
        FILE_SHORT
        | FILE_MSDOSDATE
        | FILE_LEMSDOSDATE
        | FILE_BEMSDOSDATE
        | FILE_MSDOSTIME
        | FILE_LEMSDOSTIME
        | FILE_BEMSDOSTIME => {
            if !(cvt_16(p, m) == -(1 as ::core::ffi::c_int)) {
                return 1 as ::core::ffi::c_int;
            }
        }
        FILE_LONG | FILE_DATE | FILE_LDATE => {
            if !(cvt_32(p, m) == -(1 as ::core::ffi::c_int)) {
                return 1 as ::core::ffi::c_int;
            }
        }
        FILE_QUAD | FILE_QDATE | FILE_QLDATE | FILE_QWDATE | FILE_OFFSET => {
            if !(cvt_64(p, m) == -(1 as ::core::ffi::c_int)) {
                return 1 as ::core::ffi::c_int;
            }
        }
        FILE_STRING | FILE_BESTRING16 | FILE_LESTRING16 | FILE_OCTAL => {
            (*p)
                .s[(::core::mem::size_of::<[::core::ffi::c_char; 128]>() as usize)
                .wrapping_sub(1 as usize) as usize] = '\0' as i32 as ::core::ffi::c_char;
            return 1 as ::core::ffi::c_int;
        }
        FILE_PSTRING => {
            let mut ptr1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut ptr2: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut len: size_t = 0;
            let mut sz: size_t = file_pstring_length_size(ms, m);
            if sz == FILE_BADSIZE {
                return 0 as ::core::ffi::c_int;
            }
            ptr1 = &raw mut (*p).s as *mut ::core::ffi::c_char;
            ptr2 = ptr1.offset(sz as isize);
            len = file_pstring_get_length(ms, m, ptr1);
            if len == FILE_BADSIZE {
                return 0 as ::core::ffi::c_int;
            }
            sz = (::core::mem::size_of::<[::core::ffi::c_char; 128]>() as usize)
                .wrapping_sub(sz as usize) as size_t;
            if len >= sz {
                len = sz;
            }
            loop {
                let fresh14 = len;
                len = len.wrapping_sub(1);
                if !(php_zend_type_core::value_is_nonzero(fresh14)) {
                    break;
                }
                let fresh15 = ptr2;
                ptr2 = ptr2.offset(1);
                let fresh16 = ptr1;
                ptr1 = ptr1.offset(1);
                *fresh16 = *fresh15;
            }
            *ptr1 = '\0' as i32 as ::core::ffi::c_char;
            return 1 as ::core::ffi::c_int;
        }
        FILE_BESHORT => {
            (*p).h = (((*p).hs[0 as ::core::ffi::c_int as usize] as uint16_t
                as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                | (*p).hs[1 as ::core::ffi::c_int as usize] as uint16_t
                    as ::core::ffi::c_int) as ::core::ffi::c_short as uint16_t;
            if !(cvt_16(p, m) == -(1 as ::core::ffi::c_int)) {
                return 1 as ::core::ffi::c_int;
            }
        }
        FILE_BELONG | FILE_BEDATE | FILE_BELDATE => {
            (*p).l = (((*p).hl[0 as ::core::ffi::c_int as usize] as uint32_t)
                << 24 as ::core::ffi::c_int
                | ((*p).hl[1 as ::core::ffi::c_int as usize] as uint32_t)
                    << 16 as ::core::ffi::c_int
                | ((*p).hl[2 as ::core::ffi::c_int as usize] as uint32_t)
                    << 8 as ::core::ffi::c_int
                | (*p).hl[3 as ::core::ffi::c_int as usize] as uint32_t) as int32_t
                as uint32_t;
            if !(cvt_32(p, m) == -(1 as ::core::ffi::c_int)) {
                return 1 as ::core::ffi::c_int;
            }
        }
        FILE_BEQUAD | FILE_BEQDATE | FILE_BEQLDATE | FILE_BEQWDATE => {
            (*p).q = ((*p).hq[0 as ::core::ffi::c_int as usize] as uint64_t)
                << 56 as ::core::ffi::c_int
                | ((*p).hq[1 as ::core::ffi::c_int as usize] as uint64_t)
                    << 48 as ::core::ffi::c_int
                | ((*p).hq[2 as ::core::ffi::c_int as usize] as uint64_t)
                    << 40 as ::core::ffi::c_int
                | ((*p).hq[3 as ::core::ffi::c_int as usize] as uint64_t)
                    << 32 as ::core::ffi::c_int
                | ((*p).hq[4 as ::core::ffi::c_int as usize] as uint64_t)
                    << 24 as ::core::ffi::c_int
                | ((*p).hq[5 as ::core::ffi::c_int as usize] as uint64_t)
                    << 16 as ::core::ffi::c_int
                | ((*p).hq[6 as ::core::ffi::c_int as usize] as uint64_t)
                    << 8 as ::core::ffi::c_int
                | (*p).hq[7 as ::core::ffi::c_int as usize] as uint64_t;
            if !(cvt_64(p, m) == -(1 as ::core::ffi::c_int)) {
                return 1 as ::core::ffi::c_int;
            }
        }
        FILE_LESHORT => {
            (*p).h = (((*p).hs[1 as ::core::ffi::c_int as usize] as uint16_t
                as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                | (*p).hs[0 as ::core::ffi::c_int as usize] as uint16_t
                    as ::core::ffi::c_int) as ::core::ffi::c_short as uint16_t;
            if !(cvt_16(p, m) == -(1 as ::core::ffi::c_int)) {
                return 1 as ::core::ffi::c_int;
            }
        }
        FILE_LELONG | FILE_LEDATE | FILE_LELDATE => {
            (*p).l = (((*p).hl[3 as ::core::ffi::c_int as usize] as uint32_t)
                << 24 as ::core::ffi::c_int
                | ((*p).hl[2 as ::core::ffi::c_int as usize] as uint32_t)
                    << 16 as ::core::ffi::c_int
                | ((*p).hl[1 as ::core::ffi::c_int as usize] as uint32_t)
                    << 8 as ::core::ffi::c_int
                | (*p).hl[0 as ::core::ffi::c_int as usize] as uint32_t) as int32_t
                as uint32_t;
            if !(cvt_32(p, m) == -(1 as ::core::ffi::c_int)) {
                return 1 as ::core::ffi::c_int;
            }
        }
        FILE_LEQUAD | FILE_LEQDATE | FILE_LEQLDATE | FILE_LEQWDATE => {
            (*p).q = ((*p).hq[7 as ::core::ffi::c_int as usize] as uint64_t)
                << 56 as ::core::ffi::c_int
                | ((*p).hq[6 as ::core::ffi::c_int as usize] as uint64_t)
                    << 48 as ::core::ffi::c_int
                | ((*p).hq[5 as ::core::ffi::c_int as usize] as uint64_t)
                    << 40 as ::core::ffi::c_int
                | ((*p).hq[4 as ::core::ffi::c_int as usize] as uint64_t)
                    << 32 as ::core::ffi::c_int
                | ((*p).hq[3 as ::core::ffi::c_int as usize] as uint64_t)
                    << 24 as ::core::ffi::c_int
                | ((*p).hq[2 as ::core::ffi::c_int as usize] as uint64_t)
                    << 16 as ::core::ffi::c_int
                | ((*p).hq[1 as ::core::ffi::c_int as usize] as uint64_t)
                    << 8 as ::core::ffi::c_int
                | (*p).hq[0 as ::core::ffi::c_int as usize] as uint64_t;
            if !(cvt_64(p, m) == -(1 as ::core::ffi::c_int)) {
                return 1 as ::core::ffi::c_int;
            }
        }
        FILE_MELONG | FILE_MEDATE | FILE_MELDATE => {
            (*p).l = (((*p).hl[1 as ::core::ffi::c_int as usize] as uint32_t)
                << 24 as ::core::ffi::c_int
                | ((*p).hl[0 as ::core::ffi::c_int as usize] as uint32_t)
                    << 16 as ::core::ffi::c_int
                | ((*p).hl[3 as ::core::ffi::c_int as usize] as uint32_t)
                    << 8 as ::core::ffi::c_int
                | (*p).hl[2 as ::core::ffi::c_int as usize] as uint32_t) as int32_t
                as uint32_t;
            if !(cvt_32(p, m) == -(1 as ::core::ffi::c_int)) {
                return 1 as ::core::ffi::c_int;
            }
        }
        FILE_FLOAT => {
            if !(cvt_float(p, m) == -(1 as ::core::ffi::c_int)) {
                return 1 as ::core::ffi::c_int;
            }
        }
        FILE_BEFLOAT => {
            (*p).l = ((*p).hl[0 as ::core::ffi::c_int as usize] as uint32_t)
                << 24 as ::core::ffi::c_int
                | ((*p).hl[1 as ::core::ffi::c_int as usize] as uint32_t)
                    << 16 as ::core::ffi::c_int
                | ((*p).hl[2 as ::core::ffi::c_int as usize] as uint32_t)
                    << 8 as ::core::ffi::c_int
                | (*p).hl[3 as ::core::ffi::c_int as usize] as uint32_t;
            if !(cvt_float(p, m) == -(1 as ::core::ffi::c_int)) {
                return 1 as ::core::ffi::c_int;
            }
        }
        FILE_LEFLOAT => {
            (*p).l = ((*p).hl[3 as ::core::ffi::c_int as usize] as uint32_t)
                << 24 as ::core::ffi::c_int
                | ((*p).hl[2 as ::core::ffi::c_int as usize] as uint32_t)
                    << 16 as ::core::ffi::c_int
                | ((*p).hl[1 as ::core::ffi::c_int as usize] as uint32_t)
                    << 8 as ::core::ffi::c_int
                | (*p).hl[0 as ::core::ffi::c_int as usize] as uint32_t;
            if !(cvt_float(p, m) == -(1 as ::core::ffi::c_int)) {
                return 1 as ::core::ffi::c_int;
            }
        }
        FILE_DOUBLE => {
            if !(cvt_double(p, m) == -(1 as ::core::ffi::c_int)) {
                return 1 as ::core::ffi::c_int;
            }
        }
        FILE_BEDOUBLE => {
            (*p).q = ((*p).hq[0 as ::core::ffi::c_int as usize] as uint64_t)
                << 56 as ::core::ffi::c_int
                | ((*p).hq[1 as ::core::ffi::c_int as usize] as uint64_t)
                    << 48 as ::core::ffi::c_int
                | ((*p).hq[2 as ::core::ffi::c_int as usize] as uint64_t)
                    << 40 as ::core::ffi::c_int
                | ((*p).hq[3 as ::core::ffi::c_int as usize] as uint64_t)
                    << 32 as ::core::ffi::c_int
                | ((*p).hq[4 as ::core::ffi::c_int as usize] as uint64_t)
                    << 24 as ::core::ffi::c_int
                | ((*p).hq[5 as ::core::ffi::c_int as usize] as uint64_t)
                    << 16 as ::core::ffi::c_int
                | ((*p).hq[6 as ::core::ffi::c_int as usize] as uint64_t)
                    << 8 as ::core::ffi::c_int
                | (*p).hq[7 as ::core::ffi::c_int as usize] as uint64_t;
            if !(cvt_double(p, m) == -(1 as ::core::ffi::c_int)) {
                return 1 as ::core::ffi::c_int;
            }
        }
        FILE_LEDOUBLE => {
            (*p).q = ((*p).hq[7 as ::core::ffi::c_int as usize] as uint64_t)
                << 56 as ::core::ffi::c_int
                | ((*p).hq[6 as ::core::ffi::c_int as usize] as uint64_t)
                    << 48 as ::core::ffi::c_int
                | ((*p).hq[5 as ::core::ffi::c_int as usize] as uint64_t)
                    << 40 as ::core::ffi::c_int
                | ((*p).hq[4 as ::core::ffi::c_int as usize] as uint64_t)
                    << 32 as ::core::ffi::c_int
                | ((*p).hq[3 as ::core::ffi::c_int as usize] as uint64_t)
                    << 24 as ::core::ffi::c_int
                | ((*p).hq[2 as ::core::ffi::c_int as usize] as uint64_t)
                    << 16 as ::core::ffi::c_int
                | ((*p).hq[1 as ::core::ffi::c_int as usize] as uint64_t)
                    << 8 as ::core::ffi::c_int
                | (*p).hq[0 as ::core::ffi::c_int as usize] as uint64_t;
            if !(cvt_double(p, m) == -(1 as ::core::ffi::c_int)) {
                return 1 as ::core::ffi::c_int;
            }
        }
        FILE_REGEX
        | FILE_SEARCH
        | FILE_DEFAULT
        | FILE_CLEAR
        | FILE_NAME
        | FILE_USE
        | FILE_DER
        | FILE_GUID => return 1 as ::core::ffi::c_int,
        _ => {
            file_magerror(
                ms,
                b"invalid type %d in mconvert()\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*m).type_0 as ::core::ffi::c_int,
            );
            return 0 as ::core::ffi::c_int;
        }
    }
    file_magerror(
        ms,
        b"zerodivide in mconvert()\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn mdebug(
    mut offset: uint32_t,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) {
    fprintf(
        stderr,
        b"mget/%zu @%d: \0" as *const u8 as *const ::core::ffi::c_char,
        len,
        offset,
    );
    file_showstr(stderr, str, len);
    fputc('\n' as i32, stderr);
    fputc('\n' as i32, stderr);
}
unsafe extern "C" fn mcopy(
    mut ms: *mut magic_set,
    mut p: *mut VALUETYPE,
    mut type_0: ::core::ffi::c_int,
    mut indir: ::core::ffi::c_int,
    mut s: *const ::core::ffi::c_uchar,
    mut offset: uint32_t,
    mut nbytes: size_t,
    mut m: *mut magic,
) -> ::core::ffi::c_int {
    let mut size: size_t = ::core::mem::size_of::<VALUETYPE>() as size_t;
    if indir == 0 as ::core::ffi::c_int {
        match type_0 {
            FILE_DER | FILE_SEARCH => {
                if offset as size_t > nbytes {
                    offset = nbytes as uint32_t;
                }
                (*ms).search.s = (s as uintptr_t as *const ::core::ffi::c_char)
                    .offset(offset as isize);
                (*ms).search.s_len = nbytes.wrapping_sub(offset as size_t);
                (*ms).search.offset = offset as size_t;
                return 0 as ::core::ffi::c_int;
            }
            FILE_REGEX => {
                let mut b: *const ::core::ffi::c_char = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                let mut c: *const ::core::ffi::c_char = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                let mut last: *const ::core::ffi::c_char = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                let mut buf: *const ::core::ffi::c_char = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                let mut lines: size_t = 0;
                let mut linecnt: size_t = 0;
                let mut bytecnt: size_t = 0;
                if php_zend_type_core::ptr_is_absent(s.is_null()) || nbytes < offset as size_t {
                    (*ms).search.s_len = 0 as size_t;
                    (*ms).search.s = ::core::ptr::null::<::core::ffi::c_char>();
                    return 0 as ::core::ffi::c_int;
                }
                if php_zend_type_core::flags_any_set((*m)._u._s._flags, REGEX_LINE_COUNT as uint32_t) {
                    linecnt = (*m)._u._s._count as size_t;
                    bytecnt = linecnt.wrapping_mul(80 as size_t);
                } else {
                    linecnt = 0 as size_t;
                    bytecnt = (*m)._u._s._count as size_t;
                }
                if php_zend_type_core::value_is_zero(bytecnt)
                    || bytecnt > nbytes.wrapping_sub(offset as size_t)
                {
                    bytecnt = nbytes.wrapping_sub(offset as size_t);
                }
                if bytecnt > (*ms).regex_max as size_t {
                    bytecnt = (*ms).regex_max as size_t;
                }
                buf = (s as uintptr_t as *const ::core::ffi::c_char)
                    .offset(offset as isize);
                last = (s as uintptr_t as *const ::core::ffi::c_char)
                    .offset(bytecnt as isize)
                    .offset(offset as isize);
                end = last;
                lines = linecnt;
                b = buf;
                while php_zend_type_core::value_is_nonzero(lines) && b < end
                    && {
                        c = b;
                        b = memchr(
                            c as *const ::core::ffi::c_void,
                            '\n' as i32,
                            end.offset_from(b) as ::core::ffi::c_long as size_t,
                        ) as *const ::core::ffi::c_char;
                        php_zend_type_core::ptr_is_present(b.is_null())
                            || {
                                b = memchr(
                                    c as *const ::core::ffi::c_void,
                                    '\r' as i32,
                                    end.offset_from(c) as ::core::ffi::c_long as size_t,
                                ) as *const ::core::ffi::c_char;
                                php_zend_type_core::ptr_is_present(b.is_null())
                            }
                    }
                {
                    if b < end.offset(-(1 as ::core::ffi::c_int as isize))
                        && *b.offset(0 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int == '\r' as i32
                        && *b.offset(1 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int == '\n' as i32
                    {
                        b = b.offset(1);
                    }
                    if b < end.offset(-(1 as ::core::ffi::c_int as isize))
                        && *b.offset(0 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int == '\n' as i32
                    {
                        b = b.offset(1);
                    }
                    last = b;
                    lines = lines.wrapping_sub(1);
                    b = b.offset(1);
                }
                if php_zend_type_core::value_is_nonzero(lines) {
                    last = end;
                }
                (*ms).search.s = buf;
                (*ms).search.s_len = last.offset_from(buf) as ::core::ffi::c_long
                    as size_t;
                (*ms).search.offset = offset as size_t;
                (*ms).search.rm_len = 0 as size_t;
                return 0 as ::core::ffi::c_int;
            }
            FILE_BESTRING16 | FILE_LESTRING16 => {
                let mut src: *const ::core::ffi::c_uchar = s.offset(offset as isize);
                let mut esrc: *const ::core::ffi::c_uchar = s.offset(nbytes as isize);
                let mut dst: *mut ::core::ffi::c_char = &raw mut (*p).s
                    as *mut ::core::ffi::c_char;
                let mut edst: *mut ::core::ffi::c_char = (&raw mut (*p).s
                    as *mut ::core::ffi::c_char)
                    .offset(
                        (::core::mem::size_of::<[::core::ffi::c_char; 128]>() as usize)
                            .wrapping_sub(1 as usize) as isize,
                    ) as *mut ::core::ffi::c_char;
                if type_0 == FILE_BESTRING16 {
                    src = src.offset(1);
                }
                if !(offset as size_t >= nbytes) {
                    while src < esrc {
                        if !(dst < edst) {
                            break;
                        }
                        *dst = *src as ::core::ffi::c_char;
                        if *dst as ::core::ffi::c_int == '\0' as i32 {
                            if if type_0 == FILE_BESTRING16 {
                                (*src.offset(-(1 as ::core::ffi::c_int as isize))
                                    as ::core::ffi::c_int != '\0' as i32) as ::core::ffi::c_int
                            } else {
                                (src.offset(1 as ::core::ffi::c_int as isize) < esrc
                                    && *src.offset(1 as ::core::ffi::c_int as isize)
                                        as ::core::ffi::c_int != '\0' as i32) as ::core::ffi::c_int
                            } != 0
                            {
                                *dst = ' ' as i32 as ::core::ffi::c_char;
                            }
                        }
                        src = src.offset(2 as ::core::ffi::c_int as isize);
                        dst = dst.offset(1);
                    }
                    *edst = '\0' as i32 as ::core::ffi::c_char;
                    *dst = '\0' as i32 as ::core::ffi::c_char;
                    return 0 as ::core::ffi::c_int;
                }
            }
            FILE_STRING | FILE_PSTRING => {
                if php_zend_type_core::value_is_nonzero((*m)._u._s._count)
                    && ((*m)._u._s._count as usize)
                        < ::core::mem::size_of::<VALUETYPE>() as usize
                {
                    size = (*m)._u._s._count as size_t;
                }
            }
            _ => {}
        }
    }
    if type_0 == FILE_OFFSET {
        memset(
            p as *mut ::core::ffi::c_void,
            '\0' as i32,
            ::core::mem::size_of::<VALUETYPE>() as size_t,
        );
        (*p).q = offset as uint64_t;
        return 0 as ::core::ffi::c_int;
    }
    if offset as size_t >= nbytes {
        memset(
            p as *mut ::core::ffi::c_void,
            '\0' as i32,
            ::core::mem::size_of::<VALUETYPE>() as size_t,
        );
        return 0 as ::core::ffi::c_int;
    }
    if nbytes.wrapping_sub(offset as size_t) < size {
        nbytes = nbytes.wrapping_sub(offset as size_t);
    } else {
        nbytes = size;
    }
    memcpy(
        p as *mut ::core::ffi::c_void,
        s.offset(offset as isize) as *const ::core::ffi::c_void,
        nbytes,
    );
    if nbytes < ::core::mem::size_of::<VALUETYPE>() as usize {
        memset(
            (p as uintptr_t as *mut ::core::ffi::c_void as uintptr_t
                as *mut ::core::ffi::c_char)
                .offset(nbytes as isize) as *mut ::core::ffi::c_void,
            '\0' as i32,
            (::core::mem::size_of::<VALUETYPE>() as size_t).wrapping_sub(nbytes),
        );
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn do_ops(
    mut ms: *mut magic_set,
    mut m: *mut magic,
    mut rv: *mut uint32_t,
    mut lhs: intmax_t,
    mut off: intmax_t,
) -> ::core::ffi::c_int {
    let mut offset: intmax_t = 0;
    if lhs >= UINT_MAX as intmax_t || lhs <= INT_MIN as intmax_t
        || off >= UINT_MAX as intmax_t || off <= INT_MIN as intmax_t
    {
        if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
            fprintf(
                stderr,
                b"lhs/off overflow %jd %jd\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                lhs,
                off,
            );
        }
        return 1 as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(off) {
        match (*m).in_op as ::core::ffi::c_int & FILE_OPS_MASK {
            FILE_OPAND => {
                offset = lhs & off;
            }
            FILE_OPOR => {
                offset = lhs | off;
            }
            FILE_OPXOR => {
                offset = lhs ^ off;
            }
            FILE_OPADD => {
                offset = lhs + off;
            }
            FILE_OPMINUS => {
                offset = lhs - off;
            }
            FILE_OPMULTIPLY => {
                offset = lhs * off;
            }
            FILE_OPDIVIDE => {
                offset = lhs / off;
            }
            FILE_OPMODULO => {
                offset = lhs % off;
            }
            _ => {}
        }
    } else {
        offset = lhs;
    }
    if php_zend_type_core::flags_any_set((*m).in_op as ::core::ffi::c_int, FILE_OPINVERSE) {
        offset = !offset;
    }
    if offset >= UINT_MAX as intmax_t {
        if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
            fprintf(
                stderr,
                b"offset overflow %jd\n\0" as *const u8 as *const ::core::ffi::c_char,
                offset,
            );
        }
        return 1 as ::core::ffi::c_int;
    }
    *rv = offset as uint32_t;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn msetoffset(
    mut ms: *mut magic_set,
    mut m: *mut magic,
    mut bb: *mut buffer,
    mut b: *const buffer,
    mut o: size_t,
    mut cont_level: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let mut offset: int32_t = 0;
    let mut current_block_16: u64;
    if php_zend_type_core::flags_any_set((*m).flag as ::core::ffi::c_int, OFFNEGATIVE) {
        offset = -(*m).offset;
        if cont_level > 0 as ::core::ffi::c_uint {
            if (*m).flag as ::core::ffi::c_int & (OFFADD | INDIROFFADD) != 0 {
                current_block_16 = 16874277636710806651;
            } else {
                current_block_16 = 17778012151635330486;
            }
        } else {
            current_block_16 = 17778012151635330486;
        }
        match current_block_16 {
            16874277636710806651 => {}
            _ => {
                if buffer_fill(b) == -(1 as ::core::ffi::c_int) {
                    return -(1 as ::core::ffi::c_int);
                }
                if php_zend_type_core::value_is_nonzero(o) {
                    file_magerror(
                        ms,
                        b"non zero offset %zu at level %u\0" as *const u8
                            as *const ::core::ffi::c_char,
                        o,
                        cont_level,
                    );
                    return -(1 as ::core::ffi::c_int);
                }
                if (*m).offset as size_t > (*b).elen {
                    return -(1 as ::core::ffi::c_int);
                }
                buffer_init(
                    bb,
                    -(1 as ::core::ffi::c_int),
                    ::core::ptr::null::<zend_stat_t>(),
                    (*b).ebuf,
                    (*b).elen,
                );
                (*ms).offset = (*b).elen.wrapping_sub((*m).offset as size_t) as int32_t
                    as uint32_t;
                (*ms).eoffset = (*ms).offset;
                current_block_16 = 17833034027772472439;
            }
        }
    } else {
        offset = (*m).offset;
        if cont_level == 0 as ::core::ffi::c_uint {
            current_block_16 = 16874277636710806651;
        } else {
            (*ms).offset = (*ms).eoffset.wrapping_add(offset as uint32_t);
            current_block_16 = 17833034027772472439;
        }
    }
    match current_block_16 {
        16874277636710806651 => {
            buffer_init(
                bb,
                -(1 as ::core::ffi::c_int),
                ::core::ptr::null::<zend_stat_t>(),
                (*b).fbuf,
                (*b).flen,
            );
            (*ms).offset = offset as uint32_t;
            (*ms).eoffset = 0 as uint32_t;
        }
        _ => {}
    }
    if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
        fprintf(
            stderr,
            b"bb=[%p,%zu,%zu], %d [b=%p,%zu,%zu], [o=%#x, c=%d]\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (*bb).fbuf,
            (*bb).flen,
            (*bb).elen,
            (*ms).offset,
            (*b).fbuf,
            (*b).flen,
            (*b).elen,
            offset,
            cont_level,
        );
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn save_cont(
    mut ms: *mut magic_set,
    mut c: *mut cont,
) -> ::core::ffi::c_int {
    let mut len: size_t = 0;
    *c = (*ms).c;
    len = (*c).len.wrapping_mul(::core::mem::size_of::<level_info>() as size_t);
    (*ms).c.li = (if 0 != 0 {
        if len <= 8 as size_t {
            _emalloc_8()
        } else if len <= 16 as size_t {
            _emalloc_16()
        } else if len <= 24 as size_t {
            _emalloc_24()
        } else if len <= 32 as size_t {
            _emalloc_32()
        } else if len <= 40 as size_t {
            _emalloc_40()
        } else if len <= 48 as size_t {
            _emalloc_48()
        } else if len <= 56 as size_t {
            _emalloc_56()
        } else if len <= 64 as size_t {
            _emalloc_64()
        } else if len <= 80 as size_t {
            _emalloc_80()
        } else if len <= 96 as size_t {
            _emalloc_96()
        } else if len <= 112 as size_t {
            _emalloc_112()
        } else if len <= 128 as size_t {
            _emalloc_128()
        } else if len <= 160 as size_t {
            _emalloc_160()
        } else if len <= 192 as size_t {
            _emalloc_192()
        } else if len <= 224 as size_t {
            _emalloc_224()
        } else if len <= 256 as size_t {
            _emalloc_256()
        } else if len <= 320 as size_t {
            _emalloc_320()
        } else if len <= 384 as size_t {
            _emalloc_384()
        } else if len <= 448 as size_t {
            _emalloc_448()
        } else if len <= 512 as size_t {
            _emalloc_512()
        } else if len <= 640 as size_t {
            _emalloc_640()
        } else if len <= 768 as size_t {
            _emalloc_768()
        } else if len <= 896 as size_t {
            _emalloc_896()
        } else if len <= 1024 as size_t {
            _emalloc_1024()
        } else if len <= 1280 as size_t {
            _emalloc_1280()
        } else if len <= 1536 as size_t {
            _emalloc_1536()
        } else if len <= 1792 as size_t {
            _emalloc_1792()
        } else if len <= 2048 as size_t {
            _emalloc_2048()
        } else if len <= 2560 as size_t {
            _emalloc_2560()
        } else if len <= 3072 as size_t {
            _emalloc_3072()
        } else if len
            <= ((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                        * 1 as ::core::ffi::c_int) as size_t,
                )
        {
            _emalloc_large(len)
        } else {
            _emalloc_huge(len)
        }
    } else {
        _emalloc(len)
    }) as *mut level_info;
    if php_zend_type_core::ptr_is_absent((*ms).c.li.is_null()) {
        (*ms).c = *c;
        return -(1 as ::core::ffi::c_int);
    }
    memcpy(
        (*ms).c.li as *mut ::core::ffi::c_void,
        (*c).li as *const ::core::ffi::c_void,
        len,
    );
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn restore_cont(mut ms: *mut magic_set, mut c: *mut cont) {
    _efree((*ms).c.li as *mut ::core::ffi::c_void);
    (*ms).c = *c;
}
unsafe extern "C" fn mget(
    mut ms: *mut magic_set,
    mut m: *mut magic,
    mut b: *const buffer,
    mut s: *const ::core::ffi::c_uchar,
    mut nbytes: size_t,
    mut o: size_t,
    mut cont_level: ::core::ffi::c_uint,
    mut mode: ::core::ffi::c_int,
    mut text: ::core::ffi::c_int,
    mut flip: ::core::ffi::c_int,
    mut indir_count: *mut uint16_t,
    mut name_count: *mut uint16_t,
    mut printed_something: *mut ::core::ffi::c_int,
    mut need_separator: *mut ::core::ffi::c_int,
    mut firstline: *mut ::core::ffi::c_int,
    mut returnval: *mut ::core::ffi::c_int,
    mut found_match: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut eoffset: uint32_t = 0;
    let mut offset: uint32_t = (*ms).offset;
    let mut bb: buffer = buffer {
        fd: 0,
        st: stat {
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
        fbuf: ::core::ptr::null::<::core::ffi::c_void>(),
        flen: 0,
        eoff: 0,
        ebuf: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        elen: 0,
    };
    let mut lhs: intmax_t = 0;
    let mut pb: *mut file_pushbuf_t = ::core::ptr::null_mut::<file_pushbuf_t>();
    let mut rv: ::core::ffi::c_int = 0;
    let mut oneed_separator: ::core::ffi::c_int = 0;
    let mut in_type: ::core::ffi::c_int = 0;
    let mut nfound_match: ::core::ffi::c_int = 0;
    let mut rbuf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut p: *mut VALUETYPE = &raw mut (*ms).ms_value;
    let mut ml: mlist = mlist {
        magic: ::core::ptr::null_mut::<magic>(),
        nmagic: 0,
        map: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        next: ::core::ptr::null_mut::<mlist>(),
        prev: ::core::ptr::null_mut::<mlist>(),
    };
    let mut mlp: *mut mlist = ::core::ptr::null_mut::<mlist>();
    let mut c: cont = cont {
        len: 0,
        li: ::core::ptr::null_mut::<level_info>(),
    };
    if *indir_count as ::core::ffi::c_int >= (*ms).indir_max as ::core::ffi::c_int {
        file_error(
            ms,
            0 as ::core::ffi::c_int,
            b"indirect count (%hu) exceeded\0" as *const u8
                as *const ::core::ffi::c_char,
            *indir_count as ::core::ffi::c_int,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if *name_count as ::core::ffi::c_int >= (*ms).name_max as ::core::ffi::c_int {
        file_error(
            ms,
            0 as ::core::ffi::c_int,
            b"name use count (%hu) exceeded\0" as *const u8
                as *const ::core::ffi::c_char,
            *name_count as ::core::ffi::c_int,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if mcopy(
        ms,
        p,
        (*m).type_0 as ::core::ffi::c_int,
        (*m).flag as ::core::ffi::c_int & INDIR,
        s,
        (offset as size_t).wrapping_add(o) as uint32_t,
        nbytes as uint32_t as size_t,
        m,
    ) == -(1 as ::core::ffi::c_int)
    {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
        fprintf(
            stderr,
            b"mget(type=%d, flag=%#x, offset=%u, o=%zu, nbytes=%zu, il=%hu, nc=%hu)\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*m).type_0 as ::core::ffi::c_int,
            (*m).flag as ::core::ffi::c_int,
            offset,
            o,
            nbytes,
            *indir_count as ::core::ffi::c_int,
            *name_count as ::core::ffi::c_int,
        );
        mdebug(
            offset,
            p as uintptr_t as *mut ::core::ffi::c_void as uintptr_t
                as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<VALUETYPE>() as size_t,
        );
        file_mdump(m);
    }
    if php_zend_type_core::flags_any_set((*m).flag as ::core::ffi::c_int, INDIR) {
        let mut off: intmax_t = (*m).in_offset as intmax_t;
        let sgn: ::core::ffi::c_int = (*m).in_op as ::core::ffi::c_int & FILE_OPSIGNED;
        if php_zend_type_core::flags_any_set((*m).in_op as ::core::ffi::c_int, FILE_OPINDIRECT) {
            let mut hb: *mut uint8_t = s.offset(offset as isize).offset(off as isize)
                as uintptr_t as *mut uint8_t;
            let mut hs: uint16_t = 0;
            let mut hl: uint32_t = 0;
            let mut op: ::core::ffi::c_int = 0;
            op = cvt_flip((*m).in_type as ::core::ffi::c_int, flip);
            match op {
                FILE_BYTE => {
                    if nbytes < (offset as intmax_t + off) as uint32_t as size_t
                        || 1 as size_t
                            > nbytes.wrapping_sub((offset as intmax_t + off) as size_t)
                    {
                        return 0 as ::core::ffi::c_int;
                    }
                    off = if php_zend_type_core::value_is_nonzero(sgn) {
                        *hb.offset(0 as ::core::ffi::c_int as isize) as int8_t
                            as intmax_t
                    } else {
                        *hb.offset(0 as ::core::ffi::c_int as isize) as intmax_t
                    };
                }
                FILE_SHORT => {
                    if nbytes < (offset as intmax_t + off) as uint32_t as size_t
                        || 2 as size_t
                            > nbytes.wrapping_sub((offset as intmax_t + off) as size_t)
                    {
                        return 0 as ::core::ffi::c_int;
                    }
                    memcpy(
                        &raw mut hs as *mut ::core::ffi::c_void,
                        hb as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<uint16_t>() as size_t,
                    );
                    off = if php_zend_type_core::value_is_nonzero(sgn) {
                        hs as int16_t as intmax_t
                    } else {
                        hs as intmax_t
                    };
                }
                FILE_BESHORT => {
                    if nbytes < (offset as intmax_t + off) as uint32_t as size_t
                        || 2 as size_t
                            > nbytes.wrapping_sub((offset as intmax_t + off) as size_t)
                    {
                        return 0 as ::core::ffi::c_int;
                    }
                    off = if php_zend_type_core::value_is_nonzero(sgn) {
                        ((*hb.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                            | *hb.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                as ::core::ffi::c_int) as int16_t as intmax_t
                    } else {
                        ((*hb.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                            | *hb.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                as ::core::ffi::c_int) as uint16_t as intmax_t
                    };
                }
                FILE_LESHORT => {
                    if nbytes < (offset as intmax_t + off) as uint32_t as size_t
                        || 2 as size_t
                            > nbytes.wrapping_sub((offset as intmax_t + off) as size_t)
                    {
                        return 0 as ::core::ffi::c_int;
                    }
                    off = if php_zend_type_core::value_is_nonzero(sgn) {
                        ((*hb.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                            | *hb.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                                as ::core::ffi::c_int) as int16_t as intmax_t
                    } else {
                        ((*hb.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                            | *hb.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                                as ::core::ffi::c_int) as uint16_t as intmax_t
                    };
                }
                FILE_LONG => {
                    if nbytes < (offset as intmax_t + off) as uint32_t as size_t
                        || 4 as size_t
                            > nbytes.wrapping_sub((offset as intmax_t + off) as size_t)
                    {
                        return 0 as ::core::ffi::c_int;
                    }
                    memcpy(
                        &raw mut hl as *mut ::core::ffi::c_void,
                        hb as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<uint32_t>() as size_t,
                    );
                    off = if php_zend_type_core::value_is_nonzero(sgn) {
                        hl as int32_t as intmax_t
                    } else {
                        hl as intmax_t
                    };
                }
                FILE_BELONG | FILE_BEID3 => {
                    if nbytes < (offset as intmax_t + off) as uint32_t as size_t
                        || 4 as size_t
                            > nbytes.wrapping_sub((offset as intmax_t + off) as size_t)
                    {
                        return 0 as ::core::ffi::c_int;
                    }
                    off = if php_zend_type_core::value_is_nonzero(sgn) {
                        ((*hb.offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                            << 24 as ::core::ffi::c_int
                            | (*hb.offset(1 as ::core::ffi::c_int as isize) as uint32_t)
                                << 16 as ::core::ffi::c_int
                            | (*hb.offset(2 as ::core::ffi::c_int as isize) as uint32_t)
                                << 8 as ::core::ffi::c_int
                            | *hb.offset(3 as ::core::ffi::c_int as isize) as uint32_t)
                            as int32_t as intmax_t
                    } else {
                        ((*hb.offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                            << 24 as ::core::ffi::c_int
                            | (*hb.offset(1 as ::core::ffi::c_int as isize) as uint32_t)
                                << 16 as ::core::ffi::c_int
                            | (*hb.offset(2 as ::core::ffi::c_int as isize) as uint32_t)
                                << 8 as ::core::ffi::c_int
                            | *hb.offset(3 as ::core::ffi::c_int as isize) as uint32_t)
                            as intmax_t
                    };
                }
                FILE_LEID3 | FILE_LELONG => {
                    if nbytes < (offset as intmax_t + off) as uint32_t as size_t
                        || 4 as size_t
                            > nbytes.wrapping_sub((offset as intmax_t + off) as size_t)
                    {
                        return 0 as ::core::ffi::c_int;
                    }
                    off = if php_zend_type_core::value_is_nonzero(sgn) {
                        ((*hb.offset(3 as ::core::ffi::c_int as isize) as uint32_t)
                            << 24 as ::core::ffi::c_int
                            | (*hb.offset(2 as ::core::ffi::c_int as isize) as uint32_t)
                                << 16 as ::core::ffi::c_int
                            | (*hb.offset(1 as ::core::ffi::c_int as isize) as uint32_t)
                                << 8 as ::core::ffi::c_int
                            | *hb.offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                            as int32_t as intmax_t
                    } else {
                        ((*hb.offset(3 as ::core::ffi::c_int as isize) as uint32_t)
                            << 24 as ::core::ffi::c_int
                            | (*hb.offset(2 as ::core::ffi::c_int as isize) as uint32_t)
                                << 16 as ::core::ffi::c_int
                            | (*hb.offset(1 as ::core::ffi::c_int as isize) as uint32_t)
                                << 8 as ::core::ffi::c_int
                            | *hb.offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                            as intmax_t
                    };
                }
                FILE_MELONG => {
                    if nbytes < (offset as intmax_t + off) as uint32_t as size_t
                        || 4 as size_t
                            > nbytes.wrapping_sub((offset as intmax_t + off) as size_t)
                    {
                        return 0 as ::core::ffi::c_int;
                    }
                    off = if php_zend_type_core::value_is_nonzero(sgn) {
                        ((*hb.offset(1 as ::core::ffi::c_int as isize) as uint32_t)
                            << 24 as ::core::ffi::c_int
                            | (*hb.offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                                << 16 as ::core::ffi::c_int
                            | (*hb.offset(3 as ::core::ffi::c_int as isize) as uint32_t)
                                << 8 as ::core::ffi::c_int
                            | *hb.offset(2 as ::core::ffi::c_int as isize) as uint32_t)
                            as int32_t as intmax_t
                    } else {
                        ((*hb.offset(1 as ::core::ffi::c_int as isize) as uint32_t)
                            << 24 as ::core::ffi::c_int
                            | (*hb.offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                                << 16 as ::core::ffi::c_int
                            | (*hb.offset(3 as ::core::ffi::c_int as isize) as uint32_t)
                                << 8 as ::core::ffi::c_int
                            | *hb.offset(2 as ::core::ffi::c_int as isize) as uint32_t)
                            as intmax_t
                    };
                }
                FILE_BEQUAD => {
                    if nbytes < (offset as intmax_t + off) as uint32_t as size_t
                        || 8 as size_t
                            > nbytes.wrapping_sub((offset as intmax_t + off) as size_t)
                    {
                        return 0 as ::core::ffi::c_int;
                    }
                    off = if php_zend_type_core::value_is_nonzero(sgn) {
                        ((*hb.offset(0 as ::core::ffi::c_int as isize) as uint64_t)
                            << 56 as ::core::ffi::c_int
                            | (*hb.offset(1 as ::core::ffi::c_int as isize) as uint64_t)
                                << 48 as ::core::ffi::c_int
                            | (*hb.offset(2 as ::core::ffi::c_int as isize) as uint64_t)
                                << 40 as ::core::ffi::c_int
                            | (*hb.offset(3 as ::core::ffi::c_int as isize) as uint64_t)
                                << 32 as ::core::ffi::c_int
                            | (*hb.offset(4 as ::core::ffi::c_int as isize) as uint64_t)
                                << 24 as ::core::ffi::c_int
                            | (*hb.offset(5 as ::core::ffi::c_int as isize) as uint64_t)
                                << 16 as ::core::ffi::c_int
                            | (*hb.offset(6 as ::core::ffi::c_int as isize) as uint64_t)
                                << 8 as ::core::ffi::c_int
                            | *hb.offset(7 as ::core::ffi::c_int as isize) as uint64_t)
                            as int64_t as intmax_t
                    } else {
                        ((*hb.offset(0 as ::core::ffi::c_int as isize) as uint64_t)
                            << 56 as ::core::ffi::c_int
                            | (*hb.offset(1 as ::core::ffi::c_int as isize) as uint64_t)
                                << 48 as ::core::ffi::c_int
                            | (*hb.offset(2 as ::core::ffi::c_int as isize) as uint64_t)
                                << 40 as ::core::ffi::c_int
                            | (*hb.offset(3 as ::core::ffi::c_int as isize) as uint64_t)
                                << 32 as ::core::ffi::c_int
                            | (*hb.offset(4 as ::core::ffi::c_int as isize) as uint64_t)
                                << 24 as ::core::ffi::c_int
                            | (*hb.offset(5 as ::core::ffi::c_int as isize) as uint64_t)
                                << 16 as ::core::ffi::c_int
                            | (*hb.offset(6 as ::core::ffi::c_int as isize) as uint64_t)
                                << 8 as ::core::ffi::c_int
                            | *hb.offset(7 as ::core::ffi::c_int as isize) as uint64_t)
                            as intmax_t
                    };
                }
                FILE_LEQUAD => {
                    if nbytes < (offset as intmax_t + off) as uint32_t as size_t
                        || 8 as size_t
                            > nbytes.wrapping_sub((offset as intmax_t + off) as size_t)
                    {
                        return 0 as ::core::ffi::c_int;
                    }
                    off = if php_zend_type_core::value_is_nonzero(sgn) {
                        ((*hb.offset(7 as ::core::ffi::c_int as isize) as uint64_t)
                            << 56 as ::core::ffi::c_int
                            | (*hb.offset(6 as ::core::ffi::c_int as isize) as uint64_t)
                                << 48 as ::core::ffi::c_int
                            | (*hb.offset(5 as ::core::ffi::c_int as isize) as uint64_t)
                                << 40 as ::core::ffi::c_int
                            | (*hb.offset(4 as ::core::ffi::c_int as isize) as uint64_t)
                                << 32 as ::core::ffi::c_int
                            | (*hb.offset(3 as ::core::ffi::c_int as isize) as uint64_t)
                                << 24 as ::core::ffi::c_int
                            | (*hb.offset(2 as ::core::ffi::c_int as isize) as uint64_t)
                                << 16 as ::core::ffi::c_int
                            | (*hb.offset(1 as ::core::ffi::c_int as isize) as uint64_t)
                                << 8 as ::core::ffi::c_int
                            | *hb.offset(0 as ::core::ffi::c_int as isize) as uint64_t)
                            as int64_t as intmax_t
                    } else {
                        ((*hb.offset(7 as ::core::ffi::c_int as isize) as uint64_t)
                            << 56 as ::core::ffi::c_int
                            | (*hb.offset(6 as ::core::ffi::c_int as isize) as uint64_t)
                                << 48 as ::core::ffi::c_int
                            | (*hb.offset(5 as ::core::ffi::c_int as isize) as uint64_t)
                                << 40 as ::core::ffi::c_int
                            | (*hb.offset(4 as ::core::ffi::c_int as isize) as uint64_t)
                                << 32 as ::core::ffi::c_int
                            | (*hb.offset(3 as ::core::ffi::c_int as isize) as uint64_t)
                                << 24 as ::core::ffi::c_int
                            | (*hb.offset(2 as ::core::ffi::c_int as isize) as uint64_t)
                                << 16 as ::core::ffi::c_int
                            | (*hb.offset(1 as ::core::ffi::c_int as isize) as uint64_t)
                                << 8 as ::core::ffi::c_int
                            | *hb.offset(0 as ::core::ffi::c_int as isize) as uint64_t)
                            as intmax_t
                    };
                }
                FILE_OCTAL => {
                    if nbytes < offset as size_t
                        || (*m).vallen as size_t > nbytes.wrapping_sub(offset as size_t)
                    {
                        return 0 as ::core::ffi::c_int;
                    }
                    off = if php_zend_type_core::value_is_nonzero(sgn) {
                        strtoull(
                            &raw mut (*p).s as *mut ::core::ffi::c_char,
                            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                            8 as ::core::ffi::c_int,
                        ) as int64_t as intmax_t
                    } else {
                        strtoull(
                            &raw mut (*p).s as *mut ::core::ffi::c_char,
                            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                            8 as ::core::ffi::c_int,
                        ) as uint64_t as intmax_t
                    };
                }
                _ => {
                    if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                        fprintf(
                            stderr,
                            b"bad op=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                            op,
                        );
                    }
                    return 0 as ::core::ffi::c_int;
                }
            }
            if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                fprintf(
                    stderr,
                    b"indirect offs=%jd\n\0" as *const u8 as *const ::core::ffi::c_char,
                    off,
                );
            }
        }
        in_type = cvt_flip((*m).in_type as ::core::ffi::c_int, flip);
        match in_type {
            FILE_BYTE => {
                if nbytes < offset as size_t
                    || 1 as size_t > nbytes.wrapping_sub(offset as size_t)
                {
                    return 0 as ::core::ffi::c_int;
                }
                if do_ops(
                    ms,
                    m,
                    &raw mut offset,
                    if php_zend_type_core::value_is_nonzero(sgn) {
                        (*p).b as int8_t as intmax_t
                    } else {
                        (*p).b as intmax_t
                    },
                    off,
                ) != 0
                {
                    return 0 as ::core::ffi::c_int;
                }
            }
            FILE_BESHORT => {
                if nbytes < offset as size_t
                    || 2 as size_t > nbytes.wrapping_sub(offset as size_t)
                {
                    return 0 as ::core::ffi::c_int;
                }
                if do_ops(
                    ms,
                    m,
                    &raw mut offset,
                    if php_zend_type_core::value_is_nonzero(sgn) {
                        (((*p).hs[0 as ::core::ffi::c_int as usize] as uint16_t
                            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                            | (*p).hs[1 as ::core::ffi::c_int as usize] as uint16_t
                                as ::core::ffi::c_int) as int16_t as intmax_t
                    } else {
                        (((*p).hs[0 as ::core::ffi::c_int as usize] as uint16_t
                            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                            | (*p).hs[1 as ::core::ffi::c_int as usize] as uint16_t
                                as ::core::ffi::c_int) as uint16_t as intmax_t
                    },
                    off,
                ) != 0
                {
                    return 0 as ::core::ffi::c_int;
                }
            }
            FILE_LESHORT => {
                if nbytes < offset as size_t
                    || 2 as size_t > nbytes.wrapping_sub(offset as size_t)
                {
                    return 0 as ::core::ffi::c_int;
                }
                if do_ops(
                    ms,
                    m,
                    &raw mut offset,
                    if php_zend_type_core::value_is_nonzero(sgn) {
                        (((*p).hs[1 as ::core::ffi::c_int as usize] as uint16_t
                            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                            | (*p).hs[0 as ::core::ffi::c_int as usize] as uint16_t
                                as ::core::ffi::c_int) as int16_t as intmax_t
                    } else {
                        (((*p).hs[1 as ::core::ffi::c_int as usize] as uint16_t
                            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                            | (*p).hs[0 as ::core::ffi::c_int as usize] as uint16_t
                                as ::core::ffi::c_int) as uint16_t as intmax_t
                    },
                    off,
                ) != 0
                {
                    return 0 as ::core::ffi::c_int;
                }
            }
            FILE_SHORT => {
                if nbytes < offset as size_t
                    || 2 as size_t > nbytes.wrapping_sub(offset as size_t)
                {
                    return 0 as ::core::ffi::c_int;
                }
                if do_ops(
                    ms,
                    m,
                    &raw mut offset,
                    if php_zend_type_core::value_is_nonzero(sgn) {
                        (*p).h as int16_t as intmax_t
                    } else {
                        (*p).h as intmax_t
                    },
                    off,
                ) != 0
                {
                    return 0 as ::core::ffi::c_int;
                }
            }
            FILE_BELONG | FILE_BEID3 => {
                if nbytes < offset as size_t
                    || 4 as size_t > nbytes.wrapping_sub(offset as size_t)
                {
                    return 0 as ::core::ffi::c_int;
                }
                lhs = (((*p).hl[0 as ::core::ffi::c_int as usize] as uint32_t)
                    << 24 as ::core::ffi::c_int
                    | ((*p).hl[1 as ::core::ffi::c_int as usize] as uint32_t)
                        << 16 as ::core::ffi::c_int
                    | ((*p).hl[2 as ::core::ffi::c_int as usize] as uint32_t)
                        << 8 as ::core::ffi::c_int
                    | (*p).hl[3 as ::core::ffi::c_int as usize] as uint32_t) as intmax_t;
                if in_type == FILE_BEID3 {
                    lhs = cvt_id3(ms, lhs as uint32_t) as intmax_t;
                }
                if do_ops(
                    ms,
                    m,
                    &raw mut offset,
                    if php_zend_type_core::value_is_nonzero(sgn) {
                        lhs as int32_t as intmax_t
                    } else {
                        lhs as uint32_t as intmax_t
                    },
                    off,
                ) != 0
                {
                    return 0 as ::core::ffi::c_int;
                }
            }
            FILE_LELONG | FILE_LEID3 => {
                if nbytes < offset as size_t
                    || 4 as size_t > nbytes.wrapping_sub(offset as size_t)
                {
                    return 0 as ::core::ffi::c_int;
                }
                lhs = (((*p).hl[3 as ::core::ffi::c_int as usize] as uint32_t)
                    << 24 as ::core::ffi::c_int
                    | ((*p).hl[2 as ::core::ffi::c_int as usize] as uint32_t)
                        << 16 as ::core::ffi::c_int
                    | ((*p).hl[1 as ::core::ffi::c_int as usize] as uint32_t)
                        << 8 as ::core::ffi::c_int
                    | (*p).hl[0 as ::core::ffi::c_int as usize] as uint32_t) as intmax_t;
                if in_type == FILE_LEID3 {
                    lhs = cvt_id3(ms, lhs as uint32_t) as intmax_t;
                }
                if do_ops(
                    ms,
                    m,
                    &raw mut offset,
                    if php_zend_type_core::value_is_nonzero(sgn) {
                        lhs as int32_t as intmax_t
                    } else {
                        lhs as uint32_t as intmax_t
                    },
                    off,
                ) != 0
                {
                    return 0 as ::core::ffi::c_int;
                }
            }
            FILE_MELONG => {
                if nbytes < offset as size_t
                    || 4 as size_t > nbytes.wrapping_sub(offset as size_t)
                {
                    return 0 as ::core::ffi::c_int;
                }
                if do_ops(
                    ms,
                    m,
                    &raw mut offset,
                    if php_zend_type_core::value_is_nonzero(sgn) {
                        (((*p).hl[1 as ::core::ffi::c_int as usize] as uint32_t)
                            << 24 as ::core::ffi::c_int
                            | ((*p).hl[0 as ::core::ffi::c_int as usize] as uint32_t)
                                << 16 as ::core::ffi::c_int
                            | ((*p).hl[3 as ::core::ffi::c_int as usize] as uint32_t)
                                << 8 as ::core::ffi::c_int
                            | (*p).hl[2 as ::core::ffi::c_int as usize] as uint32_t)
                            as int32_t as intmax_t
                    } else {
                        (((*p).hl[1 as ::core::ffi::c_int as usize] as uint32_t)
                            << 24 as ::core::ffi::c_int
                            | ((*p).hl[0 as ::core::ffi::c_int as usize] as uint32_t)
                                << 16 as ::core::ffi::c_int
                            | ((*p).hl[3 as ::core::ffi::c_int as usize] as uint32_t)
                                << 8 as ::core::ffi::c_int
                            | (*p).hl[2 as ::core::ffi::c_int as usize] as uint32_t)
                            as intmax_t
                    },
                    off,
                ) != 0
                {
                    return 0 as ::core::ffi::c_int;
                }
            }
            FILE_LONG => {
                if nbytes < offset as size_t
                    || 4 as size_t > nbytes.wrapping_sub(offset as size_t)
                {
                    return 0 as ::core::ffi::c_int;
                }
                if do_ops(
                    ms,
                    m,
                    &raw mut offset,
                    if php_zend_type_core::value_is_nonzero(sgn) {
                        (*p).l as int32_t as intmax_t
                    } else {
                        (*p).l as intmax_t
                    },
                    off,
                ) != 0
                {
                    return 0 as ::core::ffi::c_int;
                }
            }
            FILE_LEQUAD => {
                if nbytes < offset as size_t
                    || 8 as size_t > nbytes.wrapping_sub(offset as size_t)
                {
                    return 0 as ::core::ffi::c_int;
                }
                if do_ops(
                    ms,
                    m,
                    &raw mut offset,
                    if php_zend_type_core::value_is_nonzero(sgn) {
                        (((*p).hq[7 as ::core::ffi::c_int as usize] as uint64_t)
                            << 56 as ::core::ffi::c_int
                            | ((*p).hq[6 as ::core::ffi::c_int as usize] as uint64_t)
                                << 48 as ::core::ffi::c_int
                            | ((*p).hq[5 as ::core::ffi::c_int as usize] as uint64_t)
                                << 40 as ::core::ffi::c_int
                            | ((*p).hq[4 as ::core::ffi::c_int as usize] as uint64_t)
                                << 32 as ::core::ffi::c_int
                            | ((*p).hq[3 as ::core::ffi::c_int as usize] as uint64_t)
                                << 24 as ::core::ffi::c_int
                            | ((*p).hq[2 as ::core::ffi::c_int as usize] as uint64_t)
                                << 16 as ::core::ffi::c_int
                            | ((*p).hq[1 as ::core::ffi::c_int as usize] as uint64_t)
                                << 8 as ::core::ffi::c_int
                            | (*p).hq[0 as ::core::ffi::c_int as usize] as uint64_t)
                            as int64_t as intmax_t
                    } else {
                        (((*p).hq[7 as ::core::ffi::c_int as usize] as uint64_t)
                            << 56 as ::core::ffi::c_int
                            | ((*p).hq[6 as ::core::ffi::c_int as usize] as uint64_t)
                                << 48 as ::core::ffi::c_int
                            | ((*p).hq[5 as ::core::ffi::c_int as usize] as uint64_t)
                                << 40 as ::core::ffi::c_int
                            | ((*p).hq[4 as ::core::ffi::c_int as usize] as uint64_t)
                                << 32 as ::core::ffi::c_int
                            | ((*p).hq[3 as ::core::ffi::c_int as usize] as uint64_t)
                                << 24 as ::core::ffi::c_int
                            | ((*p).hq[2 as ::core::ffi::c_int as usize] as uint64_t)
                                << 16 as ::core::ffi::c_int
                            | ((*p).hq[1 as ::core::ffi::c_int as usize] as uint64_t)
                                << 8 as ::core::ffi::c_int
                            | (*p).hq[0 as ::core::ffi::c_int as usize] as uint64_t)
                            as intmax_t
                    },
                    off,
                ) != 0
                {
                    return 0 as ::core::ffi::c_int;
                }
            }
            FILE_BEQUAD => {
                if nbytes < offset as size_t
                    || 8 as size_t > nbytes.wrapping_sub(offset as size_t)
                {
                    return 0 as ::core::ffi::c_int;
                }
                if do_ops(
                    ms,
                    m,
                    &raw mut offset,
                    if php_zend_type_core::value_is_nonzero(sgn) {
                        (((*p).hq[0 as ::core::ffi::c_int as usize] as uint64_t)
                            << 56 as ::core::ffi::c_int
                            | ((*p).hq[1 as ::core::ffi::c_int as usize] as uint64_t)
                                << 48 as ::core::ffi::c_int
                            | ((*p).hq[2 as ::core::ffi::c_int as usize] as uint64_t)
                                << 40 as ::core::ffi::c_int
                            | ((*p).hq[3 as ::core::ffi::c_int as usize] as uint64_t)
                                << 32 as ::core::ffi::c_int
                            | ((*p).hq[4 as ::core::ffi::c_int as usize] as uint64_t)
                                << 24 as ::core::ffi::c_int
                            | ((*p).hq[5 as ::core::ffi::c_int as usize] as uint64_t)
                                << 16 as ::core::ffi::c_int
                            | ((*p).hq[6 as ::core::ffi::c_int as usize] as uint64_t)
                                << 8 as ::core::ffi::c_int
                            | (*p).hq[7 as ::core::ffi::c_int as usize] as uint64_t)
                            as int64_t as intmax_t
                    } else {
                        (((*p).hq[0 as ::core::ffi::c_int as usize] as uint64_t)
                            << 56 as ::core::ffi::c_int
                            | ((*p).hq[1 as ::core::ffi::c_int as usize] as uint64_t)
                                << 48 as ::core::ffi::c_int
                            | ((*p).hq[2 as ::core::ffi::c_int as usize] as uint64_t)
                                << 40 as ::core::ffi::c_int
                            | ((*p).hq[3 as ::core::ffi::c_int as usize] as uint64_t)
                                << 32 as ::core::ffi::c_int
                            | ((*p).hq[4 as ::core::ffi::c_int as usize] as uint64_t)
                                << 24 as ::core::ffi::c_int
                            | ((*p).hq[5 as ::core::ffi::c_int as usize] as uint64_t)
                                << 16 as ::core::ffi::c_int
                            | ((*p).hq[6 as ::core::ffi::c_int as usize] as uint64_t)
                                << 8 as ::core::ffi::c_int
                            | (*p).hq[7 as ::core::ffi::c_int as usize] as uint64_t)
                            as intmax_t
                    },
                    off,
                ) != 0
                {
                    return 0 as ::core::ffi::c_int;
                }
            }
            FILE_OCTAL => {
                if nbytes < offset as size_t
                    || (*m).vallen as size_t > nbytes.wrapping_sub(offset as size_t)
                {
                    return 0 as ::core::ffi::c_int;
                }
                if do_ops(
                    ms,
                    m,
                    &raw mut offset,
                    if php_zend_type_core::value_is_nonzero(sgn) {
                        strtoull(
                            &raw mut (*p).s as *mut ::core::ffi::c_char,
                            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                            8 as ::core::ffi::c_int,
                        ) as int64_t as intmax_t
                    } else {
                        strtoull(
                            &raw mut (*p).s as *mut ::core::ffi::c_char,
                            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                            8 as ::core::ffi::c_int,
                        ) as uint64_t as intmax_t
                    },
                    off,
                ) != 0
                {
                    return 0 as ::core::ffi::c_int;
                }
            }
            _ => {
                if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                    fprintf(
                        stderr,
                        b"bad in_type=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        in_type,
                    );
                }
                return 0 as ::core::ffi::c_int;
            }
        }
        if php_zend_type_core::flags_any_set((*m).flag as ::core::ffi::c_int, INDIROFFADD) {
            if cont_level == 0 as ::core::ffi::c_uint {
                if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                    fprintf(
                        stderr,
                        b"indirect *zero* cont_level\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                return 0 as ::core::ffi::c_int;
            }
            offset = offset
                .wrapping_add(
                    (*(*ms)
                        .c
                        .li
                        .offset(
                            cont_level.wrapping_sub(1 as ::core::ffi::c_uint) as isize,
                        ))
                        .off as uint32_t,
                );
            if php_zend_type_core::value_is_zero(offset) {
                if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                    fprintf(
                        stderr,
                        b"indirect *zero* offset\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                return 0 as ::core::ffi::c_int;
            }
            if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                fprintf(
                    stderr,
                    b"indirect +offs=%u\n\0" as *const u8 as *const ::core::ffi::c_char,
                    offset,
                );
            }
        }
        if mcopy(
            ms,
            p,
            (*m).type_0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            s,
            offset,
            nbytes,
            m,
        ) == -(1 as ::core::ffi::c_int)
        {
            return -(1 as ::core::ffi::c_int);
        }
        (*ms).offset = offset;
        if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
            mdebug(
                offset,
                p as uintptr_t as *mut ::core::ffi::c_void as uintptr_t
                    as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<VALUETYPE>() as size_t,
            );
            file_mdump(m);
        }
    }
    match (*m).type_0 as ::core::ffi::c_int {
        FILE_BYTE => {
            if nbytes < offset as size_t
                || 1 as size_t > nbytes.wrapping_sub(offset as size_t)
            {
                return 0 as ::core::ffi::c_int;
            }
        }
        FILE_SHORT | FILE_BESHORT | FILE_LESHORT => {
            if nbytes < offset as size_t
                || 2 as size_t > nbytes.wrapping_sub(offset as size_t)
            {
                return 0 as ::core::ffi::c_int;
            }
        }
        FILE_LONG
        | FILE_BELONG
        | FILE_LELONG
        | FILE_MELONG
        | FILE_DATE
        | FILE_BEDATE
        | FILE_LEDATE
        | FILE_MEDATE
        | FILE_LDATE
        | FILE_BELDATE
        | FILE_LELDATE
        | FILE_MELDATE
        | FILE_FLOAT
        | FILE_BEFLOAT
        | FILE_LEFLOAT => {
            if nbytes < offset as size_t
                || 4 as size_t > nbytes.wrapping_sub(offset as size_t)
            {
                return 0 as ::core::ffi::c_int;
            }
        }
        FILE_DOUBLE | FILE_BEDOUBLE | FILE_LEDOUBLE => {
            if nbytes < offset as size_t
                || 8 as size_t > nbytes.wrapping_sub(offset as size_t)
            {
                return 0 as ::core::ffi::c_int;
            }
        }
        FILE_GUID => {
            if nbytes < offset as size_t
                || 16 as size_t > nbytes.wrapping_sub(offset as size_t)
            {
                return 0 as ::core::ffi::c_int;
            }
        }
        FILE_STRING | FILE_PSTRING | FILE_SEARCH | FILE_OCTAL => {
            if nbytes < offset as size_t
                || (*m).vallen as size_t > nbytes.wrapping_sub(offset as size_t)
            {
                return 0 as ::core::ffi::c_int;
            }
        }
        FILE_REGEX => {
            if nbytes < offset as size_t {
                return 0 as ::core::ffi::c_int;
            }
        }
        FILE_INDIRECT => {
            if php_zend_type_core::flags_any_set((*m)._u._s._flags, INDIRECT_RELATIVE as uint32_t) {
                offset = offset.wrapping_add(o as uint32_t);
            }
            if php_zend_type_core::value_is_zero(offset) {
                return 0 as ::core::ffi::c_int;
            }
            if nbytes < offset as size_t {
                return 0 as ::core::ffi::c_int;
            }
            pb = file_push_buffer(ms);
            if php_zend_type_core::ptr_is_absent(pb.is_null()) {
                return -(1 as ::core::ffi::c_int);
            }
            *indir_count = (*indir_count).wrapping_add(1);
            bb = *b;
            bb.fbuf = s.offset(offset as isize) as *const ::core::ffi::c_void;
            bb.flen = nbytes.wrapping_sub(offset as size_t);
            bb.ebuf = NULL_0;
            bb.elen = 0 as size_t;
            rv = -(1 as ::core::ffi::c_int);
            mlp = (*(*ms).mlist[0 as ::core::ffi::c_int as usize]).next;
            while mlp != (*ms).mlist[0 as ::core::ffi::c_int as usize] {
                rv = match_0(
                    ms,
                    (*mlp).magic,
                    (*mlp).nmagic,
                    &raw mut bb,
                    0 as size_t,
                    BINTEST,
                    text,
                    0 as ::core::ffi::c_int,
                    indir_count,
                    name_count,
                    printed_something,
                    need_separator,
                    firstline,
                    ::core::ptr::null_mut::<::core::ffi::c_int>(),
                    ::core::ptr::null_mut::<::core::ffi::c_int>(),
                );
                if rv != 0 as ::core::ffi::c_int {
                    break;
                }
                mlp = (*mlp).next;
            }
            buffer_fini(&raw mut bb);
            if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                fprintf(
                    stderr,
                    b"indirect @offs=%u[%d]\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    offset,
                    rv,
                );
            }
            rbuf = file_pop_buffer(ms, pb);
            if php_zend_type_core::ptr_is_absent(rbuf.is_null()) && php_zend_type_core::flags_any_set((*ms).event_flags, EVENT_HAD_ERR) {
                return -(1 as ::core::ffi::c_int);
            }
            if rv == 1 as ::core::ffi::c_int {
                if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_NODESC)
                    && file_printf(
                        ms,
                        &raw mut (*m).desc as *mut ::core::ffi::c_char,
                        offset,
                    ) == -(1 as ::core::ffi::c_int)
                {
                    if php_zend_type_core::ptr_is_present(rbuf.is_null()) {
                        _efree(rbuf as *mut ::core::ffi::c_void);
                    }
                    return -(1 as ::core::ffi::c_int);
                }
                if file_printf(
                    ms,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    rbuf,
                ) == -(1 as ::core::ffi::c_int)
                {
                    if php_zend_type_core::ptr_is_present(rbuf.is_null()) {
                        _efree(rbuf as *mut ::core::ffi::c_void);
                    }
                    return -(1 as ::core::ffi::c_int);
                }
            }
            if php_zend_type_core::ptr_is_present(rbuf.is_null()) {
                _efree(rbuf as *mut ::core::ffi::c_void);
            }
            return rv;
        }
        FILE_USE => {
            if nbytes < offset as size_t {
                return 0 as ::core::ffi::c_int;
            }
            rbuf = &raw mut (*m).value.s as *mut ::core::ffi::c_char;
            if *rbuf as ::core::ffi::c_int == '^' as i32 {
                rbuf = rbuf.offset(1);
                flip = (php_zend_type_core::value_is_zero(flip)) as ::core::ffi::c_int;
            }
            if file_magicfind(ms, rbuf, &raw mut ml) == -(1 as ::core::ffi::c_int) {
                file_error(
                    ms,
                    0 as ::core::ffi::c_int,
                    b"cannot find entry `%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    rbuf,
                );
                return -(1 as ::core::ffi::c_int);
            }
            if save_cont(ms, &raw mut c) == -(1 as ::core::ffi::c_int) {
                file_error(
                    ms,
                    *__errno_location(),
                    b"can't allocate continuation\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            oneed_separator = *need_separator;
            if php_zend_type_core::flags_any_set((*m).flag as ::core::ffi::c_int, NOSPACE) {
                *need_separator = 0 as ::core::ffi::c_int;
            }
            nfound_match = 0 as ::core::ffi::c_int;
            *name_count = (*name_count).wrapping_add(1);
            eoffset = (*ms).eoffset;
            rv = match_0(
                ms,
                ml.magic,
                ml.nmagic,
                b,
                (offset as size_t).wrapping_add(o),
                mode,
                text,
                flip,
                indir_count,
                name_count,
                printed_something,
                need_separator,
                firstline,
                returnval,
                &raw mut nfound_match,
            );
            (*ms).ms_value.q = nfound_match as uint64_t;
            *name_count = (*name_count).wrapping_sub(1);
            *found_match |= nfound_match;
            restore_cont(ms, &raw mut c);
            if rv != 1 as ::core::ffi::c_int {
                *need_separator = oneed_separator;
            }
            (*ms).offset = offset;
            (*ms).eoffset = eoffset;
            return (php_zend_type_core::value_is_nonzero(rv) || *found_match != 0) as ::core::ffi::c_int;
        }
        FILE_NAME => {
            if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_NODESC) {
                return 1 as ::core::ffi::c_int;
            }
            if file_printf(
                ms,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*m).desc as *mut ::core::ffi::c_char,
            ) == -(1 as ::core::ffi::c_int)
            {
                return -(1 as ::core::ffi::c_int);
            }
            return 1 as ::core::ffi::c_int;
        }
        FILE_DER | FILE_DEFAULT | FILE_CLEAR | _ => {}
    }
    if mconvert(ms, m, flip) == 0 {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn file_strncmp(
    mut s1: *const ::core::ffi::c_char,
    mut s2: *const ::core::ffi::c_char,
    mut len: size_t,
    mut maxlen: size_t,
    mut flags: uint32_t,
) -> uint64_t {
    let mut a: *const ::core::ffi::c_uchar = s1 as uintptr_t
        as *const ::core::ffi::c_uchar;
    let mut b: *const ::core::ffi::c_uchar = s2 as uintptr_t
        as *const ::core::ffi::c_uchar;
    let mut ws: uint32_t = flags
        & (STRING_COMPACT_WHITESPACE | STRING_COMPACT_OPTIONAL_WHITESPACE) as uint32_t;
    let mut eb: *const ::core::ffi::c_uchar = b
        .offset((if php_zend_type_core::value_is_nonzero(ws) { maxlen } else { len }) as isize);
    let mut v: uint64_t = 0;
    v = 0 as uint64_t;
    len = len.wrapping_add(1);
    if 0 as ::core::ffi::c_long == flags as ::core::ffi::c_long {
        loop {
            len = len.wrapping_sub(1);
            if !(php_zend_type_core::value_is_positive(len)) {
                break;
            }
            let fresh0 = b;
            b = b.offset(1);
            let fresh1 = a;
            a = a.offset(1);
            v = (*fresh0 as ::core::ffi::c_int - *fresh1 as ::core::ffi::c_int)
                as uint64_t;
            if v != '\0' as i32 as uint64_t {
                break;
            }
        }
    } else {
        loop {
            len = len.wrapping_sub(1);
            if !(php_zend_type_core::value_is_positive(len)) {
                break;
            }
            if b >= eb {
                v = 1 as uint64_t;
                break;
            } else if php_zend_type_core::flags_any_set(flags, STRING_IGNORE_LOWERCASE as uint32_t)
                && *(*__ctype_b_loc()).offset(*a as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISlower as ::core::ffi::c_int as ::core::ffi::c_ushort
                        as ::core::ffi::c_int != 0
            {
                let fresh5 = a;
                a = a.offset(1);
                v = (({
                    let mut __res: ::core::ffi::c_int = 0;
                    if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize
                        > 1 as usize
                    {
                        if 0 != 0 {
                            let fresh2 = b;
                            b = b.offset(1);
                            let mut __c: ::core::ffi::c_int = *fresh2
                                as ::core::ffi::c_int;
                            __res = (if __c < -(128 as ::core::ffi::c_int)
                                || __c > 255 as ::core::ffi::c_int
                            {
                                __c as __int32_t
                            } else {
                                *(*__ctype_tolower_loc()).offset(__c as isize)
                            }) as ::core::ffi::c_int;
                        } else {
                            let fresh3 = b;
                            b = b.offset(1);
                            __res = tolower(*fresh3 as ::core::ffi::c_int);
                        }
                    } else {
                        let fresh4 = b;
                        b = b.offset(1);
                        __res = *(*__ctype_tolower_loc())
                            .offset(*fresh4 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int;
                    }
                    __res
                }) - *fresh5 as ::core::ffi::c_int) as uint64_t;
                if v != '\0' as i32 as uint64_t {
                    break;
                }
            } else if php_zend_type_core::flags_any_set(flags, STRING_IGNORE_UPPERCASE as uint32_t)
                && *(*__ctype_b_loc()).offset(*a as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISupper as ::core::ffi::c_int as ::core::ffi::c_ushort
                        as ::core::ffi::c_int != 0
            {
                let fresh9 = a;
                a = a.offset(1);
                v = (({
                    let mut __res: ::core::ffi::c_int = 0;
                    if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize
                        > 1 as usize
                    {
                        if 0 != 0 {
                            let fresh6 = b;
                            b = b.offset(1);
                            let mut __c: ::core::ffi::c_int = *fresh6
                                as ::core::ffi::c_int;
                            __res = (if __c < -(128 as ::core::ffi::c_int)
                                || __c > 255 as ::core::ffi::c_int
                            {
                                __c as __int32_t
                            } else {
                                *(*__ctype_toupper_loc()).offset(__c as isize)
                            }) as ::core::ffi::c_int;
                        } else {
                            let fresh7 = b;
                            b = b.offset(1);
                            __res = toupper(*fresh7 as ::core::ffi::c_int);
                        }
                    } else {
                        let fresh8 = b;
                        b = b.offset(1);
                        __res = *(*__ctype_toupper_loc())
                            .offset(*fresh8 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int;
                    }
                    __res
                }) - *fresh9 as ::core::ffi::c_int) as uint64_t;
                if v != '\0' as i32 as uint64_t {
                    break;
                }
            } else if php_zend_type_core::flags_any_set(flags, STRING_COMPACT_WHITESPACE as uint32_t)
                && *(*__ctype_b_loc()).offset(*a as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                        as ::core::ffi::c_int != 0
            {
                let mut _i: uint32_t = 0 as uint32_t;
                a = a.offset(1);
                let fresh10 = b;
                b = b.offset(1);
                if *(*__ctype_b_loc()).offset(*fresh10 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                        as ::core::ffi::c_int != 0
                {
                    if *(*__ctype_b_loc()).offset(*a as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int
                        & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int == 0
                    {
                        loop {
                            let fresh11 = _i;
                            _i = _i.wrapping_add(1);
                            if !((fresh11 < 2048 as uint32_t) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0 && b < eb
                                && *(*__ctype_b_loc())
                                    .offset(*b as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_int
                                    & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                                        as ::core::ffi::c_int != 0)
                            {
                                break;
                            }
                            b = b.offset(1);
                        }
                    }
                } else {
                    v = 1 as uint64_t;
                    break;
                }
            } else if php_zend_type_core::flags_any_set(flags, STRING_COMPACT_OPTIONAL_WHITESPACE as uint32_t)
                && *(*__ctype_b_loc()).offset(*a as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                        as ::core::ffi::c_int != 0
            {
                a = a.offset(1);
                while b < eb
                    && *(*__ctype_b_loc()).offset(*b as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int
                        & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int != 0
                {
                    b = b.offset(1);
                }
            } else {
                let fresh12 = b;
                b = b.offset(1);
                let fresh13 = a;
                a = a.offset(1);
                v = (*fresh12 as ::core::ffi::c_int - *fresh13 as ::core::ffi::c_int)
                    as uint64_t;
                if v != '\0' as i32 as uint64_t {
                    break;
                }
            }
        }
        if php_zend_type_core::value_is_zero(len) && php_zend_type_core::value_is_zero(v)
            && php_zend_type_core::flags_any_set(flags, STRING_FULL_WORD as uint32_t)
        {
            if php_zend_type_core::value_is_nonzero(*b as ::core::ffi::c_int)
                && *(*__ctype_b_loc()).offset(*b as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                        as ::core::ffi::c_int == 0
            {
                v = 1 as uint64_t;
            }
        }
    }
    return v;
}
unsafe extern "C" fn file_strncmp16(
    mut a: *const ::core::ffi::c_char,
    mut b: *const ::core::ffi::c_char,
    mut len: size_t,
    mut maxlen: size_t,
    mut flags: uint32_t,
) -> uint64_t {
    flags = 0 as uint32_t;
    return file_strncmp(a, b, len, maxlen, flags);
}
unsafe extern "C" fn magiccheck(
    mut ms: *mut magic_set,
    mut m: *mut magic,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut l: uint64_t = (*m).value.q;
    let mut v: uint64_t = 0;
    let mut fl: ::core::ffi::c_float = 0.;
    let mut fv: ::core::ffi::c_float = 0.;
    let mut dl: ::core::ffi::c_double = 0.;
    let mut dv: ::core::ffi::c_double = 0.;
    let mut matched: ::core::ffi::c_int = 0;
    let mut p: *mut VALUETYPE = &raw mut (*ms).ms_value;
    match (*m).type_0 as ::core::ffi::c_int {
        FILE_BYTE => {
            v = (*p).b as uint64_t;
        }
        FILE_SHORT
        | FILE_BESHORT
        | FILE_LESHORT
        | FILE_MSDOSDATE
        | FILE_LEMSDOSDATE
        | FILE_BEMSDOSDATE
        | FILE_MSDOSTIME
        | FILE_LEMSDOSTIME
        | FILE_BEMSDOSTIME => {
            v = (*p).h as uint64_t;
        }
        FILE_LONG
        | FILE_BELONG
        | FILE_LELONG
        | FILE_MELONG
        | FILE_DATE
        | FILE_BEDATE
        | FILE_LEDATE
        | FILE_MEDATE
        | FILE_LDATE
        | FILE_BELDATE
        | FILE_LELDATE
        | FILE_MELDATE => {
            v = (*p).l as uint64_t;
        }
        FILE_QUAD
        | FILE_LEQUAD
        | FILE_BEQUAD
        | FILE_QDATE
        | FILE_BEQDATE
        | FILE_LEQDATE
        | FILE_QLDATE
        | FILE_BEQLDATE
        | FILE_LEQLDATE
        | FILE_QWDATE
        | FILE_BEQWDATE
        | FILE_LEQWDATE
        | FILE_OFFSET => {
            v = (*p).q;
        }
        FILE_FLOAT | FILE_BEFLOAT | FILE_LEFLOAT => {
            fl = (*m).value.f;
            fv = (*p).f;
            match (*m).reln as ::core::ffi::c_int {
                120 => {
                    matched = 1 as ::core::ffi::c_int;
                }
                33 => {
                    matched = if fl.is_nan() as i32 != 0 || php_zend_type_core::value_is_nonzero(fv.is_nan() as i32) {
                        1 as ::core::ffi::c_int
                    } else {
                        (fv != fl) as ::core::ffi::c_int
                    };
                }
                61 => {
                    matched = if fl.is_nan() as i32 != 0 || php_zend_type_core::value_is_nonzero(fv.is_nan() as i32) {
                        0 as ::core::ffi::c_int
                    } else {
                        (fv == fl) as ::core::ffi::c_int
                    };
                }
                62 => {
                    matched = (fv > fl) as ::core::ffi::c_int;
                }
                60 => {
                    matched = (fv < fl) as ::core::ffi::c_int;
                }
                _ => {
                    file_magerror(
                        ms,
                        b"cannot happen with float: invalid relation `%c'\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*m).reln as ::core::ffi::c_int,
                    );
                    return -(1 as ::core::ffi::c_int);
                }
            }
            return matched;
        }
        FILE_DOUBLE | FILE_BEDOUBLE | FILE_LEDOUBLE => {
            dl = (*m).value.d;
            dv = (*p).d;
            match (*m).reln as ::core::ffi::c_int {
                120 => {
                    matched = 1 as ::core::ffi::c_int;
                }
                33 => {
                    matched = if dv.is_nan() as i32 != 0 || php_zend_type_core::value_is_nonzero(dl.is_nan() as i32) {
                        1 as ::core::ffi::c_int
                    } else {
                        (dv != dl) as ::core::ffi::c_int
                    };
                }
                61 => {
                    matched = if dv.is_nan() as i32 != 0 || php_zend_type_core::value_is_nonzero(dl.is_nan() as i32) {
                        0 as ::core::ffi::c_int
                    } else {
                        (dv == dl) as ::core::ffi::c_int
                    };
                }
                62 => {
                    matched = (dv > dl) as ::core::ffi::c_int;
                }
                60 => {
                    matched = (dv < dl) as ::core::ffi::c_int;
                }
                _ => {
                    file_magerror(
                        ms,
                        b"cannot happen with double: invalid relation `%c'\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*m).reln as ::core::ffi::c_int,
                    );
                    return -(1 as ::core::ffi::c_int);
                }
            }
            return matched;
        }
        FILE_DEFAULT | FILE_CLEAR => {
            l = 0 as uint64_t;
            v = 0 as uint64_t;
        }
        FILE_STRING | FILE_PSTRING | FILE_OCTAL => {
            l = 0 as uint64_t;
            v = file_strncmp(
                &raw mut (*m).value.s as *mut ::core::ffi::c_char,
                &raw mut (*p).s as *mut ::core::ffi::c_char,
                (*m).vallen as size_t,
                ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as size_t,
                (*m)._u._s._flags,
            );
        }
        FILE_BESTRING16 | FILE_LESTRING16 => {
            l = 0 as uint64_t;
            v = file_strncmp16(
                &raw mut (*m).value.s as *mut ::core::ffi::c_char,
                &raw mut (*p).s as *mut ::core::ffi::c_char,
                (*m).vallen as size_t,
                ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as size_t,
                (*m)._u._s._flags,
            );
        }
        FILE_SEARCH => {
            let mut slen: size_t = 0;
            let mut idx: size_t = 0;
            if php_zend_type_core::ptr_is_absent((*ms).search.s.is_null()) {
                return 0 as ::core::ffi::c_int;
            }
            slen = (if ((*m).vallen as usize)
                < ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as usize
            {
                (*m).vallen as usize
            } else {
                ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as usize
            }) as size_t;
            l = 0 as uint64_t;
            v = 0 as uint64_t;
            if php_zend_type_core::value_is_positive(slen) && php_zend_type_core::value_is_zero((*m)._u._s._flags) {
                let mut found: *const ::core::ffi::c_char = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                idx = ((*m)._u._s._count as size_t).wrapping_add(slen);
                if php_zend_type_core::value_is_zero((*m)._u._s._count) || (*ms).search.s_len < idx {
                    idx = (*ms).search.s_len;
                }
                found = zend_memnstr(
                    (*ms).search.s,
                    &raw mut (*m).value.s as *mut ::core::ffi::c_char,
                    slen,
                    (*ms).search.s.offset(idx as isize),
                );
                if php_zend_type_core::ptr_is_absent(found.is_null()) {
                    v = 1 as uint64_t;
                } else {
                    idx = found.offset_from((*ms).search.s) as ::core::ffi::c_long
                        as size_t;
                    (*ms).search.offset = (*ms).search.offset.wrapping_add(idx);
                    (*ms).search.rm_len = (*ms).search.s_len.wrapping_sub(idx);
                }
            } else {
                idx = 0 as size_t;
                while php_zend_type_core::value_is_zero((*m)._u._s._count)
                    || idx < (*m)._u._s._count as size_t
                {
                    if slen.wrapping_add(idx) > (*ms).search.s_len {
                        v = 1 as uint64_t;
                        break;
                    } else {
                        v = file_strncmp(
                            &raw mut (*m).value.s as *mut ::core::ffi::c_char,
                            (*ms).search.s.offset(idx as isize),
                            slen,
                            (*ms).search.s_len.wrapping_sub(idx),
                            (*m)._u._s._flags,
                        );
                        if php_zend_type_core::value_is_zero(v) {
                            (*ms).search.offset = (*ms).search.offset.wrapping_add(idx);
                            (*ms).search.rm_len = (*ms).search.s_len.wrapping_sub(idx);
                            break;
                        } else {
                            idx = idx.wrapping_add(1);
                        }
                    }
                }
            }
        }
        FILE_REGEX => {
            let mut pattern: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut options: uint32_t = 0 as uint32_t;
            let mut pce: *mut pcre_cache_entry = ::core::ptr::null_mut::<
                pcre_cache_entry,
            >();
            options = (options as ::core::ffi::c_uint | PCRE2_MULTILINE) as uint32_t;
            if php_zend_type_core::flags_any_set((*m)._u._s._flags, STRING_IGNORE_CASE as uint32_t) {
                options = (options as ::core::ffi::c_uint | PCRE2_CASELESS) as uint32_t;
            }
            pattern = convert_libmagic_pattern(
                &raw mut (*m).value.s as *mut ::core::ffi::c_char,
                (*m).vallen as size_t,
                options,
            );
            v = 0 as uint64_t;
            l = v;
            pce = pcre_get_compiled_regex_cache(pattern);
            if php_zend_type_core::ptr_is_absent(pce.is_null()) {
                zend_string_release(pattern as *mut zend_string);
                return -(1 as ::core::ffi::c_int);
            } else {
                let mut retval: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut subpats: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut haystack: *mut zend_string = ::core::ptr::null_mut::<
                    zend_string,
                >();
                retval.u1.type_info = IS_NULL as uint32_t;
                subpats.u1.type_info = IS_NULL as uint32_t;
                haystack = zend_string_init(
                    (*ms).search.s,
                    (*ms).search.s_len,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                php_pcre_match_impl(
                    pce,
                    haystack,
                    &raw mut retval,
                    &raw mut subpats,
                    0 as ::core::ffi::c_int != 0,
                    PREG_OFFSET_CAPTURE as zend_long,
                    0 as zend_off_t,
                );
                zend_string_release(haystack as *mut zend_string);
                if php_zend_type_core::value_is_negative(retval.value.lval) {
                    zval_ptr_dtor(&raw mut subpats);
                    zend_string_release(pattern as *mut zend_string);
                    return -(1 as ::core::ffi::c_int);
                } else {
                    if php_zend_type_core::value_is_positive(retval.value.lval)
                        && zval_get_type(&raw mut subpats) as ::core::ffi::c_int
                            == IS_ARRAY
                    {
                        let mut pzval: *mut zval = ::core::ptr::null_mut::<zval>();
                        let mut ht: *mut HashTable = subpats.value.arr as *mut HashTable;
                        pzval = zend_hash_index_find(ht, 0 as zend_ulong) as *mut zval;
                        if php_zend_type_core::ptr_is_present(pzval.is_null())
                            && zval_get_type(pzval) as ::core::ffi::c_int == IS_ARRAY
                        {
                            let mut match_1: *mut zval = ::core::ptr::null_mut::<zval>();
                            let mut offset: *mut zval = ::core::ptr::null_mut::<zval>();
                            match_1 = zend_hash_index_find(
                                (*pzval).value.arr,
                                0 as zend_ulong,
                            ) as *mut zval;
                            if php_zend_type_core::ptr_is_present(match_1.is_null())
                                && {
                                    offset = zend_hash_index_find(
                                        (*pzval).value.arr,
                                        1 as zend_ulong,
                                    ) as *mut zval;
                                    php_zend_type_core::ptr_is_present(offset.is_null())
                                }
                            {
                                if zval_get_type(match_1) as ::core::ffi::c_int != IS_STRING
                                    && zval_get_type(offset) as ::core::ffi::c_int != IS_LONG
                                {
                                    current_block = 12322267324376822526;
                                } else {
                                    (*ms).search.s = (*ms)
                                        .search
                                        .s
                                        .offset((*offset).value.lval as isize);
                                    (*ms).search.offset = (*ms)
                                        .search
                                        .offset
                                        .wrapping_add((*offset).value.lval as size_t);
                                    (*ms).search.rm_len = (*(*match_1).value.str_0).len;
                                    v = 0 as uint64_t;
                                    current_block = 4751196792806374320;
                                }
                            } else {
                                current_block = 12322267324376822526;
                            }
                        } else {
                            current_block = 12322267324376822526;
                        }
                        match current_block {
                            4751196792806374320 => {}
                            _ => {
                                zval_ptr_dtor(&raw mut subpats);
                                zend_string_release(pattern as *mut zend_string);
                                return -(1 as ::core::ffi::c_int);
                            }
                        }
                    } else {
                        v = 1 as uint64_t;
                    }
                    zval_ptr_dtor(&raw mut subpats);
                    zend_string_release(pattern as *mut zend_string);
                }
            }
        }
        FILE_USE => return (php_zend_type_core::value_is_nonzero((*ms).ms_value.q)) as ::core::ffi::c_int,
        FILE_NAME | FILE_INDIRECT => return 1 as ::core::ffi::c_int,
        FILE_DER => {
            matched = der_cmp(ms, m);
            if matched == -(1 as ::core::ffi::c_int) {
                if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                    fprintf(
                        stderr,
                        b"EOF comparing DER entries\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                return 0 as ::core::ffi::c_int;
            }
            return matched;
        }
        FILE_GUID => {
            l = 0 as uint64_t;
            v = memcmp(
                &raw mut (*m).value.guid as *mut uint64_t as *const ::core::ffi::c_void,
                &raw mut (*p).guid as *mut uint64_t as *const ::core::ffi::c_void,
                ::core::mem::size_of::<[uint64_t; 2]>() as size_t,
            ) as uint64_t;
        }
        _ => {
            file_magerror(
                ms,
                b"invalid type %d in magiccheck()\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*m).type_0 as ::core::ffi::c_int,
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    v = file_signextend(ms, m, v);
    match (*m).reln as ::core::ffi::c_int {
        120 => {
            if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                fprintf(
                    stderr,
                    b"%llu == *any* = 1\0" as *const u8 as *const ::core::ffi::c_char,
                    v as ::core::ffi::c_ulonglong,
                );
            }
            matched = 1 as ::core::ffi::c_int;
        }
        33 => {
            matched = (v != l) as ::core::ffi::c_int;
            if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                fprintf(
                    stderr,
                    b"%llu != %llu = %d\0" as *const u8 as *const ::core::ffi::c_char,
                    v as ::core::ffi::c_ulonglong,
                    l as ::core::ffi::c_ulonglong,
                    matched,
                );
            }
        }
        61 => {
            matched = (v == l) as ::core::ffi::c_int;
            if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                fprintf(
                    stderr,
                    b"%llu == %llu = %d\0" as *const u8 as *const ::core::ffi::c_char,
                    v as ::core::ffi::c_ulonglong,
                    l as ::core::ffi::c_ulonglong,
                    matched,
                );
            }
        }
        62 => {
            if php_zend_type_core::flags_any_set((*m).flag as ::core::ffi::c_int, UNSIGNED) {
                matched = (v > l) as ::core::ffi::c_int;
                if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                    fprintf(
                        stderr,
                        b"%llu > %llu = %d\0" as *const u8 as *const ::core::ffi::c_char,
                        v as ::core::ffi::c_ulonglong,
                        l as ::core::ffi::c_ulonglong,
                        matched,
                    );
                }
            } else {
                matched = (v as int64_t > l as int64_t) as ::core::ffi::c_int;
                if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                    fprintf(
                        stderr,
                        b"%lld > %lld = %d\0" as *const u8 as *const ::core::ffi::c_char,
                        v as ::core::ffi::c_longlong,
                        l as ::core::ffi::c_longlong,
                        matched,
                    );
                }
            }
        }
        60 => {
            if php_zend_type_core::flags_any_set((*m).flag as ::core::ffi::c_int, UNSIGNED) {
                matched = (v < l) as ::core::ffi::c_int;
                if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                    fprintf(
                        stderr,
                        b"%llu < %llu = %d\0" as *const u8 as *const ::core::ffi::c_char,
                        v as ::core::ffi::c_ulonglong,
                        l as ::core::ffi::c_ulonglong,
                        matched,
                    );
                }
            } else {
                matched = ((v as int64_t) < l as int64_t) as ::core::ffi::c_int;
                if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                    fprintf(
                        stderr,
                        b"%lld < %lld = %d\0" as *const u8 as *const ::core::ffi::c_char,
                        v as ::core::ffi::c_longlong,
                        l as ::core::ffi::c_longlong,
                        matched,
                    );
                }
            }
        }
        38 => {
            matched = (v & l == l) as ::core::ffi::c_int;
            if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                fprintf(
                    stderr,
                    b"((%llx & %llx) == %llx) = %d\0" as *const u8
                        as *const ::core::ffi::c_char,
                    v as ::core::ffi::c_ulonglong,
                    l as ::core::ffi::c_ulonglong,
                    l as ::core::ffi::c_ulonglong,
                    matched,
                );
            }
        }
        94 => {
            matched = (v & l != l) as ::core::ffi::c_int;
            if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                fprintf(
                    stderr,
                    b"((%llx & %llx) != %llx) = %d\0" as *const u8
                        as *const ::core::ffi::c_char,
                    v as ::core::ffi::c_ulonglong,
                    l as ::core::ffi::c_ulonglong,
                    l as ::core::ffi::c_ulonglong,
                    matched,
                );
            }
        }
        _ => {
            file_magerror(
                ms,
                b"cannot happen: invalid relation `%c'\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*m).reln as ::core::ffi::c_int,
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
        fprintf(
            stderr,
            b" strength=%zu\n\0" as *const u8 as *const ::core::ffi::c_char,
            file_magic_strength(m, 1 as size_t),
        );
    }
    return matched;
}
unsafe extern "C" fn handle_annotation(
    mut ms: *mut magic_set,
    mut m: *mut magic,
    mut firstline: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_APPLE)
        && php_zend_type_core::value_is_nonzero((*m).apple[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
    {
        if print_sep(ms, firstline) == -(1 as ::core::ffi::c_int) {
            return -(1 as ::core::ffi::c_int);
        }
        if file_printf(
            ms,
            b"%.8s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*m).apple as *mut ::core::ffi::c_char,
        ) == -(1 as ::core::ffi::c_int)
        {
            return -(1 as ::core::ffi::c_int);
        }
        return 1 as ::core::ffi::c_int;
    }
    if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_EXTENSION)
        && php_zend_type_core::value_is_nonzero((*m).ext[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
    {
        if print_sep(ms, firstline) == -(1 as ::core::ffi::c_int) {
            return -(1 as ::core::ffi::c_int);
        }
        if file_printf(
            ms,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*m).ext as *mut ::core::ffi::c_char,
        ) == -(1 as ::core::ffi::c_int)
        {
            return -(1 as ::core::ffi::c_int);
        }
        return 1 as ::core::ffi::c_int;
    }
    if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_MIME_TYPE)
        && php_zend_type_core::value_is_nonzero((*m).mimetype[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
    {
        let mut buf: [::core::ffi::c_char; 1024] = [0; 1024];
        let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        if print_sep(ms, firstline) == -(1 as ::core::ffi::c_int) {
            return -(1 as ::core::ffi::c_int);
        }
        if varexpand(
            ms,
            &raw mut buf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
            &raw mut (*m).mimetype as *mut ::core::ffi::c_char,
        ) == -(1 as ::core::ffi::c_int)
        {
            p = &raw mut (*m).mimetype as *mut ::core::ffi::c_char;
        } else {
            p = &raw mut buf as *mut ::core::ffi::c_char;
        }
        if file_printf(ms, b"%s\0" as *const u8 as *const ::core::ffi::c_char, p)
            == -(1 as ::core::ffi::c_int)
        {
            return -(1 as ::core::ffi::c_int);
        }
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn print_sep(
    mut ms: *mut magic_set,
    mut firstline: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(firstline) {
        return 0 as ::core::ffi::c_int;
    }
    return file_separator(ms);
}
pub const MAGIC_DEBUG: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const MAGIC_MIME_TYPE: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const MAGIC_CONTINUE: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const MAGIC_MIME_ENCODING: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
pub const MAGIC_MIME: ::core::ffi::c_int = MAGIC_MIME_TYPE | MAGIC_MIME_ENCODING;
pub const MAGIC_APPLE: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
pub const MAGIC_EXTENSION: ::core::ffi::c_int = 0x1000000 as ::core::ffi::c_int;
pub const MAGIC_NODESC: ::core::ffi::c_int = MAGIC_EXTENSION | MAGIC_MIME | MAGIC_APPLE;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MIN: ::core::ffi::c_int = -__INT_MAX__ - 1 as ::core::ffi::c_int;
pub const UINT_MAX: ::core::ffi::c_uint = (__INT_MAX__ as ::core::ffi::c_uint)
    .wrapping_mul(2 as ::core::ffi::c_uint)
    .wrapping_add(1 as ::core::ffi::c_uint);
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
