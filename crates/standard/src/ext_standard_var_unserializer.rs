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
pub struct _zend_encoding {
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
pub struct php_serialize_data {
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
    fn memchr(
        __s: *const ::core::ffi::c_void,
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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_unmangle_property_name_ex(
        name: *const zend_string,
        class_name: *mut *const ::core::ffi::c_char,
        prop_name: *mut *const ::core::ffi::c_char,
        prop_len: *mut size_t,
    ) -> zend_result;
    fn zend_lazy_object_get_property_info_for_slot(
        obj: *mut zend_object,
        slot: *mut zval,
    ) -> *mut zend_property_info;
    fn zend_separate_class_constants_table(class_type: *mut zend_class_entry) -> *mut HashTable;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn _call_user_function_impl(
        object: *mut zval,
        function_name: *mut zval,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    ) -> zend_result;
    fn zend_call_function(
        fci: *mut zend_fcall_info,
        fci_cache: *mut zend_fcall_info_cache,
    ) -> zend_result;
    fn zend_call_known_function(
        fn_0: *mut zend_function,
        object: *mut zend_object,
        called_scope: *mut zend_class_entry,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    );
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn zend_string_finit_existing_interned(
        str: *const ::core::ffi::c_char,
        len: size_t,
        permanent: bool,
        fallible: bool,
    ) -> *mut zend_string;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_one_char_string: [*mut zend_string; 256];
    static mut zend_known_strings: *mut *mut zend_string;
    static zend_empty_array: HashTable;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_real_finit(ht: *mut HashTable, packed: bool, fallible: bool) -> zend_result;
    fn zend_hash_fextend(ht: *mut HashTable, nSize: uint32_t, packed: bool) -> zend_result;
    fn zend_hash_add_new(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_update(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_fupdate(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_del(ht: *mut HashTable, h: zend_ulong) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zend_hash_lookup(ht: *mut HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_index_lookup(ht: *mut HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_fnew_array_0() -> *mut HashTable;
    fn _zend_fnew_array(size: uint32_t) -> *mut HashTable;
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_strtod(
        s00: *const ::core::ffi::c_char,
        se: *mut *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_double;
    fn _convert_to_string(op: *mut zval);
    fn zend_string_ftolower_ex(str: *mut zend_string, persistent: bool) -> *mut zend_string;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_is_valid_class_name(name: *mut zend_string) -> bool;
    fn zend_lookup_class(name: *mut zend_string) -> *mut zend_class_entry;
    fn zend_lookup_class_ex(
        name: *mut zend_string,
        lcname: *mut zend_string,
        flags: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_verify_prop_assignable_by_ref(
        prop_info: *const zend_property_info,
        orig_val: *mut zval,
        strict: bool,
    ) -> bool;
    fn zend_ref_add_type_source(
        source_list: *mut zend_property_info_source_list,
        prop: *mut zend_property_info,
    );
    fn zend_ref_del_type_source(
        source_list: *mut zend_property_info_source_list,
        prop: *const zend_property_info,
    );
    fn zval_update_constant_ex(pp: *mut zval, scope: *mut zend_class_entry) -> zend_result;
    fn zend_get_property_info_for_slot_slow(
        obj: *mut zend_object,
        slot: *mut zval,
    ) -> *mut zend_property_info;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    static mut core_globals: _php_core_globals;
    static mut basic_globals: php_basic_globals;
    static mut php_ce_incomplete_class: *mut zend_class_entry;
    fn php_store_class_name(object: *mut zval, name: *mut zend_string);
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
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
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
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
pub type intptr_t = isize;
pub type uintptr_t = usize;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_atomic_bool_s {
    pub value: bool,
}
pub type zend_atomic_bool = zend_atomic_bool_s;
pub type zend_uchar = ::core::ffi::c_uchar;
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
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_constant {
    pub value: zval,
    pub doc_comment: *mut zend_string,
    pub attributes: *mut HashTable,
    pub ce: *mut zend_class_entry,
    pub type_0: zend_type,
}
pub type zend_class_constant = _zend_class_constant;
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
pub type php_stream_statbuf = _php_stream_statbuf;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_statbuf {
    pub sb: zend_stat_t,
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
    pub serialize: C2RustUnnamed_16,
    pub unserialize: C2RustUnnamed_15,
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
pub struct C2RustUnnamed_15 {
    pub data: *mut php_unserialize_data,
    pub level: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_unserialize_data {
    pub last: *mut var_entries,
    pub first_dtor: *mut var_dtor_entries,
    pub last_dtor: *mut var_dtor_entries,
    pub allowed_classes: *mut HashTable,
    pub ref_props: *mut HashTable,
    pub cur_depth: zend_long,
    pub max_depth: zend_long,
    pub incomplete_classes_only: bool,
    pub entries: var_entries,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct var_entries {
    pub used_slots: zend_long,
    pub next: *mut ::core::ffi::c_void,
    pub data: [*mut zval; 1018],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct var_dtor_entries {
    pub used_slots: zend_long,
    pub next: *mut ::core::ffi::c_void,
    pub data: [zval; 255],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub data: *mut php_serialize_data,
    pub level: ::core::ffi::c_uint,
}
pub type php_basic_globals = _php_basic_globals;
pub type php_unserialize_data_t = *mut php_unserialize_data;
pub const INT64_MIN: i64 = i64::MIN;
pub const INT64_MAX: i64 = i64::MAX;
pub const ZEND_LONG_MAX: zend_long = INT64_MAX;
pub const ZEND_LONG_MIN: zend_long = INT64_MIN;
pub const SIZEOF_ZEND_LONG: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_atomic_load_acquire_32(mut ptr: *const uint32_t) -> uint32_t {
    // Stable equivalent of the atomic_load_acquire intrinsic
    // (nightly-only); AtomicU32::from_ptr is stable since 1.83.
    return ::core::sync::atomic::AtomicU32::from_ptr(ptr as *mut u32)
        .load(::core::sync::atomic::Ordering::Acquire);
}
pub const _ZEND_TYPE_MASK: ::core::ffi::c_uint =
    ((1 as ::core::ffi::c_uint) << 25 as ::core::ffi::c_int).wrapping_sub(1 as ::core::ffi::c_uint);
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const HT_MAX_SIZE: ::core::ffi::c_int = 0x40000000 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
pub const IS_CONSTANT_AST: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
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
pub const GC_PROTECTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const GC_REFERENCE: ::core::ffi::c_int = IS_REFERENCE | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_REFERENCE_EX: ::core::ffi::c_int = IS_REFERENCE
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_CLASS_NAME_MAP_PTR: ::core::ffi::c_int = GC_PROTECTED;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
pub const IS_OBJ_LAZY_PROXY: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 30 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zstr_has_ce_cache(mut s: *const zend_string) -> bool {
    let mut type_info: uint32_t = zend_atomic_load_acquire_32(&raw const (*s).gc.u.type_info);
    return type_info & (IS_STR_CLASS_NAME_MAP_PTR << GC_FLAGS_SHIFT) as uint32_t != 0 as uint32_t;
}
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
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_CLASS_CONST_IS_CASE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const ZEND_ACC_VIRTUAL: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
pub const ZEND_ACC_ANON_CLASS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_ACC_ENUM: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 28 as ::core::ffi::c_int;
pub const ZEND_ACC_LINKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_ACC_ALLOW_DYNAMIC_PROPERTIES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_AST_CONSTANTS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 24 as ::core::ffi::c_int;
pub const ZEND_ACC_NOT_SERIALIZABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_get_unmangled_property_name(
    mut mangled_prop: *const zend_string,
) -> *const ::core::ffi::c_char {
    let mut class_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut prop_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    zend_unmangle_property_name_ex(
        mangled_prop,
        &raw mut class_name,
        &raw mut prop_name,
        ::core::ptr::null_mut::<size_t>(),
    );
    return prop_name;
}
#[inline(always)]
unsafe extern "C" fn zend_object_is_lazy_proxy(mut obj: *const zend_object) -> bool {
    return php_zend_type_core::flags_any_set((*obj).extra_flags, IS_OBJ_LAZY_PROXY as uint32_t);
}
#[inline(always)]
unsafe extern "C" fn zend_class_constants_table(mut ce: *mut zend_class_entry) -> *mut HashTable {
    if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_HAS_AST_CONSTANTS as uint32_t)
        && php_zend_type_core::ptr_is_present((*ce).mutable_data__ptr.is_null())
    {
        let mut mutable_data: *mut zend_class_mutable_data =
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*ce).mutable_data__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void) as *mut zend_class_mutable_data;
        if php_zend_type_core::ptr_is_present(mutable_data.is_null()) && php_zend_type_core::ptr_is_present((*mutable_data).constants_table.is_null()) {
            return (*mutable_data).constants_table;
        } else {
            return zend_separate_class_constants_table(ce);
        }
    } else {
        return &raw mut (*ce).constants_table;
    };
}
#[inline(always)]
unsafe extern "C" fn _array_finit_ex(
    mut arg: *mut zval,
    mut size: size_t,
    mut packed: bool,
) -> bool {
    let mut ht: *mut zend_array = if 0 != 0 {
        if size as uint32_t <= HT_MIN_SIZE as uint32_t {
            _zend_fnew_array_0() as *mut zend_array
        } else {
            _zend_fnew_array(size as uint32_t) as *mut zend_array
        }
    } else {
        _zend_fnew_array(size as uint32_t) as *mut zend_array
    };
    if php_zend_type_core::ptr_is_absent(ht.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*arg).u1.type_info = IS_NULL as uint32_t;
        return php_zend_type_core::value_is_nonzero(false_0);
    }
    if (zend_hash_real_finit(ht as *mut HashTable, packed, 1 as ::core::ffi::c_int != 0)
        as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        _efree(ht as *mut ::core::ffi::c_void);
        (*arg).u1.type_info = IS_NULL as uint32_t;
        return php_zend_type_core::value_is_nonzero(false_0);
    }
    let mut __arr: *mut zend_array = ht;
    let mut __z: *mut zval = arg;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    return php_zend_type_core::value_is_nonzero(true_0);
}
#[inline(always)]
unsafe extern "C" fn zend_call_known_instance_method(
    mut fn_0: *mut zend_function,
    mut object: *mut zend_object,
    mut retval_ptr: *mut zval,
    mut param_count: uint32_t,
    mut params: *mut zval,
) {
    zend_call_known_function(
        fn_0,
        object,
        (*object).ce as *mut zend_class_entry,
        retval_ptr,
        param_count,
        params,
        ::core::ptr::null_mut::<HashTable>(),
    );
}
#[inline(always)]
unsafe extern "C" fn zend_call_known_instance_method_with_1_params(
    mut fn_0: *mut zend_function,
    mut object: *mut zend_object,
    mut retval_ptr: *mut zval,
    mut param: *mut zval,
) {
    zend_call_known_instance_method(fn_0, object, retval_ptr, 1 as uint32_t, param);
}
#[inline(always)]
unsafe extern "C" fn ZVAL_FSTRINGL(
    mut z: *mut zval,
    mut s: *const ::core::ffi::c_char,
    mut l: size_t,
) -> bool {
    let mut str: *mut zend_string =
        zend_string_finit(s, l, php_zend_type_core::value_is_nonzero(false_0), php_zend_type_core::value_is_nonzero(true_0)) as *mut zend_string;
    if php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut __z: *mut zval = z;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return php_zend_type_core::value_is_nonzero(false_0);
    }
    let mut __z_0: *mut zval = z;
    let mut __s_0: *mut zend_string = str;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    return php_zend_type_core::value_is_nonzero(true_0);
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
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
    return zend_string_falloc(len, persistent, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn zend_string_safe_falloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if persistent as ::core::ffi::c_int != 0 {
        _safe_malloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if fallible as ::core::ffi::c_int != 0 {
        _safe_femalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else {
        _safe_emalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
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
        | (if persistent as ::core::ffi::c_int != 0 {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = n.wrapping_mul(m).wrapping_add(l);
    return ret;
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
unsafe extern "C" fn zend_string_finit(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string =
        zend_string_safe_falloc(len, 1 as size_t, 0 as size_t, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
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
unsafe extern "C" fn zend_string_finit_fast(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut fallible: bool,
) -> *mut zend_string {
    if len > 1 as size_t {
        return zend_string_finit(str, len, 0 as ::core::ffi::c_int != 0, fallible);
    } else if php_zend_type_core::value_is_zero(len) {
        return zend_empty_string;
    } else {
        return zend_one_char_string[*str as zend_uchar as usize];
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_efree(mut s: *mut zend_string) {
    _efree(s as *mut ::core::ffi::c_void);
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
pub const HASH_NOMEM: *mut zval = -(1 as ::core::ffi::c_int) as *mut zval;
#[inline(always)]
unsafe extern "C" fn zend_hash_exists(mut ht: *const HashTable, mut key: *mut zend_string) -> bool {
    return !zend_hash_find(ht, key).is_null();
}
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
    if (*tmp as ::core::ffi::c_int > '9' as i32) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return 0 as ::core::ffi::c_int != 0;
    } else if (*tmp as ::core::ffi::c_int) < '0' as i32 {
        if *tmp as ::core::ffi::c_int != '-' as i32 {
            return 0 as ::core::ffi::c_int != 0;
        }
        tmp = tmp.offset(1);
        if *tmp as ::core::ffi::c_int > '9' as i32 || (*tmp as ::core::ffi::c_int) < '0' as i32 {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    return _zend_handle_numeric_str_ex(key, length, idx);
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
            as ::core::ffi::c_long
            != 0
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
    return zend_hash_index_fupdate_ptr(ht, h, pData, php_zend_type_core::value_is_nonzero(false_0));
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
#[inline(always)]
unsafe extern "C" fn zend_hash_index_find_ptr(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_index_find(ht, h);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn i_zval_ptr_dtor(mut zval_ptr: *mut zval) {
    if (*zval_ptr).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
        let mut ref_0: *mut zend_refcounted = (*zval_ptr).value.counted;
        if zend_gc_delref(&raw mut (*ref_0).gc) == 0 {
            rc_dtor_func(ref_0);
        } else {
            gc_check_possible_root(ref_0);
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_str(mut zval_ptr: *mut zval) {
    if (*zval_ptr).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int
        && zval_delref_p(zval_ptr) == 0
    {
        _efree((*zval_ptr).value.str_0 as *mut ::core::ffi::c_void);
    }
}
#[inline(always)]
unsafe extern "C" fn gc_check_possible_root(mut ref_0: *mut zend_refcounted) {
    if ((*ref_0).gc.u.type_info
        == (10 as ::core::ffi::c_int
            | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
            as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        let mut zv: *mut zval = &raw mut (*(ref_0 as *mut zend_reference)).val;
        if !((*zv).u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE
            != 0 as ::core::ffi::c_int)
        {
            return;
        }
        ref_0 = (*zv).value.counted;
    }
    if ((*ref_0).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
                as uint32_t)
        == 0 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        gc_possible_root(ref_0);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_string_ftolower(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_ftolower_ex(str, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline]
unsafe extern "C" fn zend_get_property_info_for_slot(
    mut obj: *mut zend_object,
    mut slot: *mut zval,
) -> *mut zend_property_info {
    if zend_object_is_lazy_proxy(obj) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return zend_lazy_object_get_property_info_for_slot(obj, slot as *mut zval)
            as *mut zend_property_info;
    }
    let mut table: *mut *mut zend_property_info =
        (*(*obj).ce).properties_info_table as *mut *mut zend_property_info;
    let mut prop_num: intptr_t =
        slot.offset_from(&raw mut (*obj).properties_table as *mut zval) as intptr_t;
    if !(*table.offset(prop_num as isize)).is_null() {
        return *table.offset(prop_num as isize);
    } else {
        return zend_get_property_info_for_slot_slow(obj, slot);
    };
}
#[inline]
unsafe extern "C" fn zend_get_typed_property_info_for_slot(
    mut obj: *mut zend_object,
    mut slot: *mut zval,
) -> *mut zend_property_info {
    let mut prop_info: *mut zend_property_info = zend_get_property_info_for_slot(obj, slot);
    if php_zend_type_core::ptr_is_present(prop_info.is_null())
        && (*prop_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t
    {
        return prop_info;
    }
    return ::core::ptr::null_mut::<zend_property_info>();
}
pub const VAR_ENTRIES_MAX: ::core::ffi::c_int = 1018 as ::core::ffi::c_int;
pub const VAR_DTOR_ENTRIES_MAX: ::core::ffi::c_int = 255 as ::core::ffi::c_int;
pub const VAR_WAKEUP_FLAG: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const VAR_UNSERIALIZE_FLAG: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn php_var_unserialize_init() -> php_unserialize_data_t {
    let mut d: php_unserialize_data_t = ::core::ptr::null_mut::<php_unserialize_data>();
    if php_zend_type_core::value_is_nonzero(basic_globals.serialize_lock) || php_zend_type_core::value_is_zero(basic_globals.unserialize.level) {
        d = (if 0 != 0 {
            if ::core::mem::size_of::<php_unserialize_data>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<php_unserialize_data>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<php_unserialize_data>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<php_unserialize_data>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<php_unserialize_data>() as size_t)
        }) as php_unserialize_data_t;
        (*d).last = &raw mut (*d).entries;
        (*d).last_dtor = ::core::ptr::null_mut::<var_dtor_entries>();
        (*d).first_dtor = (*d).last_dtor;
        (*d).allowed_classes = ::core::ptr::null_mut::<HashTable>();
        (*d).ref_props = ::core::ptr::null_mut::<HashTable>();
        (*d).cur_depth = 0 as zend_long;
        (*d).max_depth = basic_globals.unserialize_max_depth;
        (*d).incomplete_classes_only = php_zend_type_core::value_is_nonzero(false_0);
        (*d).entries.used_slots = 0 as zend_long;
        (*d).entries.next = NULL_0;
        if php_zend_type_core::value_is_zero(basic_globals.serialize_lock) {
            basic_globals.unserialize.data = d as *mut php_unserialize_data;
            basic_globals.unserialize.level = 1 as ::core::ffi::c_uint;
        }
    } else {
        d = basic_globals.unserialize.data as php_unserialize_data_t;
        basic_globals.unserialize.level = basic_globals.unserialize.level.wrapping_add(1);
    }
    return d;
}
#[no_mangle]
pub unsafe extern "C" fn php_var_unserialize_destroy(mut d: php_unserialize_data_t) {
    if php_zend_type_core::value_is_nonzero(basic_globals.serialize_lock) {
        var_destroy(&raw mut d);
        _efree(d as *mut ::core::ffi::c_void);
    } else {
        basic_globals.unserialize.level = basic_globals.unserialize.level.wrapping_sub(1);
        if php_zend_type_core::value_is_zero(basic_globals.unserialize.level) {
            basic_globals.unserialize.data = ::core::ptr::null_mut::<php_unserialize_data>();
            var_destroy(&raw mut d);
            _efree(d as *mut ::core::ffi::c_void);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_var_unserialize_get_allowed_classes(
    mut d: php_unserialize_data_t,
) -> *mut HashTable {
    return (*d).allowed_classes;
}
#[no_mangle]
pub unsafe extern "C" fn php_var_unserialize_set_allowed_classes(
    mut d: php_unserialize_data_t,
    mut classes: *mut HashTable,
) {
    (*d).allowed_classes = classes;
}
#[no_mangle]
pub unsafe extern "C" fn php_var_unserialize_set_incomplete_classes_only(
    mut d: php_unserialize_data_t,
    mut incomplete_classes_only: bool,
) {
    (*d).incomplete_classes_only = incomplete_classes_only;
}
#[no_mangle]
pub unsafe extern "C" fn php_var_unserialize_set_max_depth(
    mut d: php_unserialize_data_t,
    mut max_depth: zend_long,
) {
    (*d).max_depth = max_depth;
}
#[no_mangle]
pub unsafe extern "C" fn php_var_unserialize_get_max_depth(
    mut d: php_unserialize_data_t,
) -> zend_long {
    return (*d).max_depth;
}
#[no_mangle]
pub unsafe extern "C" fn php_var_unserialize_set_cur_depth(
    mut d: php_unserialize_data_t,
    mut cur_depth: zend_long,
) {
    (*d).cur_depth = cur_depth;
}
#[no_mangle]
pub unsafe extern "C" fn php_var_unserialize_get_cur_depth(
    mut d: php_unserialize_data_t,
) -> zend_long {
    return (*d).cur_depth;
}
#[inline]
unsafe extern "C" fn var_push(mut var_hashx: *mut php_unserialize_data_t, mut rval: *mut zval) {
    let mut var_hash: *mut var_entries = (**var_hashx).last;
    if (*var_hash).used_slots == VAR_ENTRIES_MAX as zend_long {
        var_hash = (if 0 != 0 {
            if ::core::mem::size_of::<var_entries>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<var_entries>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(::core::mem::size_of::<var_entries>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<var_entries>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<var_entries>() as size_t)
        }) as *mut var_entries;
        (*var_hash).used_slots = 0 as zend_long;
        (*var_hash).next = ::core::ptr::null_mut::<::core::ffi::c_void>();
        (*(**var_hashx).last).next = var_hash as *mut ::core::ffi::c_void;
        (**var_hashx).last = var_hash;
    }
    let fresh2 = (*var_hash).used_slots;
    (*var_hash).used_slots = (*var_hash).used_slots + 1;
    (*var_hash).data[fresh2 as usize] = rval;
}
#[no_mangle]
pub unsafe extern "C" fn var_push_dtor(
    mut var_hashx: *mut php_unserialize_data_t,
    mut rval: *mut zval,
) {
    if (*rval).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
        let mut tmp_var_0: *mut zval = var_tmp_var(var_hashx);
        if php_zend_type_core::ptr_is_absent(tmp_var_0.is_null()) {
            return;
        }
        let mut _z1: *mut zval = tmp_var_0;
        let mut _z2: *const zval = rval;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
    }
}
#[inline(never)]
unsafe extern "C" fn var_push_dtor_value(
    mut var_hashx: *mut php_unserialize_data_t,
    mut rval: *mut zval,
) {
    if (*rval).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
        let mut tmp_var_0: *mut zval = var_tmp_var(var_hashx);
        if php_zend_type_core::ptr_is_absent(tmp_var_0.is_null()) {
            return;
        }
        let mut _z1: *mut zval = tmp_var_0;
        let mut _z2: *const zval = rval;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    }
}
#[inline(always)]
unsafe extern "C" fn tmp_var(
    mut var_hashx: *mut php_unserialize_data_t,
    mut num: zend_long,
) -> *mut zval {
    let mut var_hash: *mut var_dtor_entries = ::core::ptr::null_mut::<var_dtor_entries>();
    let mut used_slots: zend_long = 0;
    if php_zend_type_core::ptr_is_absent(var_hashx.is_null()) || php_zend_type_core::ptr_is_absent((*var_hashx).is_null()) || num < 1 as zend_long {
        return ::core::ptr::null_mut::<zval>();
    }
    var_hash = (**var_hashx).last_dtor;
    if php_zend_type_core::ptr_is_absent(var_hash.is_null()) || (*var_hash).used_slots + num > VAR_DTOR_ENTRIES_MAX as zend_long {
        var_hash = (if 0 != 0 {
            if ::core::mem::size_of::<var_dtor_entries>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<var_dtor_entries>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<var_dtor_entries>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<var_dtor_entries>() as size_t)
        }) as *mut var_dtor_entries;
        (*var_hash).used_slots = 0 as zend_long;
        (*var_hash).next = ::core::ptr::null_mut::<::core::ffi::c_void>();
        if (**var_hashx).first_dtor.is_null() {
            (**var_hashx).first_dtor = var_hash;
        } else {
            (*(**var_hashx).last_dtor).next = var_hash as *mut ::core::ffi::c_void;
        }
        (**var_hashx).last_dtor = var_hash;
    }
    used_slots = (*var_hash).used_slots;
    while (*var_hash).used_slots < used_slots + num {
        (*var_hash).data[(*var_hash).used_slots as usize]
            .u1
            .type_info = IS_UNDEF as uint32_t;
        (*var_hash).data[(*var_hash).used_slots as usize].u2.extra = 0 as uint32_t;
        (*var_hash).used_slots += 1;
    }
    return (&raw mut (*var_hash).data as *mut zval).offset(used_slots as isize) as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn var_tmp_var(mut var_hashx: *mut php_unserialize_data_t) -> *mut zval {
    return tmp_var(var_hashx, 1 as zend_long);
}
#[no_mangle]
pub unsafe extern "C" fn var_replace(
    mut var_hashx: *mut php_unserialize_data_t,
    mut ozval: *mut zval,
    mut nzval: *mut zval,
) {
    let mut i: zend_long = 0;
    let mut var_hash: *mut var_entries = &raw mut (**var_hashx).entries;
    while php_zend_type_core::ptr_is_present(var_hash.is_null()) {
        i = 0 as zend_long;
        while i < (*var_hash).used_slots {
            if (*var_hash).data[i as usize] == ozval {
                (*var_hash).data[i as usize] = nzval;
            }
            i += 1;
        }
        var_hash = (*var_hash).next as *mut var_entries;
    }
}
unsafe extern "C" fn var_access(
    mut var_hashx: *mut php_unserialize_data_t,
    mut id: zend_long,
) -> *mut zval {
    let mut var_hash: *mut var_entries = &raw mut (**var_hashx).entries;
    while id >= VAR_ENTRIES_MAX as zend_long
        && php_zend_type_core::ptr_is_present(var_hash.is_null())
        && (*var_hash).used_slots == VAR_ENTRIES_MAX as zend_long
    {
        var_hash = (*var_hash).next as *mut var_entries;
        id -= VAR_ENTRIES_MAX as zend_long;
    }
    if php_zend_type_core::ptr_is_absent(var_hash.is_null()) {
        return ::core::ptr::null_mut::<zval>();
    }
    if php_zend_type_core::value_is_negative(id) || id >= (*var_hash).used_slots {
        return ::core::ptr::null_mut::<zval>();
    }
    return (*var_hash).data[id as usize];
}
#[no_mangle]
pub unsafe extern "C" fn var_destroy(mut var_hashx: *mut php_unserialize_data_t) {
    let mut next: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut i: zend_long = 0;
    let mut var_hash: *mut var_entries = (**var_hashx).entries.next as *mut var_entries;
    let mut var_dtor_hash: *mut var_dtor_entries = (**var_hashx).first_dtor;
    let mut delayed_call_failed: bool = 0 as ::core::ffi::c_int != 0;
    while php_zend_type_core::ptr_is_present(var_hash.is_null()) {
        next = (*var_hash).next;
        if 0 != 0 {
            if ::core::mem::size_of::<var_entries>() as usize <= 8 as usize {
                _efree_8(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 16 as usize {
                _efree_16(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 24 as usize {
                _efree_24(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 32 as usize {
                _efree_32(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 40 as usize {
                _efree_40(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 48 as usize {
                _efree_48(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 56 as usize {
                _efree_56(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 64 as usize {
                _efree_64(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 80 as usize {
                _efree_80(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 96 as usize {
                _efree_96(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 112 as usize {
                _efree_112(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 128 as usize {
                _efree_128(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 160 as usize {
                _efree_160(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 192 as usize {
                _efree_192(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 224 as usize {
                _efree_224(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 256 as usize {
                _efree_256(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 320 as usize {
                _efree_320(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 384 as usize {
                _efree_384(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 448 as usize {
                _efree_448(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 512 as usize {
                _efree_512(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 640 as usize {
                _efree_640(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 768 as usize {
                _efree_768(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 896 as usize {
                _efree_896(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 1024 as usize {
                _efree_1024(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 1280 as usize {
                _efree_1280(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 1536 as usize {
                _efree_1536(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 1792 as usize {
                _efree_1792(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 2048 as usize {
                _efree_2048(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 2560 as usize {
                _efree_2560(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= 3072 as usize {
                _efree_3072(var_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_entries>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _efree_large(
                    var_hash as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<var_entries>() as size_t,
                );
            } else {
                _efree_huge(
                    var_hash as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<var_entries>() as size_t,
                );
            }
        } else {
            _efree(var_hash as *mut ::core::ffi::c_void);
        }
        var_hash = next as *mut var_entries;
    }
    while php_zend_type_core::ptr_is_present(var_dtor_hash.is_null()) {
        i = 0 as zend_long;
        while i < (*var_dtor_hash).used_slots {
            let mut zv: *mut zval =
                (&raw mut (*var_dtor_hash).data as *mut zval).offset(i as isize) as *mut zval;
            if (*zv).u2.extra == VAR_WAKEUP_FLAG as uint32_t {
                if !delayed_call_failed {
                    let mut retval: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut fci: zend_fcall_info = _zend_fcall_info {
                        size: 0,
                        function_name: _zval_struct {
                            value: _zend_value { lval: 0 },
                            u1: C2RustUnnamed_0 { type_info: 0 },
                            u2: C2RustUnnamed { next: 0 },
                        },
                        retval: ::core::ptr::null::<zval>() as *mut zval,
                        params: ::core::ptr::null::<zval>() as *mut zval,
                        object: ::core::ptr::null::<zend_object>() as *mut zend_object,
                        param_count: 0,
                        named_params: ::core::ptr::null::<HashTable>() as *mut HashTable,
                    };
                    let mut fci_cache: zend_fcall_info_cache = _zend_fcall_info_cache {
                        function_handler: ::core::ptr::null::<zend_function>()
                            as *mut zend_function,
                        calling_scope: ::core::ptr::null::<zend_class_entry>()
                            as *mut zend_class_entry,
                        called_scope: ::core::ptr::null::<zend_class_entry>()
                            as *mut zend_class_entry,
                        object: ::core::ptr::null::<zend_object>() as *mut zend_object,
                        closure: ::core::ptr::null::<zend_object>() as *mut zend_object,
                    };
                    fci.size = ::core::mem::size_of::<zend_fcall_info>() as usize as size_t;
                    fci.object = (*zv).value.obj as *mut zend_object;
                    fci.retval = &raw mut retval;
                    fci.param_count = 0 as uint32_t;
                    fci.params = ::core::ptr::null_mut::<zval>();
                    fci.named_params = ::core::ptr::null_mut::<HashTable>();
                    fci.function_name.u1.type_info = IS_UNDEF as uint32_t;
                    fci_cache.function_handler = zend_hash_find_ptr(
                        &raw mut (*(*fci.object).ce).function_table,
                        *zend_known_strings.offset(ZEND_STR_WAKEUP as ::core::ffi::c_int as isize),
                    ) as *mut zend_function;
                    fci_cache.object = fci.object;
                    fci_cache.called_scope = (*fci.object).ce as *mut zend_class_entry;
                    basic_globals.serialize_lock = basic_globals.serialize_lock.wrapping_add(1);
                    if zend_call_function(&raw mut fci, &raw mut fci_cache) as ::core::ffi::c_int
                        == FAILURE as ::core::ffi::c_int
                        || zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF
                        || (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                    {
                        delayed_call_failed = 1 as ::core::ffi::c_int != 0;
                        (*(*zv).value.obj).gc.u.type_info |=
                            (((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                << GC_FLAGS_SHIFT) as uint32_t;
                    }
                    basic_globals.serialize_lock = basic_globals.serialize_lock.wrapping_sub(1);
                    zval_ptr_dtor(&raw mut retval);
                } else {
                    (*(*zv).value.obj).gc.u.type_info |=
                        (((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                }
            } else if (*zv).u2.extra == VAR_UNSERIALIZE_FLAG as uint32_t {
                if !delayed_call_failed {
                    let mut param: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut _z1: *mut zval = &raw mut param;
                    let mut _z2: *const zval = (&raw mut (*var_dtor_hash).data as *mut zval)
                        .offset((i + 1 as zend_long) as isize)
                        as *mut zval;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
                        zend_gc_addref(&raw mut (*_gc).gc);
                    }
                    basic_globals.serialize_lock = basic_globals.serialize_lock.wrapping_add(1);
                    zend_call_known_instance_method_with_1_params(
                        (*(*(*zv).value.obj).ce).__unserialize as *mut zend_function,
                        (*zv).value.obj as *mut zend_object,
                        ::core::ptr::null_mut::<zval>(),
                        &raw mut param,
                    );
                    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null())
                        || (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                    {
                        delayed_call_failed = 1 as ::core::ffi::c_int != 0;
                        (*(*zv).value.obj).gc.u.type_info |=
                            (((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                << GC_FLAGS_SHIFT) as uint32_t;
                    }
                    basic_globals.serialize_lock = basic_globals.serialize_lock.wrapping_sub(1);
                    zval_ptr_dtor(&raw mut param);
                } else {
                    (*(*zv).value.obj).gc.u.type_info |=
                        (((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                }
            }
            i_zval_ptr_dtor(zv as *mut zval);
            i += 1;
        }
        next = (*var_dtor_hash).next;
        if 0 != 0 {
            if ::core::mem::size_of::<var_dtor_entries>() as usize <= 8 as usize {
                _efree_8(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 16 as usize {
                _efree_16(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 24 as usize {
                _efree_24(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 32 as usize {
                _efree_32(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 40 as usize {
                _efree_40(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 48 as usize {
                _efree_48(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 56 as usize {
                _efree_56(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 64 as usize {
                _efree_64(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 80 as usize {
                _efree_80(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 96 as usize {
                _efree_96(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 112 as usize {
                _efree_112(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 128 as usize {
                _efree_128(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 160 as usize {
                _efree_160(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 192 as usize {
                _efree_192(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 224 as usize {
                _efree_224(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 256 as usize {
                _efree_256(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 320 as usize {
                _efree_320(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 384 as usize {
                _efree_384(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 448 as usize {
                _efree_448(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 512 as usize {
                _efree_512(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 640 as usize {
                _efree_640(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 768 as usize {
                _efree_768(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 896 as usize {
                _efree_896(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 1024 as usize {
                _efree_1024(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 1280 as usize {
                _efree_1280(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 1536 as usize {
                _efree_1536(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 1792 as usize {
                _efree_1792(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 2048 as usize {
                _efree_2048(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 2560 as usize {
                _efree_2560(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= 3072 as usize {
                _efree_3072(var_dtor_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<var_dtor_entries>() as usize <= ZEND_MM_MAX_LARGE_SIZE
            {
                _efree_large(
                    var_dtor_hash as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<var_dtor_entries>() as size_t,
                );
            } else {
                _efree_huge(
                    var_dtor_hash as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<var_dtor_entries>() as size_t,
                );
            }
        } else {
            _efree(var_dtor_hash as *mut ::core::ffi::c_void);
        }
        var_dtor_hash = next as *mut var_dtor_entries;
    }
    if !(**var_hashx).ref_props.is_null() {
        zend_hash_destroy((**var_hashx).ref_props);
        if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _efree_8((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _efree_16((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _efree_24((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _efree_32((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _efree_40((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _efree_48((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _efree_56((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _efree_64((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _efree_80((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _efree_96((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _efree_112((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _efree_128((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _efree_160((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _efree_192((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _efree_224((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _efree_256((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _efree_320((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _efree_384((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _efree_448((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _efree_512((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _efree_640((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _efree_768((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _efree_896((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _efree_1024((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _efree_1280((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _efree_1536((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _efree_1792((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _efree_2048((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _efree_2560((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _efree_3072((**var_hashx).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _efree_large(
                    (**var_hashx).ref_props as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            } else {
                _efree_huge(
                    (**var_hashx).ref_props as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            }
        } else {
            _efree((**var_hashx).ref_props as *mut ::core::ffi::c_void);
        }
    }
}
unsafe extern "C" fn unserialize_str(
    mut p: *mut *const ::core::ffi::c_uchar,
    mut len: size_t,
    mut maxlen: size_t,
) -> *mut zend_string {
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut str: *mut zend_string =
        zend_string_falloc(len, 0 as ::core::ffi::c_int != 0, php_zend_type_core::value_is_nonzero(true_0)) as *mut zend_string;
    if php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return ::core::ptr::null_mut::<zend_string>();
    }
    let mut end: *mut ::core::ffi::c_uchar =
        (*(p as *mut *mut ::core::ffi::c_uchar)).offset(maxlen as isize);
    i = 0 as size_t;
    while i < len {
        if *p >= end as *const ::core::ffi::c_uchar {
            zend_string_efree(str as *mut zend_string);
            return ::core::ptr::null_mut::<zend_string>();
        }
        if **p as ::core::ffi::c_int != '\\' as i32 {
            *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(i as isize) =
                **p as ::core::ffi::c_char;
        } else {
            let mut ch: ::core::ffi::c_uchar = 0 as ::core::ffi::c_uchar;
            j = 0 as size_t;
            while j < 2 as size_t {
                *p = (*p).offset(1);
                if **p as ::core::ffi::c_int >= '0' as i32
                    && **p as ::core::ffi::c_int <= '9' as i32
                {
                    ch = (((ch as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        + (**p as ::core::ffi::c_int - '0' as i32))
                        as ::core::ffi::c_uchar;
                } else if **p as ::core::ffi::c_int >= 'a' as i32
                    && **p as ::core::ffi::c_int <= 'f' as i32
                {
                    ch = (((ch as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        + (**p as ::core::ffi::c_int - 'a' as i32 + 10 as ::core::ffi::c_int))
                        as ::core::ffi::c_uchar;
                } else if **p as ::core::ffi::c_int >= 'A' as i32
                    && **p as ::core::ffi::c_int <= 'F' as i32
                {
                    ch = (((ch as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        + (**p as ::core::ffi::c_int - 'A' as i32 + 10 as ::core::ffi::c_int))
                        as ::core::ffi::c_uchar;
                } else {
                    zend_string_efree(str as *mut zend_string);
                    return ::core::ptr::null_mut::<zend_string>();
                }
                j = j.wrapping_add(1);
            }
            *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(i as isize) =
                ch as ::core::ffi::c_char;
        }
        *p = (*p).offset(1);
        i = i.wrapping_add(1);
    }
    *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(i as isize) =
        0 as ::core::ffi::c_char;
    (*str).len = i;
    return str;
}
#[inline]
unsafe extern "C" fn unserialize_allowed_class(
    mut lcname: *mut zend_string,
    mut var_hashx: *mut php_unserialize_data_t,
) -> ::core::ffi::c_int {
    let mut classes: *mut HashTable = (**var_hashx).allowed_classes;
    if php_zend_type_core::ptr_is_absent(classes.is_null()) {
        return 1 as ::core::ffi::c_int;
    }
    if zend_hash_num_elements(classes) == 0 {
        return 0 as ::core::ffi::c_int;
    }
    return zend_hash_exists(classes, lcname as *mut zend_string) as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn parse_iv2(
    mut p: *const ::core::ffi::c_uchar,
    mut q: *mut *const ::core::ffi::c_uchar,
) -> zend_long {
    let mut result: zend_ulong = 0 as zend_ulong;
    let mut neg: zend_ulong = 0 as zend_ulong;
    let mut start: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    if *p as ::core::ffi::c_int == '-' as i32 {
        neg = 1 as zend_ulong;
        p = p.offset(1);
    } else if (*p as ::core::ffi::c_int == '+' as i32) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        p = p.offset(1);
    }
    while (*p as ::core::ffi::c_int == '0' as i32) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        p = p.offset(1);
    }
    start = p;
    while *p as ::core::ffi::c_int >= '0' as i32 && *p as ::core::ffi::c_int <= '9' as i32 {
        result = result
            .wrapping_mul(10 as zend_ulong)
            .wrapping_add((*p as zend_ulong).wrapping_sub('0' as i32 as zend_ulong));
        p = p.offset(1);
    }
    if php_zend_type_core::ptr_is_present(q.is_null()) {
        *q = p;
    }
    if (p.offset_from(start) as ::core::ffi::c_long
        > (20 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as ::core::ffi::c_long)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
        || SIZEOF_ZEND_LONG == 4 as ::core::ffi::c_int
            && (p.offset_from(start) as ::core::ffi::c_long
                == (20 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as ::core::ffi::c_long)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            && (*start as ::core::ffi::c_int > '2' as i32) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
        || (result > (9223372036854775807 as zend_ulong).wrapping_add(neg)) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Numerical result out of range\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return if php_zend_type_core::value_is_zero(neg) {
            ZEND_LONG_MAX as zend_long
        } else {
            ZEND_LONG_MIN as zend_long
        };
    }
    return (if php_zend_type_core::value_is_zero(neg) {
        result
    } else {
        result.wrapping_neg()
    }) as zend_long;
}
#[inline]
unsafe extern "C" fn parse_iv(mut p: *const ::core::ffi::c_uchar) -> zend_long {
    return parse_iv2(p, ::core::ptr::null_mut::<*const ::core::ffi::c_uchar>());
}
#[inline]
unsafe extern "C" fn parse_uiv(mut p: *const ::core::ffi::c_uchar) -> size_t {
    let mut cursor: ::core::ffi::c_uchar = 0;
    let mut result: size_t = 0 as size_t;
    loop {
        cursor = *p;
        if !(cursor as ::core::ffi::c_int >= '0' as i32
            && cursor as ::core::ffi::c_int <= '9' as i32)
        {
            break;
        }
        result = result.wrapping_mul(10 as size_t).wrapping_add(
            (cursor as ::core::ffi::c_int
                - '0' as i32 as ::core::ffi::c_uchar as ::core::ffi::c_int) as size_t,
        );
        p = p.offset(1);
    }
    return result;
}
#[inline(always)]
unsafe extern "C" fn process_nested_array_data(
    mut rval: *mut zval,
    mut p: *mut *const ::core::ffi::c_uchar,
    mut max: *const ::core::ffi::c_uchar,
    mut var_hash: *mut php_unserialize_data_t,
    mut ht: *mut HashTable,
    mut elements: zend_long,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    if php_zend_type_core::ptr_is_present(var_hash.is_null()) {
        if (**var_hash).max_depth > 0 as zend_long
            && (**var_hash).cur_depth >= (**var_hash).max_depth
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Maximum depth of %ld exceeded. The depth limit can be changed using the max_depth unserialize() option or the unserialize_max_depth ini setting\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (**var_hash).max_depth,
            );
            return 0 as ::core::ffi::c_int;
        }
        (**var_hash).cur_depth += 1;
    }
    loop {
        let fresh0 = elements;
        elements = elements - 1;
        if !(php_zend_type_core::value_is_positive(fresh0)) {
            current_block = 17184638872671510253;
            break;
        }
        let mut key: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut idx: zend_ulong = 0;
        key.u1.type_info = IS_UNDEF as uint32_t;
        if php_var_unserialize_internal(
            &raw mut key,
            p,
            max,
            ::core::ptr::null_mut::<php_unserialize_data_t>(),
        ) == 0
        {
            zval_ptr_dtor(&raw mut key);
            current_block = 14358894626341511568;
            break;
        } else {
            if zval_get_type(&raw mut key) as ::core::ffi::c_int == IS_LONG {
                idx = key.value.lval as zend_ulong;
                current_block = 10152551988526403277;
            } else if zval_get_type(&raw mut key) as ::core::ffi::c_int == IS_STRING {
                if _zend_handle_numeric_str(
                    &raw mut (*key.value.str_0).val as *mut ::core::ffi::c_char,
                    (*key.value.str_0).len,
                    &raw mut idx,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zval_ptr_dtor_str(&raw mut key);
                    current_block = 10152551988526403277;
                } else {
                    data = zend_hash_lookup(ht, key.value.str_0 as *mut zend_string) as *mut zval;
                    if (php_zend_type_core::value_is_not_one((*data).u1.type_info)) as ::core::ffi::c_int
                        as ::core::ffi::c_long
                        != 0
                    {
                        var_push_dtor_value(var_hash, data);
                        (*data).u1.type_info = IS_NULL as uint32_t;
                    }
                    zval_ptr_dtor_str(&raw mut key);
                    current_block = 11932355480408055363;
                }
            } else {
                zval_ptr_dtor(&raw mut key);
                current_block = 14358894626341511568;
                break;
            }
            match current_block {
                10152551988526403277 => {
                    data = zend_hash_index_lookup(ht, idx) as *mut zval;
                    if (php_zend_type_core::value_is_not_one((*data).u1.type_info)) as ::core::ffi::c_int
                        as ::core::ffi::c_long
                        != 0
                    {
                        var_push_dtor_value(var_hash, data);
                        (*data).u1.type_info = IS_NULL as uint32_t;
                    }
                }
                _ => {}
            }
            if php_var_unserialize_internal(data, p, max, var_hash) == 0 {
                current_block = 14358894626341511568;
                break;
            }
            if php_zend_type_core::value_is_nonzero(elements)
                && *(*p).offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                    != ';' as i32
                && *(*p).offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                    != '}' as i32
            {
                *p = (*p).offset(-1);
                current_block = 14358894626341511568;
                break;
            } else if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                current_block = 14358894626341511568;
                break;
            }
        }
    }
    match current_block {
        14358894626341511568 => {
            if php_zend_type_core::ptr_is_present(var_hash.is_null()) {
                (**var_hash).cur_depth -= 1;
            }
            return 0 as ::core::ffi::c_int;
        }
        _ => {
            if php_zend_type_core::ptr_is_present(var_hash.is_null()) {
                (**var_hash).cur_depth -= 1;
            }
            return 1 as ::core::ffi::c_int;
        }
    };
}
unsafe extern "C" fn is_property_visibility_changed(
    mut ce: *mut zend_class_entry,
    mut key: *mut zval,
) -> ::core::ffi::c_int {
    if zend_hash_num_elements(&raw mut (*ce).properties_info) > 0 as uint32_t {
        let mut existing_propinfo: *mut zend_property_info =
            ::core::ptr::null_mut::<zend_property_info>();
        let mut unmangled_class: *const ::core::ffi::c_char =
            ::core::ptr::null::<::core::ffi::c_char>();
        let mut unmangled_prop: *const ::core::ffi::c_char =
            ::core::ptr::null::<::core::ffi::c_char>();
        let mut unmangled_prop_len: size_t = 0;
        if (zend_unmangle_property_name_ex(
            (*key).value.str_0,
            &raw mut unmangled_class,
            &raw mut unmangled_prop,
            &raw mut unmangled_prop_len,
        ) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            zval_ptr_dtor_str(key as *mut zval);
            return -(1 as ::core::ffi::c_int);
        }
        if php_zend_type_core::ptr_is_absent(unmangled_class.is_null()) {
            existing_propinfo = zend_hash_find_ptr(
                &raw mut (*ce).properties_info,
                (*key).value.str_0 as *mut zend_string,
            ) as *mut zend_property_info;
        } else if strcmp(
            unmangled_class,
            b"*\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
            || strcasecmp(
                unmangled_class,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
            ) == 0
        {
            existing_propinfo = zend_hash_str_find_ptr(
                &raw mut (*ce).properties_info,
                unmangled_prop,
                unmangled_prop_len,
            ) as *mut zend_property_info;
        }
        if php_zend_type_core::ptr_is_present(existing_propinfo.is_null()) {
            if php_zend_type_core::flags_are_clear((*existing_propinfo).flags, ZEND_ACC_VIRTUAL as uint32_t) {
                zval_ptr_dtor_str(key as *mut zval);
                let mut __z: *mut zval = key;
                let mut __s: *mut zend_string = (*existing_propinfo).name;
                (*__z).value.str_0 = __s as *mut zend_string;
                if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                    (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                } else {
                    zend_gc_addref(&raw mut (*__s).gc);
                    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                }
                return 1 as ::core::ffi::c_int;
            } else {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Cannot unserialize value for virtual property %s::$%s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*(*existing_propinfo).ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*(*key).value.str_0).val as *mut ::core::ffi::c_char,
                );
                zval_ptr_dtor_str(key as *mut zval);
                return -(1 as ::core::ffi::c_int);
            }
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn is_incomplete_class_reserved_member(mut name: *const zend_string) -> bool {
    return zend_string_equals_cstr(
        name as *const zend_string,
        b"__PHP_Incomplete_Class_Name\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            name as *const zend_string,
            b"__PHP_Incomplete_Class_Serialized\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
        || zend_string_equals_cstr(
            name as *const zend_string,
            b"__PHP_Incomplete_Enum_Case\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0;
}
#[inline(always)]
unsafe extern "C" fn process_nested_object_data(
    mut rval: *mut zval,
    mut p: *mut *const ::core::ffi::c_uchar,
    mut max: *const ::core::ffi::c_uchar,
    mut var_hash: *mut php_unserialize_data_t,
    mut ht: *mut HashTable,
    mut elements: zend_long,
    mut obj: *mut zend_object,
) -> ::core::ffi::c_int {
    let mut ret_0: ::core::ffi::c_int = 0;
    let mut current_block: u64;
    if php_zend_type_core::ptr_is_present(var_hash.is_null()) {
        if (**var_hash).max_depth > 0 as zend_long
            && (**var_hash).cur_depth >= (**var_hash).max_depth
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Maximum depth of %ld exceeded. The depth limit can be changed using the max_depth unserialize() option or the unserialize_max_depth ini setting\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (**var_hash).max_depth,
            );
            return 0 as ::core::ffi::c_int;
        }
        (**var_hash).cur_depth += 1;
    }
    loop {
        let fresh1 = elements;
        elements = elements - 1;
        if !(php_zend_type_core::value_is_positive(fresh1)) {
            current_block = 1209030638129645089;
            break;
        }
        let mut key: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut info: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
        key.u1.type_info = IS_UNDEF as uint32_t;
        if php_var_unserialize_internal(
            &raw mut key,
            p,
            max,
            ::core::ptr::null_mut::<php_unserialize_data_t>(),
        ) == 0
        {
            zval_ptr_dtor(&raw mut key);
            current_block = 11199432814835870799;
            break;
        } else if (php_zend_type_core::ptr_is_present(var_hash.is_null())
            && (**var_hash).incomplete_classes_only as ::core::ffi::c_int != 0)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
            && zval_get_type(&raw mut key) as ::core::ffi::c_int == IS_STRING
            && is_incomplete_class_reserved_member(key.value.str_0) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
        {
            zval_ptr_dtor(&raw mut key);
            current_block = 11199432814835870799;
            break;
        } else {
            if !((zval_get_type(&raw mut key) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                if zval_get_type(&raw mut key) as ::core::ffi::c_int == IS_LONG {
                    if zval_get_type(&raw mut key) as ::core::ffi::c_int != IS_STRING {
                        _convert_to_string(&raw mut key);
                    }
                } else {
                    zval_ptr_dtor(&raw mut key);
                    current_block = 11199432814835870799;
                    break;
                }
            }
            data = zend_hash_find(ht, key.value.str_0 as *mut zend_string) as *mut zval;
            if php_zend_type_core::ptr_is_present(data.is_null()) {
                if zval_get_type(data) as ::core::ffi::c_int == IS_INDIRECT {
                    current_block = 10533652884521513143;
                } else {
                    let mut ret: ::core::ffi::c_int = is_property_visibility_changed(
                        (*obj).ce as *mut zend_class_entry,
                        &raw mut key,
                    );
                    if ret > 0 as ::core::ffi::c_int {
                        current_block = 16113947218408594958;
                    } else {
                        if php_zend_type_core::value_is_zero(ret) {
                            var_push_dtor_value(var_hash, data);
                            (*data).u1.type_info = IS_NULL as uint32_t;
                        } else if ret < 0 as ::core::ffi::c_int {
                            current_block = 11199432814835870799;
                            break;
                        }
                        current_block = 9512719473022792396;
                    }
                }
            } else {
                ret_0 = is_property_visibility_changed(
                    (*obj).ce as *mut zend_class_entry,
                    &raw mut key,
                );
                if (php_zend_type_core::value_is_zero(ret_0)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    if ((*(*obj).ce).ce_flags
                        & ((1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int) as uint32_t
                        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        zend_throw_error(
                            ::core::ptr::null_mut::<zend_class_entry>(),
                            b"Cannot create dynamic property %s::$%s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*(*(*obj).ce).name).val as *mut ::core::ffi::c_char,
                            zend_get_unmangled_property_name(key.value.str_0),
                        );
                        zval_ptr_dtor_str(&raw mut key);
                        current_block = 11199432814835870799;
                        break;
                    } else {
                        if (*(*obj).ce).ce_flags & ZEND_ACC_ALLOW_DYNAMIC_PROPERTIES as uint32_t
                            == 0
                        {
                            zend_error(
                                E_DEPRECATED,
                                b"Creation of dynamic property %s::$%s is deprecated\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut (*(*(*obj).ce).name).val as *mut ::core::ffi::c_char,
                                zend_get_unmangled_property_name(key.value.str_0),
                            );
                            if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                                zval_ptr_dtor_str(&raw mut key);
                                current_block = 11199432814835870799;
                                break;
                            }
                        }
                        data = zend_hash_add_new(
                            ht,
                            key.value.str_0 as *mut zend_string,
                            &raw mut executor_globals.uninitialized_zval,
                        ) as *mut zval;
                    }
                    current_block = 9512719473022792396;
                } else {
                    if ret_0 < 0 as ::core::ffi::c_int {
                        current_block = 11199432814835870799;
                        break;
                    }
                    current_block = 16113947218408594958;
                }
            }
            match current_block {
                16113947218408594958 => {
                    data = zend_hash_lookup(ht, key.value.str_0 as *mut zend_string) as *mut zval;
                    if zval_get_type(data) as ::core::ffi::c_int == IS_INDIRECT {
                        current_block = 10533652884521513143;
                    } else {
                        if (php_zend_type_core::value_is_not_one((*data).u1.type_info)) as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0
                        {
                            var_push_dtor_value(var_hash, data);
                            (*data).u1.type_info = IS_NULL as uint32_t;
                        }
                        current_block = 9512719473022792396;
                    }
                }
                _ => {}
            }
            match current_block {
                10533652884521513143 => {
                    data = (*data).value.zv as *mut zval;
                    info = zend_get_typed_property_info_for_slot(obj, data);
                    if php_zend_type_core::ptr_is_present(info.is_null()) {
                        if zval_get_type(data) as ::core::ffi::c_int == IS_REFERENCE {
                            zend_ref_del_type_source(&raw mut (*(*data).value.ref_0).sources, info);
                        }
                        if !(**var_hash).ref_props.is_null() {
                            zend_hash_index_del((**var_hash).ref_props, data as zend_ulong);
                        }
                    }
                    if (*data).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
                        var_push_dtor_value(var_hash, data);
                    }
                    (*data).u1.type_info = IS_NULL as uint32_t;
                }
                _ => {}
            }
            zval_ptr_dtor_str(&raw mut key);
            if php_var_unserialize_internal(data, p, max, var_hash) == 0 {
                if php_zend_type_core::ptr_is_present(info.is_null()) && zval_get_type(data) as ::core::ffi::c_int == IS_REFERENCE {
                    zend_ref_add_type_source(&raw mut (*(*data).value.ref_0).sources, info);
                }
                current_block = 11199432814835870799;
                break;
            } else {
                if php_zend_type_core::ptr_is_present(info.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    if !zend_verify_prop_assignable_by_ref(info, data, 1 as ::core::ffi::c_int != 0)
                    {
                        zval_ptr_dtor(data as *mut zval);
                        (*data).u1.type_info = IS_UNDEF as uint32_t;
                        current_block = 11199432814835870799;
                        break;
                    } else if zval_get_type(data) as ::core::ffi::c_int == IS_REFERENCE {
                        zend_ref_add_type_source(&raw mut (*(*data).value.ref_0).sources, info);
                    } else {
                        if (**var_hash).ref_props.is_null() {
                            (**var_hash).ref_props = (if 0 != 0 {
                                if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                                    _emalloc_8()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 16 as usize
                                {
                                    _emalloc_16()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 24 as usize
                                {
                                    _emalloc_24()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 32 as usize
                                {
                                    _emalloc_32()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 40 as usize
                                {
                                    _emalloc_40()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 48 as usize
                                {
                                    _emalloc_48()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 56 as usize
                                {
                                    _emalloc_56()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 64 as usize
                                {
                                    _emalloc_64()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 80 as usize
                                {
                                    _emalloc_80()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 96 as usize
                                {
                                    _emalloc_96()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 112 as usize
                                {
                                    _emalloc_112()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 128 as usize
                                {
                                    _emalloc_128()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 160 as usize
                                {
                                    _emalloc_160()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 192 as usize
                                {
                                    _emalloc_192()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 224 as usize
                                {
                                    _emalloc_224()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 256 as usize
                                {
                                    _emalloc_256()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 320 as usize
                                {
                                    _emalloc_320()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 384 as usize
                                {
                                    _emalloc_384()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 448 as usize
                                {
                                    _emalloc_448()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 512 as usize
                                {
                                    _emalloc_512()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 640 as usize
                                {
                                    _emalloc_640()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 768 as usize
                                {
                                    _emalloc_768()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 896 as usize
                                {
                                    _emalloc_896()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 1024 as usize
                                {
                                    _emalloc_1024()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 1280 as usize
                                {
                                    _emalloc_1280()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 1536 as usize
                                {
                                    _emalloc_1536()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 1792 as usize
                                {
                                    _emalloc_1792()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 2048 as usize
                                {
                                    _emalloc_2048()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 2560 as usize
                                {
                                    _emalloc_2560()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 3072 as usize
                                {
                                    _emalloc_3072()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= ZEND_MM_MAX_LARGE_SIZE
                                {
                                    _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
                                } else {
                                    _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
                                }
                            } else {
                                _emalloc(::core::mem::size_of::<HashTable>() as size_t)
                            })
                                as *mut HashTable;
                            _zend_hash_init(
                                (**var_hash).ref_props,
                                8 as uint32_t,
                                None,
                                0 as ::core::ffi::c_int != 0,
                            );
                        }
                        zend_hash_index_update_ptr(
                            (**var_hash).ref_props,
                            data as zend_ulong,
                            info as *mut ::core::ffi::c_void,
                        );
                    }
                }
                if php_zend_type_core::value_is_nonzero(elements)
                    && *(*p).offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                        != ';' as i32
                    && *(*p).offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                        != '}' as i32
                {
                    *p = (*p).offset(-1);
                    current_block = 11199432814835870799;
                    break;
                } else if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                    != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    current_block = 11199432814835870799;
                    break;
                }
            }
        }
    }
    match current_block {
        11199432814835870799 => {
            if php_zend_type_core::ptr_is_present(var_hash.is_null()) {
                (**var_hash).cur_depth -= 1;
            }
            return 0 as ::core::ffi::c_int;
        }
        _ => {
            if php_zend_type_core::ptr_is_present(var_hash.is_null()) {
                (**var_hash).cur_depth -= 1;
            }
            return 1 as ::core::ffi::c_int;
        }
    };
}
#[inline]
unsafe extern "C" fn finish_nested_data(
    mut rval: *mut zval,
    mut p: *mut *const ::core::ffi::c_uchar,
    mut max: *const ::core::ffi::c_uchar,
    mut var_hash: *mut php_unserialize_data_t,
) -> ::core::ffi::c_int {
    if *p >= max || **p as ::core::ffi::c_int != '}' as i32 {
        return 0 as ::core::ffi::c_int;
    }
    *p = (*p).offset(1);
    return 1 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn object_custom(
    mut rval: *mut zval,
    mut p: *mut *const ::core::ffi::c_uchar,
    mut max: *const ::core::ffi::c_uchar,
    mut var_hash: *mut php_unserialize_data_t,
    mut ce: *mut zend_class_entry,
    mut keep_payload: bool,
) -> ::core::ffi::c_int {
    let mut datalen: zend_long = 0;
    datalen = parse_iv2((*p).offset(2 as ::core::ffi::c_int as isize), p);
    if (max.offset_from(*p) as ::core::ffi::c_long) < 2 as ::core::ffi::c_long {
        return 0 as ::core::ffi::c_int;
    }
    if *(*p).offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != ':' as i32 {
        return 0 as ::core::ffi::c_int;
    }
    if *(*p).offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != '{' as i32 {
        *p = (*p).offset(1 as ::core::ffi::c_int as isize);
        return 0 as ::core::ffi::c_int;
    }
    *p = (*p).offset(2 as ::core::ffi::c_int as isize);
    if php_zend_type_core::value_is_negative(datalen) || max.offset_from(*p) as zend_long <= datalen {
        zend_error(
            E_WARNING,
            b"Insufficient data for unserializing - %ld required, %ld present\0" as *const u8
                as *const ::core::ffi::c_char,
            datalen,
            max.offset_from(*p) as ::core::ffi::c_long as zend_long,
        );
        return 0 as ::core::ffi::c_int;
    }
    if *(*p).offset(datalen as isize) as ::core::ffi::c_int != '}' as i32 {
        *p = (*p).offset(datalen as isize);
        return 0 as ::core::ffi::c_int;
    }
    if keep_payload {
        let mut payload: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        if !ZVAL_FSTRINGL(
            &raw mut payload,
            *p as *const ::core::ffi::c_char,
            datalen as size_t,
        ) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            return 0 as ::core::ffi::c_int;
        }
        object_init_ex(rval, ce);
        zend_hash_str_update(
            (*(*(*rval).value.obj).handlers)
                .get_properties
                .expect("non-null function pointer")(
                (*rval).value.obj as *mut zend_object
            ),
            MAGIC_MEMBER_SERIALIZED.as_ptr(),
            (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t)
                .wrapping_sub(1 as size_t),
            &raw mut payload,
        );
    } else if (*ce).unserialize.is_none() {
        zend_error(
            E_WARNING,
            b"Class %s has no unserializer\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
        );
        object_init_ex(rval, ce);
    } else if (*ce).unserialize.expect("non-null function pointer")(
        rval as *mut zval,
        ce as *mut zend_class_entry,
        *p,
        datalen as size_t,
        var_hash as *mut zend_unserialize_data,
    ) != SUCCESS as ::core::ffi::c_int
    {
        return 0 as ::core::ffi::c_int;
    }
    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return 0 as ::core::ffi::c_int;
    }
    *p = (*p).offset((datalen + 1 as zend_long) as isize);
    return 1 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn object_common(
    mut rval: *mut zval,
    mut p: *mut *const ::core::ffi::c_uchar,
    mut max: *const ::core::ffi::c_uchar,
    mut var_hash: *mut php_unserialize_data_t,
    mut elements: zend_long,
    mut has_unserialize: bool,
) -> ::core::ffi::c_int {
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut has_wakeup: bool = false;
    if has_unserialize {
        let mut ary: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
        if elements >= HT_MAX_SIZE as zend_long {
            return 0 as ::core::ffi::c_int;
        }
        if !_array_finit_ex(
            &raw mut ary,
            elements as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            return 0 as ::core::ffi::c_int;
        }
        if process_nested_array_data(
            rval,
            p,
            max,
            var_hash,
            ary.value.arr as *mut HashTable,
            elements,
        ) == 0
            || finish_nested_data(rval, p, max, var_hash) == 0
        {
            if (zval_get_type(rval) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                rval = &raw mut (*(*rval).value.ref_0).val as *mut zval;
            }
            (*(*rval).value.obj).gc.u.type_info |= (((1 as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int)
                << GC_FLAGS_SHIFT) as uint32_t;
            let mut _z1: *mut zval = var_tmp_var(var_hash);
            let mut _z2: *const zval = &raw mut ary;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            return 0 as ::core::ffi::c_int;
        }
        if (zval_get_type(rval) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            rval = &raw mut (*(*rval).value.ref_0).val as *mut zval;
        }
        tmp = tmp_var(var_hash, 2 as zend_long);
        let mut _z1_0: *mut zval = tmp;
        let mut _z2_0: *const zval = rval;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
        if _t_0 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc_0).gc);
        }
        (*tmp).u2.extra = VAR_UNSERIALIZE_FLAG as uint32_t;
        tmp = tmp.offset(1);
        let mut _z1_1: *mut zval = tmp;
        let mut _z2_1: *const zval = &raw mut ary;
        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
        (*_z1_1).value.counted = _gc_1;
        (*_z1_1).u1.type_info = _t_1;
        return 1 as ::core::ffi::c_int;
    }
    has_wakeup = (*(*rval).value.obj).ce != php_ce_incomplete_class
        && zend_hash_exists(
            &raw mut (*(*(*rval).value.obj).ce).function_table,
            *zend_known_strings.offset(ZEND_STR_WAKEUP as ::core::ffi::c_int as isize),
        ) as ::core::ffi::c_int
            != 0;
    ht = (*(*(*rval).value.obj).handlers)
        .get_properties
        .expect("non-null function pointer")((*rval).value.obj as *mut zend_object);
    if elements >= (HT_MAX_SIZE as uint32_t).wrapping_sub(zend_hash_num_elements(ht)) as zend_long {
        return 0 as ::core::ffi::c_int;
    }
    if (zend_hash_fextend(
        ht,
        (zend_hash_num_elements(ht) as zend_long + elements) as uint32_t,
        (*ht).u.flags & ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t
            != 0 as uint32_t,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return 0 as ::core::ffi::c_int;
    }
    if process_nested_object_data(
        rval,
        p,
        max,
        var_hash,
        ht,
        elements,
        (*rval).value.obj as *mut zend_object,
    ) == 0
        || finish_nested_data(rval, p, max, var_hash) == 0
    {
        if has_wakeup {
            if (zval_get_type(rval) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                rval = &raw mut (*(*rval).value.ref_0).val as *mut zval;
            }
            (*(*rval).value.obj).gc.u.type_info |= (((1 as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int)
                << GC_FLAGS_SHIFT) as uint32_t;
        }
        return 0 as ::core::ffi::c_int;
    }
    if (zval_get_type(rval) as ::core::ffi::c_int == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        rval = &raw mut (*(*rval).value.ref_0).val as *mut zval;
    }
    if has_wakeup {
        let mut wakeup_var: *mut zval = var_tmp_var(var_hash);
        let mut _z1_2: *mut zval = wakeup_var;
        let mut _z2_2: *const zval = rval;
        let mut _gc_2: *mut zend_refcounted = (*_z2_2).value.counted;
        let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
        (*_z1_2).value.counted = _gc_2;
        (*_z1_2).u1.type_info = _t_2;
        if _t_2 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc_2).gc);
        }
        (*wakeup_var).u2.extra = VAR_WAKEUP_FLAG as uint32_t;
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_var_unserialize(
    mut rval: *mut zval,
    mut p: *mut *const ::core::ffi::c_uchar,
    mut max: *const ::core::ffi::c_uchar,
    mut var_hash: *mut php_unserialize_data_t,
) -> ::core::ffi::c_int {
    let mut orig_var_entries: *mut var_entries = (**var_hash).last;
    let mut orig_used_slots: zend_long = if php_zend_type_core::ptr_is_present(orig_var_entries.is_null()) {
        (*orig_var_entries).used_slots
    } else {
        0 as zend_long
    };
    let mut result: ::core::ffi::c_int = 0;
    result = php_var_unserialize_internal(rval, p, max, var_hash);
    if php_zend_type_core::value_is_zero(result) {
        let mut e: *mut var_entries = orig_var_entries;
        let mut s: zend_long = orig_used_slots;
        while php_zend_type_core::ptr_is_present(e.is_null()) {
            while s < (*e).used_slots {
                (*e).data[s as usize] = ::core::ptr::null_mut::<zval>();
                s += 1;
            }
            e = (*e).next as *mut var_entries;
            s = 0 as zend_long;
        }
    }
    return result;
}
unsafe extern "C" fn php_var_unserialize_internal(
    mut rval: *mut zval,
    mut p: *mut *const ::core::ffi::c_uchar,
    mut max: *const ::core::ffi::c_uchar,
    mut var_hash: *mut php_unserialize_data_t,
) -> ::core::ffi::c_int {
    let mut ce_0: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut c: *mut zend_class_constant = ::core::ptr::null_mut::<zend_class_constant>();
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut current_block: u64;
    let mut cursor: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut limit: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut marker: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut start: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut rval_ref: *mut zval = ::core::ptr::null_mut::<zval>();
    limit = max;
    cursor = *p;
    if cursor >= limit {
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(var_hash.is_null())
        && *(*p).offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 'R' as i32
    {
        var_push(var_hash, rval);
    }
    start = cursor;
    let mut yych: ::core::ffi::c_uchar = 0;
    static mut yybm: [::core::ffi::c_uchar; 256] = [
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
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
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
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
    (limit.offset_from(cursor) as ::core::ffi::c_long) < 7 as ::core::ffi::c_long;
    yych = *cursor;
    match yych as ::core::ffi::c_int {
        67 | 79 => {
            cursor = cursor.offset(1);
            marker = cursor;
            yych = *marker;
            if yych as ::core::ffi::c_int == ':' as i32 {
                cursor = cursor.offset(1);
                yych = *cursor;
                if yybm[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int
                    & 128 as ::core::ffi::c_int
                    != 0
                {
                    loop {
                        cursor = cursor.offset(1);
                        (limit.offset_from(cursor) as ::core::ffi::c_long)
                            < 2 as ::core::ffi::c_long;
                        yych = *cursor;
                        if !(yybm[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int) as usize]
                            as ::core::ffi::c_int
                            & 128 as ::core::ffi::c_int
                            != 0)
                        {
                            break;
                        }
                    }
                    if yych as ::core::ffi::c_int <= '/' as i32 {
                        current_block = 9256333514623692444;
                    } else if yych as ::core::ffi::c_int <= ':' as i32 {
                        cursor = cursor.offset(1);
                        yych = *cursor;
                        if yych as ::core::ffi::c_int == '"' as i32 {
                            cursor = cursor.offset(1);
                            let mut len: size_t = 0;
                            let mut maxlen: size_t = 0;
                            let mut elements: zend_long = 0;
                            let mut str: *mut ::core::ffi::c_char =
                                ::core::ptr::null_mut::<::core::ffi::c_char>();
                            let mut class_name: *mut zend_string =
                                ::core::ptr::null_mut::<zend_string>();
                            let mut ce: *mut zend_class_entry =
                                ::core::ptr::null_mut::<zend_class_entry>();
                            let mut incomplete_class: bool = 0 as ::core::ffi::c_int != 0;
                            let mut custom_object: bool = 0 as ::core::ffi::c_int != 0;
                            let mut has_unserialize: bool = 0 as ::core::ffi::c_int != 0;
                            let mut user_func: zval = _zval_struct {
                                value: _zend_value { lval: 0 },
                                u1: C2RustUnnamed_0 { type_info: 0 },
                                u2: C2RustUnnamed { next: 0 },
                            };
                            let mut retval: zval = _zval_struct {
                                value: _zend_value { lval: 0 },
                                u1: C2RustUnnamed_0 { type_info: 0 },
                                u2: C2RustUnnamed { next: 0 },
                            };
                            let mut args: [zval; 1] = [_zval_struct {
                                value: _zend_value { lval: 0 },
                                u1: C2RustUnnamed_0 { type_info: 0 },
                                u2: C2RustUnnamed { next: 0 },
                            }; 1];
                            if php_zend_type_core::ptr_is_absent(var_hash.is_null()) {
                                return 0 as ::core::ffi::c_int;
                            }
                            if *start as ::core::ffi::c_int == 'C' as i32 {
                                custom_object = 1 as ::core::ffi::c_int != 0;
                            }
                            len = parse_uiv(start.offset(2 as ::core::ffi::c_int as isize));
                            maxlen = max.offset_from(cursor) as ::core::ffi::c_long as size_t;
                            if maxlen < len || php_zend_type_core::value_is_zero(len) {
                                *p = start.offset(2 as ::core::ffi::c_int as isize);
                                return 0 as ::core::ffi::c_int;
                            }
                            str = cursor as *mut ::core::ffi::c_char;
                            cursor = cursor.offset(len as isize);
                            if *cursor as ::core::ffi::c_int != '"' as i32 {
                                *p = cursor;
                                return 0 as ::core::ffi::c_int;
                            }
                            if *cursor.offset(1 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int
                                != ':' as i32
                            {
                                *p = cursor.offset(1 as ::core::ffi::c_int as isize);
                                return 0 as ::core::ffi::c_int;
                            }
                            if php_zend_type_core::value_is_zero(len) {
                                return 0 as ::core::ffi::c_int;
                            }
                            if *str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                                == '\0' as i32
                            {
                                return 0 as ::core::ffi::c_int;
                            }
                            if *str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                                == '\\' as i32
                            {
                                return 0 as ::core::ffi::c_int;
                            }
                            class_name = zend_string_finit_existing_interned(
                                str,
                                len,
                                php_zend_type_core::value_is_nonzero(false_0),
                                php_zend_type_core::value_is_nonzero(true_0),
                            ) as *mut zend_string;
                            if php_zend_type_core::ptr_is_absent(class_name.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
                                != 0
                            {
                                return 0 as ::core::ffi::c_int;
                            }
                            let mut current_block_319: u64;
                            let mut lc_name: *mut zend_string =
                                ::core::ptr::null_mut::<zend_string>();
                            if (**var_hash).incomplete_classes_only {
                                if !zend_is_valid_class_name(class_name) {
                                    zend_string_release_ex(
                                        class_name as *mut zend_string,
                                        0 as ::core::ffi::c_int != 0,
                                    );
                                    return 0 as ::core::ffi::c_int;
                                }
                                incomplete_class = 1 as ::core::ffi::c_int != 0;
                                ce = php_ce_incomplete_class;
                            } else {
                                if (**var_hash).allowed_classes.is_null()
                                    && zstr_has_ce_cache(class_name) as ::core::ffi::c_int != 0
                                {
                                    ce = if 1 as ::core::ffi::c_int == 0
                                        || ((zend_gc_refcount(&raw mut (*class_name).gc)
                                            .wrapping_sub(1 as uint32_t)
                                            as usize)
                                            .wrapping_div(::core::mem::size_of::<
                                                *mut ::core::ffi::c_void,
                                            >(
                                            )
                                                as usize)
                                            < compiler_globals.map_ptr_last)
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                    {
                                        *((compiler_globals.map_ptr_base
                                            as *mut ::core::ffi::c_char)
                                            .offset(zend_gc_refcount(&raw mut (*class_name).gc)
                                                as isize)
                                            as *mut *mut ::core::ffi::c_void
                                            as *mut *mut zend_class_entry)
                                    } else {
                                        ::core::ptr::null_mut::<zend_class_entry>()
                                    };
                                    if php_zend_type_core::ptr_is_present(ce.is_null()) {
                                        current_block_319 = 10423599207896046896;
                                    } else {
                                        current_block_319 = 11445261666053051600;
                                    }
                                } else {
                                    current_block_319 = 11445261666053051600;
                                }
                                match current_block_319 {
                                    10423599207896046896 => {}
                                    _ => {
                                        lc_name = zend_string_ftolower(class_name);
                                        if php_zend_type_core::ptr_is_absent(lc_name.is_null()) as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            zend_string_release_ex(
                                                class_name as *mut zend_string,
                                                0 as ::core::ffi::c_int != 0,
                                            );
                                            return 0 as ::core::ffi::c_int;
                                        }
                                        if unserialize_allowed_class(lc_name, var_hash) == 0 {
                                            zend_string_release_ex(
                                                lc_name as *mut zend_string,
                                                0 as ::core::ffi::c_int != 0,
                                            );
                                            if !zend_is_valid_class_name(class_name) {
                                                zend_string_release_ex(
                                                    class_name as *mut zend_string,
                                                    0 as ::core::ffi::c_int != 0,
                                                );
                                                return 0 as ::core::ffi::c_int;
                                            }
                                            incomplete_class = 1 as ::core::ffi::c_int != 0;
                                            ce = php_ce_incomplete_class;
                                        } else {
                                            if !(**var_hash).allowed_classes.is_null()
                                                && zstr_has_ce_cache(class_name)
                                                    as ::core::ffi::c_int
                                                    != 0
                                            {
                                                ce = if 1 as ::core::ffi::c_int == 0
                                                    || ((zend_gc_refcount(&raw mut (*class_name).gc)
                                                        .wrapping_sub(1 as uint32_t)
                                                        as usize)
                                                        .wrapping_div(::core::mem::size_of::<
                                                            *mut ::core::ffi::c_void,
                                                        >(
                                                        )
                                                            as usize)
                                                        < compiler_globals.map_ptr_last)
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                {
                                                    *((compiler_globals.map_ptr_base
                                                        as *mut ::core::ffi::c_char)
                                                        .offset(zend_gc_refcount(
                                                            &raw mut (*class_name).gc,
                                                        )
                                                            as isize)
                                                        as *mut *mut ::core::ffi::c_void
                                                        as *mut *mut zend_class_entry)
                                                } else {
                                                    ::core::ptr::null_mut::<zend_class_entry>()
                                                };
                                                if php_zend_type_core::ptr_is_present(ce.is_null()) {
                                                    zend_string_release_ex(
                                                        lc_name as *mut zend_string,
                                                        0 as ::core::ffi::c_int != 0,
                                                    );
                                                    current_block_319 = 10423599207896046896;
                                                } else {
                                                    current_block_319 = 10249476801029275358;
                                                }
                                            } else {
                                                current_block_319 = 10249476801029275358;
                                            }
                                            match current_block_319 {
                                                10423599207896046896 => {}
                                                _ => {
                                                    ce = zend_hash_find_ptr(
                                                        executor_globals.class_table,
                                                        lc_name as *mut zend_string,
                                                    )
                                                        as *mut zend_class_entry;
                                                    if php_zend_type_core::ptr_is_present(ce.is_null())
                                                        && (*ce).ce_flags
                                                            & ZEND_ACC_LINKED as uint32_t
                                                            != 0
                                                        && (*ce).ce_flags
                                                            & ZEND_ACC_ANON_CLASS as uint32_t
                                                            == 0
                                                    {
                                                        zend_string_release_ex(
                                                            lc_name as *mut zend_string,
                                                            0 as ::core::ffi::c_int != 0,
                                                        );
                                                    } else {
                                                        if !zstr_has_ce_cache(class_name)
                                                            && !zend_is_valid_class_name(class_name)
                                                        {
                                                            zend_string_release_ex(
                                                                lc_name as *mut zend_string,
                                                                0 as ::core::ffi::c_int != 0,
                                                            );
                                                            zend_string_release_ex(
                                                                class_name as *mut zend_string,
                                                                0 as ::core::ffi::c_int != 0,
                                                            );
                                                            return 0 as ::core::ffi::c_int;
                                                        }
                                                        basic_globals.serialize_lock =
                                                            basic_globals
                                                                .serialize_lock
                                                                .wrapping_add(1);
                                                        ce = zend_lookup_class_ex(
                                                            class_name,
                                                            lc_name,
                                                            0 as uint32_t,
                                                        );
                                                        basic_globals.serialize_lock =
                                                            basic_globals
                                                                .serialize_lock
                                                                .wrapping_sub(1);
                                                        zend_string_release_ex(
                                                            lc_name as *mut zend_string,
                                                            0 as ::core::ffi::c_int != 0,
                                                        );
                                                        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                                                            zend_string_release_ex(
                                                                class_name as *mut zend_string,
                                                                0 as ::core::ffi::c_int != 0,
                                                            );
                                                            return 0 as ::core::ffi::c_int;
                                                        }
                                                        if php_zend_type_core::ptr_is_absent(ce.is_null()) {
                                                            if core_globals
                                                                .unserialize_callback_func
                                                                .is_null()
                                                                || *core_globals
                                                                    .unserialize_callback_func
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                    as ::core::ffi::c_int
                                                                    == '\0' as i32
                                                            {
                                                                incomplete_class =
                                                                    1 as ::core::ffi::c_int != 0;
                                                                ce = php_ce_incomplete_class;
                                                            } else {
                                                                let mut _s: *const ::core::ffi::c_char = core_globals
                                                                    .unserialize_callback_func;
                                                                let mut __z_1: *mut zval =
                                                                    &raw mut user_func;
                                                                let mut __s: *mut zend_string =
                                                                    zend_string_init(
                                                                        _s,
                                                                        strlen(_s),
                                                                        0 as ::core::ffi::c_int
                                                                            != 0,
                                                                    )
                                                                        as *mut zend_string;
                                                                (*__z_1).value.str_0 =
                                                                    __s as *mut zend_string;
                                                                (*__z_1).u1.type_info =
                                                                    IS_STRING_EX as uint32_t;
                                                                let mut __z_2: *mut zval =
                                                                    (&raw mut args as *mut zval)
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )
                                                                        as *mut zval;
                                                                let mut __s_0: *mut zend_string =
                                                                    class_name;
                                                                (*__z_2).value.str_0 =
                                                                    __s_0 as *mut zend_string;
                                                                (*__z_2).u1.type_info =
                                                                    (if zval_gc_flags(
                                                                        (*__s_0).gc.u.type_info,
                                                                    ) & IS_STR_INTERNED
                                                                        as uint32_t
                                                                        != 0
                                                                    {
                                                                        IS_INTERNED_STRING_EX
                                                                    } else {
                                                                        IS_STRING_EX
                                                                    })
                                                                        as uint32_t;
                                                                basic_globals.serialize_lock =
                                                                    basic_globals
                                                                        .serialize_lock
                                                                        .wrapping_add(1);
                                                                _call_user_function_impl(
                                                                    ::core::ptr::null_mut::<zval>(),
                                                                    &raw mut user_func,
                                                                    &raw mut retval,
                                                                    1 as uint32_t,
                                                                    &raw mut args as *mut zval,
                                                                    ::core::ptr::null_mut::<
                                                                        HashTable,
                                                                    >(
                                                                    ),
                                                                );
                                                                basic_globals.serialize_lock =
                                                                    basic_globals
                                                                        .serialize_lock
                                                                        .wrapping_sub(1);
                                                                zval_ptr_dtor(&raw mut retval);
                                                                if !executor_globals
                                                                    .exception
                                                                    .is_null()
                                                                {
                                                                    zend_string_release_ex(
                                                                        class_name
                                                                            as *mut zend_string,
                                                                        0 as ::core::ffi::c_int
                                                                            != 0,
                                                                    );
                                                                    zval_ptr_dtor(
                                                                        &raw mut user_func,
                                                                    );
                                                                    return 0 as ::core::ffi::c_int;
                                                                }
                                                                basic_globals.serialize_lock =
                                                                    basic_globals
                                                                        .serialize_lock
                                                                        .wrapping_add(1);
                                                                ce = zend_lookup_class(class_name);
                                                                if php_zend_type_core::ptr_is_absent(ce.is_null()) {
                                                                    php_error_docref(
                                                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                                                        E_WARNING,
                                                                        b"Function %s() hasn't defined the class it was called for\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                        &raw mut (*user_func.value.str_0).val
                                                                            as *mut ::core::ffi::c_char,
                                                                    );
                                                                    incomplete_class = 1
                                                                        as ::core::ffi::c_int
                                                                        != 0;
                                                                    ce = php_ce_incomplete_class;
                                                                }
                                                                basic_globals.serialize_lock =
                                                                    basic_globals
                                                                        .serialize_lock
                                                                        .wrapping_sub(1);
                                                                zval_ptr_dtor(&raw mut user_func);
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            *p = cursor;
                            if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_NOT_SERIALIZABLE as uint32_t) {
                                zend_throw_exception_ex(
                                    ::core::ptr::null_mut::<zend_class_entry>(),
                                    0 as zend_long,
                                    b"Unserialization of '%s' is not allowed\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                                );
                                zend_string_release_ex(
                                    class_name as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                return 0 as ::core::ffi::c_int;
                            }
                            if custom_object {
                                let mut ret: ::core::ffi::c_int = 0;
                                ret = object_custom(
                                    rval,
                                    p,
                                    max,
                                    var_hash,
                                    ce,
                                    (**var_hash).incomplete_classes_only,
                                );
                                if php_zend_type_core::value_is_nonzero(ret) && incomplete_class as ::core::ffi::c_int != 0 {
                                    php_store_class_name(rval, class_name);
                                }
                                zend_string_release_ex(
                                    class_name as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                return ret;
                            }
                            if *p >= max.offset(-(2 as ::core::ffi::c_int as isize)) {
                                zend_error(
                                    E_WARNING,
                                    b"Bad unserialize data\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                zend_string_release_ex(
                                    class_name as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                return 0 as ::core::ffi::c_int;
                            }
                            elements = parse_iv2((*p).offset(2 as ::core::ffi::c_int as isize), p);
                            if php_zend_type_core::value_is_negative(elements)
                                || elements > max.offset_from(cursor) as zend_long / 2 as zend_long
                            {
                                zend_string_release_ex(
                                    class_name as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                return 0 as ::core::ffi::c_int;
                            }
                            cursor = *p;
                            if *cursor as ::core::ffi::c_int != ':' as i32 {
                                zend_string_release_ex(
                                    class_name as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                return 0 as ::core::ffi::c_int;
                            }
                            if *cursor.offset(1 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int
                                != '{' as i32
                            {
                                *p = cursor.offset(1 as ::core::ffi::c_int as isize);
                                zend_string_release_ex(
                                    class_name as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                return 0 as ::core::ffi::c_int;
                            }
                            *p = (*p).offset(2 as ::core::ffi::c_int as isize);
                            has_unserialize = !incomplete_class && php_zend_type_core::ptr_is_present((*ce).__unserialize.is_null());
                            if (*ce).serialize.is_some() && !has_unserialize {
                                zend_error(
                                    E_WARNING,
                                    b"Erroneous data format for unserializing '%s'\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                                );
                                zend_string_release_ex(
                                    class_name as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                return 0 as ::core::ffi::c_int;
                            }
                            if object_init_ex(rval, ce) as ::core::ffi::c_int
                                == FAILURE as ::core::ffi::c_int
                            {
                                zend_string_release_ex(
                                    class_name as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                return 0 as ::core::ffi::c_int;
                            }
                            if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                zend_string_release_ex(
                                    class_name as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                return 0 as ::core::ffi::c_int;
                            }
                            if incomplete_class {
                                php_store_class_name(rval, class_name);
                            }
                            zend_string_release_ex(
                                class_name as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                            return object_common(
                                rval,
                                p,
                                max,
                                var_hash,
                                elements,
                                has_unserialize,
                            );
                        } else {
                            current_block = 9256333514623692444;
                        }
                    } else {
                        current_block = 9256333514623692444;
                    }
                } else {
                    current_block = 9256333514623692444;
                }
            } else {
                current_block = 15820298329873217862;
            }
        }
        69 => {
            cursor = cursor.offset(1);
            marker = cursor;
            yych = *marker;
            if yych as ::core::ffi::c_int == ':' as i32 {
                cursor = cursor.offset(1);
                yych = *cursor;
                if yych as ::core::ffi::c_int <= '/' as i32 {
                    current_block = 9256333514623692444;
                } else if yych as ::core::ffi::c_int <= '9' as i32 {
                    loop {
                        cursor = cursor.offset(1);
                        (limit.offset_from(cursor) as ::core::ffi::c_long)
                            < 2 as ::core::ffi::c_long;
                        yych = *cursor;
                        if yych as ::core::ffi::c_int <= '/' as i32 {
                            current_block = 9256333514623692444;
                            break;
                        }
                        if yych as ::core::ffi::c_int <= '9' as i32 {
                            continue;
                        }
                        if yych as ::core::ffi::c_int <= ':' as i32 {
                            current_block = 1555161845835530753;
                            break;
                        } else {
                            current_block = 9256333514623692444;
                            break;
                        }
                    }
                    match current_block {
                        9256333514623692444 => {}
                        _ => {
                            cursor = cursor.offset(1);
                            yych = *cursor;
                            if yych as ::core::ffi::c_int == '"' as i32 {
                                cursor = cursor.offset(1);
                                if php_zend_type_core::ptr_is_absent(var_hash.is_null()) {
                                    return 0 as ::core::ffi::c_int;
                                }
                                let mut len_0: size_t =
                                    parse_uiv(start.offset(2 as ::core::ffi::c_int as isize));
                                let mut maxlen_0: size_t =
                                    max.offset_from(cursor) as ::core::ffi::c_long as size_t;
                                if maxlen_0 < len_0 || php_zend_type_core::value_is_zero(len_0) {
                                    *p = start.offset(2 as ::core::ffi::c_int as isize);
                                    return 0 as ::core::ffi::c_int;
                                }
                                let mut str_0: *mut ::core::ffi::c_char =
                                    cursor as *mut ::core::ffi::c_char;
                                cursor = cursor.offset(len_0 as isize);
                                if *cursor as ::core::ffi::c_int != '"' as i32 {
                                    *p = cursor;
                                    return 0 as ::core::ffi::c_int;
                                }
                                if *cursor.offset(1 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_int
                                    != ';' as i32
                                {
                                    *p = cursor.offset(1 as ::core::ffi::c_int as isize);
                                    return 0 as ::core::ffi::c_int;
                                }
                                let mut colon_ptr: *mut ::core::ffi::c_char =
                                    memchr(str_0 as *const ::core::ffi::c_void, ':' as i32, len_0)
                                        as *mut ::core::ffi::c_char;
                                if php_zend_type_core::ptr_is_absent(colon_ptr.is_null()) {
                                    php_error_docref(
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                        E_WARNING,
                                        b"Invalid enum name '%.*s' (missing colon)\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        len_0 as ::core::ffi::c_int,
                                        str_0,
                                    );
                                    return 0 as ::core::ffi::c_int;
                                }
                                let mut colon_pos: size_t =
                                    colon_ptr.offset_from(str_0) as ::core::ffi::c_long as size_t;
                                let mut enum_name: *mut zend_string = zend_string_init(
                                    str_0,
                                    colon_pos,
                                    0 as ::core::ffi::c_int != 0,
                                )
                                    as *mut zend_string;
                                let mut case_name: *mut zend_string = zend_string_init(
                                    str_0.offset(colon_pos.wrapping_add(1 as size_t) as isize)
                                        as *mut ::core::ffi::c_char,
                                    len_0.wrapping_sub(colon_pos).wrapping_sub(1 as size_t),
                                    0 as ::core::ffi::c_int != 0,
                                )
                                    as *mut zend_string;
                                if zend_is_valid_class_name(enum_name) {
                                    if (**var_hash).incomplete_classes_only {
                                        let mut case_zv: zval = _zval_struct {
                                            value: _zend_value { lval: 0 },
                                            u1: C2RustUnnamed_0 { type_info: 0 },
                                            u2: C2RustUnnamed { next: 0 },
                                        };
                                        cursor = cursor.offset(2 as ::core::ffi::c_int as isize);
                                        *p = cursor;
                                        object_init_ex(rval, php_ce_incomplete_class);
                                        if !((executor_globals.delayed_oom.state
                                            as ::core::ffi::c_uint
                                            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                                                as ::core::ffi::c_uint)
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0)
                                        {
                                            php_store_class_name(rval, enum_name);
                                            let mut __z_3: *mut zval = &raw mut case_zv;
                                            let mut __s_1: *mut zend_string = case_name;
                                            (*__z_3).value.str_0 = __s_1 as *mut zend_string;
                                            (*__z_3).u1.type_info =
                                                (if zval_gc_flags((*__s_1).gc.u.type_info)
                                                    & IS_STR_INTERNED as uint32_t
                                                    != 0
                                                {
                                                    IS_INTERNED_STRING_EX
                                                } else {
                                                    IS_STRING_EX
                                                })
                                                    as uint32_t;
                                            zend_hash_str_update(
                                                (*(*(*rval).value.obj).handlers)
                                                    .get_properties
                                                    .expect(
                                                        "non-null function pointer",
                                                    )((*rval).value.obj as *mut zend_object),
                                                MAGIC_MEMBER_ENUM_CASE.as_ptr(),
                                                (::core::mem::size_of::<[::core::ffi::c_char; 27]>()
                                                    as size_t)
                                                    .wrapping_sub(1 as size_t),
                                                &raw mut case_zv,
                                            );
                                            zend_string_release_ex(
                                                enum_name as *mut zend_string,
                                                0 as ::core::ffi::c_int != 0,
                                            );
                                            return 1 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        basic_globals.serialize_lock =
                                            basic_globals.serialize_lock.wrapping_add(1);
                                        ce_0 = zend_lookup_class(enum_name);
                                        basic_globals.serialize_lock =
                                            basic_globals.serialize_lock.wrapping_sub(1);
                                        if php_zend_type_core::ptr_is_absent(ce_0.is_null()) {
                                            php_error_docref(
                                                ::core::ptr::null::<::core::ffi::c_char>(),
                                                E_WARNING,
                                                b"Class '%s' not found\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                &raw mut (*enum_name).val
                                                    as *mut ::core::ffi::c_char,
                                            );
                                        } else if php_zend_type_core::flags_are_clear((*ce_0).ce_flags, ZEND_ACC_ENUM as uint32_t)
                                        {
                                            php_error_docref(
                                                ::core::ptr::null::<::core::ffi::c_char>(),
                                                E_WARNING,
                                                b"Class '%s' is not an enum\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                &raw mut (*enum_name).val
                                                    as *mut ::core::ffi::c_char,
                                            );
                                        } else {
                                            cursor =
                                                cursor.offset(2 as ::core::ffi::c_int as isize);
                                            *p = cursor;
                                            c = zend_hash_find_ptr(
                                                zend_class_constants_table(ce_0),
                                                case_name as *mut zend_string,
                                            )
                                                as *mut zend_class_constant;
                                            if php_zend_type_core::ptr_is_absent(c.is_null()) {
                                                php_error_docref(
                                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                                    E_WARNING,
                                                    b"Undefined constant %s::%s\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut (*enum_name).val
                                                        as *mut ::core::ffi::c_char,
                                                    &raw mut (*case_name).val
                                                        as *mut ::core::ffi::c_char,
                                                );
                                            } else if (*c).value.u2.constant_flags
                                                & ZEND_CLASS_CONST_IS_CASE as uint32_t
                                                == 0
                                            {
                                                php_error_docref(
                                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                                    E_WARNING,
                                                    b"%s::%s is not an enum case\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut (*enum_name).val
                                                        as *mut ::core::ffi::c_char,
                                                    &raw mut (*case_name).val
                                                        as *mut ::core::ffi::c_char,
                                                );
                                            } else {
                                                zend_string_release_ex(
                                                    enum_name as *mut zend_string,
                                                    0 as ::core::ffi::c_int != 0,
                                                );
                                                zend_string_release_ex(
                                                    case_name as *mut zend_string,
                                                    0 as ::core::ffi::c_int != 0,
                                                );
                                                value = &raw mut (*c).value;
                                                if zval_get_type(value) as ::core::ffi::c_int
                                                    == IS_CONSTANT_AST
                                                {
                                                    basic_globals.serialize_lock = basic_globals
                                                        .serialize_lock
                                                        .wrapping_add(1);
                                                    let mut result: zend_result =
                                                        zval_update_constant_ex(value, (*c).ce);
                                                    basic_globals.serialize_lock = basic_globals
                                                        .serialize_lock
                                                        .wrapping_sub(1);
                                                    if result as ::core::ffi::c_int
                                                        == FAILURE as ::core::ffi::c_int
                                                    {
                                                        return 0 as ::core::ffi::c_int;
                                                    }
                                                }
                                                let mut _z1_2: *mut zval = rval;
                                                let mut _z2_2: *const zval = value;
                                                let mut _gc_2: *mut zend_refcounted =
                                                    (*_z2_2).value.counted;
                                                let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
                                                (*_z1_2).value.counted = _gc_2;
                                                (*_z1_2).u1.type_info = _t_2;
                                                if _t_2 & Z_TYPE_FLAGS_MASK as uint32_t
                                                    != 0 as uint32_t
                                                {
                                                    zend_gc_addref(&raw mut (*_gc_2).gc);
                                                }
                                                return 1 as ::core::ffi::c_int;
                                            }
                                        }
                                    }
                                }
                                zend_string_release_ex(
                                    enum_name as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                zend_string_release_ex(
                                    case_name as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                return 0 as ::core::ffi::c_int;
                            } else {
                                current_block = 9256333514623692444;
                            }
                        }
                    }
                } else {
                    current_block = 9256333514623692444;
                }
            } else {
                current_block = 15820298329873217862;
            }
        }
        78 => {
            cursor = cursor.offset(1);
            yych = *cursor;
            if yych as ::core::ffi::c_int == ';' as i32 {
                cursor = cursor.offset(1);
                *p = cursor;
                (*rval).u1.type_info = IS_NULL as uint32_t;
                return 1 as ::core::ffi::c_int;
            } else {
                current_block = 15820298329873217862;
            }
        }
        82 => {
            cursor = cursor.offset(1);
            marker = cursor;
            yych = *marker;
            if yych as ::core::ffi::c_int == ':' as i32 {
                cursor = cursor.offset(1);
                yych = *cursor;
                if yych as ::core::ffi::c_int <= '/' as i32 {
                    current_block = 9256333514623692444;
                } else if yych as ::core::ffi::c_int <= '9' as i32 {
                    loop {
                        cursor = cursor.offset(1);
                        limit <= cursor;
                        yych = *cursor;
                        if yych as ::core::ffi::c_int <= '/' as i32 {
                            current_block = 9256333514623692444;
                            break;
                        }
                        if yych as ::core::ffi::c_int <= '9' as i32 {
                            continue;
                        }
                        if yych as ::core::ffi::c_int == ';' as i32 {
                            current_block = 11622733615139328179;
                            break;
                        } else {
                            current_block = 9256333514623692444;
                            break;
                        }
                    }
                    match current_block {
                        9256333514623692444 => {}
                        _ => {
                            cursor = cursor.offset(1);
                            let mut id: zend_long = 0;
                            *p = cursor;
                            if php_zend_type_core::ptr_is_absent(var_hash.is_null()) {
                                return 0 as ::core::ffi::c_int;
                            }
                            id = parse_uiv(start.offset(2 as ::core::ffi::c_int as isize))
                                .wrapping_sub(1 as size_t)
                                as zend_long;
                            if id == -(1 as ::core::ffi::c_int) as zend_long || {
                                rval_ref = var_access(var_hash, id);
                                php_zend_type_core::ptr_is_absent(rval_ref.is_null())
                            } {
                                return 0 as ::core::ffi::c_int;
                            }
                            if rval_ref == rval
                                || zval_get_type(rval_ref) as ::core::ffi::c_int == IS_REFERENCE
                                    && &raw mut (*(*rval_ref).value.ref_0).val == rval
                            {
                                return 0 as ::core::ffi::c_int;
                            }
                            if !(zval_get_type(rval_ref) as ::core::ffi::c_int == IS_REFERENCE) {
                                let mut info: *mut zend_property_info =
                                    ::core::ptr::null_mut::<zend_property_info>();
                                if !(**var_hash).ref_props.is_null() {
                                    info = zend_hash_index_find_ptr(
                                        (**var_hash).ref_props,
                                        rval_ref as zend_ulong,
                                    )
                                        as *mut zend_property_info;
                                }
                                let mut _ref: *mut zend_reference = (if 0 != 0 {
                                    if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 8 as usize
                                    {
                                        _emalloc_8()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 16 as usize
                                    {
                                        _emalloc_16()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 24 as usize
                                    {
                                        _emalloc_24()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 32 as usize
                                    {
                                        _emalloc_32()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 40 as usize
                                    {
                                        _emalloc_40()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 48 as usize
                                    {
                                        _emalloc_48()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 56 as usize
                                    {
                                        _emalloc_56()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 64 as usize
                                    {
                                        _emalloc_64()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 80 as usize
                                    {
                                        _emalloc_80()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 96 as usize
                                    {
                                        _emalloc_96()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 112 as usize
                                    {
                                        _emalloc_112()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 128 as usize
                                    {
                                        _emalloc_128()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 160 as usize
                                    {
                                        _emalloc_160()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 192 as usize
                                    {
                                        _emalloc_192()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 224 as usize
                                    {
                                        _emalloc_224()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 256 as usize
                                    {
                                        _emalloc_256()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 320 as usize
                                    {
                                        _emalloc_320()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 384 as usize
                                    {
                                        _emalloc_384()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 448 as usize
                                    {
                                        _emalloc_448()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 512 as usize
                                    {
                                        _emalloc_512()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 640 as usize
                                    {
                                        _emalloc_640()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 768 as usize
                                    {
                                        _emalloc_768()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 896 as usize
                                    {
                                        _emalloc_896()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 1024 as usize
                                    {
                                        _emalloc_1024()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 1280 as usize
                                    {
                                        _emalloc_1280()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 1536 as usize
                                    {
                                        _emalloc_1536()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 1792 as usize
                                    {
                                        _emalloc_1792()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 2048 as usize
                                    {
                                        _emalloc_2048()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 2560 as usize
                                    {
                                        _emalloc_2560()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= 3072 as usize
                                    {
                                        _emalloc_3072()
                                    } else if ::core::mem::size_of::<zend_reference>() as usize
                                        <= ZEND_MM_MAX_LARGE_SIZE
                                    {
                                        _emalloc_large(
                                            ::core::mem::size_of::<zend_reference>() as size_t
                                        )
                                    } else {
                                        _emalloc_huge(
                                            ::core::mem::size_of::<zend_reference>() as size_t
                                        )
                                    }
                                } else {
                                    _emalloc(::core::mem::size_of::<zend_reference>() as size_t)
                                })
                                    as *mut zend_reference;
                                zend_gc_set_refcount(&raw mut (*_ref).gc, 1 as uint32_t);
                                (*_ref).gc.u.type_info = GC_REFERENCE as uint32_t;
                                let mut _z1: *mut zval = &raw mut (*_ref).val;
                                let mut _z2: *const zval = rval_ref;
                                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                                let mut _t: uint32_t = (*_z2).u1.type_info;
                                (*_z1).value.counted = _gc;
                                (*_z1).u1.type_info = _t;
                                (*_ref).sources.ptr =
                                    ::core::ptr::null_mut::<_zend_property_info>();
                                (*rval_ref).value.ref_0 = _ref;
                                (*rval_ref).u1.type_info = IS_REFERENCE_EX as uint32_t;
                                if php_zend_type_core::ptr_is_present(info.is_null()) {
                                    zend_ref_add_type_source(
                                        &raw mut (*(*rval_ref).value.ref_0).sources,
                                        info,
                                    );
                                }
                            }
                            let mut _z1_0: *mut zval = rval;
                            let mut _z2_0: *const zval = rval_ref;
                            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                            (*_z1_0).value.counted = _gc_0;
                            (*_z1_0).u1.type_info = _t_0;
                            if _t_0 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
                                zend_gc_addref(&raw mut (*_gc_0).gc);
                            }
                            return 1 as ::core::ffi::c_int;
                        }
                    }
                } else {
                    current_block = 9256333514623692444;
                }
            } else {
                current_block = 15820298329873217862;
            }
        }
        83 => {
            cursor = cursor.offset(1);
            marker = cursor;
            yych = *marker;
            if yych as ::core::ffi::c_int == ':' as i32 {
                cursor = cursor.offset(1);
                yych = *cursor;
                if yych as ::core::ffi::c_int <= '/' as i32 {
                    current_block = 9256333514623692444;
                } else if yych as ::core::ffi::c_int <= '9' as i32 {
                    loop {
                        cursor = cursor.offset(1);
                        (limit.offset_from(cursor) as ::core::ffi::c_long)
                            < 2 as ::core::ffi::c_long;
                        yych = *cursor;
                        if yych as ::core::ffi::c_int <= '/' as i32 {
                            current_block = 9256333514623692444;
                            break;
                        }
                        if yych as ::core::ffi::c_int <= '9' as i32 {
                            continue;
                        }
                        if yych as ::core::ffi::c_int <= ':' as i32 {
                            current_block = 13313470122589658471;
                            break;
                        } else {
                            current_block = 9256333514623692444;
                            break;
                        }
                    }
                    match current_block {
                        9256333514623692444 => {}
                        _ => {
                            cursor = cursor.offset(1);
                            yych = *cursor;
                            if yych as ::core::ffi::c_int == '"' as i32 {
                                cursor = cursor.offset(1);
                                let mut len_1: size_t = 0;
                                let mut maxlen_1: size_t = 0;
                                let mut str_1: *mut zend_string =
                                    ::core::ptr::null_mut::<zend_string>();
                                len_1 = parse_uiv(start.offset(2 as ::core::ffi::c_int as isize));
                                maxlen_1 = max.offset_from(cursor) as ::core::ffi::c_long as size_t;
                                if maxlen_1 < len_1 {
                                    *p = start.offset(2 as ::core::ffi::c_int as isize);
                                    return 0 as ::core::ffi::c_int;
                                }
                                str_1 = unserialize_str(&raw mut cursor, len_1, maxlen_1);
                                if php_zend_type_core::ptr_is_absent(str_1.is_null()) {
                                    return 0 as ::core::ffi::c_int;
                                }
                                if *cursor as ::core::ffi::c_int != '"' as i32 {
                                    zend_string_efree(str_1 as *mut zend_string);
                                    *p = cursor;
                                    return 0 as ::core::ffi::c_int;
                                }
                                if *cursor.offset(1 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_int
                                    != ';' as i32
                                {
                                    _efree(str_1 as *mut ::core::ffi::c_void);
                                    *p = cursor.offset(1 as ::core::ffi::c_int as isize);
                                    return 0 as ::core::ffi::c_int;
                                }
                                cursor = cursor.offset(2 as ::core::ffi::c_int as isize);
                                *p = cursor;
                                let mut __z_4: *mut zval = rval;
                                let mut __s_2: *mut zend_string = str_1;
                                (*__z_4).value.str_0 = __s_2 as *mut zend_string;
                                (*__z_4).u1.type_info = (if zval_gc_flags((*__s_2).gc.u.type_info)
                                    & IS_STR_INTERNED as uint32_t
                                    != 0
                                {
                                    IS_INTERNED_STRING_EX
                                } else {
                                    IS_STRING_EX
                                })
                                    as uint32_t;
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_DEPRECATED,
                                    b"Unserializing the 'S' format is deprecated\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                return 1 as ::core::ffi::c_int;
                            } else {
                                current_block = 9256333514623692444;
                            }
                        }
                    }
                } else {
                    current_block = 9256333514623692444;
                }
            } else {
                current_block = 15820298329873217862;
            }
        }
        97 => {
            cursor = cursor.offset(1);
            marker = cursor;
            yych = *marker;
            if yych as ::core::ffi::c_int == ':' as i32 {
                cursor = cursor.offset(1);
                yych = *cursor;
                if yych as ::core::ffi::c_int <= '/' as i32 {
                    current_block = 9256333514623692444;
                } else if yych as ::core::ffi::c_int <= '9' as i32 {
                    loop {
                        cursor = cursor.offset(1);
                        (limit.offset_from(cursor) as ::core::ffi::c_long)
                            < 2 as ::core::ffi::c_long;
                        yych = *cursor;
                        if yych as ::core::ffi::c_int <= '/' as i32 {
                            current_block = 9256333514623692444;
                            break;
                        }
                        if yych as ::core::ffi::c_int <= '9' as i32 {
                            continue;
                        }
                        if yych as ::core::ffi::c_int <= ':' as i32 {
                            current_block = 3847003086553670625;
                            break;
                        } else {
                            current_block = 9256333514623692444;
                            break;
                        }
                    }
                    match current_block {
                        9256333514623692444 => {}
                        _ => {
                            cursor = cursor.offset(1);
                            yych = *cursor;
                            if yych as ::core::ffi::c_int == '{' as i32 {
                                cursor = cursor.offset(1);
                                let mut elements_0: zend_long =
                                    parse_iv(start.offset(2 as ::core::ffi::c_int as isize));
                                *p = cursor;
                                if php_zend_type_core::ptr_is_absent(var_hash.is_null()) {
                                    return 0 as ::core::ffi::c_int;
                                }
                                if php_zend_type_core::value_is_negative(elements_0)
                                    || elements_0 >= HT_MAX_SIZE as zend_long
                                    || elements_0
                                        > max.offset_from(cursor) as zend_long / 2 as zend_long
                                {
                                    return 0 as ::core::ffi::c_int;
                                }
                                if php_zend_type_core::value_is_nonzero(elements_0) {
                                    if !_array_finit_ex(
                                        rval,
                                        elements_0 as size_t,
                                        0 as ::core::ffi::c_int != 0,
                                    ) as ::core::ffi::c_int
                                        as ::core::ffi::c_long
                                        != 0
                                    {
                                        return 0 as ::core::ffi::c_int;
                                    }
                                } else {
                                    let mut __z_5: *mut zval = rval;
                                    (*__z_5).value.arr = &raw const zend_empty_array
                                        as *mut zend_array
                                        as *mut zend_array;
                                    (*__z_5).u1.type_info = IS_ARRAY as uint32_t;
                                    return finish_nested_data(rval, p, max, var_hash);
                                }
                                if process_nested_array_data(
                                    rval,
                                    p,
                                    max,
                                    var_hash,
                                    (*rval).value.arr as *mut HashTable,
                                    elements_0,
                                ) == 0
                                {
                                    return 0 as ::core::ffi::c_int;
                                }
                                return finish_nested_data(rval, p, max, var_hash);
                            } else {
                                current_block = 9256333514623692444;
                            }
                        }
                    }
                } else {
                    current_block = 9256333514623692444;
                }
            } else {
                current_block = 15820298329873217862;
            }
        }
        98 => {
            cursor = cursor.offset(1);
            marker = cursor;
            yych = *marker;
            if yych as ::core::ffi::c_int == ':' as i32 {
                cursor = cursor.offset(1);
                yych = *cursor;
                if yych as ::core::ffi::c_int <= '/' as i32 {
                    current_block = 9256333514623692444;
                } else {
                    if yych as ::core::ffi::c_int <= '0' as i32 {
                        cursor = cursor.offset(1);
                        yych = *cursor;
                        if yych as ::core::ffi::c_int == ';' as i32 {
                            cursor = cursor.offset(1);
                            *p = cursor;
                            (*rval).u1.type_info = IS_FALSE as uint32_t;
                            return 1 as ::core::ffi::c_int;
                        }
                    } else if yych as ::core::ffi::c_int <= '1' as i32 {
                        cursor = cursor.offset(1);
                        yych = *cursor;
                        if yych as ::core::ffi::c_int == ';' as i32 {
                            cursor = cursor.offset(1);
                            *p = cursor;
                            (*rval).u1.type_info = IS_TRUE as uint32_t;
                            return 1 as ::core::ffi::c_int;
                        }
                    }
                    current_block = 9256333514623692444;
                }
            } else {
                current_block = 15820298329873217862;
            }
        }
        100 => {
            cursor = cursor.offset(1);
            marker = cursor;
            yych = *marker;
            if yych as ::core::ffi::c_int == ':' as i32 {
                cursor = cursor.offset(1);
                yych = *cursor;
                if yych as ::core::ffi::c_int <= '/' as i32 {
                    if yych as ::core::ffi::c_int <= ',' as i32 {
                        if yych as ::core::ffi::c_int == '+' as i32 {
                            cursor = cursor.offset(1);
                            yych = *cursor;
                            if yych as ::core::ffi::c_int == '.' as i32 {
                                current_block = 15380460492682370902;
                            } else if yych as ::core::ffi::c_int <= '/' as i32 {
                                current_block = 9256333514623692444;
                            } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                current_block = 8706079159663551043;
                            } else {
                                current_block = 9256333514623692444;
                            }
                        } else {
                            current_block = 9256333514623692444;
                        }
                    } else if yych as ::core::ffi::c_int <= '-' as i32 {
                        cursor = cursor.offset(1);
                        yych = *cursor;
                        if yych as ::core::ffi::c_int <= '/' as i32 {
                            if yych as ::core::ffi::c_int != '.' as i32 {
                                current_block = 9256333514623692444;
                            } else {
                                current_block = 15380460492682370902;
                            }
                        } else if yych as ::core::ffi::c_int <= '9' as i32 {
                            current_block = 8706079159663551043;
                        } else if yych as ::core::ffi::c_int == 'I' as i32 {
                            current_block = 16766532309253858403;
                        } else {
                            current_block = 9256333514623692444;
                        }
                    } else if yych as ::core::ffi::c_int <= '.' as i32 {
                        current_block = 15380460492682370902;
                    } else {
                        current_block = 9256333514623692444;
                    }
                    match current_block {
                        9256333514623692444 => {}
                        8706079159663551043 => {}
                        16766532309253858403 => {}
                        _ => {
                            cursor = cursor.offset(1);
                            yych = *cursor;
                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                current_block = 9256333514623692444;
                            } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                current_block = 95405843502555923;
                            } else {
                                current_block = 9256333514623692444;
                            }
                        }
                    }
                } else if yych as ::core::ffi::c_int <= 'I' as i32 {
                    if yych as ::core::ffi::c_int <= '9' as i32 {
                        current_block = 8706079159663551043;
                    } else if yych as ::core::ffi::c_int <= 'H' as i32 {
                        current_block = 9256333514623692444;
                    } else {
                        current_block = 16766532309253858403;
                    }
                } else if yych as ::core::ffi::c_int == 'N' as i32 {
                    cursor = cursor.offset(1);
                    yych = *cursor;
                    if yych as ::core::ffi::c_int == 'A' as i32 {
                        cursor = cursor.offset(1);
                        yych = *cursor;
                        if yych as ::core::ffi::c_int == 'N' as i32 {
                            current_block = 1521363616963648265;
                        } else {
                            current_block = 9256333514623692444;
                        }
                    } else {
                        current_block = 9256333514623692444;
                    }
                } else {
                    current_block = 9256333514623692444;
                }
                match current_block {
                    9256333514623692444 => {}
                    _ => {
                        match current_block {
                            16766532309253858403 => {
                                cursor = cursor.offset(1);
                                yych = *cursor;
                                if yych as ::core::ffi::c_int == 'N' as i32 {
                                    cursor = cursor.offset(1);
                                    yych = *cursor;
                                    if yych as ::core::ffi::c_int == 'F' as i32 {
                                        current_block = 1521363616963648265;
                                    } else {
                                        current_block = 9256333514623692444;
                                    }
                                } else {
                                    current_block = 9256333514623692444;
                                }
                            }
                            8706079159663551043 => {
                                loop {
                                    cursor = cursor.offset(1);
                                    (limit.offset_from(cursor) as ::core::ffi::c_long)
                                        < 3 as ::core::ffi::c_long;
                                    yych = *cursor;
                                    if yych as ::core::ffi::c_int <= ':' as i32 {
                                        if yych as ::core::ffi::c_int <= '.' as i32 {
                                            if yych as ::core::ffi::c_int <= '-' as i32 {
                                                current_block = 9256333514623692444;
                                                break;
                                            } else {
                                                current_block = 95405843502555923;
                                                break;
                                            }
                                        } else {
                                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                                current_block = 9256333514623692444;
                                                break;
                                            }
                                            if !(yych as ::core::ffi::c_int <= '9' as i32) {
                                                current_block = 9256333514623692444;
                                                break;
                                            }
                                        }
                                    } else if yych as ::core::ffi::c_int <= 'E' as i32 {
                                        current_block = 13718575627189773797;
                                        break;
                                    } else {
                                        current_block = 10720305954121010852;
                                        break;
                                    }
                                }
                                match current_block {
                                    9256333514623692444 => {}
                                    95405843502555923 => {}
                                    _ => match current_block {
                                        10720305954121010852 => {
                                            if yych as ::core::ffi::c_int == 'e' as i32 {
                                                current_block = 3429323906856885825;
                                            } else {
                                                current_block = 9256333514623692444;
                                            }
                                        }
                                        _ => {
                                            if yych as ::core::ffi::c_int <= ';' as i32 {
                                                current_block = 4145895714353333913;
                                            } else if yych as ::core::ffi::c_int <= 'D' as i32 {
                                                current_block = 9256333514623692444;
                                            } else {
                                                current_block = 3429323906856885825;
                                            }
                                        }
                                    },
                                }
                            }
                            _ => {}
                        }
                        match current_block {
                            9256333514623692444 => {}
                            _ => {
                                match current_block {
                                    95405843502555923 => {
                                        loop {
                                            cursor = cursor.offset(1);
                                            (limit.offset_from(cursor) as ::core::ffi::c_long)
                                                < 3 as ::core::ffi::c_long;
                                            yych = *cursor;
                                            if yych as ::core::ffi::c_int <= ';' as i32 {
                                                if yych as ::core::ffi::c_int <= '/' as i32 {
                                                    current_block = 9256333514623692444;
                                                    break;
                                                }
                                                if yych as ::core::ffi::c_int <= '9' as i32 {
                                                    continue;
                                                }
                                                if yych as ::core::ffi::c_int <= ':' as i32 {
                                                    current_block = 9256333514623692444;
                                                    break;
                                                } else {
                                                    current_block = 4145895714353333913;
                                                    break;
                                                }
                                            } else if yych as ::core::ffi::c_int <= 'E' as i32 {
                                                current_block = 7991679940794782184;
                                                break;
                                            } else {
                                                current_block = 7822482261646769021;
                                                break;
                                            }
                                        }
                                        match current_block {
                                            9256333514623692444 => {}
                                            4145895714353333913 => {}
                                            _ => match current_block {
                                                7991679940794782184 => {
                                                    if yych as ::core::ffi::c_int <= 'D' as i32 {
                                                        current_block = 9256333514623692444;
                                                    } else {
                                                        current_block = 3429323906856885825;
                                                    }
                                                }
                                                _ => {
                                                    if yych as ::core::ffi::c_int == 'e' as i32 {
                                                        current_block = 3429323906856885825;
                                                    } else {
                                                        current_block = 9256333514623692444;
                                                    }
                                                }
                                            },
                                        }
                                    }
                                    1521363616963648265 => {
                                        cursor = cursor.offset(1);
                                        yych = *cursor;
                                        if yych as ::core::ffi::c_int == ';' as i32 {
                                            cursor = cursor.offset(1);
                                            *p = cursor;
                                            if strncmp(
                                                (start as *mut ::core::ffi::c_char)
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                                b"NAN\0" as *const u8 as *const ::core::ffi::c_char,
                                                3 as size_t,
                                            ) == 0
                                            {
                                                let mut __z_7: *mut zval = rval;
                                                (*__z_7).value.dval =
                                                    ::core::f32::NAN as ::core::ffi::c_double;
                                                (*__z_7).u1.type_info = IS_DOUBLE as uint32_t;
                                            } else if strncmp(
                                                (start as *mut ::core::ffi::c_char)
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                                b"INF\0" as *const u8 as *const ::core::ffi::c_char,
                                                3 as size_t,
                                            ) == 0
                                            {
                                                let mut __z_8: *mut zval = rval;
                                                (*__z_8).value.dval =
                                                    ::core::f32::INFINITY as ::core::ffi::c_double;
                                                (*__z_8).u1.type_info = IS_DOUBLE as uint32_t;
                                            } else if strncmp(
                                                (start as *mut ::core::ffi::c_char)
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                                b"-INF\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                4 as size_t,
                                            ) == 0
                                            {
                                                let mut __z_9: *mut zval = rval;
                                                (*__z_9).value.dval =
                                                    -::core::f32::INFINITY as ::core::ffi::c_double;
                                                (*__z_9).u1.type_info = IS_DOUBLE as uint32_t;
                                            } else {
                                                (*rval).u1.type_info = IS_NULL as uint32_t;
                                            }
                                            return 1 as ::core::ffi::c_int;
                                        } else {
                                            current_block = 9256333514623692444;
                                        }
                                    }
                                    _ => {}
                                }
                                match current_block {
                                    9256333514623692444 => {}
                                    _ => {
                                        match current_block {
                                            3429323906856885825 => {
                                                cursor = cursor.offset(1);
                                                yych = *cursor;
                                                if yych as ::core::ffi::c_int <= ',' as i32 {
                                                    if yych as ::core::ffi::c_int == '+' as i32 {
                                                        current_block = 10142868056883535895;
                                                    } else {
                                                        current_block = 9256333514623692444;
                                                    }
                                                } else if yych as ::core::ffi::c_int <= '-' as i32 {
                                                    current_block = 10142868056883535895;
                                                } else if yych as ::core::ffi::c_int <= '/' as i32 {
                                                    current_block = 9256333514623692444;
                                                } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                                    current_block = 14343950879224694833;
                                                } else {
                                                    current_block = 9256333514623692444;
                                                }
                                                match current_block {
                                                    9256333514623692444 => {}
                                                    _ => {
                                                        match current_block {
                                                            10142868056883535895 => {
                                                                cursor = cursor.offset(1);
                                                                yych = *cursor;
                                                                if yych as ::core::ffi::c_int
                                                                    <= '/' as i32
                                                                {
                                                                    current_block =
                                                                        9256333514623692444;
                                                                } else if yych as ::core::ffi::c_int
                                                                    >= ':' as i32
                                                                {
                                                                    current_block =
                                                                        9256333514623692444;
                                                                } else {
                                                                    current_block =
                                                                        14343950879224694833;
                                                                }
                                                            }
                                                            _ => {}
                                                        }
                                                        match current_block {
                                                            9256333514623692444 => {}
                                                            _ => loop {
                                                                cursor = cursor.offset(1);
                                                                limit <= cursor;
                                                                yych = *cursor;
                                                                if yych as ::core::ffi::c_int
                                                                    <= '/' as i32
                                                                {
                                                                    current_block =
                                                                        9256333514623692444;
                                                                    break;
                                                                }
                                                                if yych as ::core::ffi::c_int
                                                                    <= '9' as i32
                                                                {
                                                                    continue;
                                                                }
                                                                if yych as ::core::ffi::c_int
                                                                    == ';' as i32
                                                                {
                                                                    current_block =
                                                                        4145895714353333913;
                                                                    break;
                                                                } else {
                                                                    current_block =
                                                                        9256333514623692444;
                                                                    break;
                                                                }
                                                            },
                                                        }
                                                    }
                                                }
                                            }
                                            _ => {}
                                        }
                                        match current_block {
                                            9256333514623692444 => {}
                                            _ => {
                                                cursor = cursor.offset(1);
                                                *p = cursor;
                                                let mut __z: *mut zval = rval;
                                                (*__z).value.dval = zend_strtod(
                                                    (start as *const ::core::ffi::c_char)
                                                        .offset(2 as ::core::ffi::c_int as isize),
                                                    ::core::ptr::null_mut::<
                                                        *const ::core::ffi::c_char,
                                                    >(
                                                    ),
                                                );
                                                (*__z).u1.type_info = IS_DOUBLE as uint32_t;
                                                return 1 as ::core::ffi::c_int;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                current_block = 15820298329873217862;
            }
        }
        105 => {
            cursor = cursor.offset(1);
            marker = cursor;
            yych = *marker;
            if yych as ::core::ffi::c_int == ':' as i32 {
                cursor = cursor.offset(1);
                yych = *cursor;
                if yych as ::core::ffi::c_int <= ',' as i32 {
                    if yych as ::core::ffi::c_int == '+' as i32 {
                        current_block = 5748902464793518170;
                    } else {
                        current_block = 9256333514623692444;
                    }
                } else if yych as ::core::ffi::c_int <= '-' as i32 {
                    current_block = 5748902464793518170;
                } else if yych as ::core::ffi::c_int <= '/' as i32 {
                    current_block = 9256333514623692444;
                } else if yych as ::core::ffi::c_int <= '9' as i32 {
                    current_block = 7391944381074273667;
                } else {
                    current_block = 9256333514623692444;
                }
                match current_block {
                    9256333514623692444 => {}
                    _ => {
                        match current_block {
                            5748902464793518170 => {
                                cursor = cursor.offset(1);
                                yych = *cursor;
                                if yych as ::core::ffi::c_int <= '/' as i32 {
                                    current_block = 9256333514623692444;
                                } else if yych as ::core::ffi::c_int >= ':' as i32 {
                                    current_block = 9256333514623692444;
                                } else {
                                    current_block = 7391944381074273667;
                                }
                            }
                            _ => {}
                        }
                        match current_block {
                            9256333514623692444 => {}
                            _ => {
                                loop {
                                    cursor = cursor.offset(1);
                                    limit <= cursor;
                                    yych = *cursor;
                                    if yych as ::core::ffi::c_int <= '/' as i32 {
                                        current_block = 9256333514623692444;
                                        break;
                                    }
                                    if yych as ::core::ffi::c_int <= '9' as i32 {
                                        continue;
                                    }
                                    if yych as ::core::ffi::c_int == ';' as i32 {
                                        current_block = 14688095513888360988;
                                        break;
                                    } else {
                                        current_block = 9256333514623692444;
                                        break;
                                    }
                                }
                                match current_block {
                                    9256333514623692444 => {}
                                    _ => {
                                        cursor = cursor.offset(1);
                                        *p = cursor;
                                        let mut __z_0: *mut zval = rval;
                                        (*__z_0).value.lval = parse_iv(
                                            start.offset(2 as ::core::ffi::c_int as isize),
                                        );
                                        (*__z_0).u1.type_info = IS_LONG as uint32_t;
                                        return 1 as ::core::ffi::c_int;
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                current_block = 15820298329873217862;
            }
        }
        114 => {
            cursor = cursor.offset(1);
            marker = cursor;
            yych = *marker;
            if yych as ::core::ffi::c_int == ':' as i32 {
                cursor = cursor.offset(1);
                yych = *cursor;
                if yych as ::core::ffi::c_int <= '/' as i32 {
                    current_block = 9256333514623692444;
                } else if yych as ::core::ffi::c_int <= '9' as i32 {
                    loop {
                        cursor = cursor.offset(1);
                        limit <= cursor;
                        yych = *cursor;
                        if yych as ::core::ffi::c_int <= '/' as i32 {
                            current_block = 9256333514623692444;
                            break;
                        }
                        if yych as ::core::ffi::c_int <= '9' as i32 {
                            continue;
                        }
                        if yych as ::core::ffi::c_int == ';' as i32 {
                            current_block = 8844860101311312714;
                            break;
                        } else {
                            current_block = 9256333514623692444;
                            break;
                        }
                    }
                    match current_block {
                        9256333514623692444 => {}
                        _ => {
                            cursor = cursor.offset(1);
                            let mut id_0: zend_long = 0;
                            *p = cursor;
                            if php_zend_type_core::ptr_is_absent(var_hash.is_null()) {
                                return 0 as ::core::ffi::c_int;
                            }
                            id_0 = parse_uiv(start.offset(2 as ::core::ffi::c_int as isize))
                                .wrapping_sub(1 as size_t)
                                as zend_long;
                            if id_0 == -(1 as ::core::ffi::c_int) as zend_long || {
                                rval_ref = var_access(var_hash, id_0);
                                php_zend_type_core::ptr_is_absent(rval_ref.is_null())
                            } {
                                return 0 as ::core::ffi::c_int;
                            }
                            if rval_ref == rval {
                                return 0 as ::core::ffi::c_int;
                            }
                            if (zval_get_type(rval_ref) as ::core::ffi::c_int
                                == 10 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                rval_ref = &raw mut (*(*rval_ref).value.ref_0).val as *mut zval;
                            }
                            if zval_get_type(rval_ref) as ::core::ffi::c_int != IS_OBJECT {
                                return 0 as ::core::ffi::c_int;
                            }
                            let mut _z1_1: *mut zval = rval;
                            let mut _z2_1: *const zval = rval_ref;
                            let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                            let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                            (*_z1_1).value.counted = _gc_1;
                            (*_z1_1).u1.type_info = _t_1;
                            if _t_1 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
                                zend_gc_addref(&raw mut (*_gc_1).gc);
                            }
                            return 1 as ::core::ffi::c_int;
                        }
                    }
                } else {
                    current_block = 9256333514623692444;
                }
            } else {
                current_block = 15820298329873217862;
            }
        }
        115 => {
            cursor = cursor.offset(1);
            marker = cursor;
            yych = *marker;
            if yych as ::core::ffi::c_int == ':' as i32 {
                cursor = cursor.offset(1);
                yych = *cursor;
                if yych as ::core::ffi::c_int <= '/' as i32 {
                    current_block = 9256333514623692444;
                } else if yych as ::core::ffi::c_int <= '9' as i32 {
                    loop {
                        cursor = cursor.offset(1);
                        (limit.offset_from(cursor) as ::core::ffi::c_long)
                            < 2 as ::core::ffi::c_long;
                        yych = *cursor;
                        if yych as ::core::ffi::c_int <= '/' as i32 {
                            current_block = 9256333514623692444;
                            break;
                        }
                        if yych as ::core::ffi::c_int <= '9' as i32 {
                            continue;
                        }
                        if yych as ::core::ffi::c_int <= ':' as i32 {
                            current_block = 10160245714578878450;
                            break;
                        } else {
                            current_block = 9256333514623692444;
                            break;
                        }
                    }
                    match current_block {
                        9256333514623692444 => {}
                        _ => {
                            cursor = cursor.offset(1);
                            yych = *cursor;
                            if yych as ::core::ffi::c_int == '"' as i32 {
                                cursor = cursor.offset(1);
                                let mut len_2: size_t = 0;
                                let mut maxlen_2: size_t = 0;
                                let mut str_2: *mut ::core::ffi::c_char =
                                    ::core::ptr::null_mut::<::core::ffi::c_char>();
                                len_2 = parse_uiv(start.offset(2 as ::core::ffi::c_int as isize));
                                maxlen_2 = max.offset_from(cursor) as ::core::ffi::c_long as size_t;
                                if maxlen_2 < len_2 {
                                    *p = start.offset(2 as ::core::ffi::c_int as isize);
                                    return 0 as ::core::ffi::c_int;
                                }
                                str_2 = cursor as *mut ::core::ffi::c_char;
                                cursor = cursor.offset(len_2 as isize);
                                if *cursor as ::core::ffi::c_int != '"' as i32 {
                                    *p = cursor;
                                    return 0 as ::core::ffi::c_int;
                                }
                                if *cursor.offset(1 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_int
                                    != ';' as i32
                                {
                                    *p = cursor.offset(1 as ::core::ffi::c_int as isize);
                                    return 0 as ::core::ffi::c_int;
                                }
                                cursor = cursor.offset(2 as ::core::ffi::c_int as isize);
                                *p = cursor;
                                let mut zstr: *mut zend_string =
                                    ::core::ptr::null_mut::<zend_string>();
                                if php_zend_type_core::ptr_is_absent(var_hash.is_null()) {
                                    zstr = zend_string_finit_existing_interned(
                                        str_2,
                                        len_2,
                                        php_zend_type_core::value_is_nonzero(false_0),
                                        php_zend_type_core::value_is_nonzero(true_0),
                                    )
                                        as *mut zend_string;
                                } else {
                                    zstr = zend_string_finit_fast(str_2, len_2, php_zend_type_core::value_is_nonzero(true_0))
                                        as *mut zend_string;
                                }
                                if php_zend_type_core::ptr_is_absent(zstr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                {
                                    return 0 as ::core::ffi::c_int;
                                }
                                let mut __z_6: *mut zval = rval;
                                let mut __s_3: *mut zend_string = zstr;
                                (*__z_6).value.str_0 = __s_3 as *mut zend_string;
                                (*__z_6).u1.type_info = (if zval_gc_flags((*__s_3).gc.u.type_info)
                                    & IS_STR_INTERNED as uint32_t
                                    != 0
                                {
                                    IS_INTERNED_STRING_EX
                                } else {
                                    IS_STRING_EX
                                })
                                    as uint32_t;
                                return 1 as ::core::ffi::c_int;
                            } else {
                                current_block = 9256333514623692444;
                            }
                        }
                    }
                } else {
                    current_block = 9256333514623692444;
                }
            } else {
                current_block = 15820298329873217862;
            }
        }
        125 => {
            cursor = cursor.offset(1);
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Unexpected end of serialized data\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return 0 as ::core::ffi::c_int;
        }
        _ => {
            cursor = cursor.offset(1);
            current_block = 15820298329873217862;
        }
    }
    match current_block {
        9256333514623692444 => {
            cursor = marker;
        }
        _ => {}
    }
    return 0 as ::core::ffi::c_int;
}
pub const MAGIC_MEMBER_SERIALIZED: [::core::ffi::c_char; 34] = unsafe {
    ::core::mem::transmute::<[u8; 34], [::core::ffi::c_char; 34]>(
        *b"__PHP_Incomplete_Class_Serialized\0",
    )
};
pub const MAGIC_MEMBER_ENUM_CASE: [::core::ffi::c_char; 27] = unsafe {
    ::core::mem::transmute::<[u8; 27], [::core::ffi::c_char; 27]>(*b"__PHP_Incomplete_Enum_Case\0")
};
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __ATOMIC_ACQUIRE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
