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
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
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
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn sscanf(
        __s: *const ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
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
    fn add_assoc_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
    fn add_assoc_stringl_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
        length: size_t,
    );
    fn add_index_long(arg: *mut zval, index: zend_ulong, n: zend_long);
    fn add_index_string(arg: *mut zval, index: zend_ulong, str: *const ::core::ffi::c_char);
    fn zend_try_assign_typed_ref_arr(
        ref_0: *mut zend_reference,
        arr: *mut zend_array,
    ) -> zend_result;
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_value_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
    fn zend_parse_arg_bool_slow(arg: *const zval, dest: *mut bool, arg_num: uint32_t) -> bool;
    fn zend_parse_arg_long_slow(arg: *const zval, dest: *mut zend_long, arg_num: uint32_t) -> bool;
    fn zend_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_bool_slow(arg: *const zval, dest: *mut bool, arg_num: uint32_t) -> bool;
    fn zend_flf_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_long_slow(
        arg: *const zval,
        dest: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _erealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_index_add(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_del(ht: *mut HashTable, h: zend_ulong) -> zend_result;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zval_ptr_safe_dtor(zval_ptr: *mut zval);
    fn __errno_location() -> *mut ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn zend_get_constant_str(name: *const ::core::ffi::c_char, name_len: size_t) -> *mut zval;
    fn zend_register_long_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        lval: zend_long,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_seek(
        stream: *mut php_stream,
        offset: zend_off_t,
        whence: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_read(
        stream: *mut php_stream,
        buf: *mut ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
    fn _php_stream_eof(stream: *mut php_stream) -> bool;
    fn _php_stream_getc(stream: *mut php_stream) -> ::core::ffi::c_int;
    fn _php_stream_get_line(
        stream: *mut php_stream,
        buf: *mut ::core::ffi::c_char,
        maxlen: size_t,
        returned_len: *mut size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn _php_stream_memory_open(mode: ::core::ffi::c_int, buf: *mut zend_string) -> *mut php_stream;
    fn AvifInfoIdentifyStream(
        stream: *mut ::core::ffi::c_void,
        read: read_stream_t,
        skip: skip_stream_t,
    ) -> AvifInfoStatus;
    fn AvifInfoGetFeaturesStream(
        stream: *mut ::core::ffi::c_void,
        read: read_stream_t,
        skip: skip_stream_t,
        features: *mut AvifInfoFeatures,
    ) -> AvifInfoStatus;
    static mut basic_functions_module: zend_module_entry;
    fn _safe_ferealloc(ptr: *mut ::core::ffi::c_void, nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_erealloc(ptr: *mut ::core::ffi::c_void, nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _php_stream_copy_to_mem(src: *mut php_stream, maxlen: size_t, persistent: bool) -> *mut zend_string;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn uncompress(
        dest: *mut ::core::ffi::c_uchar,
        destLen: *mut ::core::ffi::c_ulong,
        source: *const ::core::ffi::c_uchar,
        sourceLen: ::core::ffi::c_ulong,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const IS_STR_INTERNED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const Z_OK: ::core::ffi::c_int = 0;
pub const Z_MEM_ERROR: ::core::ffi::c_int = -4;
pub const Z_BUF_ERROR: ::core::ffi::c_int = -5;
pub const ULONG_MAX: ::core::ffi::c_ulong = ::core::ffi::c_ulong::MAX;
pub type Bytef = ::core::ffi::c_uchar;
pub type uLong = ::core::ffi::c_ulong;
pub type uLongf = ::core::ffi::c_ulong;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_constant {
    pub value: zval,
    pub name: *mut zend_string,
    pub filename: *mut zend_string,
    pub attributes: *mut HashTable,
}
pub type zend_constant = _zend_constant;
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
pub type AvifInfoStatus = ::core::ffi::c_uint;
pub const kAvifInfoInvalidFile: AvifInfoStatus = 3;
pub const kAvifInfoTooComplex: AvifInfoStatus = 2;
pub const kAvifInfoNotEnoughData: AvifInfoStatus = 1;
pub const kAvifInfoOk: AvifInfoStatus = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct AvifInfoFeatures {
    pub width: uint32_t,
    pub height: uint32_t,
    pub bit_depth: uint32_t,
    pub num_channels: uint32_t,
    pub has_gainmap: uint8_t,
    pub gainmap_item_id: uint8_t,
    pub primary_item_id_location: uint64_t,
    pub primary_item_id_bytes: uint8_t,
}
pub type read_stream_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t) -> *const uint8_t>;
pub type skip_stream_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t) -> ()>;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const IMAGE_FILETYPE_FIXED_COUNT: C2RustUnnamed_15 = 21;
pub const IMAGE_FILETYPE_HEIF: C2RustUnnamed_15 = 20;
pub const IMAGE_FILETYPE_AVIF: C2RustUnnamed_15 = 19;
pub const IMAGE_FILETYPE_WEBP: C2RustUnnamed_15 = 18;
pub const IMAGE_FILETYPE_ICO: C2RustUnnamed_15 = 17;
pub const IMAGE_FILETYPE_XBM: C2RustUnnamed_15 = 16;
pub const IMAGE_FILETYPE_WBMP: C2RustUnnamed_15 = 15;
pub const IMAGE_FILETYPE_IFF: C2RustUnnamed_15 = 14;
pub const IMAGE_FILETYPE_SWC: C2RustUnnamed_15 = 13;
pub const IMAGE_FILETYPE_JB2: C2RustUnnamed_15 = 12;
pub const IMAGE_FILETYPE_JPX: C2RustUnnamed_15 = 11;
pub const IMAGE_FILETYPE_JP2: C2RustUnnamed_15 = 10;
pub const IMAGE_FILETYPE_JPC: C2RustUnnamed_15 = 9;
pub const IMAGE_FILETYPE_TIFF_MM: C2RustUnnamed_15 = 8;
pub const IMAGE_FILETYPE_TIFF_II: C2RustUnnamed_15 = 7;
pub const IMAGE_FILETYPE_BMP: C2RustUnnamed_15 = 6;
pub const IMAGE_FILETYPE_PSD: C2RustUnnamed_15 = 5;
pub const IMAGE_FILETYPE_SWF: C2RustUnnamed_15 = 4;
pub const IMAGE_FILETYPE_PNG: C2RustUnnamed_15 = 3;
pub const IMAGE_FILETYPE_JPEG: C2RustUnnamed_15 = 2;
pub const IMAGE_FILETYPE_GIF: C2RustUnnamed_15 = 1;
pub const IMAGE_FILETYPE_UNKNOWN: C2RustUnnamed_15 = 0;
pub type php_image_identify = Option<unsafe extern "C" fn(*mut php_stream) -> zend_result>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_image_handler {
    pub mime_type: *const ::core::ffi::c_char,
    pub extension: *const ::core::ffi::c_char,
    pub const_name: *const ::core::ffi::c_char,
    pub identify: php_image_identify,
    pub get_info: php_image_get_info,
}
pub type php_image_get_info = Option<unsafe extern "C" fn(*mut php_stream) -> *mut php_gfxinfo>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_gfxinfo {
    pub width: ::core::ffi::c_uint,
    pub height: ::core::ffi::c_uint,
    pub width_unit: *mut zend_string,
    pub height_unit: *mut zend_string,
    pub bits: ::core::ffi::c_uint,
    pub channels: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_avif_stream {
    pub stream: *mut php_stream,
    pub buffer: [uint8_t; 64],
}
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    if (*p).u.type_info & GC_IMMUTABLE as uint32_t == 0 {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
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
unsafe extern "C" fn add_assoc_string(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
) {
    add_assoc_string_ex(arg, key, strlen(key), str);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_stringl(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    add_assoc_stringl_ex(arg, key, strlen(key), str, length);
}
#[inline(always)]
unsafe extern "C" fn zend_str_has_nul_byte(mut str: *const zend_string) -> bool {
    return (*str).len != strlen(&raw const (*str).val as *const ::core::ffi::c_char);
}
#[inline(always)]
unsafe extern "C" fn zend_try_array_init_size(mut zv: *mut zval, mut size: uint32_t) -> *mut zval {
    let mut arr: *mut zend_array = if 0 != 0 {
        if size <= HT_MIN_SIZE as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(size) as *mut zend_array
        }
    } else {
        _zend_new_array(size) as *mut zend_array
    };
    if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut ref_0: *mut zend_reference = (*zv).value.ref_0;
        if !(*ref_0).sources.ptr.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            if zend_try_assign_typed_ref_arr(ref_0, arr) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                return ::core::ptr::null_mut::<zval>();
            }
            return &raw mut (*ref_0).val;
        }
        zv = &raw mut (*ref_0).val as *mut zval;
    }
    zval_ptr_safe_dtor(zv as *mut zval);
    let mut __arr: *mut zend_array = arr;
    let mut __z: *mut zval = zv;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    return zv;
}
#[inline(always)]
unsafe extern "C" fn zend_try_array_init(mut zv: *mut zval) -> *mut zval {
    return zend_try_array_init_size(zv, 0 as uint32_t);
}
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_bool_ex(
    mut arg: *const zval,
    mut dest: *mut bool,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if check_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 3 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = 1 as ::core::ffi::c_int != 0;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 2 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        *dest = 0 as ::core::ffi::c_int != 0;
    } else if check_null as ::core::ffi::c_int != 0
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = 1 as ::core::ffi::c_int != 0;
        *dest = 0 as ::core::ffi::c_int != 0;
    } else if frameless {
        return zend_flf_parse_arg_bool_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_bool_slow(arg, dest, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_bool(
    mut arg: *const zval,
    mut dest: *mut bool,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_bool_ex(arg, dest, is_null, check_null, arg_num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_long_ex(
    mut arg: *mut zval,
    mut dest: *mut zend_long,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if check_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = (*arg).value.lval;
    } else if check_null as ::core::ffi::c_int != 0
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = 1 as ::core::ffi::c_int != 0;
        *dest = 0 as zend_long;
    } else if frameless {
        return zend_flf_parse_arg_long_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_long_slow(arg, dest, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_long(
    mut arg: *mut zval,
    mut dest: *mut zend_long,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_long_ex(arg, dest, is_null, check_null, arg_num, false_0 != 0);
}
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
unsafe extern "C" fn zend_parse_arg_zval_deref(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
) {
    *dest = if check_null as ::core::ffi::c_int != 0
        && (zval_get_type(arg) as ::core::ffi::c_int == 1 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        ::core::ptr::null_mut::<zval>()
    } else {
        arg
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if persistent as ::core::ffi::c_int != 0 {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if fallible as ::core::ffi::c_int != 0 {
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
        && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if persistent as ::core::ffi::c_int != 0 {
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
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
    return if !zv.is_null() { (*zv).value.ptr } else { NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_find_ptr(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_index_find(ht, h);
    if !zv.is_null() {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
pub const CONST_PERSISTENT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int =
    PHP_STREAM_FREE_CALL_DTOR | PHP_STREAM_FREE_RELEASE_STREAM;
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut php_sig_gif: [::core::ffi::c_char; 3] = [
    'G' as i32 as ::core::ffi::c_char,
    'I' as i32 as ::core::ffi::c_char,
    'F' as i32 as ::core::ffi::c_char,
];
#[no_mangle]
pub static mut php_sig_psd: [::core::ffi::c_char; 4] = [
    '8' as i32 as ::core::ffi::c_char,
    'B' as i32 as ::core::ffi::c_char,
    'P' as i32 as ::core::ffi::c_char,
    'S' as i32 as ::core::ffi::c_char,
];
#[no_mangle]
pub static mut php_sig_bmp: [::core::ffi::c_char; 2] = [
    'B' as i32 as ::core::ffi::c_char,
    'M' as i32 as ::core::ffi::c_char,
];
#[no_mangle]
pub static mut php_sig_swf: [::core::ffi::c_char; 3] = [
    'F' as i32 as ::core::ffi::c_char,
    'W' as i32 as ::core::ffi::c_char,
    'S' as i32 as ::core::ffi::c_char,
];
#[no_mangle]
pub static mut php_sig_swc: [::core::ffi::c_char; 3] = [
    'C' as i32 as ::core::ffi::c_char,
    'W' as i32 as ::core::ffi::c_char,
    'S' as i32 as ::core::ffi::c_char,
];
#[no_mangle]
pub static mut php_sig_jpg: [::core::ffi::c_char; 3] = [
    0xff as ::core::ffi::c_int as ::core::ffi::c_char,
    0xd8 as ::core::ffi::c_int as ::core::ffi::c_char,
    0xff as ::core::ffi::c_int as ::core::ffi::c_char,
];
#[no_mangle]
pub static mut php_sig_png: [::core::ffi::c_char; 8] = [
    0x89 as ::core::ffi::c_int as ::core::ffi::c_char,
    0x50 as ::core::ffi::c_int as ::core::ffi::c_char,
    0x4e as ::core::ffi::c_int as ::core::ffi::c_char,
    0x47 as ::core::ffi::c_int as ::core::ffi::c_char,
    0xd as ::core::ffi::c_int as ::core::ffi::c_char,
    0xa as ::core::ffi::c_int as ::core::ffi::c_char,
    0x1a as ::core::ffi::c_int as ::core::ffi::c_char,
    0xa as ::core::ffi::c_int as ::core::ffi::c_char,
];
#[no_mangle]
pub static mut php_sig_tif_ii: [::core::ffi::c_char; 4] = [
    'I' as i32 as ::core::ffi::c_char,
    'I' as i32 as ::core::ffi::c_char,
    0x2a as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
];
#[no_mangle]
pub static mut php_sig_tif_mm: [::core::ffi::c_char; 4] = [
    'M' as i32 as ::core::ffi::c_char,
    'M' as i32 as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0x2a as ::core::ffi::c_int as ::core::ffi::c_char,
];
#[no_mangle]
pub static mut php_sig_jpc: [::core::ffi::c_char; 3] = [
    0xff as ::core::ffi::c_int as ::core::ffi::c_char,
    0x4f as ::core::ffi::c_int as ::core::ffi::c_char,
    0xff as ::core::ffi::c_int as ::core::ffi::c_char,
];
#[no_mangle]
pub static mut php_sig_jp2: [::core::ffi::c_char; 12] = [
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0xc as ::core::ffi::c_int as ::core::ffi::c_char,
    0x6a as ::core::ffi::c_int as ::core::ffi::c_char,
    0x50 as ::core::ffi::c_int as ::core::ffi::c_char,
    0x20 as ::core::ffi::c_int as ::core::ffi::c_char,
    0x20 as ::core::ffi::c_int as ::core::ffi::c_char,
    0xd as ::core::ffi::c_int as ::core::ffi::c_char,
    0xa as ::core::ffi::c_int as ::core::ffi::c_char,
    0x87 as ::core::ffi::c_int as ::core::ffi::c_char,
    0xa as ::core::ffi::c_int as ::core::ffi::c_char,
];
#[no_mangle]
pub static mut php_sig_iff: [::core::ffi::c_char; 4] = [
    'F' as i32 as ::core::ffi::c_char,
    'O' as i32 as ::core::ffi::c_char,
    'R' as i32 as ::core::ffi::c_char,
    'M' as i32 as ::core::ffi::c_char,
];
#[no_mangle]
pub static mut php_sig_ico: [::core::ffi::c_char; 4] = [
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
];
#[no_mangle]
pub static mut php_sig_riff: [::core::ffi::c_char; 4] = [
    'R' as i32 as ::core::ffi::c_char,
    'I' as i32 as ::core::ffi::c_char,
    'F' as i32 as ::core::ffi::c_char,
    'F' as i32 as ::core::ffi::c_char,
];
#[no_mangle]
pub static mut php_sig_webp: [::core::ffi::c_char; 4] = [
    'W' as i32 as ::core::ffi::c_char,
    'E' as i32 as ::core::ffi::c_char,
    'B' as i32 as ::core::ffi::c_char,
    'P' as i32 as ::core::ffi::c_char,
];
#[no_mangle]
pub static mut php_sig_ftyp: [::core::ffi::c_char; 4] = [
    'f' as i32 as ::core::ffi::c_char,
    't' as i32 as ::core::ffi::c_char,
    'y' as i32 as ::core::ffi::c_char,
    'p' as i32 as ::core::ffi::c_char,
];
#[no_mangle]
pub static mut php_sig_mif1: [::core::ffi::c_char; 4] = [
    'm' as i32 as ::core::ffi::c_char,
    'i' as i32 as ::core::ffi::c_char,
    'f' as i32 as ::core::ffi::c_char,
    '1' as i32 as ::core::ffi::c_char,
];
#[no_mangle]
pub static mut php_sig_heic: [::core::ffi::c_char; 4] = [
    'h' as i32 as ::core::ffi::c_char,
    'e' as i32 as ::core::ffi::c_char,
    'i' as i32 as ::core::ffi::c_char,
    'c' as i32 as ::core::ffi::c_char,
];
#[no_mangle]
pub static mut php_sig_heix: [::core::ffi::c_char; 4] = [
    'h' as i32 as ::core::ffi::c_char,
    'e' as i32 as ::core::ffi::c_char,
    'i' as i32 as ::core::ffi::c_char,
    'x' as i32 as ::core::ffi::c_char,
];
static mut php_image_handlers: zend_array = _zend_array {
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
static mut php_image_handler_next_id: ::core::ffi::c_int =
    IMAGE_FILETYPE_FIXED_COUNT as ::core::ffi::c_int;
unsafe extern "C" fn php_handle_gif(mut stream: *mut php_stream) -> *mut php_gfxinfo {
    let mut result: *mut php_gfxinfo = ::core::ptr::null_mut::<php_gfxinfo>();
    let mut dim: [::core::ffi::c_uchar; 5] = [0; 5];
    if _php_stream_seek(stream, 3 as zend_off_t, 1 as ::core::ffi::c_int) != 0 {
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    if _php_stream_read(
        stream,
        &raw mut dim as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_uchar; 5]>() as size_t,
    ) as usize
        != ::core::mem::size_of::<[::core::ffi::c_uchar; 5]>() as usize
    {
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    result =
        _ecalloc(1 as size_t, ::core::mem::size_of::<php_gfxinfo>() as size_t) as *mut php_gfxinfo;
    (*result).width = dim[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint
        | (dim[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint) << 8 as ::core::ffi::c_int;
    (*result).height = dim[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint
        | (dim[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint) << 8 as ::core::ffi::c_int;
    (*result).bits = if dim[4 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
        & 0x80 as ::core::ffi::c_int
        != 0
    {
        (dim[4 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint & 0x7 as ::core::ffi::c_uint)
            .wrapping_add(1 as ::core::ffi::c_uint)
    } else {
        0 as ::core::ffi::c_uint
    };
    (*result).channels = 3 as ::core::ffi::c_uint;
    return result;
}
unsafe extern "C" fn php_handle_psd(mut stream: *mut php_stream) -> *mut php_gfxinfo {
    let mut result: *mut php_gfxinfo = ::core::ptr::null_mut::<php_gfxinfo>();
    let mut dim: [::core::ffi::c_uchar; 8] = [0; 8];
    if _php_stream_seek(stream, 11 as zend_off_t, 1 as ::core::ffi::c_int) != 0 {
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    if _php_stream_read(
        stream,
        &raw mut dim as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_uchar; 8]>() as size_t,
    ) as usize
        != ::core::mem::size_of::<[::core::ffi::c_uchar; 8]>() as usize
    {
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    result =
        _ecalloc(1 as size_t, ::core::mem::size_of::<php_gfxinfo>() as size_t) as *mut php_gfxinfo;
    (*result).height = ((dim[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
        << 24 as ::core::ffi::c_int)
        .wrapping_add(
            (dim[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                << 16 as ::core::ffi::c_int,
        )
        .wrapping_add(
            (dim[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                << 8 as ::core::ffi::c_int,
        )
        .wrapping_add(dim[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint);
    (*result).width = ((dim[4 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
        << 24 as ::core::ffi::c_int)
        .wrapping_add(
            (dim[5 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                << 16 as ::core::ffi::c_int,
        )
        .wrapping_add(
            (dim[6 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                << 8 as ::core::ffi::c_int,
        )
        .wrapping_add(dim[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint);
    return result;
}
unsafe extern "C" fn php_handle_bmp(mut stream: *mut php_stream) -> *mut php_gfxinfo {
    let mut result: *mut php_gfxinfo = ::core::ptr::null_mut::<php_gfxinfo>();
    let mut dim: [::core::ffi::c_uchar; 16] = [0; 16];
    let mut size: ::core::ffi::c_int = 0;
    if _php_stream_seek(stream, 11 as zend_off_t, 1 as ::core::ffi::c_int) != 0 {
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    if _php_stream_read(
        stream,
        &raw mut dim as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_uchar; 16]>() as size_t,
    ) as usize
        != ::core::mem::size_of::<[::core::ffi::c_uchar; 16]>() as usize
    {
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    size = ((dim[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
        << 24 as ::core::ffi::c_int)
        .wrapping_add(
            (dim[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                << 16 as ::core::ffi::c_int,
        )
        .wrapping_add(
            (dim[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                << 8 as ::core::ffi::c_int,
        )
        .wrapping_add(dim[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
        as ::core::ffi::c_int;
    if size == 12 as ::core::ffi::c_int {
        result = _ecalloc(1 as size_t, ::core::mem::size_of::<php_gfxinfo>() as size_t)
            as *mut php_gfxinfo;
        (*result).width = ((dim[5 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
            << 8 as ::core::ffi::c_int)
            .wrapping_add(dim[4 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint);
        (*result).height = ((dim[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
            << 8 as ::core::ffi::c_int)
            .wrapping_add(dim[6 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint);
        (*result).bits = dim[11 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint;
    } else if size > 12 as ::core::ffi::c_int
        && (size <= 64 as ::core::ffi::c_int
            || size == 108 as ::core::ffi::c_int
            || size == 124 as ::core::ffi::c_int)
    {
        result = _ecalloc(1 as size_t, ::core::mem::size_of::<php_gfxinfo>() as size_t)
            as *mut php_gfxinfo;
        (*result).width = ((dim[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int)
            .wrapping_add(
                (dim[6 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                    << 16 as ::core::ffi::c_int,
            )
            .wrapping_add(
                (dim[5 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                    << 8 as ::core::ffi::c_int,
            )
            .wrapping_add(dim[4 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint);
        (*result).height = ((dim[11 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int)
            .wrapping_add(
                (dim[10 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                    << 16 as ::core::ffi::c_int,
            )
            .wrapping_add(
                (dim[9 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                    << 8 as ::core::ffi::c_int,
            )
            .wrapping_add(dim[8 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint);
        (*result).height = abs((*result).height as ::core::ffi::c_int) as ::core::ffi::c_uint;
        (*result).bits = ((dim[15 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
            << 8 as ::core::ffi::c_int)
            .wrapping_add(dim[14 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint);
    } else {
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    return result;
}
unsafe extern "C" fn php_swf_get_bits(
    mut buffer: *mut ::core::ffi::c_uchar,
    mut pos: ::core::ffi::c_uint,
    mut count: ::core::ffi::c_uint,
) -> ::core::ffi::c_ulong {
    let mut loop_0: ::core::ffi::c_uint = 0;
    let mut result: ::core::ffi::c_ulong = 0 as ::core::ffi::c_ulong;
    loop_0 = pos;
    while loop_0 < pos.wrapping_add(count) {
        result = result.wrapping_add(
            ((*buffer.offset(loop_0.wrapping_div(8 as ::core::ffi::c_uint) as isize)
                as ::core::ffi::c_int
                >> (7 as ::core::ffi::c_uint)
                    .wrapping_sub(loop_0.wrapping_rem(8 as ::core::ffi::c_uint))
                & 0x1 as ::core::ffi::c_int)
                << count
                    .wrapping_sub(loop_0.wrapping_sub(pos))
                    .wrapping_sub(1 as ::core::ffi::c_uint)) as ::core::ffi::c_ulong,
        );
        loop_0 = loop_0.wrapping_add(1);
    }
    return result;
}
// Round 488: php_handle_swc ported from a fresh c2rust transpile of
// ext/standard/image.c with HAVE_ZLIB defined (the original translation
// predates ext/zlib, so the SWC branch was preprocessed out and
// getimagesize() on compressed SWF only emitted the no-zlib notice).
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
unsafe extern "C" fn zend_string_release_ex(
    mut s: *mut zend_string,
    mut persistent: bool,
) {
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
unsafe extern "C" fn php_handle_swc(mut stream: *mut php_stream) -> *mut php_gfxinfo {
    let mut result: *mut php_gfxinfo = ::core::ptr::null_mut::<php_gfxinfo>();
    let mut bits: ::core::ffi::c_long = 0;
    let mut a: [::core::ffi::c_uchar; 64] = [0; 64];
    let mut len: ::core::ffi::c_ulong = 64 as ::core::ffi::c_ulong;
    let mut szlength: ::core::ffi::c_ulong = 0;
    let mut factor: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut maxfactor: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
        << 15 as ::core::ffi::c_int;
    let mut status: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut b: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut buf: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut bufz: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if _php_stream_seek(stream, 5 as zend_off_t, 1 as ::core::ffi::c_int) != 0 {
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    if _php_stream_read(
        stream,
        &raw mut a as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_uchar; 64]>() as size_t,
    ) as usize != ::core::mem::size_of::<[::core::ffi::c_uchar; 64]>() as usize
    {
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    b = _ecalloc(1 as size_t, (len as size_t).wrapping_add(1 as size_t))
        as *mut ::core::ffi::c_uchar;
    if uncompress(
        b as *mut Bytef,
        &raw mut len,
        &raw mut a as *mut ::core::ffi::c_uchar,
        ::core::mem::size_of::<[::core::ffi::c_uchar; 64]>() as uLong,
    ) != Z_OK
    {
        if _php_stream_seek(stream, 8 as zend_off_t, 0 as ::core::ffi::c_int) != 0 {
            _efree(b as *mut ::core::ffi::c_void);
            return ::core::ptr::null_mut::<php_gfxinfo>();
        }
        bufz = _php_stream_copy_to_mem(
            stream,
            -(1 as ::core::ffi::c_int) as size_t,
            0 as ::core::ffi::c_int != 0,
        );
        if bufz.is_null() {
            _efree(b as *mut ::core::ffi::c_void);
            return ::core::ptr::null_mut::<php_gfxinfo>();
        }
        loop {
            factor <<= 1 as ::core::ffi::c_int;
            if (*bufz).len > (ULONG_MAX as size_t).wrapping_div(factor as size_t) {
                status = Z_MEM_ERROR;
                break;
            } else {
                szlength = (*bufz).len.wrapping_mul(factor as size_t)
                    as ::core::ffi::c_ulong;
                let mut new_buf: *mut ::core::ffi::c_uchar = (if 1 as ::core::ffi::c_int
                    != 0
                {
                    _safe_ferealloc(
                        buf as *mut ::core::ffi::c_void,
                        1 as size_t,
                        szlength as size_t,
                        0 as size_t,
                    )
                } else {
                    _safe_erealloc(
                        buf as *mut ::core::ffi::c_void,
                        1 as size_t,
                        szlength as size_t,
                        0 as size_t,
                    )
                }) as *mut ::core::ffi::c_uchar;
                if new_buf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    _efree(b as *mut ::core::ffi::c_void);
                    zend_string_release_ex(
                        bufz as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    _efree(buf as *mut ::core::ffi::c_void);
                    return ::core::ptr::null_mut::<php_gfxinfo>();
                }
                buf = new_buf;
                status = uncompress(
                    buf as *mut Bytef,
                    &raw mut szlength,
                    &raw mut (*bufz).val as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_uchar,
                    (*bufz).len as uLong,
                );
                if !(status == Z_BUF_ERROR && factor < maxfactor) {
                    break;
                }
            }
        }
        if !bufz.is_null() {
            zend_string_release_ex(
                bufz as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
        if status == Z_OK {
            memcpy(
                b as *mut ::core::ffi::c_void,
                buf as *const ::core::ffi::c_void,
                len as size_t,
            );
        }
        if !buf.is_null() {
            _efree(buf as *mut ::core::ffi::c_void);
        }
    }
    if status == 0 {
        result = _ecalloc(1 as size_t, ::core::mem::size_of::<php_gfxinfo>() as size_t)
            as *mut php_gfxinfo;
        bits = php_swf_get_bits(b, 0 as ::core::ffi::c_uint, 5 as ::core::ffi::c_uint)
            as ::core::ffi::c_long;
        (*result).width = php_swf_get_bits(
                b,
                (5 as ::core::ffi::c_long + bits) as ::core::ffi::c_uint,
                bits as ::core::ffi::c_uint,
            )
            .wrapping_sub(
                php_swf_get_bits(
                    b,
                    5 as ::core::ffi::c_uint,
                    bits as ::core::ffi::c_uint,
                ),
            )
            .wrapping_div(20 as ::core::ffi::c_ulong) as ::core::ffi::c_uint;
        (*result).height = php_swf_get_bits(
                b,
                (5 as ::core::ffi::c_long + 3 as ::core::ffi::c_long * bits)
                    as ::core::ffi::c_uint,
                bits as ::core::ffi::c_uint,
            )
            .wrapping_sub(
                php_swf_get_bits(
                    b,
                    (5 as ::core::ffi::c_long + 2 as ::core::ffi::c_long * bits)
                        as ::core::ffi::c_uint,
                    bits as ::core::ffi::c_uint,
                ),
            )
            .wrapping_div(20 as ::core::ffi::c_ulong) as ::core::ffi::c_uint;
    } else {
        result = ::core::ptr::null_mut::<php_gfxinfo>();
    }
    _efree(b as *mut ::core::ffi::c_void);
    return result;
}
unsafe extern "C" fn php_handle_swf(mut stream: *mut php_stream) -> *mut php_gfxinfo {
    let mut result: *mut php_gfxinfo = ::core::ptr::null_mut::<php_gfxinfo>();
    let mut bits: ::core::ffi::c_long = 0;
    let mut a: [::core::ffi::c_uchar; 32] = [0; 32];
    if _php_stream_seek(stream, 5 as zend_off_t, 1 as ::core::ffi::c_int) != 0 {
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    if _php_stream_read(
        stream,
        &raw mut a as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_uchar; 32]>() as size_t,
    ) as usize
        != ::core::mem::size_of::<[::core::ffi::c_uchar; 32]>() as usize
    {
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    result =
        _ecalloc(1 as size_t, ::core::mem::size_of::<php_gfxinfo>() as size_t) as *mut php_gfxinfo;
    bits = php_swf_get_bits(
        &raw mut a as *mut ::core::ffi::c_uchar,
        0 as ::core::ffi::c_uint,
        5 as ::core::ffi::c_uint,
    ) as ::core::ffi::c_long;
    (*result).width = php_swf_get_bits(
        &raw mut a as *mut ::core::ffi::c_uchar,
        (5 as ::core::ffi::c_long + bits) as ::core::ffi::c_uint,
        bits as ::core::ffi::c_uint,
    )
    .wrapping_sub(php_swf_get_bits(
        &raw mut a as *mut ::core::ffi::c_uchar,
        5 as ::core::ffi::c_uint,
        bits as ::core::ffi::c_uint,
    ))
    .wrapping_div(20 as ::core::ffi::c_ulong) as ::core::ffi::c_uint;
    (*result).height = php_swf_get_bits(
        &raw mut a as *mut ::core::ffi::c_uchar,
        (5 as ::core::ffi::c_long + 3 as ::core::ffi::c_long * bits) as ::core::ffi::c_uint,
        bits as ::core::ffi::c_uint,
    )
    .wrapping_sub(php_swf_get_bits(
        &raw mut a as *mut ::core::ffi::c_uchar,
        (5 as ::core::ffi::c_long + 2 as ::core::ffi::c_long * bits) as ::core::ffi::c_uint,
        bits as ::core::ffi::c_uint,
    ))
    .wrapping_div(20 as ::core::ffi::c_ulong) as ::core::ffi::c_uint;
    (*result).bits = 0 as ::core::ffi::c_uint;
    (*result).channels = 0 as ::core::ffi::c_uint;
    return result;
}
unsafe extern "C" fn php_handle_png(mut stream: *mut php_stream) -> *mut php_gfxinfo {
    let mut result: *mut php_gfxinfo = ::core::ptr::null_mut::<php_gfxinfo>();
    let mut dim: [::core::ffi::c_uchar; 9] = [0; 9];
    if _php_stream_seek(stream, 8 as zend_off_t, 1 as ::core::ffi::c_int) != 0 {
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    if (_php_stream_read(
        stream,
        &raw mut dim as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_uchar; 9]>() as size_t,
    ) as usize)
        < ::core::mem::size_of::<[::core::ffi::c_uchar; 9]>() as usize
    {
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    result =
        _ecalloc(1 as size_t, ::core::mem::size_of::<php_gfxinfo>() as size_t) as *mut php_gfxinfo;
    (*result).width = ((dim[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
        << 24 as ::core::ffi::c_int)
        .wrapping_add(
            (dim[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                << 16 as ::core::ffi::c_int,
        )
        .wrapping_add(
            (dim[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                << 8 as ::core::ffi::c_int,
        )
        .wrapping_add(dim[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint);
    (*result).height = ((dim[4 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
        << 24 as ::core::ffi::c_int)
        .wrapping_add(
            (dim[5 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                << 16 as ::core::ffi::c_int,
        )
        .wrapping_add(
            (dim[6 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                << 8 as ::core::ffi::c_int,
        )
        .wrapping_add(dim[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint);
    (*result).bits = dim[8 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint;
    return result;
}
pub const M_SOF0: ::core::ffi::c_uint = 192 as ::core::ffi::c_uint;
pub const M_SOF1: ::core::ffi::c_uint = 193 as ::core::ffi::c_uint;
pub const M_SOF2: ::core::ffi::c_uint = 194 as ::core::ffi::c_uint;
pub const M_SOF3: ::core::ffi::c_uint = 195 as ::core::ffi::c_uint;
pub const M_SOF5: ::core::ffi::c_uint = 197 as ::core::ffi::c_uint;
pub const M_SOF6: ::core::ffi::c_uint = 198 as ::core::ffi::c_uint;
pub const M_SOF7: ::core::ffi::c_uint = 199 as ::core::ffi::c_uint;
pub const M_SOF9: ::core::ffi::c_uint = 201 as ::core::ffi::c_uint;
pub const M_SOF10: ::core::ffi::c_uint = 202 as ::core::ffi::c_uint;
pub const M_SOF11: ::core::ffi::c_uint = 203 as ::core::ffi::c_uint;
pub const M_SOF13: ::core::ffi::c_uint = 205 as ::core::ffi::c_uint;
pub const M_SOF14: ::core::ffi::c_uint = 206 as ::core::ffi::c_uint;
pub const M_SOF15: ::core::ffi::c_uint = 207 as ::core::ffi::c_uint;
pub const M_EOI: ::core::ffi::c_int = 0xd9 as ::core::ffi::c_int;
pub const M_SOS: ::core::ffi::c_uint = 218 as ::core::ffi::c_uint;
pub const M_APP0: ::core::ffi::c_int = 0xe0 as ::core::ffi::c_int;
pub const M_APP1: ::core::ffi::c_uint = 225 as ::core::ffi::c_uint;
pub const M_APP2: ::core::ffi::c_uint = 226 as ::core::ffi::c_uint;
pub const M_APP3: ::core::ffi::c_uint = 227 as ::core::ffi::c_uint;
pub const M_APP4: ::core::ffi::c_uint = 228 as ::core::ffi::c_uint;
pub const M_APP5: ::core::ffi::c_uint = 229 as ::core::ffi::c_uint;
pub const M_APP6: ::core::ffi::c_uint = 230 as ::core::ffi::c_uint;
pub const M_APP7: ::core::ffi::c_uint = 231 as ::core::ffi::c_uint;
pub const M_APP8: ::core::ffi::c_uint = 232 as ::core::ffi::c_uint;
pub const M_APP9: ::core::ffi::c_uint = 233 as ::core::ffi::c_uint;
pub const M_APP10: ::core::ffi::c_uint = 234 as ::core::ffi::c_uint;
pub const M_APP11: ::core::ffi::c_uint = 235 as ::core::ffi::c_uint;
pub const M_APP12: ::core::ffi::c_uint = 236 as ::core::ffi::c_uint;
pub const M_APP13: ::core::ffi::c_uint = 237 as ::core::ffi::c_uint;
pub const M_APP14: ::core::ffi::c_uint = 238 as ::core::ffi::c_uint;
pub const M_APP15: ::core::ffi::c_uint = 239 as ::core::ffi::c_uint;
pub const M_PSEUDO: ::core::ffi::c_int = 0xffd8 as ::core::ffi::c_int;
unsafe extern "C" fn php_read2(mut stream: *mut php_stream) -> ::core::ffi::c_ushort {
    let mut a: [::core::ffi::c_uchar; 2] = [0; 2];
    if (_php_stream_read(
        stream,
        &raw mut a as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_uchar; 2]>() as size_t,
    ) as usize)
        < ::core::mem::size_of::<[::core::ffi::c_uchar; 2]>() as usize
    {
        return 0 as ::core::ffi::c_ushort;
    }
    return (((a[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_ushort as ::core::ffi::c_int)
        << 8 as ::core::ffi::c_int)
        + a[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_ushort as ::core::ffi::c_int)
        as ::core::ffi::c_ushort;
}
unsafe extern "C" fn php_next_marker(
    mut stream: *mut php_stream,
    mut last_marker: ::core::ffi::c_int,
    mut ff_read: ::core::ffi::c_int,
) -> ::core::ffi::c_uint {
    let mut a: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut marker: ::core::ffi::c_int = 0;
    if ff_read == 0 {
        let mut extraneous: size_t = 0 as size_t;
        loop {
            marker = _php_stream_getc(stream);
            if !(marker != 0xff as ::core::ffi::c_int) {
                break;
            }
            if marker == EOF {
                return M_EOI as ::core::ffi::c_uint;
            }
            extraneous = extraneous.wrapping_add(1);
        }
        if extraneous != 0 {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Corrupt JPEG data: %zu extraneous bytes before marker\0" as *const u8
                    as *const ::core::ffi::c_char,
                extraneous,
            );
        }
    }
    a = 1 as ::core::ffi::c_int;
    loop {
        marker = _php_stream_getc(stream);
        if marker == EOF {
            return M_EOI as ::core::ffi::c_uint;
        }
        a += 1;
        if !(marker == 0xff as ::core::ffi::c_int) {
            break;
        }
    }
    if a < 2 as ::core::ffi::c_int {
        return M_EOI as ::core::ffi::c_uint;
    }
    return marker as ::core::ffi::c_uint;
}
unsafe extern "C" fn php_skip_variable(mut stream: *mut php_stream) -> ::core::ffi::c_int {
    let mut length: zend_off_t = php_read2(stream) as ::core::ffi::c_uint as zend_off_t;
    if length < 2 as zend_off_t {
        return 0 as ::core::ffi::c_int;
    }
    length = length - 2 as zend_off_t;
    _php_stream_seek(stream, length, 1 as ::core::ffi::c_int);
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_read_stream_all_chunks(
    mut stream: *mut php_stream,
    mut buffer: *mut ::core::ffi::c_char,
    mut length: size_t,
) -> size_t {
    let mut read_total: size_t = 0 as size_t;
    loop {
        let mut read_now: ssize_t =
            _php_stream_read(stream, buffer, length.wrapping_sub(read_total));
        read_total = read_total.wrapping_add(read_now as size_t);
        if (read_now as size_t) < (*stream).chunk_size && read_total != length {
            return 0 as size_t;
        }
        buffer = buffer.offset(read_now as isize);
        if !(read_total < length) {
            break;
        }
    }
    return read_total;
}
unsafe extern "C" fn php_read_APP(
    mut stream: *mut php_stream,
    mut marker: ::core::ffi::c_uint,
    mut info: *mut zval,
) -> ::core::ffi::c_int {
    let mut length: size_t = 0;
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut markername: [::core::ffi::c_char; 16] = [0; 16];
    let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
    length = php_read2(stream) as size_t;
    if length < 2 as size_t {
        return 0 as ::core::ffi::c_int;
    }
    length = length.wrapping_sub(2 as size_t);
    buffer = (if 0 != 0 {
        if length <= 8 as size_t {
            _emalloc_8()
        } else if length <= 16 as size_t {
            _emalloc_16()
        } else if length <= 24 as size_t {
            _emalloc_24()
        } else if length <= 32 as size_t {
            _emalloc_32()
        } else if length <= 40 as size_t {
            _emalloc_40()
        } else if length <= 48 as size_t {
            _emalloc_48()
        } else if length <= 56 as size_t {
            _emalloc_56()
        } else if length <= 64 as size_t {
            _emalloc_64()
        } else if length <= 80 as size_t {
            _emalloc_80()
        } else if length <= 96 as size_t {
            _emalloc_96()
        } else if length <= 112 as size_t {
            _emalloc_112()
        } else if length <= 128 as size_t {
            _emalloc_128()
        } else if length <= 160 as size_t {
            _emalloc_160()
        } else if length <= 192 as size_t {
            _emalloc_192()
        } else if length <= 224 as size_t {
            _emalloc_224()
        } else if length <= 256 as size_t {
            _emalloc_256()
        } else if length <= 320 as size_t {
            _emalloc_320()
        } else if length <= 384 as size_t {
            _emalloc_384()
        } else if length <= 448 as size_t {
            _emalloc_448()
        } else if length <= 512 as size_t {
            _emalloc_512()
        } else if length <= 640 as size_t {
            _emalloc_640()
        } else if length <= 768 as size_t {
            _emalloc_768()
        } else if length <= 896 as size_t {
            _emalloc_896()
        } else if length <= 1024 as size_t {
            _emalloc_1024()
        } else if length <= 1280 as size_t {
            _emalloc_1280()
        } else if length <= 1536 as size_t {
            _emalloc_1536()
        } else if length <= 1792 as size_t {
            _emalloc_1792()
        } else if length <= 2048 as size_t {
            _emalloc_2048()
        } else if length <= 2560 as size_t {
            _emalloc_2560()
        } else if length <= 3072 as size_t {
            _emalloc_3072()
        } else if length <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(length)
        } else {
            _emalloc_huge(length)
        }
    } else {
        _emalloc(length)
    }) as *mut ::core::ffi::c_char;
    if php_read_stream_all_chunks(stream, buffer, length) != length {
        _efree(buffer as *mut ::core::ffi::c_void);
        return 0 as ::core::ffi::c_int;
    }
    ap_php_snprintf(
        &raw mut markername as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t,
        b"APP%d\0" as *const u8 as *const ::core::ffi::c_char,
        marker.wrapping_sub(M_APP0 as ::core::ffi::c_uint),
    );
    tmp = zend_hash_str_find(
        (*info).value.arr,
        &raw mut markername as *mut ::core::ffi::c_char,
        strlen(&raw mut markername as *mut ::core::ffi::c_char),
    ) as *mut zval;
    if tmp.is_null() {
        add_assoc_stringl(
            info,
            &raw mut markername as *mut ::core::ffi::c_char,
            buffer,
            length,
        );
    }
    _efree(buffer as *mut ::core::ffi::c_void);
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_handle_jpeg(
    mut stream: *mut php_stream,
    mut info: *mut zval,
) -> *mut php_gfxinfo {
    let mut result: *mut php_gfxinfo = ::core::ptr::null_mut::<php_gfxinfo>();
    let mut marker: ::core::ffi::c_uint = M_PSEUDO as ::core::ffi::c_uint;
    let mut length: ::core::ffi::c_ushort = 0;
    let mut ff_read: ::core::ffi::c_ushort = 1 as ::core::ffi::c_ushort;
    loop {
        marker = php_next_marker(
            stream,
            marker as ::core::ffi::c_int,
            ff_read as ::core::ffi::c_int,
        );
        ff_read = 0 as ::core::ffi::c_ushort;
        match marker {
            192 | 193 | 194 | 195 | 197 | 198 | 199 | 201 | 202 | 203 | 205 | 206 | 207 => {
                if result.is_null() {
                    result = _ecalloc(1 as size_t, ::core::mem::size_of::<php_gfxinfo>() as size_t)
                        as *mut php_gfxinfo;
                    length = php_read2(stream);
                    (*result).bits = _php_stream_getc(stream) as ::core::ffi::c_uint;
                    (*result).height = php_read2(stream) as ::core::ffi::c_uint;
                    (*result).width = php_read2(stream) as ::core::ffi::c_uint;
                    (*result).channels = _php_stream_getc(stream) as ::core::ffi::c_uint;
                    if info.is_null() || (length as ::core::ffi::c_int) < 8 as ::core::ffi::c_int {
                        return result;
                    }
                    if _php_stream_seek(
                        stream,
                        (length as ::core::ffi::c_int - 8 as ::core::ffi::c_int) as zend_off_t,
                        1 as ::core::ffi::c_int,
                    ) != 0
                    {
                        return result;
                    }
                } else if php_skip_variable(stream) == 0 {
                    return result;
                }
            }
            224 | 225 | 226 | 227 | 228 | 229 | 230 | 231 | 232 | 233 | 234 | 235 | 236 | 237
            | 238 | 239 => {
                if !info.is_null() {
                    if php_read_APP(stream, marker, info) == 0 {
                        return result;
                    }
                } else if php_skip_variable(stream) == 0 {
                    return result;
                }
            }
            218 | 217 => return result,
            _ => {
                if php_skip_variable(stream) == 0 {
                    return result;
                }
            }
        }
    }
}
unsafe extern "C" fn php_read4(mut stream: *mut php_stream) -> ::core::ffi::c_uint {
    let mut a: [::core::ffi::c_uchar; 4] = [0; 4];
    if _php_stream_read(
        stream,
        &raw mut a as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_uchar; 4]>() as size_t,
    ) as usize
        != ::core::mem::size_of::<[::core::ffi::c_uchar; 4]>() as usize
    {
        return 0 as ::core::ffi::c_uint;
    }
    return ((a[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
        << 24 as ::core::ffi::c_int)
        .wrapping_add(
            (a[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                << 16 as ::core::ffi::c_int,
        )
        .wrapping_add(
            (a[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint) << 8 as ::core::ffi::c_int,
        )
        .wrapping_add(a[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint);
}
pub const JPEG2000_MARKER_SIZ: ::core::ffi::c_int = 0x51 as ::core::ffi::c_int;
unsafe extern "C" fn php_handle_jpc(mut stream: *mut php_stream) -> *mut php_gfxinfo {
    let mut result: *mut php_gfxinfo = ::core::ptr::null_mut::<php_gfxinfo>();
    let mut highest_bit_depth: ::core::ffi::c_int = 0;
    let mut bit_depth: ::core::ffi::c_int = 0;
    let mut first_marker_id: ::core::ffi::c_uchar = 0;
    let mut i: ::core::ffi::c_uint = 0;
    first_marker_id = _php_stream_getc(stream) as ::core::ffi::c_uchar;
    if first_marker_id as ::core::ffi::c_int != JPEG2000_MARKER_SIZ {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"JPEG2000 codestream corrupt(Expected SIZ marker not found after SOC)\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    result =
        _ecalloc(1 as size_t, ::core::mem::size_of::<php_gfxinfo>() as size_t) as *mut php_gfxinfo;
    php_read2(stream);
    php_read2(stream);
    (*result).width = php_read4(stream);
    (*result).height = php_read4(stream);
    if _php_stream_seek(stream, 24 as zend_off_t, 1 as ::core::ffi::c_int) != 0 {
        _efree(result as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    (*result).channels = php_read2(stream) as ::core::ffi::c_uint;
    if (*result).channels == 0 as ::core::ffi::c_uint
        && _php_stream_eof(stream) as ::core::ffi::c_int != 0
        || (*result).channels > 256 as ::core::ffi::c_uint
    {
        _efree(result as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    highest_bit_depth = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_uint;
    while i < (*result).channels {
        bit_depth = _php_stream_getc(stream);
        bit_depth += 1;
        if bit_depth > highest_bit_depth {
            highest_bit_depth = bit_depth;
        }
        _php_stream_getc(stream);
        _php_stream_getc(stream);
        i = i.wrapping_add(1);
    }
    (*result).bits = highest_bit_depth as ::core::ffi::c_uint;
    return result;
}
unsafe extern "C" fn php_handle_jp2(mut stream: *mut php_stream) -> *mut php_gfxinfo {
    let mut result: *mut php_gfxinfo = ::core::ptr::null_mut::<php_gfxinfo>();
    let mut box_length: ::core::ffi::c_uint = 0;
    let mut box_type: ::core::ffi::c_uint = 0;
    let mut jp2c_box_id: [::core::ffi::c_char; 4] = [
        0x6a as ::core::ffi::c_int as ::core::ffi::c_char,
        0x70 as ::core::ffi::c_int as ::core::ffi::c_char,
        0x32 as ::core::ffi::c_int as ::core::ffi::c_char,
        0x63 as ::core::ffi::c_int as ::core::ffi::c_char,
    ];
    loop {
        box_length = php_read4(stream);
        if _php_stream_read(
            stream,
            &raw mut box_type as *mut ::core::ffi::c_void as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
        ) as usize
            != ::core::mem::size_of::<::core::ffi::c_uint>() as usize
        {
            break;
        }
        if box_length == 1 as ::core::ffi::c_uint {
            return ::core::ptr::null_mut::<php_gfxinfo>();
        }
        if memcmp(
            &raw mut box_type as *const ::core::ffi::c_void,
            &raw mut jp2c_box_id as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        {
            _php_stream_seek(stream, 3 as zend_off_t, 1 as ::core::ffi::c_int);
            result = php_handle_jpc(stream);
            break;
        } else {
            if box_length as ::core::ffi::c_int <= 0 as ::core::ffi::c_int {
                break;
            }
            if _php_stream_seek(
                stream,
                box_length.wrapping_sub(8 as ::core::ffi::c_uint) as zend_off_t,
                1 as ::core::ffi::c_int,
            ) != 0
            {
                break;
            }
        }
    }
    if result.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"JP2 file has no codestreams at root level\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    return result;
}
#[no_mangle]
pub static mut php_tiff_bytes_per_format: [::core::ffi::c_int; 13] = [
    0 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    4 as ::core::ffi::c_int,
    8 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    4 as ::core::ffi::c_int,
    8 as ::core::ffi::c_int,
    4 as ::core::ffi::c_int,
    8 as ::core::ffi::c_int,
];
pub const TAG_IMAGEWIDTH: ::core::ffi::c_int = 256;
pub const TAG_IMAGEHEIGHT: ::core::ffi::c_int = 257;
pub const TAG_COMP_IMAGEWIDTH: ::core::ffi::c_int = 40962;
pub const TAG_COMP_IMAGEHEIGHT: ::core::ffi::c_int = 40963;
pub const TAG_FMT_BYTE: ::core::ffi::c_int = 1;
pub const TAG_FMT_USHORT: ::core::ffi::c_int = 3;
pub const TAG_FMT_ULONG: ::core::ffi::c_int = 4;
pub const TAG_FMT_SBYTE: ::core::ffi::c_int = 6;
pub const TAG_FMT_SSHORT: ::core::ffi::c_int = 8;
pub const TAG_FMT_SLONG: ::core::ffi::c_int = 9;
unsafe extern "C" fn php_ifd_get16u(
    mut Short: *mut ::core::ffi::c_void,
    mut motorola_intel: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if motorola_intel != 0 {
        return (*(Short as *mut ::core::ffi::c_uchar).offset(0 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
            | *(Short as *mut ::core::ffi::c_uchar).offset(1 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int;
    } else {
        return (*(Short as *mut ::core::ffi::c_uchar).offset(1 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
            | *(Short as *mut ::core::ffi::c_uchar).offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int;
    };
}
unsafe extern "C" fn php_ifd_get16s(
    mut Short: *mut ::core::ffi::c_void,
    mut motorola_intel: ::core::ffi::c_int,
) -> ::core::ffi::c_short {
    return php_ifd_get16u(Short, motorola_intel) as ::core::ffi::c_short;
}
unsafe extern "C" fn php_ifd_get32s(
    mut Long: *mut ::core::ffi::c_void,
    mut motorola_intel: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if motorola_intel != 0 {
        return ((*(Long as *mut ::core::ffi::c_uchar).offset(0 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int
            | ((*(Long as *mut ::core::ffi::c_uchar).offset(1 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int)
                << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
            | ((*(Long as *mut ::core::ffi::c_uchar).offset(2 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int) as ::core::ffi::c_uint
            | ((*(Long as *mut ::core::ffi::c_uchar).offset(3 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as ::core::ffi::c_uint)
            as ::core::ffi::c_int;
    } else {
        return ((*(Long as *mut ::core::ffi::c_uchar).offset(3 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int
            | ((*(Long as *mut ::core::ffi::c_uchar).offset(2 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int)
                << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
            | ((*(Long as *mut ::core::ffi::c_uchar).offset(1 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int) as ::core::ffi::c_uint
            | ((*(Long as *mut ::core::ffi::c_uchar).offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as ::core::ffi::c_uint)
            as ::core::ffi::c_int;
    };
}
unsafe extern "C" fn php_ifd_get32u(
    mut Long: *mut ::core::ffi::c_void,
    mut motorola_intel: ::core::ffi::c_int,
) -> ::core::ffi::c_uint {
    return php_ifd_get32s(Long, motorola_intel) as ::core::ffi::c_uint
        & 0xffffffff as ::core::ffi::c_uint;
}
unsafe extern "C" fn php_handle_tiff(
    mut stream: *mut php_stream,
    mut info: *mut zval,
    mut motorola_intel: ::core::ffi::c_int,
) -> *mut php_gfxinfo {
    let mut result: *mut php_gfxinfo = ::core::ptr::null_mut::<php_gfxinfo>();
    let mut i: ::core::ffi::c_int = 0;
    let mut num_entries: ::core::ffi::c_int = 0;
    let mut dir_entry: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut ifd_size: size_t = 0;
    let mut dir_size: size_t = 0;
    let mut entry_value: size_t = 0;
    let mut width: size_t = 0 as size_t;
    let mut height: size_t = 0 as size_t;
    let mut ifd_addr: size_t = 0;
    let mut entry_tag: ::core::ffi::c_int = 0;
    let mut entry_type: ::core::ffi::c_int = 0;
    let mut ifd_data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ifd_ptr: [::core::ffi::c_char; 4] = [0; 4];
    if _php_stream_read(
        stream,
        &raw mut ifd_ptr as *mut ::core::ffi::c_char,
        4 as size_t,
    ) != 4 as ssize_t
    {
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    ifd_addr = php_ifd_get32u(
        &raw mut ifd_ptr as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        motorola_intel,
    ) as size_t;
    if _php_stream_seek(
        stream,
        ifd_addr.wrapping_sub(8 as size_t) as zend_off_t,
        1 as ::core::ffi::c_int,
    ) != 0
    {
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    ifd_size = 2 as size_t;
    ifd_data = (if 0 != 0 {
        if ifd_size <= 8 as size_t {
            _emalloc_8()
        } else if ifd_size <= 16 as size_t {
            _emalloc_16()
        } else if ifd_size <= 24 as size_t {
            _emalloc_24()
        } else if ifd_size <= 32 as size_t {
            _emalloc_32()
        } else if ifd_size <= 40 as size_t {
            _emalloc_40()
        } else if ifd_size <= 48 as size_t {
            _emalloc_48()
        } else if ifd_size <= 56 as size_t {
            _emalloc_56()
        } else if ifd_size <= 64 as size_t {
            _emalloc_64()
        } else if ifd_size <= 80 as size_t {
            _emalloc_80()
        } else if ifd_size <= 96 as size_t {
            _emalloc_96()
        } else if ifd_size <= 112 as size_t {
            _emalloc_112()
        } else if ifd_size <= 128 as size_t {
            _emalloc_128()
        } else if ifd_size <= 160 as size_t {
            _emalloc_160()
        } else if ifd_size <= 192 as size_t {
            _emalloc_192()
        } else if ifd_size <= 224 as size_t {
            _emalloc_224()
        } else if ifd_size <= 256 as size_t {
            _emalloc_256()
        } else if ifd_size <= 320 as size_t {
            _emalloc_320()
        } else if ifd_size <= 384 as size_t {
            _emalloc_384()
        } else if ifd_size <= 448 as size_t {
            _emalloc_448()
        } else if ifd_size <= 512 as size_t {
            _emalloc_512()
        } else if ifd_size <= 640 as size_t {
            _emalloc_640()
        } else if ifd_size <= 768 as size_t {
            _emalloc_768()
        } else if ifd_size <= 896 as size_t {
            _emalloc_896()
        } else if ifd_size <= 1024 as size_t {
            _emalloc_1024()
        } else if ifd_size <= 1280 as size_t {
            _emalloc_1280()
        } else if ifd_size <= 1536 as size_t {
            _emalloc_1536()
        } else if ifd_size <= 1792 as size_t {
            _emalloc_1792()
        } else if ifd_size <= 2048 as size_t {
            _emalloc_2048()
        } else if ifd_size <= 2560 as size_t {
            _emalloc_2560()
        } else if ifd_size <= 3072 as size_t {
            _emalloc_3072()
        } else if ifd_size <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(ifd_size)
        } else {
            _emalloc_huge(ifd_size)
        }
    } else {
        _emalloc(ifd_size)
    }) as *mut ::core::ffi::c_char;
    if _php_stream_read(stream, ifd_data, 2 as size_t) != 2 as ssize_t {
        _efree(ifd_data as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    num_entries = php_ifd_get16u(ifd_data as *mut ::core::ffi::c_void, motorola_intel);
    dir_size = (2 as ::core::ffi::c_int
        + 12 as ::core::ffi::c_int * num_entries
        + 4 as ::core::ffi::c_int) as size_t;
    ifd_size = dir_size;
    ifd_data =
        _erealloc(ifd_data as *mut ::core::ffi::c_void, ifd_size) as *mut ::core::ffi::c_char;
    if _php_stream_read(
        stream,
        ifd_data.offset(2 as ::core::ffi::c_int as isize),
        dir_size.wrapping_sub(2 as size_t),
    ) as size_t
        != dir_size.wrapping_sub(2 as size_t)
    {
        _efree(ifd_data as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    ifd_size = dir_size;
    let mut current_block_31: u64;
    i = 0 as ::core::ffi::c_int;
    while i < num_entries {
        dir_entry = (ifd_data as *mut ::core::ffi::c_uchar)
            .offset(2 as ::core::ffi::c_int as isize)
            .offset((i * 12 as ::core::ffi::c_int) as isize);
        entry_tag = php_ifd_get16u(
            dir_entry.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
            motorola_intel,
        );
        entry_type = php_ifd_get16u(
            dir_entry.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
            motorola_intel,
        );
        match entry_type {
            TAG_FMT_BYTE | TAG_FMT_SBYTE => {
                entry_value = *dir_entry.offset(8 as ::core::ffi::c_int as isize) as size_t;
                current_block_31 = 15925075030174552612;
            }
            TAG_FMT_USHORT => {
                entry_value = php_ifd_get16u(
                    dir_entry.offset(8 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
                    motorola_intel,
                ) as size_t;
                current_block_31 = 15925075030174552612;
            }
            TAG_FMT_SSHORT => {
                entry_value = php_ifd_get16s(
                    dir_entry.offset(8 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
                    motorola_intel,
                ) as size_t;
                current_block_31 = 15925075030174552612;
            }
            TAG_FMT_ULONG => {
                entry_value = php_ifd_get32u(
                    dir_entry.offset(8 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
                    motorola_intel,
                ) as size_t;
                current_block_31 = 15925075030174552612;
            }
            TAG_FMT_SLONG => {
                entry_value = php_ifd_get32s(
                    dir_entry.offset(8 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
                    motorola_intel,
                ) as size_t;
                current_block_31 = 15925075030174552612;
            }
            _ => {
                current_block_31 = 13056961889198038528;
            }
        }
        match current_block_31 {
            15925075030174552612 => match entry_tag {
                TAG_IMAGEWIDTH | TAG_COMP_IMAGEWIDTH => {
                    width = entry_value;
                }
                TAG_IMAGEHEIGHT | TAG_COMP_IMAGEHEIGHT => {
                    height = entry_value;
                }
                _ => {}
            },
            _ => {}
        }
        i += 1;
    }
    _efree(ifd_data as *mut ::core::ffi::c_void);
    if width != 0 && height != 0 {
        result = _ecalloc(1 as size_t, ::core::mem::size_of::<php_gfxinfo>() as size_t)
            as *mut php_gfxinfo;
        (*result).height = height as ::core::ffi::c_uint;
        (*result).width = width as ::core::ffi::c_uint;
        (*result).bits = 0 as ::core::ffi::c_uint;
        (*result).channels = 0 as ::core::ffi::c_uint;
        return result;
    }
    return ::core::ptr::null_mut::<php_gfxinfo>();
}
unsafe extern "C" fn php_handle_iff(mut stream: *mut php_stream) -> *mut php_gfxinfo {
    let mut result: *mut php_gfxinfo = ::core::ptr::null_mut::<php_gfxinfo>();
    let mut a: [::core::ffi::c_uchar; 10] = [0; 10];
    let mut chunkId: ::core::ffi::c_int = 0;
    let mut size: ::core::ffi::c_int = 0;
    let mut width: ::core::ffi::c_short = 0;
    let mut height: ::core::ffi::c_short = 0;
    let mut bits: ::core::ffi::c_short = 0;
    if _php_stream_read(
        stream,
        &raw mut a as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
        8 as size_t,
    ) != 8 as ssize_t
    {
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    if strncmp(
        (&raw mut a as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char)
            .offset(4 as ::core::ffi::c_int as isize),
        b"ILBM\0" as *const u8 as *const ::core::ffi::c_char,
        4 as size_t,
    ) != 0
        && strncmp(
            (&raw mut a as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize),
            b"PBM \0" as *const u8 as *const ::core::ffi::c_char,
            4 as size_t,
        ) != 0
    {
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    loop {
        if _php_stream_read(
            stream,
            &raw mut a as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
            8 as size_t,
        ) != 8 as ssize_t
        {
            return ::core::ptr::null_mut::<php_gfxinfo>();
        }
        chunkId = php_ifd_get32s(
            (&raw mut a as *mut ::core::ffi::c_uchar).offset(0 as ::core::ffi::c_int as isize)
                as *mut ::core::ffi::c_void,
            1 as ::core::ffi::c_int,
        );
        size = php_ifd_get32s(
            (&raw mut a as *mut ::core::ffi::c_uchar).offset(4 as ::core::ffi::c_int as isize)
                as *mut ::core::ffi::c_void,
            1 as ::core::ffi::c_int,
        );
        if size < 0 as ::core::ffi::c_int {
            return ::core::ptr::null_mut::<php_gfxinfo>();
        }
        if size & 1 as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
            if size == INT_MAX {
                return ::core::ptr::null_mut::<php_gfxinfo>();
            }
            size += 1;
        }
        if chunkId == 0x424d4844 as ::core::ffi::c_int {
            if size < 9 as ::core::ffi::c_int
                || _php_stream_read(
                    stream,
                    &raw mut a as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
                    9 as size_t,
                ) != 9 as ssize_t
            {
                return ::core::ptr::null_mut::<php_gfxinfo>();
            }
            width = php_ifd_get16s(
                (&raw mut a as *mut ::core::ffi::c_uchar).offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
            );
            height = php_ifd_get16s(
                (&raw mut a as *mut ::core::ffi::c_uchar).offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
            );
            bits = (a[8 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as ::core::ffi::c_short;
            if width as ::core::ffi::c_int > 0 as ::core::ffi::c_int
                && height as ::core::ffi::c_int > 0 as ::core::ffi::c_int
                && bits as ::core::ffi::c_int > 0 as ::core::ffi::c_int
                && (bits as ::core::ffi::c_int) < 33 as ::core::ffi::c_int
            {
                result = _ecalloc(1 as size_t, ::core::mem::size_of::<php_gfxinfo>() as size_t)
                    as *mut php_gfxinfo;
                (*result).width = width as ::core::ffi::c_uint;
                (*result).height = height as ::core::ffi::c_uint;
                (*result).bits = bits as ::core::ffi::c_uint;
                (*result).channels = 0 as ::core::ffi::c_uint;
                return result;
            }
        } else if _php_stream_seek(stream, size as zend_off_t, 1 as ::core::ffi::c_int) != 0 {
            return ::core::ptr::null_mut::<php_gfxinfo>();
        }
    }
}
unsafe extern "C" fn php_get_wbmp(
    mut stream: *mut php_stream,
    mut result: *mut *mut php_gfxinfo,
    mut check: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut width: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut height: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if _php_stream_seek(stream, 0 as zend_off_t, SEEK_SET) != 0 {
        return 0 as ::core::ffi::c_int;
    }
    if _php_stream_getc(stream) != 0 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    loop {
        i = _php_stream_getc(stream);
        if i < 0 as ::core::ffi::c_int {
            return 0 as ::core::ffi::c_int;
        }
        if !(i & 0x80 as ::core::ffi::c_int != 0) {
            break;
        }
    }
    loop {
        i = _php_stream_getc(stream);
        if i < 0 as ::core::ffi::c_int {
            return 0 as ::core::ffi::c_int;
        }
        width = width << 7 as ::core::ffi::c_int | i & 0x7f as ::core::ffi::c_int;
        if width > 2048 as ::core::ffi::c_int {
            return 0 as ::core::ffi::c_int;
        }
        if !(i & 0x80 as ::core::ffi::c_int != 0) {
            break;
        }
    }
    loop {
        i = _php_stream_getc(stream);
        if i < 0 as ::core::ffi::c_int {
            return 0 as ::core::ffi::c_int;
        }
        height = height << 7 as ::core::ffi::c_int | i & 0x7f as ::core::ffi::c_int;
        if height > 2048 as ::core::ffi::c_int {
            return 0 as ::core::ffi::c_int;
        }
        if !(i & 0x80 as ::core::ffi::c_int != 0) {
            break;
        }
    }
    if height == 0 || width == 0 {
        return 0 as ::core::ffi::c_int;
    }
    if check == 0 {
        (**result).width = width as ::core::ffi::c_uint;
        (**result).height = height as ::core::ffi::c_uint;
    }
    return IMAGE_FILETYPE_WBMP as ::core::ffi::c_int;
}
unsafe extern "C" fn php_handle_wbmp(mut stream: *mut php_stream) -> *mut php_gfxinfo {
    let mut result: *mut php_gfxinfo =
        _ecalloc(1 as size_t, ::core::mem::size_of::<php_gfxinfo>() as size_t) as *mut php_gfxinfo;
    if php_get_wbmp(stream, &raw mut result, 0 as ::core::ffi::c_int) == 0 {
        _efree(result as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    return result;
}
unsafe extern "C" fn php_get_xbm(
    mut stream: *mut php_stream,
    mut result: *mut *mut php_gfxinfo,
) -> ::core::ffi::c_int {
    let mut fline: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut iname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut type_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut offset: ::core::ffi::c_int = 0;
    let mut value: ::core::ffi::c_long = 0;
    let mut width: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut height: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    if !result.is_null() {
        *result = ::core::ptr::null_mut::<php_gfxinfo>();
    }
    if _php_stream_seek(stream, 0 as zend_off_t, SEEK_SET) != 0 {
        return 0 as ::core::ffi::c_int;
    }
    loop {
        fline = _php_stream_get_line(
            stream,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            0 as size_t,
            ::core::ptr::null_mut::<size_t>(),
        );
        if fline.is_null() {
            break;
        }
        if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            _efree(fline as *mut ::core::ffi::c_void);
            fline = ::core::ptr::null_mut::<::core::ffi::c_char>();
            break;
        } else {
            iname = _estrdup(fline);
            if sscanf(
                fline,
                b"#define %s %n\0" as *const u8 as *const ::core::ffi::c_char,
                iname,
                &raw mut offset,
            ) == 1 as ::core::ffi::c_int
            {
                *__errno_location() = 0 as ::core::ffi::c_int;
                value = strtol(
                    fline.offset(offset as isize),
                    &raw mut end,
                    10 as ::core::ffi::c_int,
                );
                if end != fline.offset(offset as isize)
                    && *__errno_location() == 0 as ::core::ffi::c_int
                    && value > 0 as ::core::ffi::c_long
                    && value <= INT_MAX as ::core::ffi::c_long
                {
                    type_0 = strrchr(iname, '_' as i32);
                    if type_0.is_null() {
                        type_0 = iname;
                    } else {
                        type_0 = type_0.offset(1);
                    }
                    if strcmp(
                        b"width\0" as *const u8 as *const ::core::ffi::c_char,
                        type_0,
                    ) == 0
                    {
                        width = value as ::core::ffi::c_uint;
                        if height != 0 {
                            _efree(iname as *mut ::core::ffi::c_void);
                            break;
                        }
                    }
                    if strcmp(
                        b"height\0" as *const u8 as *const ::core::ffi::c_char,
                        type_0,
                    ) == 0
                    {
                        height = value as ::core::ffi::c_uint;
                        if width != 0 {
                            _efree(iname as *mut ::core::ffi::c_void);
                            break;
                        }
                    }
                }
            }
            _efree(fline as *mut ::core::ffi::c_void);
            _efree(iname as *mut ::core::ffi::c_void);
        }
    }
    if !fline.is_null() {
        _efree(fline as *mut ::core::ffi::c_void);
    }
    if width != 0 && height != 0 {
        if !result.is_null() {
            *result = _ecalloc(1 as size_t, ::core::mem::size_of::<php_gfxinfo>() as size_t)
                as *mut php_gfxinfo;
            (**result).width = width;
            (**result).height = height;
        }
        return IMAGE_FILETYPE_XBM as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_handle_xbm(mut stream: *mut php_stream) -> *mut php_gfxinfo {
    let mut result: *mut php_gfxinfo = ::core::ptr::null_mut::<php_gfxinfo>();
    php_get_xbm(stream, &raw mut result);
    return result;
}
unsafe extern "C" fn php_handle_ico(mut stream: *mut php_stream) -> *mut php_gfxinfo {
    let mut result: *mut php_gfxinfo = ::core::ptr::null_mut::<php_gfxinfo>();
    let mut dim: [::core::ffi::c_uchar; 16] = [0; 16];
    let mut num_icons: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if _php_stream_read(
        stream,
        &raw mut dim as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
        2 as size_t,
    ) != 2 as ssize_t
    {
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    num_icons = ((dim[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
        << 8 as ::core::ffi::c_int)
        .wrapping_add(dim[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
        as ::core::ffi::c_int;
    if num_icons < 1 as ::core::ffi::c_int || num_icons > 255 as ::core::ffi::c_int {
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    result =
        _ecalloc(1 as size_t, ::core::mem::size_of::<php_gfxinfo>() as size_t) as *mut php_gfxinfo;
    while num_icons > 0 as ::core::ffi::c_int {
        if _php_stream_read(
            stream,
            &raw mut dim as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_uchar; 16]>() as size_t,
        ) as usize
            != ::core::mem::size_of::<[::core::ffi::c_uchar; 16]>() as usize
        {
            break;
        }
        if ((dim[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
            << 8 as ::core::ffi::c_int)
            .wrapping_add(dim[6 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
            >= (*result).bits
        {
            (*result).width = dim[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint;
            (*result).height = dim[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint;
            (*result).bits = ((dim[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                << 8 as ::core::ffi::c_int)
                .wrapping_add(dim[6 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint);
        }
        num_icons -= 1;
    }
    if 0 as ::core::ffi::c_uint == (*result).width {
        (*result).width = 256 as ::core::ffi::c_uint;
    }
    if 0 as ::core::ffi::c_uint == (*result).height {
        (*result).height = 256 as ::core::ffi::c_uint;
    }
    return result;
}
unsafe extern "C" fn php_handle_webp(mut stream: *mut php_stream) -> *mut php_gfxinfo {
    let mut result: *mut php_gfxinfo = ::core::ptr::null_mut::<php_gfxinfo>();
    let sig: [::core::ffi::c_char; 3] = [
        'V' as i32 as ::core::ffi::c_char,
        'P' as i32 as ::core::ffi::c_char,
        '8' as i32 as ::core::ffi::c_char,
    ];
    let mut buf: [::core::ffi::c_uchar; 18] = [0; 18];
    let mut format: ::core::ffi::c_char = 0;
    if _php_stream_read(
        stream,
        &raw mut buf as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
        18 as size_t,
    ) != 18 as ssize_t
    {
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    if memcmp(
        &raw mut buf as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        &raw const sig as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        3 as size_t,
    ) != 0
    {
        return ::core::ptr::null_mut::<php_gfxinfo>();
    }
    match buf[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_int {
        32 | 76 | 88 => {
            format = buf[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_char;
        }
        _ => return ::core::ptr::null_mut::<php_gfxinfo>(),
    }
    result =
        _ecalloc(1 as size_t, ::core::mem::size_of::<php_gfxinfo>() as size_t) as *mut php_gfxinfo;
    match format as ::core::ffi::c_int {
        32 => {
            (*result).width = (buf[14 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                + ((buf[15 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                    & 0x3f as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int))
                as ::core::ffi::c_uint;
            (*result).height = (buf[16 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                + ((buf[17 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                    & 0x3f as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int))
                as ::core::ffi::c_uint;
        }
        76 => {
            (*result).width = (buf[9 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                + ((buf[10 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                    & 0x3f as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
            (*result).height = ((buf[10 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                >> 6 as ::core::ffi::c_int)
                + ((buf[11 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
                    << 2 as ::core::ffi::c_int)
                + ((buf[12 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                    & 0xf as ::core::ffi::c_int)
                    << 10 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
        }
        88 => {
            (*result).width = (buf[12 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                + ((buf[13 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int)
                + ((buf[14 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
                    << 16 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
            (*result).height = (buf[15 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                + ((buf[16 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int)
                + ((buf[17 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
                    << 16 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
        }
        _ => {}
    }
    (*result).bits = 8 as ::core::ffi::c_uint;
    return result;
}
unsafe extern "C" fn php_avif_stream_read(
    mut stream: *mut ::core::ffi::c_void,
    mut num_bytes: size_t,
) -> *const uint8_t {
    let mut avif_stream: *mut php_avif_stream = stream as *mut php_avif_stream;
    if avif_stream.is_null() || (*avif_stream).stream.is_null() {
        return ::core::ptr::null::<uint8_t>();
    }
    if _php_stream_read(
        (*avif_stream).stream,
        &raw mut (*avif_stream).buffer as *mut uint8_t as *mut ::core::ffi::c_char,
        num_bytes,
    ) as size_t
        != num_bytes
    {
        (*avif_stream).stream = ::core::ptr::null_mut::<php_stream>();
        return ::core::ptr::null::<uint8_t>();
    }
    return &raw mut (*avif_stream).buffer as *mut uint8_t;
}
unsafe extern "C" fn php_avif_stream_skip(
    mut stream: *mut ::core::ffi::c_void,
    mut num_bytes: size_t,
) {
    let mut avif_stream: *mut php_avif_stream = stream as *mut php_avif_stream;
    if avif_stream.is_null() || (*avif_stream).stream.is_null() {
        return;
    }
    if _php_stream_seek(
        (*avif_stream).stream,
        num_bytes as zend_off_t,
        1 as ::core::ffi::c_int,
    ) != 0
    {
        (*avif_stream).stream = ::core::ptr::null_mut::<php_stream>();
    }
}
unsafe extern "C" fn php_handle_avif(mut stream: *mut php_stream) -> *mut php_gfxinfo {
    let mut result: *mut php_gfxinfo = ::core::ptr::null_mut::<php_gfxinfo>();
    let mut features: AvifInfoFeatures = AvifInfoFeatures {
        width: 0,
        height: 0,
        bit_depth: 0,
        num_channels: 0,
        has_gainmap: 0,
        gainmap_item_id: 0,
        primary_item_id_location: 0,
        primary_item_id_bytes: 0,
    };
    let mut avif_stream: php_avif_stream = php_avif_stream {
        stream: ::core::ptr::null_mut::<php_stream>(),
        buffer: [0; 64],
    };
    avif_stream.stream = stream;
    if AvifInfoGetFeaturesStream(
        &raw mut avif_stream as *mut ::core::ffi::c_void,
        Some(
            php_avif_stream_read
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t) -> *const uint8_t,
        ),
        Some(php_avif_stream_skip as unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t) -> ()),
        &raw mut features,
    ) as ::core::ffi::c_uint
        == kAvifInfoOk as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        result = _ecalloc(1 as size_t, ::core::mem::size_of::<php_gfxinfo>() as size_t)
            as *mut php_gfxinfo;
        (*result).width = features.width as ::core::ffi::c_uint;
        (*result).height = features.height as ::core::ffi::c_uint;
        (*result).bits = features.bit_depth as ::core::ffi::c_uint;
        (*result).channels = features.num_channels as ::core::ffi::c_uint;
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn php_is_image_avif(mut stream: *mut php_stream) -> bool {
    let mut avif_stream: php_avif_stream = php_avif_stream {
        stream: ::core::ptr::null_mut::<php_stream>(),
        buffer: [0; 64],
    };
    avif_stream.stream = stream;
    return AvifInfoIdentifyStream(
        &raw mut avif_stream as *mut ::core::ffi::c_void,
        Some(
            php_avif_stream_read
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t) -> *const uint8_t,
        ),
        Some(php_avif_stream_skip as unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t) -> ()),
    ) as ::core::ffi::c_uint
        == kAvifInfoOk as ::core::ffi::c_int as ::core::ffi::c_uint;
}
#[no_mangle]
pub unsafe extern "C" fn php_image_type_to_mime_type(
    mut image_type: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    match image_type {
        1 => return b"image/gif\0" as *const u8 as *const ::core::ffi::c_char,
        2 => return b"image/jpeg\0" as *const u8 as *const ::core::ffi::c_char,
        3 => return b"image/png\0" as *const u8 as *const ::core::ffi::c_char,
        4 | 13 => {
            return b"application/x-shockwave-flash\0" as *const u8 as *const ::core::ffi::c_char;
        }
        5 => return b"image/psd\0" as *const u8 as *const ::core::ffi::c_char,
        6 => return b"image/bmp\0" as *const u8 as *const ::core::ffi::c_char,
        7 | 8 => return b"image/tiff\0" as *const u8 as *const ::core::ffi::c_char,
        14 => return b"image/iff\0" as *const u8 as *const ::core::ffi::c_char,
        15 => return b"image/vnd.wap.wbmp\0" as *const u8 as *const ::core::ffi::c_char,
        9 => {
            return b"application/octet-stream\0" as *const u8 as *const ::core::ffi::c_char;
        }
        10 => return b"image/jp2\0" as *const u8 as *const ::core::ffi::c_char,
        16 => return b"image/xbm\0" as *const u8 as *const ::core::ffi::c_char,
        17 => {
            return b"image/vnd.microsoft.icon\0" as *const u8 as *const ::core::ffi::c_char;
        }
        18 => return b"image/webp\0" as *const u8 as *const ::core::ffi::c_char,
        19 => return b"image/avif\0" as *const u8 as *const ::core::ffi::c_char,
        20 => return b"image/heif\0" as *const u8 as *const ::core::ffi::c_char,
        0 => {}
        _ => {
            let mut handler: *const php_image_handler =
                zend_hash_index_find_ptr(&raw mut php_image_handlers, image_type as zend_ulong)
                    as *const php_image_handler;
            if !handler.is_null() {
                return (*handler).mime_type;
            }
        }
    }
    return b"application/octet-stream\0" as *const u8 as *const ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn zif_image_type_to_mime_type(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut p_image_type: zend_long = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut p_image_type,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut _s: *const ::core::ffi::c_char =
        php_image_type_to_mime_type(p_image_type as ::core::ffi::c_int);
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_image_type_to_extension(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut image_type: zend_long = 0;
    let mut inc_dot: bool = 1 as ::core::ffi::c_int != 0;
    let mut imgext: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_71: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_71 = 2168227384378665163;
            } else {
                current_block_71 = 26972500619410423;
            }
        } else {
            current_block_71 = 26972500619410423;
        }
        match current_block_71 {
            2168227384378665163 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut image_type,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_71 = 2168227384378665163;
                        } else {
                            current_block_71 = 13619784596304402172;
                        }
                    } else {
                        current_block_71 = 13619784596304402172;
                    }
                    match current_block_71 {
                        2168227384378665163 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_bool(
                                _arg,
                                &raw mut inc_dot,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_BOOL as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    match image_type {
        1 => {
            imgext = b".gif\0" as *const u8 as *const ::core::ffi::c_char;
        }
        2 => {
            imgext = b".jpeg\0" as *const u8 as *const ::core::ffi::c_char;
        }
        3 => {
            imgext = b".png\0" as *const u8 as *const ::core::ffi::c_char;
        }
        4 | 13 => {
            imgext = b".swf\0" as *const u8 as *const ::core::ffi::c_char;
        }
        5 => {
            imgext = b".psd\0" as *const u8 as *const ::core::ffi::c_char;
        }
        6 | 15 => {
            imgext = b".bmp\0" as *const u8 as *const ::core::ffi::c_char;
        }
        7 | 8 => {
            imgext = b".tiff\0" as *const u8 as *const ::core::ffi::c_char;
        }
        14 => {
            imgext = b".iff\0" as *const u8 as *const ::core::ffi::c_char;
        }
        9 => {
            imgext = b".jpc\0" as *const u8 as *const ::core::ffi::c_char;
        }
        10 => {
            imgext = b".jp2\0" as *const u8 as *const ::core::ffi::c_char;
        }
        11 => {
            imgext = b".jpx\0" as *const u8 as *const ::core::ffi::c_char;
        }
        12 => {
            imgext = b".jb2\0" as *const u8 as *const ::core::ffi::c_char;
        }
        16 => {
            imgext = b".xbm\0" as *const u8 as *const ::core::ffi::c_char;
        }
        17 => {
            imgext = b".ico\0" as *const u8 as *const ::core::ffi::c_char;
        }
        18 => {
            imgext = b".webp\0" as *const u8 as *const ::core::ffi::c_char;
        }
        19 => {
            imgext = b".avif\0" as *const u8 as *const ::core::ffi::c_char;
        }
        20 => {
            imgext = b".heif\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ => {
            let mut handler: *const php_image_handler =
                zend_hash_index_find_ptr(&raw mut php_image_handlers, image_type as zend_ulong)
                    as *const php_image_handler;
            if !handler.is_null() {
                imgext = (*handler).extension;
            }
        }
    }
    if !imgext.is_null() {
        let mut _s: *const ::core::ffi::c_char =
            imgext.offset(!inc_dot as ::core::ffi::c_int as isize) as *const ::core::ffi::c_char;
        let mut __z_1: *mut zval = return_value;
        let mut __s: *mut zend_string =
            zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z_1).value.str_0 = __s as *mut zend_string;
        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn php_getimagetype(
    mut stream: *mut php_stream,
    mut input: *const ::core::ffi::c_char,
    mut filetype: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut tmp: [::core::ffi::c_char; 12] = [0; 12];
    let mut twelve_bytes_read: ::core::ffi::c_int = 0;
    if filetype.is_null() {
        filetype = &raw mut tmp as *mut ::core::ffi::c_char;
    }
    if _php_stream_read(stream, filetype, 3 as size_t) != 3 as ssize_t {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_NOTICE,
            b"Error reading from %s!\0" as *const u8 as *const ::core::ffi::c_char,
            input,
        );
        return IMAGE_FILETYPE_UNKNOWN as ::core::ffi::c_int;
    }
    if memcmp(
        filetype as *const ::core::ffi::c_void,
        &raw const php_sig_gif as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        3 as size_t,
    ) == 0
    {
        return IMAGE_FILETYPE_GIF as ::core::ffi::c_int;
    } else if memcmp(
        filetype as *const ::core::ffi::c_void,
        &raw const php_sig_jpg as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        3 as size_t,
    ) == 0
    {
        return IMAGE_FILETYPE_JPEG as ::core::ffi::c_int;
    } else if memcmp(
        filetype as *const ::core::ffi::c_void,
        &raw const php_sig_png as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        3 as size_t,
    ) == 0
    {
        if _php_stream_read(
            stream,
            filetype.offset(3 as ::core::ffi::c_int as isize),
            5 as size_t,
        ) != 5 as ssize_t
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_NOTICE,
                b"Error reading from %s!\0" as *const u8 as *const ::core::ffi::c_char,
                input,
            );
            return IMAGE_FILETYPE_UNKNOWN as ::core::ffi::c_int;
        }
        if memcmp(
            filetype as *const ::core::ffi::c_void,
            &raw const php_sig_png as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            8 as size_t,
        ) == 0
        {
            return IMAGE_FILETYPE_PNG as ::core::ffi::c_int;
        } else {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"PNG file corrupted by ASCII conversion\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return IMAGE_FILETYPE_UNKNOWN as ::core::ffi::c_int;
        }
    } else if memcmp(
        filetype as *const ::core::ffi::c_void,
        &raw const php_sig_swf as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        3 as size_t,
    ) == 0
    {
        return IMAGE_FILETYPE_SWF as ::core::ffi::c_int;
    } else if memcmp(
        filetype as *const ::core::ffi::c_void,
        &raw const php_sig_swc as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        3 as size_t,
    ) == 0
    {
        return IMAGE_FILETYPE_SWC as ::core::ffi::c_int;
    } else if memcmp(
        filetype as *const ::core::ffi::c_void,
        &raw const php_sig_psd as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        3 as size_t,
    ) == 0
    {
        return IMAGE_FILETYPE_PSD as ::core::ffi::c_int;
    } else if memcmp(
        filetype as *const ::core::ffi::c_void,
        &raw const php_sig_bmp as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        2 as size_t,
    ) == 0
    {
        return IMAGE_FILETYPE_BMP as ::core::ffi::c_int;
    } else if memcmp(
        filetype as *const ::core::ffi::c_void,
        &raw const php_sig_jpc as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        3 as size_t,
    ) == 0
    {
        return IMAGE_FILETYPE_JPC as ::core::ffi::c_int;
    } else if memcmp(
        filetype as *const ::core::ffi::c_void,
        &raw const php_sig_riff as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        3 as size_t,
    ) == 0
    {
        if _php_stream_read(
            stream,
            filetype.offset(3 as ::core::ffi::c_int as isize),
            9 as size_t,
        ) != 9 as ssize_t
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_NOTICE,
                b"Error reading from %s!\0" as *const u8 as *const ::core::ffi::c_char,
                input,
            );
            return IMAGE_FILETYPE_UNKNOWN as ::core::ffi::c_int;
        }
        if memcmp(
            filetype.offset(8 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
            &raw const php_sig_webp as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        {
            return IMAGE_FILETYPE_WEBP as ::core::ffi::c_int;
        } else {
            return IMAGE_FILETYPE_UNKNOWN as ::core::ffi::c_int;
        }
    }
    if _php_stream_read(
        stream,
        filetype.offset(3 as ::core::ffi::c_int as isize),
        1 as size_t,
    ) != 1 as ssize_t
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_NOTICE,
            b"Error reading from %s!\0" as *const u8 as *const ::core::ffi::c_char,
            input,
        );
        return IMAGE_FILETYPE_UNKNOWN as ::core::ffi::c_int;
    }
    if memcmp(
        filetype as *const ::core::ffi::c_void,
        &raw const php_sig_tif_ii as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        4 as size_t,
    ) == 0
    {
        return IMAGE_FILETYPE_TIFF_II as ::core::ffi::c_int;
    } else if memcmp(
        filetype as *const ::core::ffi::c_void,
        &raw const php_sig_tif_mm as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        4 as size_t,
    ) == 0
    {
        return IMAGE_FILETYPE_TIFF_MM as ::core::ffi::c_int;
    } else if memcmp(
        filetype as *const ::core::ffi::c_void,
        &raw const php_sig_iff as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        4 as size_t,
    ) == 0
    {
        return IMAGE_FILETYPE_IFF as ::core::ffi::c_int;
    } else if memcmp(
        filetype as *const ::core::ffi::c_void,
        &raw const php_sig_ico as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        4 as size_t,
    ) == 0
    {
        return IMAGE_FILETYPE_ICO as ::core::ffi::c_int;
    }
    twelve_bytes_read = (_php_stream_read(
        stream,
        filetype.offset(4 as ::core::ffi::c_int as isize),
        8 as size_t,
    ) == 8 as ssize_t) as ::core::ffi::c_int;
    if twelve_bytes_read != 0
        && memcmp(
            filetype as *const ::core::ffi::c_void,
            &raw const php_sig_jp2 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            12 as size_t,
        ) == 0
    {
        return IMAGE_FILETYPE_JP2 as ::core::ffi::c_int;
    }
    if _php_stream_seek(stream, 0 as zend_off_t, SEEK_SET) == 0
        && php_is_image_avif(stream) as ::core::ffi::c_int != 0
    {
        return IMAGE_FILETYPE_AVIF as ::core::ffi::c_int;
    }
    if twelve_bytes_read != 0
        && memcmp(
            filetype.offset(4 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
            &raw const php_sig_ftyp as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        && (memcmp(
            filetype.offset(8 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
            &raw const php_sig_mif1 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
            || memcmp(
                filetype.offset(8 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
                &raw const php_sig_heic as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                4 as size_t,
            ) == 0
            || memcmp(
                filetype.offset(8 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
                &raw const php_sig_heix as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                4 as size_t,
            ) == 0)
    {
        return IMAGE_FILETYPE_HEIF as ::core::ffi::c_int;
    }
    if php_get_wbmp(
        stream,
        ::core::ptr::null_mut::<*mut php_gfxinfo>(),
        1 as ::core::ffi::c_int,
    ) != 0
    {
        return IMAGE_FILETYPE_WBMP as ::core::ffi::c_int;
    }
    if twelve_bytes_read == 0 {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_NOTICE,
            b"Error reading from %s!\0" as *const u8 as *const ::core::ffi::c_char,
            input,
        );
        return IMAGE_FILETYPE_UNKNOWN as ::core::ffi::c_int;
    }
    if php_get_xbm(stream, ::core::ptr::null_mut::<*mut php_gfxinfo>()) != 0 {
        return IMAGE_FILETYPE_XBM as ::core::ffi::c_int;
    }
    let mut h: zend_ulong = 0;
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut __ht: *const HashTable = &raw mut php_image_handlers;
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
    let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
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
            h = __h;
            zv = _z;
            let mut handler: *const php_image_handler = (*zv).value.ptr as *const php_image_handler;
            if (*handler).identify.expect("non-null function pointer")(stream) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
            {
                return h as ::core::ffi::c_int;
            }
        }
        _count = _count.wrapping_sub(1);
    }
    return IMAGE_FILETYPE_UNKNOWN as ::core::ffi::c_int;
}
unsafe extern "C" fn php_getimagesize_from_stream(
    mut stream: *mut php_stream,
    mut input: *mut ::core::ffi::c_char,
    mut info: *mut zval,
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut itype: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut result: *mut php_gfxinfo = ::core::ptr::null_mut::<php_gfxinfo>();
    let mut mime_type: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if stream.is_null() {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    itype = php_getimagetype(
        stream,
        input,
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
    );
    match itype {
        1 => {
            result = php_handle_gif(stream);
        }
        2 => {
            if !info.is_null() {
                result = php_handle_jpeg(stream, info);
            } else {
                result = php_handle_jpeg(stream, ::core::ptr::null_mut::<zval>());
            }
        }
        3 => {
            result = php_handle_png(stream);
        }
        4 => {
            result = php_handle_swf(stream);
        }
        13 => {
            result = php_handle_swc(stream);
        }
        5 => {
            result = php_handle_psd(stream);
        }
        6 => {
            result = php_handle_bmp(stream);
        }
        7 => {
            result = php_handle_tiff(
                stream,
                ::core::ptr::null_mut::<zval>(),
                0 as ::core::ffi::c_int,
            );
        }
        8 => {
            result = php_handle_tiff(
                stream,
                ::core::ptr::null_mut::<zval>(),
                1 as ::core::ffi::c_int,
            );
        }
        9 => {
            result = php_handle_jpc(stream);
        }
        10 => {
            result = php_handle_jp2(stream);
        }
        14 => {
            result = php_handle_iff(stream);
        }
        15 => {
            result = php_handle_wbmp(stream);
        }
        16 => {
            result = php_handle_xbm(stream);
        }
        17 => {
            result = php_handle_ico(stream);
        }
        18 => {
            result = php_handle_webp(stream);
        }
        19 => {
            result = php_handle_avif(stream);
        }
        20 => {
            if _php_stream_seek(stream, 0 as zend_off_t, SEEK_SET) == 0 {
                result = php_handle_avif(stream);
            }
        }
        0 => {}
        _ => {
            let mut handler: *mut php_image_handler =
                zend_hash_index_find_ptr(&raw mut php_image_handlers, itype as zend_ulong)
                    as *mut php_image_handler;
            if !handler.is_null() {
                result = (*handler).get_info.expect("non-null function pointer")(stream);
                mime_type = (*handler).mime_type;
            }
        }
    }
    if !result.is_null() {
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
        add_index_long(return_value, 0 as zend_ulong, (*result).width as zend_long);
        add_index_long(return_value, 1 as zend_ulong, (*result).height as zend_long);
        add_index_long(return_value, 2 as zend_ulong, itype as zend_long);
        if ((*result).width_unit.is_null()
            || zend_string_equals_cstr(
                (*result).width_unit,
                b"px\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as ::core::ffi::c_int
                != 0)
            && ((*result).height_unit.is_null()
                || zend_string_equals_cstr(
                    (*result).height_unit,
                    b"px\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as ::core::ffi::c_int
                    != 0)
        {
            let mut temp: [::core::ffi::c_char; 59] = [0; 59];
            ap_php_snprintf(
                &raw mut temp as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 59]>() as size_t,
                b"width=\"%d\" height=\"%d\"\0" as *const u8 as *const ::core::ffi::c_char,
                (*result).width,
                (*result).height,
            );
            add_index_string(
                return_value,
                3 as zend_ulong,
                &raw mut temp as *mut ::core::ffi::c_char,
            );
        }
        if (*result).bits != 0 as ::core::ffi::c_uint {
            add_assoc_long(
                return_value,
                b"bits\0" as *const u8 as *const ::core::ffi::c_char,
                (*result).bits as zend_long,
            );
        }
        if (*result).channels != 0 as ::core::ffi::c_uint {
            add_assoc_long(
                return_value,
                b"channels\0" as *const u8 as *const ::core::ffi::c_char,
                (*result).channels as zend_long,
            );
        }
        add_assoc_string(
            return_value,
            b"mime\0" as *const u8 as *const ::core::ffi::c_char,
            if !mime_type.is_null() {
                mime_type
            } else {
                php_image_type_to_mime_type(itype)
            },
        );
        if !(*result).width_unit.is_null() {
            add_assoc_str(
                return_value,
                b"width_unit\0" as *const u8 as *const ::core::ffi::c_char,
                (*result).width_unit,
            );
        } else {
            add_assoc_string(
                return_value,
                b"width_unit\0" as *const u8 as *const ::core::ffi::c_char,
                b"px\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if !(*result).height_unit.is_null() {
            add_assoc_str(
                return_value,
                b"height_unit\0" as *const u8 as *const ::core::ffi::c_char,
                (*result).height_unit,
            );
        } else {
            add_assoc_string(
                return_value,
                b"height_unit\0" as *const u8 as *const ::core::ffi::c_char,
                b"px\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        _efree(result as *mut ::core::ffi::c_void);
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
pub const FROM_DATA: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const FROM_PATH: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
unsafe extern "C" fn php_getimagesize_from_any(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut mode: ::core::ffi::c_int,
) {
    let mut info: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut input: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let argc: ::core::ffi::c_int = (*execute_data).This.u2.num_args as ::core::ffi::c_int;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_70: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_70 = 7385833325316299293;
            } else {
                current_block_70 = 12147880666119273379;
            }
        } else {
            current_block_70 = 12147880666119273379;
        }
        match current_block_70 {
            7385833325316299293 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut input, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_70 = 7385833325316299293;
                        } else {
                            current_block_70 = 13678349939556791712;
                        }
                    } else {
                        current_block_70 = 13678349939556791712;
                    }
                    match current_block_70 {
                        7385833325316299293 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            zend_parse_arg_zval_deref(
                                _arg,
                                &raw mut info,
                                0 as ::core::ffi::c_int != 0,
                            );
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if mode == FROM_PATH && zend_str_has_nul_byte(input) as ::core::ffi::c_int != 0 {
        zend_argument_value_error(
            1 as uint32_t,
            b"must not contain any null bytes\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if argc == 2 as ::core::ffi::c_int {
        info = zend_try_array_init(info);
        if info.is_null() {
            return;
        }
    }
    if mode == FROM_PATH {
        stream = _php_stream_open_wrapper_ex(
            &raw mut (*input).val as *mut ::core::ffi::c_char,
            b"rb\0" as *const u8 as *const ::core::ffi::c_char,
            0x10 as ::core::ffi::c_int | 0x8 as ::core::ffi::c_int | 0 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<*mut zend_string>(),
            ::core::ptr::null_mut::<php_stream_context>(),
        );
    } else {
        stream = _php_stream_memory_open(0x1 as ::core::ffi::c_int, input);
    }
    if stream.is_null() {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    php_getimagesize_from_stream(
        stream,
        &raw mut (*input).val as *mut ::core::ffi::c_char,
        info,
        execute_data,
        return_value,
    );
    _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
}
#[no_mangle]
pub unsafe extern "C" fn zif_getimagesize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_getimagesize_from_any(execute_data, return_value, FROM_PATH);
}
#[no_mangle]
pub unsafe extern "C" fn zif_getimagesizefromstring(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_getimagesize_from_any(execute_data, return_value, FROM_DATA);
}
#[no_mangle]
pub unsafe extern "C" fn zm_startup_image(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    _zend_hash_init(
        &raw mut php_image_handlers,
        4 as uint32_t,
        None,
        1 as ::core::ffi::c_int != 0,
    );
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_shutdown_image(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    zend_hash_destroy(&raw mut php_image_handlers);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_image_register_handler(
    mut handler: *const php_image_handler,
) -> ::core::ffi::c_int {
    zend_hash_index_add_ptr(
        &raw mut php_image_handlers,
        php_image_handler_next_id as zend_ulong,
        handler as *mut ::core::ffi::c_void,
    );
    zend_register_long_constant(
        (*handler).const_name,
        strlen((*handler).const_name),
        php_image_handler_next_id as zend_long,
        CONST_PERSISTENT,
        basic_functions_module.module_number,
    );
    let ref mut fresh0 = (*zend_get_constant_str(
        b"IMAGETYPE_COUNT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t).wrapping_sub(1 as size_t),
    ))
    .value
    .lval;
    *fresh0 += 1;
    let fresh1 = php_image_handler_next_id;
    php_image_handler_next_id = php_image_handler_next_id + 1;
    return fresh1;
}
#[no_mangle]
pub unsafe extern "C" fn php_image_unregister_handler(
    mut image_type: ::core::ffi::c_int,
) -> zend_result {
    return zend_hash_index_del(&raw mut php_image_handlers, image_type as zend_ulong);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
