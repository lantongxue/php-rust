#[cfg(target_arch = "x86")]
pub use ::core::arch::x86::{
    __m128i, _mm_add_epi8, _mm_and_si128, _mm_cmpgt_epi8, _mm_cmplt_epi8,
    _mm_loadu_si128, _mm_set_epi8, _mm_set1_epi8, _mm_storeu_si128, _mm_movemask_epi8,
    _mm_setzero_si128,
};
#[cfg(target_arch = "x86_64")]
pub use ::core::arch::x86_64::{
    __m128i, _mm_add_epi8, _mm_and_si128, _mm_cmpgt_epi8, _mm_cmplt_epi8,
    _mm_loadu_si128, _mm_set_epi8, _mm_set1_epi8, _mm_storeu_si128, _mm_movemask_epi8,
    _mm_setzero_si128,
};
// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_ini_entry {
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
pub struct _zend_encoding {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_ini_parser_param {
    _private: [u8; 0],
}

// __m128i_u is the unaligned 128-bit vector type from emmintrin.h
// (typedef __m128i __m128i_u); c2rust skipped the typedef as an
// unsupported vector type but still uses it. Same fix as zend_hash.rs.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub type __m128i_u = __m128i;

extern "C" {
    fn __ctype_tolower_loc() -> *mut *const __int32_t;
    fn __ctype_get_mb_cur_max() -> size_t;
    fn strtoll(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_longlong;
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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strcoll(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn pow(
        __x: ::core::ffi::c_double,
        __y: ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn fmod(
        __x: ::core::ffi::c_double,
        __y: ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    static std_object_handlers: zend_object_handlers;
    static mut zend_ce_closure: *mut zend_class_entry;
    fn zend_std_get_properties(object: *mut zend_object) -> *mut HashTable;
    fn zend_std_cast_object_tostring(
        object: *mut zend_object,
        writeobj: *mut zval,
        type_0: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_std_build_object_properties_array(zobj: *mut zend_object) -> *mut HashTable;
    fn zend_get_properties_for(
        obj: *mut zval,
        purpose: zend_prop_purpose,
    ) -> *mut HashTable;
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn zend_error_unchecked(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_type_error(format: *const ::core::ffi::c_char, ...);
    static mut zend_standard_class_def: *mut zend_class_entry;
    fn zend_zval_type_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_zval_value_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_get_type_by_const(type_0: ::core::ffi::c_int) -> *const ::core::ffi::c_char;
    fn object_init(arg: *mut zval);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_realloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_768(_: *mut ::core::ffi::c_void);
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
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_one_char_string: [*mut zend_string; 256];
    static mut zend_known_strings: *mut *mut zend_string;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn zend_hash_add_new(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_add_new(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_merge(
        target: *mut HashTable,
        source: *const HashTable,
        pCopyConstructor: copy_ctor_func_t,
        overwrite: bool,
    );
    fn zend_hash_compare(
        ht1: *mut HashTable,
        ht2: *mut HashTable,
        compar: compare_func_t,
        ordered: bool,
    ) -> ::core::ffi::c_int;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn zend_symtable_to_proptable(ht: *mut HashTable) -> *mut HashTable;
    fn zend_proptable_to_symtable(
        ht: *mut HashTable,
        always_duplicate: bool,
    ) -> *mut HashTable;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_add_ref(p: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_gcvt(
        value: ::core::ffi::c_double,
        ndigit: ::core::ffi::c_int,
        dec_point: ::core::ffi::c_char,
        exponent: ::core::ffi::c_char,
        buf: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn zend_strtod(
        s00: *const ::core::ffi::c_char,
        se: *mut *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_double;
    pub static mut compiler_globals: _zend_compiler_globals;
    pub static mut executor_globals: zend_executor_globals;
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_objects_new(ce: *mut zend_class_entry) -> *mut zend_object;
    static mut zend_ce_arithmetic_error: *mut zend_class_entry;
    static mut zend_ce_division_by_zero_error: *mut zend_class_entry;
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
    fn setlocale(
        __category: ::core::ffi::c_int,
        __locale: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn nl_langinfo(__item: nl_item) -> *mut ::core::ffi::c_char;
}
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type size_t = usize;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_atomic_bool_s {
    pub value: bool,
}
pub type zend_atomic_bool = zend_atomic_bool_s;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct __loadu_si128 {
    pub __v: __m128i_u,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct __storeu_si128 {
    pub __v: __m128i_u,
}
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
pub type compare_func_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type copy_ctor_func_t = Option<unsafe extern "C" fn(*mut zval) -> ()>;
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
pub type zend_executor_globals = _zend_executor_globals;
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
pub type zend_ini_entry = _zend_ini_entry;
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type __jmp_buf = [::core::ffi::c_long; 8];
pub const DIV_SUCCESS: zend_div_status = 0;
pub type zend_div_status = ::core::ffi::c_uint;
pub const DIV_TYPES_NOT_HANDLED: zend_div_status = 2;
pub const DIV_BY_ZERO: zend_div_status = 1;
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
pub type zend_file_context = _zend_file_context;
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
pub type zend_declarables = _zend_declarables;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_declarables {
    pub ticks: zend_long,
}
pub type zend_oparray_context = _zend_oparray_context;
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
pub type zend_brk_cont_element = _zend_brk_cont_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_brk_cont_element {
    pub start: ::core::ffi::c_int,
    pub cont: ::core::ffi::c_int,
    pub brk: ::core::ffi::c_int,
    pub parent: ::core::ffi::c_int,
    pub is_switch: bool,
}
pub const CODESET: C2RustUnnamed_15 = 14;
pub type nl_item = ::core::ffi::c_int;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const _NL_NUM: C2RustUnnamed_15 = 786449;
pub const _NL_NUM_LC_IDENTIFICATION: C2RustUnnamed_15 = 786448;
pub const _NL_IDENTIFICATION_CODESET: C2RustUnnamed_15 = 786447;
pub const _NL_IDENTIFICATION_CATEGORY: C2RustUnnamed_15 = 786446;
pub const _NL_IDENTIFICATION_DATE: C2RustUnnamed_15 = 786445;
pub const _NL_IDENTIFICATION_REVISION: C2RustUnnamed_15 = 786444;
pub const _NL_IDENTIFICATION_ABBREVIATION: C2RustUnnamed_15 = 786443;
pub const _NL_IDENTIFICATION_APPLICATION: C2RustUnnamed_15 = 786442;
pub const _NL_IDENTIFICATION_AUDIENCE: C2RustUnnamed_15 = 786441;
pub const _NL_IDENTIFICATION_TERRITORY: C2RustUnnamed_15 = 786440;
pub const _NL_IDENTIFICATION_LANGUAGE: C2RustUnnamed_15 = 786439;
pub const _NL_IDENTIFICATION_FAX: C2RustUnnamed_15 = 786438;
pub const _NL_IDENTIFICATION_TEL: C2RustUnnamed_15 = 786437;
pub const _NL_IDENTIFICATION_EMAIL: C2RustUnnamed_15 = 786436;
pub const _NL_IDENTIFICATION_CONTACT: C2RustUnnamed_15 = 786435;
pub const _NL_IDENTIFICATION_ADDRESS: C2RustUnnamed_15 = 786434;
pub const _NL_IDENTIFICATION_SOURCE: C2RustUnnamed_15 = 786433;
pub const _NL_IDENTIFICATION_TITLE: C2RustUnnamed_15 = 786432;
pub const _NL_NUM_LC_MEASUREMENT: C2RustUnnamed_15 = 720898;
pub const _NL_MEASUREMENT_CODESET: C2RustUnnamed_15 = 720897;
pub const _NL_MEASUREMENT_MEASUREMENT: C2RustUnnamed_15 = 720896;
pub const _NL_NUM_LC_TELEPHONE: C2RustUnnamed_15 = 655365;
pub const _NL_TELEPHONE_CODESET: C2RustUnnamed_15 = 655364;
pub const _NL_TELEPHONE_INT_PREFIX: C2RustUnnamed_15 = 655363;
pub const _NL_TELEPHONE_INT_SELECT: C2RustUnnamed_15 = 655362;
pub const _NL_TELEPHONE_TEL_DOM_FMT: C2RustUnnamed_15 = 655361;
pub const _NL_TELEPHONE_TEL_INT_FMT: C2RustUnnamed_15 = 655360;
pub const _NL_NUM_LC_ADDRESS: C2RustUnnamed_15 = 589837;
pub const _NL_ADDRESS_CODESET: C2RustUnnamed_15 = 589836;
pub const _NL_ADDRESS_LANG_LIB: C2RustUnnamed_15 = 589835;
pub const _NL_ADDRESS_LANG_TERM: C2RustUnnamed_15 = 589834;
pub const _NL_ADDRESS_LANG_AB: C2RustUnnamed_15 = 589833;
pub const _NL_ADDRESS_LANG_NAME: C2RustUnnamed_15 = 589832;
pub const _NL_ADDRESS_COUNTRY_ISBN: C2RustUnnamed_15 = 589831;
pub const _NL_ADDRESS_COUNTRY_NUM: C2RustUnnamed_15 = 589830;
pub const _NL_ADDRESS_COUNTRY_CAR: C2RustUnnamed_15 = 589829;
pub const _NL_ADDRESS_COUNTRY_AB3: C2RustUnnamed_15 = 589828;
pub const _NL_ADDRESS_COUNTRY_AB2: C2RustUnnamed_15 = 589827;
pub const _NL_ADDRESS_COUNTRY_POST: C2RustUnnamed_15 = 589826;
pub const _NL_ADDRESS_COUNTRY_NAME: C2RustUnnamed_15 = 589825;
pub const _NL_ADDRESS_POSTAL_FMT: C2RustUnnamed_15 = 589824;
pub const _NL_NUM_LC_NAME: C2RustUnnamed_15 = 524295;
pub const _NL_NAME_CODESET: C2RustUnnamed_15 = 524294;
pub const _NL_NAME_NAME_MS: C2RustUnnamed_15 = 524293;
pub const _NL_NAME_NAME_MISS: C2RustUnnamed_15 = 524292;
pub const _NL_NAME_NAME_MRS: C2RustUnnamed_15 = 524291;
pub const _NL_NAME_NAME_MR: C2RustUnnamed_15 = 524290;
pub const _NL_NAME_NAME_GEN: C2RustUnnamed_15 = 524289;
pub const _NL_NAME_NAME_FMT: C2RustUnnamed_15 = 524288;
pub const _NL_NUM_LC_PAPER: C2RustUnnamed_15 = 458755;
pub const _NL_PAPER_CODESET: C2RustUnnamed_15 = 458754;
pub const _NL_PAPER_WIDTH: C2RustUnnamed_15 = 458753;
pub const _NL_PAPER_HEIGHT: C2RustUnnamed_15 = 458752;
pub const _NL_NUM_LC_MESSAGES: C2RustUnnamed_15 = 327685;
pub const _NL_MESSAGES_CODESET: C2RustUnnamed_15 = 327684;
pub const __NOSTR: C2RustUnnamed_15 = 327683;
pub const __YESSTR: C2RustUnnamed_15 = 327682;
pub const __NOEXPR: C2RustUnnamed_15 = 327681;
pub const __YESEXPR: C2RustUnnamed_15 = 327680;
pub const _NL_NUM_LC_NUMERIC: C2RustUnnamed_15 = 65542;
pub const _NL_NUMERIC_CODESET: C2RustUnnamed_15 = 65541;
pub const _NL_NUMERIC_THOUSANDS_SEP_WC: C2RustUnnamed_15 = 65540;
pub const _NL_NUMERIC_DECIMAL_POINT_WC: C2RustUnnamed_15 = 65539;
pub const __GROUPING: C2RustUnnamed_15 = 65538;
pub const THOUSEP: C2RustUnnamed_15 = 65537;
pub const __THOUSANDS_SEP: C2RustUnnamed_15 = 65537;
pub const RADIXCHAR: C2RustUnnamed_15 = 65536;
pub const __DECIMAL_POINT: C2RustUnnamed_15 = 65536;
pub const _NL_NUM_LC_MONETARY: C2RustUnnamed_15 = 262190;
pub const _NL_MONETARY_CODESET: C2RustUnnamed_15 = 262189;
pub const _NL_MONETARY_THOUSANDS_SEP_WC: C2RustUnnamed_15 = 262188;
pub const _NL_MONETARY_DECIMAL_POINT_WC: C2RustUnnamed_15 = 262187;
pub const _NL_MONETARY_CONVERSION_RATE: C2RustUnnamed_15 = 262186;
pub const _NL_MONETARY_DUO_VALID_TO: C2RustUnnamed_15 = 262185;
pub const _NL_MONETARY_DUO_VALID_FROM: C2RustUnnamed_15 = 262184;
pub const _NL_MONETARY_UNO_VALID_TO: C2RustUnnamed_15 = 262183;
pub const _NL_MONETARY_UNO_VALID_FROM: C2RustUnnamed_15 = 262182;
pub const _NL_MONETARY_DUO_INT_N_SIGN_POSN: C2RustUnnamed_15 = 262181;
pub const _NL_MONETARY_DUO_INT_P_SIGN_POSN: C2RustUnnamed_15 = 262180;
pub const _NL_MONETARY_DUO_N_SIGN_POSN: C2RustUnnamed_15 = 262179;
pub const _NL_MONETARY_DUO_P_SIGN_POSN: C2RustUnnamed_15 = 262178;
pub const _NL_MONETARY_DUO_INT_N_SEP_BY_SPACE: C2RustUnnamed_15 = 262177;
pub const _NL_MONETARY_DUO_INT_N_CS_PRECEDES: C2RustUnnamed_15 = 262176;
pub const _NL_MONETARY_DUO_INT_P_SEP_BY_SPACE: C2RustUnnamed_15 = 262175;
pub const _NL_MONETARY_DUO_INT_P_CS_PRECEDES: C2RustUnnamed_15 = 262174;
pub const _NL_MONETARY_DUO_N_SEP_BY_SPACE: C2RustUnnamed_15 = 262173;
pub const _NL_MONETARY_DUO_N_CS_PRECEDES: C2RustUnnamed_15 = 262172;
pub const _NL_MONETARY_DUO_P_SEP_BY_SPACE: C2RustUnnamed_15 = 262171;
pub const _NL_MONETARY_DUO_P_CS_PRECEDES: C2RustUnnamed_15 = 262170;
pub const _NL_MONETARY_DUO_FRAC_DIGITS: C2RustUnnamed_15 = 262169;
pub const _NL_MONETARY_DUO_INT_FRAC_DIGITS: C2RustUnnamed_15 = 262168;
pub const _NL_MONETARY_DUO_CURRENCY_SYMBOL: C2RustUnnamed_15 = 262167;
pub const _NL_MONETARY_DUO_INT_CURR_SYMBOL: C2RustUnnamed_15 = 262166;
pub const __INT_N_SIGN_POSN: C2RustUnnamed_15 = 262165;
pub const __INT_P_SIGN_POSN: C2RustUnnamed_15 = 262164;
pub const __INT_N_SEP_BY_SPACE: C2RustUnnamed_15 = 262163;
pub const __INT_N_CS_PRECEDES: C2RustUnnamed_15 = 262162;
pub const __INT_P_SEP_BY_SPACE: C2RustUnnamed_15 = 262161;
pub const __INT_P_CS_PRECEDES: C2RustUnnamed_15 = 262160;
pub const _NL_MONETARY_CRNCYSTR: C2RustUnnamed_15 = 262159;
pub const __N_SIGN_POSN: C2RustUnnamed_15 = 262158;
pub const __P_SIGN_POSN: C2RustUnnamed_15 = 262157;
pub const __N_SEP_BY_SPACE: C2RustUnnamed_15 = 262156;
pub const __N_CS_PRECEDES: C2RustUnnamed_15 = 262155;
pub const __P_SEP_BY_SPACE: C2RustUnnamed_15 = 262154;
pub const __P_CS_PRECEDES: C2RustUnnamed_15 = 262153;
pub const __FRAC_DIGITS: C2RustUnnamed_15 = 262152;
pub const __INT_FRAC_DIGITS: C2RustUnnamed_15 = 262151;
pub const __NEGATIVE_SIGN: C2RustUnnamed_15 = 262150;
pub const __POSITIVE_SIGN: C2RustUnnamed_15 = 262149;
pub const __MON_GROUPING: C2RustUnnamed_15 = 262148;
pub const __MON_THOUSANDS_SEP: C2RustUnnamed_15 = 262147;
pub const __MON_DECIMAL_POINT: C2RustUnnamed_15 = 262146;
pub const __CURRENCY_SYMBOL: C2RustUnnamed_15 = 262145;
pub const __INT_CURR_SYMBOL: C2RustUnnamed_15 = 262144;
pub const _NL_NUM_LC_CTYPE: C2RustUnnamed_15 = 86;
pub const _NL_CTYPE_EXTRA_MAP_14: C2RustUnnamed_15 = 85;
pub const _NL_CTYPE_EXTRA_MAP_13: C2RustUnnamed_15 = 84;
pub const _NL_CTYPE_EXTRA_MAP_12: C2RustUnnamed_15 = 83;
pub const _NL_CTYPE_EXTRA_MAP_11: C2RustUnnamed_15 = 82;
pub const _NL_CTYPE_EXTRA_MAP_10: C2RustUnnamed_15 = 81;
pub const _NL_CTYPE_EXTRA_MAP_9: C2RustUnnamed_15 = 80;
pub const _NL_CTYPE_EXTRA_MAP_8: C2RustUnnamed_15 = 79;
pub const _NL_CTYPE_EXTRA_MAP_7: C2RustUnnamed_15 = 78;
pub const _NL_CTYPE_EXTRA_MAP_6: C2RustUnnamed_15 = 77;
pub const _NL_CTYPE_EXTRA_MAP_5: C2RustUnnamed_15 = 76;
pub const _NL_CTYPE_EXTRA_MAP_4: C2RustUnnamed_15 = 75;
pub const _NL_CTYPE_EXTRA_MAP_3: C2RustUnnamed_15 = 74;
pub const _NL_CTYPE_EXTRA_MAP_2: C2RustUnnamed_15 = 73;
pub const _NL_CTYPE_EXTRA_MAP_1: C2RustUnnamed_15 = 72;
pub const _NL_CTYPE_NONASCII_CASE: C2RustUnnamed_15 = 71;
pub const _NL_CTYPE_MAP_TO_NONASCII: C2RustUnnamed_15 = 70;
pub const _NL_CTYPE_TRANSLIT_IGNORE: C2RustUnnamed_15 = 69;
pub const _NL_CTYPE_TRANSLIT_IGNORE_LEN: C2RustUnnamed_15 = 68;
pub const _NL_CTYPE_TRANSLIT_DEFAULT_MISSING: C2RustUnnamed_15 = 67;
pub const _NL_CTYPE_TRANSLIT_DEFAULT_MISSING_LEN: C2RustUnnamed_15 = 66;
pub const _NL_CTYPE_TRANSLIT_TO_TBL: C2RustUnnamed_15 = 65;
pub const _NL_CTYPE_TRANSLIT_TO_IDX: C2RustUnnamed_15 = 64;
pub const _NL_CTYPE_TRANSLIT_FROM_TBL: C2RustUnnamed_15 = 63;
pub const _NL_CTYPE_TRANSLIT_FROM_IDX: C2RustUnnamed_15 = 62;
pub const _NL_CTYPE_TRANSLIT_TAB_SIZE: C2RustUnnamed_15 = 61;
pub const _NL_CTYPE_OUTDIGIT9_WC: C2RustUnnamed_15 = 60;
pub const _NL_CTYPE_OUTDIGIT8_WC: C2RustUnnamed_15 = 59;
pub const _NL_CTYPE_OUTDIGIT7_WC: C2RustUnnamed_15 = 58;
pub const _NL_CTYPE_OUTDIGIT6_WC: C2RustUnnamed_15 = 57;
pub const _NL_CTYPE_OUTDIGIT5_WC: C2RustUnnamed_15 = 56;
pub const _NL_CTYPE_OUTDIGIT4_WC: C2RustUnnamed_15 = 55;
pub const _NL_CTYPE_OUTDIGIT3_WC: C2RustUnnamed_15 = 54;
pub const _NL_CTYPE_OUTDIGIT2_WC: C2RustUnnamed_15 = 53;
pub const _NL_CTYPE_OUTDIGIT1_WC: C2RustUnnamed_15 = 52;
pub const _NL_CTYPE_OUTDIGIT0_WC: C2RustUnnamed_15 = 51;
pub const _NL_CTYPE_OUTDIGIT9_MB: C2RustUnnamed_15 = 50;
pub const _NL_CTYPE_OUTDIGIT8_MB: C2RustUnnamed_15 = 49;
pub const _NL_CTYPE_OUTDIGIT7_MB: C2RustUnnamed_15 = 48;
pub const _NL_CTYPE_OUTDIGIT6_MB: C2RustUnnamed_15 = 47;
pub const _NL_CTYPE_OUTDIGIT5_MB: C2RustUnnamed_15 = 46;
pub const _NL_CTYPE_OUTDIGIT4_MB: C2RustUnnamed_15 = 45;
pub const _NL_CTYPE_OUTDIGIT3_MB: C2RustUnnamed_15 = 44;
pub const _NL_CTYPE_OUTDIGIT2_MB: C2RustUnnamed_15 = 43;
pub const _NL_CTYPE_OUTDIGIT1_MB: C2RustUnnamed_15 = 42;
pub const _NL_CTYPE_OUTDIGIT0_MB: C2RustUnnamed_15 = 41;
pub const _NL_CTYPE_INDIGITS9_WC: C2RustUnnamed_15 = 40;
pub const _NL_CTYPE_INDIGITS8_WC: C2RustUnnamed_15 = 39;
pub const _NL_CTYPE_INDIGITS7_WC: C2RustUnnamed_15 = 38;
pub const _NL_CTYPE_INDIGITS6_WC: C2RustUnnamed_15 = 37;
pub const _NL_CTYPE_INDIGITS5_WC: C2RustUnnamed_15 = 36;
pub const _NL_CTYPE_INDIGITS4_WC: C2RustUnnamed_15 = 35;
pub const _NL_CTYPE_INDIGITS3_WC: C2RustUnnamed_15 = 34;
pub const _NL_CTYPE_INDIGITS2_WC: C2RustUnnamed_15 = 33;
pub const _NL_CTYPE_INDIGITS1_WC: C2RustUnnamed_15 = 32;
pub const _NL_CTYPE_INDIGITS0_WC: C2RustUnnamed_15 = 31;
pub const _NL_CTYPE_INDIGITS_WC_LEN: C2RustUnnamed_15 = 30;
pub const _NL_CTYPE_INDIGITS9_MB: C2RustUnnamed_15 = 29;
pub const _NL_CTYPE_INDIGITS8_MB: C2RustUnnamed_15 = 28;
pub const _NL_CTYPE_INDIGITS7_MB: C2RustUnnamed_15 = 27;
pub const _NL_CTYPE_INDIGITS6_MB: C2RustUnnamed_15 = 26;
pub const _NL_CTYPE_INDIGITS5_MB: C2RustUnnamed_15 = 25;
pub const _NL_CTYPE_INDIGITS4_MB: C2RustUnnamed_15 = 24;
pub const _NL_CTYPE_INDIGITS3_MB: C2RustUnnamed_15 = 23;
pub const _NL_CTYPE_INDIGITS2_MB: C2RustUnnamed_15 = 22;
pub const _NL_CTYPE_INDIGITS1_MB: C2RustUnnamed_15 = 21;
pub const _NL_CTYPE_INDIGITS0_MB: C2RustUnnamed_15 = 20;
pub const _NL_CTYPE_INDIGITS_MB_LEN: C2RustUnnamed_15 = 19;
pub const _NL_CTYPE_MAP_OFFSET: C2RustUnnamed_15 = 18;
pub const _NL_CTYPE_CLASS_OFFSET: C2RustUnnamed_15 = 17;
pub const _NL_CTYPE_TOLOWER32: C2RustUnnamed_15 = 16;
pub const _NL_CTYPE_TOUPPER32: C2RustUnnamed_15 = 15;
pub const _NL_CTYPE_CODESET_NAME: C2RustUnnamed_15 = 14;
pub const _NL_CTYPE_MB_CUR_MAX: C2RustUnnamed_15 = 13;
pub const _NL_CTYPE_WIDTH: C2RustUnnamed_15 = 12;
pub const _NL_CTYPE_MAP_NAMES: C2RustUnnamed_15 = 11;
pub const _NL_CTYPE_CLASS_NAMES: C2RustUnnamed_15 = 10;
pub const _NL_CTYPE_GAP6: C2RustUnnamed_15 = 9;
pub const _NL_CTYPE_GAP5: C2RustUnnamed_15 = 8;
pub const _NL_CTYPE_GAP4: C2RustUnnamed_15 = 7;
pub const _NL_CTYPE_GAP3: C2RustUnnamed_15 = 6;
pub const _NL_CTYPE_CLASS32: C2RustUnnamed_15 = 5;
pub const _NL_CTYPE_GAP2: C2RustUnnamed_15 = 4;
pub const _NL_CTYPE_TOLOWER: C2RustUnnamed_15 = 3;
pub const _NL_CTYPE_GAP1: C2RustUnnamed_15 = 2;
pub const _NL_CTYPE_TOUPPER: C2RustUnnamed_15 = 1;
pub const _NL_CTYPE_CLASS: C2RustUnnamed_15 = 0;
pub const _NL_NUM_LC_COLLATE: C2RustUnnamed_15 = 196627;
pub const _NL_COLLATE_CODESET: C2RustUnnamed_15 = 196626;
pub const _NL_COLLATE_COLLSEQWC: C2RustUnnamed_15 = 196625;
pub const _NL_COLLATE_COLLSEQMB: C2RustUnnamed_15 = 196624;
pub const _NL_COLLATE_SYMB_EXTRAMB: C2RustUnnamed_15 = 196623;
pub const _NL_COLLATE_SYMB_TABLEMB: C2RustUnnamed_15 = 196622;
pub const _NL_COLLATE_SYMB_HASH_SIZEMB: C2RustUnnamed_15 = 196621;
pub const _NL_COLLATE_INDIRECTWC: C2RustUnnamed_15 = 196620;
pub const _NL_COLLATE_EXTRAWC: C2RustUnnamed_15 = 196619;
pub const _NL_COLLATE_WEIGHTWC: C2RustUnnamed_15 = 196618;
pub const _NL_COLLATE_TABLEWC: C2RustUnnamed_15 = 196617;
pub const _NL_COLLATE_GAP3: C2RustUnnamed_15 = 196616;
pub const _NL_COLLATE_GAP2: C2RustUnnamed_15 = 196615;
pub const _NL_COLLATE_GAP1: C2RustUnnamed_15 = 196614;
pub const _NL_COLLATE_INDIRECTMB: C2RustUnnamed_15 = 196613;
pub const _NL_COLLATE_EXTRAMB: C2RustUnnamed_15 = 196612;
pub const _NL_COLLATE_WEIGHTMB: C2RustUnnamed_15 = 196611;
pub const _NL_COLLATE_TABLEMB: C2RustUnnamed_15 = 196610;
pub const _NL_COLLATE_RULESETS: C2RustUnnamed_15 = 196609;
pub const _NL_COLLATE_NRULES: C2RustUnnamed_15 = 196608;
pub const _NL_NUM_LC_TIME: C2RustUnnamed_15 = 131231;
pub const _NL_WABALTMON_12: C2RustUnnamed_15 = 131230;
pub const _NL_WABALTMON_11: C2RustUnnamed_15 = 131229;
pub const _NL_WABALTMON_10: C2RustUnnamed_15 = 131228;
pub const _NL_WABALTMON_9: C2RustUnnamed_15 = 131227;
pub const _NL_WABALTMON_8: C2RustUnnamed_15 = 131226;
pub const _NL_WABALTMON_7: C2RustUnnamed_15 = 131225;
pub const _NL_WABALTMON_6: C2RustUnnamed_15 = 131224;
pub const _NL_WABALTMON_5: C2RustUnnamed_15 = 131223;
pub const _NL_WABALTMON_4: C2RustUnnamed_15 = 131222;
pub const _NL_WABALTMON_3: C2RustUnnamed_15 = 131221;
pub const _NL_WABALTMON_2: C2RustUnnamed_15 = 131220;
pub const _NL_WABALTMON_1: C2RustUnnamed_15 = 131219;
pub const _NL_ABALTMON_12: C2RustUnnamed_15 = 131218;
pub const _NL_ABALTMON_11: C2RustUnnamed_15 = 131217;
pub const _NL_ABALTMON_10: C2RustUnnamed_15 = 131216;
pub const _NL_ABALTMON_9: C2RustUnnamed_15 = 131215;
pub const _NL_ABALTMON_8: C2RustUnnamed_15 = 131214;
pub const _NL_ABALTMON_7: C2RustUnnamed_15 = 131213;
pub const _NL_ABALTMON_6: C2RustUnnamed_15 = 131212;
pub const _NL_ABALTMON_5: C2RustUnnamed_15 = 131211;
pub const _NL_ABALTMON_4: C2RustUnnamed_15 = 131210;
pub const _NL_ABALTMON_3: C2RustUnnamed_15 = 131209;
pub const _NL_ABALTMON_2: C2RustUnnamed_15 = 131208;
pub const _NL_ABALTMON_1: C2RustUnnamed_15 = 131207;
pub const _NL_WALTMON_12: C2RustUnnamed_15 = 131206;
pub const _NL_WALTMON_11: C2RustUnnamed_15 = 131205;
pub const _NL_WALTMON_10: C2RustUnnamed_15 = 131204;
pub const _NL_WALTMON_9: C2RustUnnamed_15 = 131203;
pub const _NL_WALTMON_8: C2RustUnnamed_15 = 131202;
pub const _NL_WALTMON_7: C2RustUnnamed_15 = 131201;
pub const _NL_WALTMON_6: C2RustUnnamed_15 = 131200;
pub const _NL_WALTMON_5: C2RustUnnamed_15 = 131199;
pub const _NL_WALTMON_4: C2RustUnnamed_15 = 131198;
pub const _NL_WALTMON_3: C2RustUnnamed_15 = 131197;
pub const _NL_WALTMON_2: C2RustUnnamed_15 = 131196;
pub const _NL_WALTMON_1: C2RustUnnamed_15 = 131195;
pub const __ALTMON_12: C2RustUnnamed_15 = 131194;
pub const __ALTMON_11: C2RustUnnamed_15 = 131193;
pub const __ALTMON_10: C2RustUnnamed_15 = 131192;
pub const __ALTMON_9: C2RustUnnamed_15 = 131191;
pub const __ALTMON_8: C2RustUnnamed_15 = 131190;
pub const __ALTMON_7: C2RustUnnamed_15 = 131189;
pub const __ALTMON_6: C2RustUnnamed_15 = 131188;
pub const __ALTMON_5: C2RustUnnamed_15 = 131187;
pub const __ALTMON_4: C2RustUnnamed_15 = 131186;
pub const __ALTMON_3: C2RustUnnamed_15 = 131185;
pub const __ALTMON_2: C2RustUnnamed_15 = 131184;
pub const __ALTMON_1: C2RustUnnamed_15 = 131183;
pub const _NL_TIME_CODESET: C2RustUnnamed_15 = 131182;
pub const _NL_W_DATE_FMT: C2RustUnnamed_15 = 131181;
pub const _DATE_FMT: C2RustUnnamed_15 = 131180;
pub const _NL_TIME_TIMEZONE: C2RustUnnamed_15 = 131179;
pub const _NL_TIME_CAL_DIRECTION: C2RustUnnamed_15 = 131178;
pub const _NL_TIME_FIRST_WORKDAY: C2RustUnnamed_15 = 131177;
pub const _NL_TIME_FIRST_WEEKDAY: C2RustUnnamed_15 = 131176;
pub const _NL_TIME_WEEK_1STWEEK: C2RustUnnamed_15 = 131175;
pub const _NL_TIME_WEEK_1STDAY: C2RustUnnamed_15 = 131174;
pub const _NL_TIME_WEEK_NDAYS: C2RustUnnamed_15 = 131173;
pub const _NL_WERA_T_FMT: C2RustUnnamed_15 = 131172;
pub const _NL_WERA_D_T_FMT: C2RustUnnamed_15 = 131171;
pub const _NL_WALT_DIGITS: C2RustUnnamed_15 = 131170;
pub const _NL_WERA_D_FMT: C2RustUnnamed_15 = 131169;
pub const _NL_WERA_YEAR: C2RustUnnamed_15 = 131168;
pub const _NL_WT_FMT_AMPM: C2RustUnnamed_15 = 131167;
pub const _NL_WT_FMT: C2RustUnnamed_15 = 131166;
pub const _NL_WD_FMT: C2RustUnnamed_15 = 131165;
pub const _NL_WD_T_FMT: C2RustUnnamed_15 = 131164;
pub const _NL_WPM_STR: C2RustUnnamed_15 = 131163;
pub const _NL_WAM_STR: C2RustUnnamed_15 = 131162;
pub const _NL_WMON_12: C2RustUnnamed_15 = 131161;
pub const _NL_WMON_11: C2RustUnnamed_15 = 131160;
pub const _NL_WMON_10: C2RustUnnamed_15 = 131159;
pub const _NL_WMON_9: C2RustUnnamed_15 = 131158;
pub const _NL_WMON_8: C2RustUnnamed_15 = 131157;
pub const _NL_WMON_7: C2RustUnnamed_15 = 131156;
pub const _NL_WMON_6: C2RustUnnamed_15 = 131155;
pub const _NL_WMON_5: C2RustUnnamed_15 = 131154;
pub const _NL_WMON_4: C2RustUnnamed_15 = 131153;
pub const _NL_WMON_3: C2RustUnnamed_15 = 131152;
pub const _NL_WMON_2: C2RustUnnamed_15 = 131151;
pub const _NL_WMON_1: C2RustUnnamed_15 = 131150;
pub const _NL_WABMON_12: C2RustUnnamed_15 = 131149;
pub const _NL_WABMON_11: C2RustUnnamed_15 = 131148;
pub const _NL_WABMON_10: C2RustUnnamed_15 = 131147;
pub const _NL_WABMON_9: C2RustUnnamed_15 = 131146;
pub const _NL_WABMON_8: C2RustUnnamed_15 = 131145;
pub const _NL_WABMON_7: C2RustUnnamed_15 = 131144;
pub const _NL_WABMON_6: C2RustUnnamed_15 = 131143;
pub const _NL_WABMON_5: C2RustUnnamed_15 = 131142;
pub const _NL_WABMON_4: C2RustUnnamed_15 = 131141;
pub const _NL_WABMON_3: C2RustUnnamed_15 = 131140;
pub const _NL_WABMON_2: C2RustUnnamed_15 = 131139;
pub const _NL_WABMON_1: C2RustUnnamed_15 = 131138;
pub const _NL_WDAY_7: C2RustUnnamed_15 = 131137;
pub const _NL_WDAY_6: C2RustUnnamed_15 = 131136;
pub const _NL_WDAY_5: C2RustUnnamed_15 = 131135;
pub const _NL_WDAY_4: C2RustUnnamed_15 = 131134;
pub const _NL_WDAY_3: C2RustUnnamed_15 = 131133;
pub const _NL_WDAY_2: C2RustUnnamed_15 = 131132;
pub const _NL_WDAY_1: C2RustUnnamed_15 = 131131;
pub const _NL_WABDAY_7: C2RustUnnamed_15 = 131130;
pub const _NL_WABDAY_6: C2RustUnnamed_15 = 131129;
pub const _NL_WABDAY_5: C2RustUnnamed_15 = 131128;
pub const _NL_WABDAY_4: C2RustUnnamed_15 = 131127;
pub const _NL_WABDAY_3: C2RustUnnamed_15 = 131126;
pub const _NL_WABDAY_2: C2RustUnnamed_15 = 131125;
pub const _NL_WABDAY_1: C2RustUnnamed_15 = 131124;
pub const _NL_TIME_ERA_ENTRIES: C2RustUnnamed_15 = 131123;
pub const _NL_TIME_ERA_NUM_ENTRIES: C2RustUnnamed_15 = 131122;
pub const ERA_T_FMT: C2RustUnnamed_15 = 131121;
pub const ERA_D_T_FMT: C2RustUnnamed_15 = 131120;
pub const ALT_DIGITS: C2RustUnnamed_15 = 131119;
pub const ERA_D_FMT: C2RustUnnamed_15 = 131118;
pub const __ERA_YEAR: C2RustUnnamed_15 = 131117;
pub const ERA: C2RustUnnamed_15 = 131116;
pub const T_FMT_AMPM: C2RustUnnamed_15 = 131115;
pub const T_FMT: C2RustUnnamed_15 = 131114;
pub const D_FMT: C2RustUnnamed_15 = 131113;
pub const D_T_FMT: C2RustUnnamed_15 = 131112;
pub const PM_STR: C2RustUnnamed_15 = 131111;
pub const AM_STR: C2RustUnnamed_15 = 131110;
pub const MON_12: C2RustUnnamed_15 = 131109;
pub const MON_11: C2RustUnnamed_15 = 131108;
pub const MON_10: C2RustUnnamed_15 = 131107;
pub const MON_9: C2RustUnnamed_15 = 131106;
pub const MON_8: C2RustUnnamed_15 = 131105;
pub const MON_7: C2RustUnnamed_15 = 131104;
pub const MON_6: C2RustUnnamed_15 = 131103;
pub const MON_5: C2RustUnnamed_15 = 131102;
pub const MON_4: C2RustUnnamed_15 = 131101;
pub const MON_3: C2RustUnnamed_15 = 131100;
pub const MON_2: C2RustUnnamed_15 = 131099;
pub const MON_1: C2RustUnnamed_15 = 131098;
pub const ABMON_12: C2RustUnnamed_15 = 131097;
pub const ABMON_11: C2RustUnnamed_15 = 131096;
pub const ABMON_10: C2RustUnnamed_15 = 131095;
pub const ABMON_9: C2RustUnnamed_15 = 131094;
pub const ABMON_8: C2RustUnnamed_15 = 131093;
pub const ABMON_7: C2RustUnnamed_15 = 131092;
pub const ABMON_6: C2RustUnnamed_15 = 131091;
pub const ABMON_5: C2RustUnnamed_15 = 131090;
pub const ABMON_4: C2RustUnnamed_15 = 131089;
pub const ABMON_3: C2RustUnnamed_15 = 131088;
pub const ABMON_2: C2RustUnnamed_15 = 131087;
pub const ABMON_1: C2RustUnnamed_15 = 131086;
pub const DAY_7: C2RustUnnamed_15 = 131085;
pub const DAY_6: C2RustUnnamed_15 = 131084;
pub const DAY_5: C2RustUnnamed_15 = 131083;
pub const DAY_4: C2RustUnnamed_15 = 131082;
pub const DAY_3: C2RustUnnamed_15 = 131081;
pub const DAY_2: C2RustUnnamed_15 = 131080;
pub const DAY_1: C2RustUnnamed_15 = 131079;
pub const ABDAY_7: C2RustUnnamed_15 = 131078;
pub const ABDAY_6: C2RustUnnamed_15 = 131077;
pub const ABDAY_5: C2RustUnnamed_15 = 131076;
pub const ABDAY_4: C2RustUnnamed_15 = 131075;
pub const ABDAY_3: C2RustUnnamed_15 = 131074;
pub const ABDAY_2: C2RustUnnamed_15 = 131073;
pub const ABDAY_1: C2RustUnnamed_15 = 131072;
#[inline]
unsafe extern "C" fn tolower(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if __c >= -(128 as ::core::ffi::c_int) && __c < 256 as ::core::ffi::c_int {
        *(*__ctype_tolower_loc()).offset(__c as isize) as ::core::ffi::c_int
    } else {
        __c
    };
}
pub const INT64_MIN: ::core::ffi::c_long = -(9223372036854775807 as ::core::ffi::c_long)
    - 1 as ::core::ffi::c_long;
pub const INT64_MAX: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
pub const ZEND_LONG_MAX: ::core::ffi::c_long = INT64_MAX;
pub const ZEND_LONG_MIN: ::core::ffi::c_long = INT64_MIN;
pub const MAX_LENGTH_OF_LONG: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const LONG_MIN_DIGITS: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<
        [u8; 20],
        [::core::ffi::c_char; 20],
    >(*b"9223372036854775808\0")
};
static mut long_min_digits: [::core::ffi::c_char; 20] = LONG_MIN_DIGITS;
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1;
pub const IS_FALSE: ::core::ffi::c_int = 2;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const IS_DOUBLE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
pub const _IS_BOOL: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
pub const _IS_NUMBER: ::core::ffi::c_int = 19 as ::core::ffi::c_int;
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
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_PROTECTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 5 as ::core::ffi::c_int;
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
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
pub const IS_STR_VALID_UTF8: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 9 as ::core::ffi::c_int;
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_OBJ_LAZY_UNINITIALIZED: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 31 as ::core::ffi::c_int;
pub const IS_OBJ_LAZY_PROXY: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 30 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_gc_try_addref(mut p: *mut zend_refcounted_h) {
    if (*p).u.type_info & GC_IMMUTABLE as uint32_t == 0 {
        (*p).refcount = (*p).refcount.wrapping_add(1);
    }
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
#[inline(always)]
unsafe extern "C" fn zval_refcount_p(mut pz: *const zval) -> uint32_t {
    return zend_gc_refcount(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_ACC_INTERFACE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_object_is_lazy_proxy(mut obj: *const zend_object) -> bool {
    return (*obj).extra_flags & IS_OBJ_LAZY_PROXY as uint32_t != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_lazy_object_initialized(mut obj: *const zend_object) -> bool {
    return (*obj).extra_flags & IS_OBJ_LAZY_UNINITIALIZED as uint32_t == 0;
}
pub const ZEND_ADD: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_SUB: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZSTR_COPYABLE_CONCAT_PROPERTIES: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 9 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_string_forget_hash_val(mut s: *mut zend_string) {
    (*s).h = 0 as zend_ulong;
    (*s).gc.u.type_info
        &= !(((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
            as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_string_addref(mut s: *mut zend_string) -> uint32_t {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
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
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
}
#[inline(always)]
unsafe extern "C" fn zend_string_fextend(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            ret = (if persistent as ::core::ffi::c_int != 0 {
                _safe_realloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else if fallible as ::core::ffi::c_int != 0 {
                _safe_ferealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                _safe_erealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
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
            }) != 0 && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*s).len.wrapping_add(1 as size_t),
    );
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_extend(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_fextend(s, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_free(mut s: *mut zend_string) {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        if zval_gc_flags((*s).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
        {
            free(s as *mut ::core::ffi::c_void);
        } else {
            _efree(s as *mut ::core::ffi::c_void);
        };
    }
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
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
unsafe extern "C" fn zend_string_equal_content(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return (*s1).len == (*s2).len
        && zend_string_equal_val(s1, s2) as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return s1 == s2 || zend_string_equal_content(s1, s2) as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_array_release(mut array: *mut zend_array) {
    if zval_gc_flags((*array).gc.u.type_info) & IS_ARRAY_IMMUTABLE as uint32_t == 0 {
        if zend_gc_delref(&raw mut (*array).gc) == 0 as uint32_t {
            zend_array_destroy(array as *mut HashTable);
        }
    }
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
            | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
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
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as uint32_t) == 0 as uint32_t)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        gc_possible_root(ref_0);
    }
}
#[inline(always)]
unsafe extern "C" fn gc_check_possible_root_no_ref(mut ref_0: *mut zend_refcounted) {
    if ((*ref_0).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as uint32_t) == 0 as uint32_t)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        gc_possible_root(ref_0);
    }
}
pub const BLOCKCONV_STRIDE: usize = ::core::mem::size_of::<__m128i>();
#[no_mangle]
pub static mut zend_tolower_map: [::core::ffi::c_uchar; 256] = [
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x13 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x15 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x17 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x19 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x21 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x23 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x26 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x27 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x91 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x92 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x93 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x95 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x98 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xae as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xbe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xca as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xda as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xdb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xdc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xdd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xde as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xdf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xeb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xec as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xed as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xee as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xef as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xfa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xfb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xfc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xfd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xfe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
];
#[no_mangle]
pub static mut zend_toupper_map: [::core::ffi::c_uchar; 256] = [
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x13 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x15 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x17 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x19 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x21 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x23 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x26 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x27 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x41 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x58 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x41 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x58 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x91 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x92 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x93 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x95 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x98 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xae as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xbe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xca as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xda as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xdb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xdc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xdd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xde as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xdf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xeb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xec as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xed as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xee as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xef as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xfa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xfb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xfc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xfd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xfe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
];
unsafe extern "C" fn zend_atol_internal(
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
) -> zend_long {
    if str_len == 0 {
        str_len = strlen(str);
    }
    let mut retval: zend_ulong = strtoll(
        str,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        0 as ::core::ffi::c_int,
    ) as zend_ulong;
    if str_len > 0 as size_t {
        let mut current_block_7: u64;
        match *str.offset(str_len.wrapping_sub(1 as size_t) as isize)
            as ::core::ffi::c_int
        {
            103 | 71 => {
                retval = retval.wrapping_mul(1024 as zend_ulong);
                current_block_7 = 8892795761897855938;
            }
            109 | 77 => {
                current_block_7 = 8892795761897855938;
            }
            107 | 75 => {
                current_block_7 = 11695505307538401320;
            }
            _ => {
                current_block_7 = 3640593987805443782;
            }
        }
        match current_block_7 {
            8892795761897855938 => {
                retval = retval.wrapping_mul(1024 as zend_ulong);
                current_block_7 = 11695505307538401320;
            }
            _ => {}
        }
        match current_block_7 {
            11695505307538401320 => {
                retval = retval.wrapping_mul(1024 as zend_ulong);
            }
            _ => {}
        }
    }
    return retval as zend_long;
}
#[no_mangle]
pub unsafe extern "C" fn zend_atol(
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
) -> zend_long {
    return zend_atol_internal(str, str_len);
}
#[no_mangle]
pub unsafe extern "C" fn zend_atoi(
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
) -> ::core::ffi::c_int {
    return zend_atol_internal(str, str_len) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn convert_scalar_to_number(mut op: *mut zval) {
    loop {
        match zval_get_type(op) as ::core::ffi::c_int {
            IS_REFERENCE => {
                zend_unwrap_reference(op as *mut zval);
            }
            IS_STRING => {
                let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                str = (*op).value.str_0 as *mut zend_string;
                (*op).u1.type_info = is_numeric_string(
                    &raw mut (*str).val as *mut ::core::ffi::c_char,
                    (*str).len,
                    &raw mut (*op).value.lval,
                    &raw mut (*op).value.dval,
                    1 as ::core::ffi::c_int != 0,
                ) as uint32_t;
                if (*op).u1.type_info == 0 as uint32_t {
                    let mut __z: *mut zval = op;
                    (*__z).value.lval = 0 as zend_long;
                    (*__z).u1.type_info = IS_LONG as uint32_t;
                }
                zend_string_release_ex(
                    str as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                break;
            }
            IS_NULL | IS_FALSE => {
                let mut __z_0: *mut zval = op;
                (*__z_0).value.lval = 0 as zend_long;
                (*__z_0).u1.type_info = IS_LONG as uint32_t;
                break;
            }
            IS_TRUE => {
                let mut __z_1: *mut zval = op;
                (*__z_1).value.lval = 1 as zend_long;
                (*__z_1).u1.type_info = IS_LONG as uint32_t;
                break;
            }
            IS_RESOURCE => {
                let mut l: zend_long = (*(*op).value.res).handle;
                zval_ptr_dtor(op as *mut zval);
                let mut __z_2: *mut zval = op;
                (*__z_2).value.lval = l;
                (*__z_2).u1.type_info = IS_LONG as uint32_t;
                break;
            }
            IS_OBJECT => {
                let mut dst: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                dst.u1.type_info = IS_UNDEF as uint32_t;
                if (*(*(*op).value.obj).handlers)
                    .cast_object
                    .expect(
                        "non-null function pointer",
                    )(
                    (*op).value.obj as *mut zend_object,
                    &raw mut dst,
                    19 as ::core::ffi::c_int,
                ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
                {
                    zend_error(
                        E_WARNING,
                        b"Object of class %s could not be converted to %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*(*(*(*op).value.obj).ce).name).val
                            as *mut ::core::ffi::c_char,
                        zend_get_type_by_const(19 as ::core::ffi::c_int),
                    );
                }
                zval_ptr_dtor(op as *mut zval);
                if zval_get_type(&raw mut dst) as ::core::ffi::c_int == IS_LONG
                    || zval_get_type(&raw mut dst) as ::core::ffi::c_int == IS_DOUBLE
                {
                    let mut _z1: *mut zval = op;
                    let mut _z2: *const zval = &raw mut dst;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                } else {
                    let mut __z_3: *mut zval = op;
                    (*__z_3).value.lval = 1 as zend_long;
                    (*__z_3).u1.type_info = IS_LONG as uint32_t;
                }
                break;
            }
            _ => {
                break;
            }
        }
    };
}
#[inline(never)]
unsafe extern "C" fn _zendi_convert_scalar_to_number_silent(
    mut op: *mut zval,
    mut holder: *mut zval,
) -> *mut zval {
    match zval_get_type(op) as ::core::ffi::c_int {
        IS_NULL | IS_FALSE => {
            let mut __z: *mut zval = holder;
            (*__z).value.lval = 0 as zend_long;
            (*__z).u1.type_info = IS_LONG as uint32_t;
            return holder;
        }
        IS_TRUE => {
            let mut __z_0: *mut zval = holder;
            (*__z_0).value.lval = 1 as zend_long;
            (*__z_0).u1.type_info = IS_LONG as uint32_t;
            return holder;
        }
        IS_STRING => {
            (*holder).u1.type_info = is_numeric_string(
                &raw mut (*(*op).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*op).value.str_0).len,
                &raw mut (*holder).value.lval,
                &raw mut (*holder).value.dval,
                1 as ::core::ffi::c_int != 0,
            ) as uint32_t;
            if (*holder).u1.type_info == 0 as uint32_t {
                let mut __z_1: *mut zval = holder;
                (*__z_1).value.lval = 0 as zend_long;
                (*__z_1).u1.type_info = IS_LONG as uint32_t;
            }
            return holder;
        }
        IS_RESOURCE => {
            let mut __z_2: *mut zval = holder;
            (*__z_2).value.lval = (*(*op).value.res).handle;
            (*__z_2).u1.type_info = IS_LONG as uint32_t;
            return holder;
        }
        IS_OBJECT => {
            (*holder).u1.type_info = IS_UNDEF as uint32_t;
            if (*(*(*op).value.obj).handlers)
                .cast_object
                .expect(
                    "non-null function pointer",
                )(
                (*op).value.obj as *mut zend_object,
                holder as *mut zval,
                19 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
            {
                zend_error(
                    E_WARNING,
                    b"Object of class %s could not be converted to %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*(*(*op).value.obj).ce).name).val
                        as *mut ::core::ffi::c_char,
                    zend_get_type_by_const(19 as ::core::ffi::c_int),
                );
            }
            if !executor_globals.exception.is_null() as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
                || (zval_get_type(holder) as ::core::ffi::c_int
                    != 4 as ::core::ffi::c_int
                    && zval_get_type(holder) as ::core::ffi::c_int
                        != 5 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut __z_3: *mut zval = holder;
                (*__z_3).value.lval = 1 as zend_long;
                (*__z_3).u1.type_info = IS_LONG as uint32_t;
            }
            return holder;
        }
        IS_LONG | IS_DOUBLE | _ => return op,
    };
}
#[inline(never)]
unsafe extern "C" fn _zendi_try_convert_scalar_to_number(
    mut op: *mut zval,
    mut holder: *mut zval,
) -> zend_result {
    match zval_get_type(op) as ::core::ffi::c_int {
        IS_NULL | IS_FALSE => {
            let mut __z: *mut zval = holder;
            (*__z).value.lval = 0 as zend_long;
            (*__z).u1.type_info = IS_LONG as uint32_t;
            return SUCCESS;
        }
        IS_TRUE => {
            let mut __z_0: *mut zval = holder;
            (*__z_0).value.lval = 1 as zend_long;
            (*__z_0).u1.type_info = IS_LONG as uint32_t;
            return SUCCESS;
        }
        IS_STRING => {
            let mut trailing_data: bool = false_0 != 0;
            (*holder).u1.type_info = is_numeric_string_ex(
                &raw mut (*(*op).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*op).value.str_0).len,
                &raw mut (*holder).value.lval,
                &raw mut (*holder).value.dval,
                true_0 != 0,
                ::core::ptr::null_mut::<::core::ffi::c_int>(),
                &raw mut trailing_data,
            ) as uint32_t;
            if 0 as uint32_t == (*holder).u1.type_info {
                return FAILURE;
            }
            if trailing_data as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                zend_error(
                    E_WARNING,
                    b"A non-numeric value encountered\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                if !executor_globals.exception.is_null() as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
            }
            return SUCCESS;
        }
        IS_OBJECT => {
            if (*(*(*op).value.obj).handlers)
                .cast_object
                .expect(
                    "non-null function pointer",
                )((*op).value.obj as *mut zend_object, holder as *mut zval, _IS_NUMBER)
                as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
                || !executor_globals.exception.is_null()
            {
                return FAILURE;
            }
            return SUCCESS;
        }
        IS_RESOURCE | IS_ARRAY => return FAILURE,
        _ => {
            unreachable!();
        }
    };
}
#[inline(always)]
unsafe extern "C" fn zendi_try_convert_scalar_to_number(
    mut op: *mut zval,
    mut holder: *mut zval,
) -> zend_result {
    if zval_get_type(op) as ::core::ffi::c_int == IS_LONG
        || zval_get_type(op) as ::core::ffi::c_int == IS_DOUBLE
    {
        let mut _z1: *mut zval = holder;
        let mut _z2: *const zval = op;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        return SUCCESS;
    } else {
        return _zendi_try_convert_scalar_to_number(op, holder)
    };
}
#[inline(never)]
unsafe extern "C" fn zendi_try_get_long(
    mut op: *const zval,
    mut failed: *mut bool,
) -> zend_long {
    *failed = 0 as ::core::ffi::c_int != 0;
    loop {
        match zval_get_type(op) as ::core::ffi::c_int {
            IS_NULL | IS_FALSE => return 0 as zend_long,
            IS_TRUE => return 1 as zend_long,
            IS_DOUBLE => {
                let mut dval: ::core::ffi::c_double = (*op).value.dval;
                let mut lval: zend_long = zend_dval_to_lval_safe(dval);
                if !executor_globals.exception.is_null() as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    *failed = 1 as ::core::ffi::c_int != 0;
                }
                return lval;
            }
            IS_STRING => {
                let mut type_0: uint8_t = 0;
                let mut lval_0: zend_long = 0;
                let mut dval_0: ::core::ffi::c_double = 0.;
                let mut trailing_data: bool = false_0 != 0;
                let mut op_str: *mut zend_string = ::core::ptr::null_mut::<
                    zend_string,
                >();
                type_0 = is_numeric_string_ex(
                    &raw mut (*(*op).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*op).value.str_0).len,
                    &raw mut lval_0,
                    &raw mut dval_0,
                    true_0 != 0,
                    ::core::ptr::null_mut::<::core::ffi::c_int>(),
                    &raw mut trailing_data,
                );
                if type_0 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                    *failed = 1 as ::core::ffi::c_int != 0;
                    return 0 as zend_long;
                }
                if trailing_data as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    if type_0 as ::core::ffi::c_int != IS_LONG {
                        op_str = zend_string_copy((*op).value.str_0 as *mut zend_string)
                            as *mut zend_string;
                    }
                    zend_error(
                        E_WARNING,
                        b"A non-numeric value encountered\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    if !executor_globals.exception.is_null() as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        *failed = 1 as ::core::ffi::c_int != 0;
                        zend_tmp_string_release(op_str);
                        return 0 as zend_long;
                    }
                }
                if (type_0 as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    return lval_0
                } else {
                    if op_str.is_null() {
                        op_str = zend_string_copy((*op).value.str_0 as *mut zend_string)
                            as *mut zend_string;
                    }
                    lval_0 = zend_dval_to_lval_cap(dval_0, op_str);
                    if !zend_is_long_compatible(dval_0, lval_0) {
                        zend_incompatible_string_to_long_error(op_str);
                        if !executor_globals.exception.is_null() as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            *failed = 1 as ::core::ffi::c_int != 0;
                        }
                    }
                    zend_string_release(op_str as *mut zend_string);
                    return lval_0;
                }
            }
            IS_OBJECT => {
                let mut dst: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                if (*(*(*op).value.obj).handlers)
                    .cast_object
                    .expect(
                        "non-null function pointer",
                    )((*op).value.obj as *mut zend_object, &raw mut dst, IS_LONG)
                    as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
                    || !executor_globals.exception.is_null()
                {
                    *failed = 1 as ::core::ffi::c_int != 0;
                    return 0 as zend_long;
                }
                return dst.value.lval;
            }
            IS_RESOURCE | IS_ARRAY => {
                *failed = 1 as ::core::ffi::c_int != 0;
                return 0 as zend_long;
            }
            IS_REFERENCE => {
                op = &raw mut (*(*op).value.ref_0).val;
                if !(zval_get_type(op) as ::core::ffi::c_int == IS_LONG) {
                    continue;
                }
                return (*op).value.lval;
            }
            _ => {
                unreachable!();
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zval_try_get_long(
    mut op: *const zval,
    mut failed: *mut bool,
) -> zend_long {
    if (zval_get_type(op) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *failed = false_0 != 0;
        return (*op).value.lval;
    }
    return zendi_try_get_long(op, failed);
}
#[no_mangle]
pub unsafe extern "C" fn convert_to_long(mut op: *mut zval) {
    let mut tmp: zend_long = 0;
    loop {
        match zval_get_type(op) as ::core::ffi::c_int {
            IS_NULL | IS_FALSE => {
                let mut __z: *mut zval = op;
                (*__z).value.lval = 0 as zend_long;
                (*__z).u1.type_info = IS_LONG as uint32_t;
                break;
            }
            IS_TRUE => {
                let mut __z_0: *mut zval = op;
                (*__z_0).value.lval = 1 as zend_long;
                (*__z_0).u1.type_info = IS_LONG as uint32_t;
                break;
            }
            IS_RESOURCE => {
                tmp = (*(*op).value.res).handle;
                zval_ptr_dtor(op as *mut zval);
                let mut __z_1: *mut zval = op;
                (*__z_1).value.lval = tmp;
                (*__z_1).u1.type_info = IS_LONG as uint32_t;
                break;
            }
            IS_LONG => {
                break;
            }
            IS_DOUBLE => {
                let mut new_value: zend_long = zend_dval_to_lval((*op).value.dval);
                zval_ptr_dtor(op as *mut zval);
                let mut __z_2: *mut zval = op;
                (*__z_2).value.lval = new_value;
                (*__z_2).u1.type_info = IS_LONG as uint32_t;
                break;
            }
            IS_STRING => {
                let mut str: *mut zend_string = (*op).value.str_0 as *mut zend_string;
                let mut __z_3: *mut zval = op;
                (*__z_3).value.lval = zval_get_long(op);
                (*__z_3).u1.type_info = IS_LONG as uint32_t;
                zend_string_release_ex(
                    str as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                break;
            }
            IS_ARRAY => {
                tmp = (if zend_hash_num_elements((*op).value.arr) != 0 {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                }) as zend_long;
                zval_ptr_dtor(op as *mut zval);
                let mut __z_4: *mut zval = op;
                (*__z_4).value.lval = tmp;
                (*__z_4).u1.type_info = IS_LONG as uint32_t;
                break;
            }
            IS_OBJECT => {
                let mut dst: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                dst.u1.type_info = IS_UNDEF as uint32_t;
                if (*(*(*op).value.obj).handlers)
                    .cast_object
                    .expect(
                        "non-null function pointer",
                    )(
                    (*op).value.obj as *mut zend_object,
                    &raw mut dst,
                    4 as ::core::ffi::c_int,
                ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
                {
                    zend_error(
                        E_WARNING,
                        b"Object of class %s could not be converted to %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*(*(*(*op).value.obj).ce).name).val
                            as *mut ::core::ffi::c_char,
                        zend_get_type_by_const(4 as ::core::ffi::c_int),
                    );
                }
                zval_ptr_dtor(op as *mut zval);
                if zval_get_type(&raw mut dst) as ::core::ffi::c_int == IS_LONG {
                    let mut __z_5: *mut zval = op;
                    (*__z_5).value.lval = dst.value.lval;
                    (*__z_5).u1.type_info = IS_LONG as uint32_t;
                } else {
                    let mut __z_6: *mut zval = op;
                    (*__z_6).value.lval = 1 as zend_long;
                    (*__z_6).u1.type_info = IS_LONG as uint32_t;
                }
                return;
            }
            IS_REFERENCE => {
                zend_unwrap_reference(op as *mut zval);
            }
            _ => {
                unreachable!();
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn convert_to_double(mut op: *mut zval) {
    let mut tmp: ::core::ffi::c_double = 0.;
    loop {
        match zval_get_type(op) as ::core::ffi::c_int {
            IS_NULL | IS_FALSE => {
                let mut __z: *mut zval = op;
                (*__z).value.dval = 0.0f64;
                (*__z).u1.type_info = IS_DOUBLE as uint32_t;
                break;
            }
            IS_TRUE => {
                let mut __z_0: *mut zval = op;
                (*__z_0).value.dval = 1.0f64;
                (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
                break;
            }
            IS_RESOURCE => {
                let mut d: ::core::ffi::c_double = (*(*op).value.res).handle
                    as ::core::ffi::c_double;
                zval_ptr_dtor(op as *mut zval);
                let mut __z_1: *mut zval = op;
                (*__z_1).value.dval = d;
                (*__z_1).u1.type_info = IS_DOUBLE as uint32_t;
                break;
            }
            IS_LONG => {
                let mut __z_2: *mut zval = op;
                (*__z_2).value.dval = (*op).value.lval as ::core::ffi::c_double;
                (*__z_2).u1.type_info = IS_DOUBLE as uint32_t;
                break;
            }
            IS_DOUBLE => {
                break;
            }
            IS_STRING => {
                let mut str: *mut zend_string = (*op).value.str_0 as *mut zend_string;
                let mut __z_3: *mut zval = op;
                (*__z_3).value.dval = zend_strtod(
                    &raw mut (*str).val as *mut ::core::ffi::c_char,
                    ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
                );
                (*__z_3).u1.type_info = IS_DOUBLE as uint32_t;
                zend_string_release_ex(
                    str as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                break;
            }
            IS_ARRAY => {
                tmp = (if zend_hash_num_elements((*op).value.arr) != 0 {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                }) as ::core::ffi::c_double;
                zval_ptr_dtor(op as *mut zval);
                let mut __z_4: *mut zval = op;
                (*__z_4).value.dval = tmp;
                (*__z_4).u1.type_info = IS_DOUBLE as uint32_t;
                break;
            }
            IS_OBJECT => {
                let mut dst: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                dst.u1.type_info = IS_UNDEF as uint32_t;
                if (*(*(*op).value.obj).handlers)
                    .cast_object
                    .expect(
                        "non-null function pointer",
                    )(
                    (*op).value.obj as *mut zend_object,
                    &raw mut dst,
                    5 as ::core::ffi::c_int,
                ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
                {
                    zend_error(
                        E_WARNING,
                        b"Object of class %s could not be converted to %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*(*(*(*op).value.obj).ce).name).val
                            as *mut ::core::ffi::c_char,
                        zend_get_type_by_const(5 as ::core::ffi::c_int),
                    );
                }
                zval_ptr_dtor(op as *mut zval);
                if zval_get_type(&raw mut dst) as ::core::ffi::c_int == IS_DOUBLE {
                    let mut __z_5: *mut zval = op;
                    (*__z_5).value.dval = dst.value.dval;
                    (*__z_5).u1.type_info = IS_DOUBLE as uint32_t;
                } else {
                    let mut __z_6: *mut zval = op;
                    (*__z_6).value.dval = 1.0f64;
                    (*__z_6).u1.type_info = IS_DOUBLE as uint32_t;
                }
                break;
            }
            IS_REFERENCE => {
                zend_unwrap_reference(op as *mut zval);
            }
            _ => {
                unreachable!();
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn convert_to_null(mut op: *mut zval) {
    if (zval_get_type(op) as ::core::ffi::c_int == 5 as ::core::ffi::c_int
        && (*op).value.dval.is_nan() as i32 != 0) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_nan_coerced_to_type_warning(IS_NULL as uint8_t);
    }
    zval_ptr_dtor(op as *mut zval);
    (*op).u1.type_info = IS_NULL as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn convert_to_boolean(mut op: *mut zval) {
    let mut tmp: bool = false;
    loop {
        match zval_get_type(op) as ::core::ffi::c_int {
            IS_FALSE | IS_TRUE => {
                break;
            }
            IS_NULL => {
                (*op).u1.type_info = IS_FALSE as uint32_t;
                break;
            }
            IS_RESOURCE => {
                let mut l: zend_long = (if (*(*op).value.res).handle != 0 {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                }) as zend_long;
                zval_ptr_dtor(op as *mut zval);
                (*op).u1.type_info = (if l != 0 { IS_TRUE } else { IS_FALSE })
                    as uint32_t;
                break;
            }
            IS_LONG => {
                (*op).u1.type_info = (if if (*op).value.lval != 0 {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                } != 0
                {
                    IS_TRUE
                } else {
                    IS_FALSE
                }) as uint32_t;
                break;
            }
            IS_DOUBLE => {
                let mut new_value: bool = if (*op).value.dval != 0. {
                    true_0
                } else {
                    false_0
                } != 0;
                if ((*op).value.dval.is_nan() as i32 != 0) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_nan_coerced_to_type_warning(_IS_BOOL as uint8_t);
                    zval_ptr_dtor(op as *mut zval);
                }
                (*op).u1.type_info = (if new_value as ::core::ffi::c_int != 0 {
                    IS_TRUE
                } else {
                    IS_FALSE
                }) as uint32_t;
                break;
            }
            IS_STRING => {
                let mut str: *mut zend_string = (*op).value.str_0 as *mut zend_string;
                if (*str).len == 0 as size_t
                    || (*str).len == 1 as size_t
                        && *(&raw mut (*str).val as *mut ::core::ffi::c_char)
                            .offset(0 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int == '0' as i32
                {
                    (*op).u1.type_info = IS_FALSE as uint32_t;
                } else {
                    (*op).u1.type_info = IS_TRUE as uint32_t;
                }
                zend_string_release_ex(
                    str as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                break;
            }
            IS_ARRAY => {
                tmp = if zend_hash_num_elements((*op).value.arr) != 0 {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                } != 0;
                zval_ptr_dtor(op as *mut zval);
                (*op).u1.type_info = (if tmp as ::core::ffi::c_int != 0 {
                    IS_TRUE
                } else {
                    IS_FALSE
                }) as uint32_t;
                break;
            }
            IS_OBJECT => {
                let mut dst: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                dst.u1.type_info = IS_UNDEF as uint32_t;
                if (*(*(*op).value.obj).handlers)
                    .cast_object
                    .expect(
                        "non-null function pointer",
                    )(
                    (*op).value.obj as *mut zend_object,
                    &raw mut dst,
                    18 as ::core::ffi::c_int,
                ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
                {
                    zend_error(
                        E_WARNING,
                        b"Object of class %s could not be converted to %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*(*(*(*op).value.obj).ce).name).val
                            as *mut ::core::ffi::c_char,
                        zend_get_type_by_const(18 as ::core::ffi::c_int),
                    );
                }
                zval_ptr_dtor(op as *mut zval);
                if dst.u1.type_info == IS_FALSE as uint32_t
                    || dst.u1.type_info == IS_TRUE as uint32_t
                {
                    (*op).u1.type_info = dst.u1.type_info;
                } else {
                    (*op).u1.type_info = IS_TRUE as uint32_t;
                }
                break;
            }
            IS_REFERENCE => {
                zend_unwrap_reference(op as *mut zval);
            }
            _ => {
                unreachable!();
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn _convert_to_string(mut op: *mut zval) {
    loop {
        match zval_get_type(op) as ::core::ffi::c_int {
            IS_UNDEF | IS_NULL | IS_FALSE => {
                let mut __z: *mut zval = op;
                let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
                (*__z).value.str_0 = __s as *mut zend_string;
                (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                break;
            }
            IS_TRUE => {
                let mut _c: ::core::ffi::c_char = '1' as i32 as ::core::ffi::c_char;
                let mut __z_0: *mut zval = op;
                let mut __s_0: *mut zend_string = zend_one_char_string[_c as zend_uchar
                    as usize];
                (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                break;
            }
            IS_STRING => {
                break;
            }
            IS_RESOURCE => {
                let mut str: *mut zend_string = zend_strpprintf(
                    0 as size_t,
                    b"Resource id #%ld\0" as *const u8 as *const ::core::ffi::c_char,
                    (*(*op).value.res).handle,
                );
                zval_ptr_dtor(op as *mut zval);
                let mut __z_1: *mut zval = op;
                let mut __s_1: *mut zend_string = str;
                (*__z_1).value.str_0 = __s_1 as *mut zend_string;
                (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
                break;
            }
            IS_LONG => {
                let mut __z_2: *mut zval = op;
                let mut __s_2: *mut zend_string = zend_long_to_str((*op).value.lval);
                (*__z_2).value.str_0 = __s_2 as *mut zend_string;
                (*__z_2).u1.type_info = (if zval_gc_flags((*__s_2).gc.u.type_info)
                    & IS_STR_INTERNED as uint32_t != 0
                {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
                break;
            }
            IS_DOUBLE => {
                let mut new_value: *mut zend_string = zend_double_to_str(
                    (*op).value.dval,
                );
                zval_ptr_dtor(op as *mut zval);
                let mut __z_3: *mut zval = op;
                let mut __s_3: *mut zend_string = new_value;
                (*__z_3).value.str_0 = __s_3 as *mut zend_string;
                (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
                break;
            }
            IS_ARRAY => {
                zend_error(
                    E_WARNING,
                    b"Array to string conversion\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                zval_ptr_dtor(op as *mut zval);
                let mut __z_4: *mut zval = op;
                let mut __s_4: *mut zend_string = *zend_known_strings
                    .offset(ZEND_STR_ARRAY_CAPITALIZED as ::core::ffi::c_int as isize)
                    as *mut zend_string;
                (*__z_4).value.str_0 = __s_4 as *mut zend_string;
                (*__z_4).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                break;
            }
            IS_OBJECT => {
                let mut tmp: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                if (*(*(*op).value.obj).handlers)
                    .cast_object
                    .expect(
                        "non-null function pointer",
                    )((*op).value.obj as *mut zend_object, &raw mut tmp, IS_STRING)
                    as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
                {
                    zval_ptr_dtor(op as *mut zval);
                    let mut _z1: *mut zval = op;
                    let mut _z2: *const zval = &raw mut tmp;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    return;
                }
                if executor_globals.exception.is_null() {
                    zend_throw_error(
                        ::core::ptr::null_mut::<zend_class_entry>(),
                        b"Object of class %s could not be converted to string\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*(*(*(*op).value.obj).ce).name).val
                            as *mut ::core::ffi::c_char,
                    );
                }
                zval_ptr_dtor(op as *mut zval);
                let mut __z_5: *mut zval = op;
                let mut __s_5: *mut zend_string = zend_empty_string as *mut zend_string;
                (*__z_5).value.str_0 = __s_5 as *mut zend_string;
                (*__z_5).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                break;
            }
            IS_REFERENCE => {
                zend_unwrap_reference(op as *mut zval);
            }
            _ => {
                unreachable!();
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn _try_convert_to_string(mut op: *mut zval) -> bool {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    str = zval_try_get_string_func(op);
    if str.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return 0 as ::core::ffi::c_int != 0;
    }
    zval_ptr_dtor(op as *mut zval);
    let mut __z: *mut zval = op;
    let mut __s: *mut zend_string = str;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if zval_gc_flags((*__s).gc.u.type_info)
        & IS_STR_INTERNED as uint32_t != 0
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    return 1 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn convert_scalar_to_array(mut op: *mut zval) {
    if (zval_get_type(op) as ::core::ffi::c_int == 5 as ::core::ffi::c_int
        && (*op).value.dval.is_nan() as i32 != 0) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_nan_coerced_to_type_warning(IS_ARRAY as uint8_t);
    }
    let mut ht: *mut HashTable = if 0 != 0 {
        if 1 as ::core::ffi::c_int as uint32_t <= HT_MIN_SIZE as uint32_t {
            _zend_new_array_0()
        } else {
            _zend_new_array(1 as uint32_t)
        }
    } else {
        _zend_new_array(1 as uint32_t)
    };
    zend_hash_index_add_new(ht, 0 as zend_ulong, op as *mut zval);
    let mut __arr: *mut zend_array = ht as *mut zend_array;
    let mut __z: *mut zval = op;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
}
// Hand-written (round 11): c2rust dropped `convert_to_array`
// (Zend/zend_operators.c:843) from the translation — the same
// single-function-drop quirk as round 6's zend_closures functions
// (its siblings convert_to_long/double/null/boolean/object all
// landed). Faithful port of the C code, using this module's own
// helpers (convert_scalar_to_array, zend_unwrap_reference,
// zend_object_release, zend_array_release, _zend_new_array_0).
// `zend_release_properties(ht)` is the zend_object_handlers.h:339
// macro (`if (ht) { zend_array_release(ht); }`);
// `array_init(op)` is the zend_API.h:538 macro
// (`ZVAL_ARR(op, zend_new_array(0))`, i.e. _zend_new_array_0());
// `ZEND_STD_BUILD_OBJECT_PROPERTIES_ARRAY_COMPATIBLE` is the
// zend_object_handlers.h:294 macro, expanded inline below.
// gen-shim used to stub it with the message "Zend/zend_operators.c
// is not translated yet" — wrong, the TU is translated, only this
// function was dropped; the stub disappears once this lands.
#[no_mangle]
pub unsafe extern "C" fn convert_to_array(mut op: *mut zval) {
    loop {
        match zval_get_type(op) as ::core::ffi::c_int {
            IS_ARRAY => {
                break;
            }
            IS_OBJECT => {
                let obj = (*op).value.obj;
                if (*obj).ce == zend_ce_closure {
                    convert_scalar_to_array(op as *mut zval);
                } else if (*obj).properties.is_null()
                    && (*(*obj).handlers).get_properties_for.is_none()
                    && (*(*obj).handlers).get_properties
                        == Some(zend_std_get_properties)
                    && (!zend_object_is_lazy_proxy(obj)
                        || !zend_lazy_object_initialized(obj))
                {
                    // ZEND_STD_BUILD_OBJECT_PROPERTIES_ARRAY_COMPATIBLE
                    let ht = zend_std_build_object_properties_array(obj);
                    zend_object_release(obj);
                    (*op).value.arr = ht as *mut zend_array;
                    (*op).u1.type_info = IS_ARRAY_EX as uint32_t;
                } else {
                    let obj_ht = zend_get_properties_for(
                        op as *mut zval,
                        ZEND_PROP_PURPOSE_ARRAY_CAST,
                    );
                    if !obj_ht.is_null() {
                        let new_obj_ht = zend_proptable_to_symtable(
                            obj_ht,
                            (*(*obj).ce).default_properties_count != 0
                                || (*obj).handlers
                                    != &raw const std_object_handlers
                                || zval_gc_flags((*obj_ht).gc.u.type_info)
                                    & GC_PROTECTED as uint32_t
                                    != 0,
                        );
                        zval_ptr_dtor(op as *mut zval);
                        (*op).value.arr = new_obj_ht as *mut zend_array;
                        (*op).u1.type_info = IS_ARRAY_EX as uint32_t;
                        // zend_release_properties(obj_ht)
                        zend_array_release(obj_ht as *mut zend_array);
                    } else {
                        zval_ptr_dtor(op as *mut zval);
                        // array_init(op)
                        (*op).value.arr =
                            _zend_new_array_0() as *mut zend_array;
                        (*op).u1.type_info = IS_ARRAY_EX as uint32_t;
                    }
                }
                break;
            }
            IS_NULL => {
                // array_init(op)
                (*op).value.arr = _zend_new_array_0() as *mut zend_array;
                (*op).u1.type_info = IS_ARRAY_EX as uint32_t;
                break;
            }
            IS_REFERENCE => {
                zend_unwrap_reference(op as *mut zval);
            }
            _ => {
                convert_scalar_to_array(op as *mut zval);
                break;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn convert_to_object(mut op: *mut zval) {
    let mut current_block_27: u64;
    loop {
        match zval_get_type(op) as ::core::ffi::c_int {
            IS_ARRAY => {
                let mut ht: *mut HashTable = zend_symtable_to_proptable(
                    (*op).value.arr as *mut HashTable,
                );
                let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
                if zval_gc_flags((*ht).gc.u.type_info) & IS_ARRAY_IMMUTABLE as uint32_t
                    != 0
                {
                    ht = zend_array_dup(ht);
                } else if ht != (*op).value.arr {
                    zval_ptr_dtor(op as *mut zval);
                } else {
                    zend_gc_delref(&raw mut (*ht).gc);
                }
                obj = zend_objects_new(zend_standard_class_def as *mut zend_class_entry);
                (*obj).properties = ht;
                let mut __z: *mut zval = op;
                (*__z).value.obj = obj as *mut zend_object;
                (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
                current_block_27 = 17788412896529399552;
                break;
            }
            IS_OBJECT => {
                current_block_27 = 17788412896529399552;
                break;
            }
            IS_NULL => {
                object_init(op);
                current_block_27 = 17788412896529399552;
                break;
            }
            IS_REFERENCE => {
                zend_unwrap_reference(op as *mut zval);
            }
            IS_DOUBLE => {
                if ((*op).value.dval.is_nan() as i32 != 0) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_nan_coerced_to_type_warning(IS_OBJECT as uint8_t);
                }
                current_block_27 = 11584701595673473500;
                break;
            }
            _ => {
                current_block_27 = 11584701595673473500;
                break;
            }
        }
    }
    match current_block_27 {
        11584701595673473500 => {
            let mut tmp: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut _z1: *mut zval = &raw mut tmp;
            let mut _z2: *const zval = op;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            object_init(op);
            zend_hash_add_new(
                (*(*(*op).value.obj).handlers)
                    .get_properties
                    .expect(
                        "non-null function pointer",
                    )((*op).value.obj as *mut zend_object),
                *zend_known_strings
                    .offset(ZEND_STR_SCALAR as ::core::ffi::c_int as isize),
                &raw mut tmp,
            );
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_incompatible_double_to_long_error(
    mut d: ::core::ffi::c_double,
) {
    zend_error_unchecked(
        E_DEPRECATED,
        b"Implicit conversion from float %.*H to int loses precision\0" as *const u8
            as *const ::core::ffi::c_char,
        -(1 as ::core::ffi::c_int),
        d,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_incompatible_string_to_long_error(
    mut s: *const zend_string,
) {
    zend_error(
        E_DEPRECATED,
        b"Implicit conversion from float-string \"%s\" to int loses precision\0"
            as *const u8 as *const ::core::ffi::c_char,
        &raw const (*s).val as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_oob_double_to_long_error(mut d: ::core::ffi::c_double) {
    zend_error_unchecked(
        E_WARNING,
        b"The float %.*H is not representable as an int, cast occurred\0" as *const u8
            as *const ::core::ffi::c_char,
        -(1 as ::core::ffi::c_int),
        d,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_oob_string_to_long_error(mut s: *const zend_string) {
    zend_error_unchecked(
        E_WARNING,
        b"The float-string \"%s\" is not representable as an int, cast occurred\0"
            as *const u8 as *const ::core::ffi::c_char,
        &raw const (*s).val as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_nan_coerced_to_type_warning(mut type_0: uint8_t) {
    zend_error(
        E_WARNING,
        b"unexpected NAN value was coerced to %s\0" as *const u8
            as *const ::core::ffi::c_char,
        zend_get_type_by_const(type_0 as ::core::ffi::c_int),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zval_get_long_func(
    mut op: *const zval,
    mut is_strict: bool,
) -> zend_long {
    loop {
        match zval_get_type(op) as ::core::ffi::c_int {
            IS_UNDEF | IS_NULL | IS_FALSE => return 0 as zend_long,
            IS_TRUE => return 1 as zend_long,
            IS_RESOURCE => return (*(*op).value.res).handle,
            IS_LONG => return (*op).value.lval,
            IS_DOUBLE => {
                let mut dval: ::core::ffi::c_double = (*op).value.dval;
                let mut lval: zend_long = zend_dval_to_lval(dval);
                if is_strict as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    if !zend_is_long_compatible(dval, lval) {
                        zend_incompatible_double_to_long_error(dval);
                    }
                }
                return lval;
            }
            IS_STRING => {
                let mut type_0: uint8_t = 0;
                let mut lval_0: zend_long = 0;
                let mut dval_0: ::core::ffi::c_double = 0.;
                type_0 = is_numeric_string(
                    &raw mut (*(*op).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*op).value.str_0).len,
                    &raw mut lval_0,
                    &raw mut dval_0,
                    true_0 != 0,
                );
                if 0 as ::core::ffi::c_int == type_0 as ::core::ffi::c_int {
                    return 0 as zend_long
                } else if (type_0 as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    return lval_0
                } else {
                    lval_0 = zend_dval_to_lval_cap(dval_0, (*op).value.str_0);
                    if is_strict as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        if !zend_is_long_compatible(dval_0, lval_0) {
                            zend_incompatible_string_to_long_error((*op).value.str_0);
                        }
                    }
                    return lval_0;
                }
            }
            IS_ARRAY => {
                return (if zend_hash_num_elements((*op).value.arr) != 0 {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                }) as zend_long;
            }
            IS_OBJECT => {
                let mut dst: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                dst.u1.type_info = IS_UNDEF as uint32_t;
                if (*(*(*op).value.obj).handlers)
                    .cast_object
                    .expect(
                        "non-null function pointer",
                    )(
                    (*op).value.obj as *mut zend_object,
                    &raw mut dst,
                    4 as ::core::ffi::c_int,
                ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
                {
                    zend_error(
                        E_WARNING,
                        b"Object of class %s could not be converted to %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*(*(*(*op).value.obj).ce).name).val
                            as *mut ::core::ffi::c_char,
                        zend_get_type_by_const(4 as ::core::ffi::c_int),
                    );
                }
                if zval_get_type(&raw mut dst) as ::core::ffi::c_int == IS_LONG {
                    return dst.value.lval
                } else {
                    return 1 as zend_long
                }
            }
            IS_REFERENCE => {
                op = &raw mut (*(*op).value.ref_0).val;
            }
            _ => {
                unreachable!();
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zval_get_double_func(
    mut op: *const zval,
) -> ::core::ffi::c_double {
    loop {
        match zval_get_type(op) as ::core::ffi::c_int {
            IS_NULL | IS_FALSE => return 0.0f64,
            IS_TRUE => return 1.0f64,
            IS_RESOURCE => return (*(*op).value.res).handle as ::core::ffi::c_double,
            IS_LONG => return (*op).value.lval as ::core::ffi::c_double,
            IS_DOUBLE => return (*op).value.dval,
            IS_STRING => {
                return zend_strtod(
                    &raw mut (*(*op).value.str_0).val as *mut ::core::ffi::c_char,
                    ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
                );
            }
            IS_ARRAY => {
                return if zend_hash_num_elements((*op).value.arr) != 0 {
                    1.0f64
                } else {
                    0.0f64
                };
            }
            IS_OBJECT => {
                let mut dst: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                dst.u1.type_info = IS_UNDEF as uint32_t;
                if (*(*(*op).value.obj).handlers)
                    .cast_object
                    .expect(
                        "non-null function pointer",
                    )(
                    (*op).value.obj as *mut zend_object,
                    &raw mut dst,
                    5 as ::core::ffi::c_int,
                ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
                {
                    zend_error(
                        E_WARNING,
                        b"Object of class %s could not be converted to %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*(*(*(*op).value.obj).ce).name).val
                            as *mut ::core::ffi::c_char,
                        zend_get_type_by_const(5 as ::core::ffi::c_int),
                    );
                }
                if zval_get_type(&raw mut dst) as ::core::ffi::c_int == IS_DOUBLE {
                    return dst.value.dval
                } else {
                    return 1.0f64
                }
            }
            IS_REFERENCE => {
                op = &raw mut (*(*op).value.ref_0).val;
            }
            _ => {
                unreachable!();
            }
        }
    };
}
#[inline(always)]
unsafe extern "C" fn __zval_get_string_func(
    mut op: *mut zval,
    mut try_0: bool,
) -> *mut zend_string {
    loop {
        match zval_get_type(op) as ::core::ffi::c_int {
            IS_UNDEF | IS_NULL | IS_FALSE => return zend_empty_string as *mut zend_string,
            IS_TRUE => return zend_one_char_string['1' as i32 as usize],
            IS_RESOURCE => {
                return zend_strpprintf(
                    0 as size_t,
                    b"Resource id #%ld\0" as *const u8 as *const ::core::ffi::c_char,
                    (*(*op).value.res).handle,
                );
            }
            IS_LONG => return zend_long_to_str((*op).value.lval),
            IS_DOUBLE => return zend_double_to_str((*op).value.dval),
            IS_ARRAY => {
                zend_error(
                    E_WARNING,
                    b"Array to string conversion\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return if try_0 as ::core::ffi::c_int != 0
                    && !executor_globals.exception.is_null() as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                {
                    ::core::ptr::null_mut::<zend_string>()
                } else {
                    *zend_known_strings
                        .offset(
                            ZEND_STR_ARRAY_CAPITALIZED as ::core::ffi::c_int as isize,
                        ) as *mut zend_string
                };
            }
            IS_OBJECT => {
                let mut tmp: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                if (*(*(*op).value.obj).handlers)
                    .cast_object
                    .expect(
                        "non-null function pointer",
                    )((*op).value.obj as *mut zend_object, &raw mut tmp, IS_STRING)
                    as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
                {
                    return tmp.value.str_0 as *mut zend_string;
                }
                if executor_globals.exception.is_null() {
                    zend_throw_error(
                        ::core::ptr::null_mut::<zend_class_entry>(),
                        b"Object of class %s could not be converted to string\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*(*(*(*op).value.obj).ce).name).val
                            as *mut ::core::ffi::c_char,
                    );
                }
                return if try_0 as ::core::ffi::c_int != 0 {
                    ::core::ptr::null_mut::<zend_string>()
                } else {
                    zend_empty_string as *mut zend_string
                };
            }
            IS_REFERENCE => {
                op = &raw mut (*(*op).value.ref_0).val as *mut zval;
            }
            IS_STRING => {
                return zend_string_copy((*op).value.str_0 as *mut zend_string)
                    as *mut zend_string;
            }
            _ => {
                unreachable!();
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zval_get_string_func(mut op: *mut zval) -> *mut zend_string {
    return __zval_get_string_func(op, 0 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zval_try_get_string_func(
    mut op: *mut zval,
) -> *mut zend_string {
    return __zval_get_string_func(op, 1 as ::core::ffi::c_int != 0);
}
#[inline(never)]
unsafe extern "C" fn zend_binop_error(
    mut operator: *const ::core::ffi::c_char,
    mut op1: *mut zval,
    mut op2: *mut zval,
) {
    if !executor_globals.exception.is_null() {
        return;
    }
    zend_type_error(
        b"Unsupported operand types: %s %s %s\0" as *const u8
            as *const ::core::ffi::c_char,
        zend_zval_type_name(op1),
        operator,
        zend_zval_type_name(op2),
    );
}
#[inline(never)]
unsafe extern "C" fn add_function_array(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) {
    if result == op1 && (*op1).value.arr == (*op2).value.arr {
        return;
    }
    if result != op1 {
        let mut __arr: *mut zend_array = zend_array_dup((*op1).value.arr)
            as *mut zend_array;
        let mut __z: *mut zval = result;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    } else {
        let mut __zv: *mut zval = result;
        let mut _arr: *mut zend_array = (*__zv).value.arr as *mut zend_array;
        if (zend_gc_refcount(&raw mut (*_arr).gc) > 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            let mut __arr_0: *mut zend_array = zend_array_dup(_arr) as *mut zend_array;
            let mut __z_0: *mut zval = __zv;
            (*__z_0).value.arr = __arr_0 as *mut zend_array;
            (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
            zend_gc_try_delref(&raw mut (*_arr).gc);
        }
    }
    zend_hash_merge(
        (*result).value.arr as *mut HashTable,
        (*op2).value.arr,
        Some(zval_add_ref as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
}
#[inline(always)]
unsafe extern "C" fn add_function_fast(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    let mut type_pair: uint8_t = ((zval_get_type(op1) as ::core::ffi::c_int)
        << 4 as ::core::ffi::c_int | zval_get_type(op2) as ::core::ffi::c_int)
        as uint8_t;
    if (type_pair as ::core::ffi::c_int
        == (4 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | 4 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        fast_long_add_function(result as *mut zval, op1 as *mut zval, op2 as *mut zval);
        return SUCCESS;
    } else if (type_pair as ::core::ffi::c_int
        == (5 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | 5 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut __z: *mut zval = result;
        (*__z).value.dval = (*op1).value.dval + (*op2).value.dval;
        (*__z).u1.type_info = IS_DOUBLE as uint32_t;
        return SUCCESS;
    } else if (type_pair as ::core::ffi::c_int
        == (4 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | 5 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut __z_0: *mut zval = result;
        (*__z_0).value.dval = (*op1).value.lval as ::core::ffi::c_double
            + (*op2).value.dval;
        (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
        return SUCCESS;
    } else if (type_pair as ::core::ffi::c_int
        == (5 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | 4 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut __z_1: *mut zval = result;
        (*__z_1).value.dval = (*op1).value.dval
            + (*op2).value.lval as ::core::ffi::c_double;
        (*__z_1).u1.type_info = IS_DOUBLE as uint32_t;
        return SUCCESS;
    } else if (type_pair as ::core::ffi::c_int
        == (7 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | 7 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        add_function_array(result, op1, op2);
        return SUCCESS;
    } else {
        return FAILURE
    };
}
#[inline(never)]
unsafe extern "C" fn add_function_slow(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    if (zval_get_type(op1) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        op1 = &raw mut (*(*op1).value.ref_0).val as *mut zval;
    }
    if (zval_get_type(op2) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        op2 = &raw mut (*(*op2).value.ref_0).val as *mut zval;
    }
    if add_function_fast(result, op1, op2) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
    {
        return SUCCESS;
    }
    if (zval_get_type(op1) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && (*(*(*op1).value.obj).handlers).do_operation.is_some() as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
    {
        if (SUCCESS as ::core::ffi::c_int
            == (*(*(*op1).value.obj).handlers)
                .do_operation
                .expect(
                    "non-null function pointer",
                )(1 as uint8_t, result as *mut zval, op1 as *mut zval, op2 as *mut zval)
                as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return SUCCESS;
        }
    } else if (zval_get_type(op2) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && (*(*(*op2).value.obj).handlers).do_operation.is_some() as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        && (SUCCESS as ::core::ffi::c_int
            == (*(*(*op2).value.obj).handlers)
                .do_operation
                .expect(
                    "non-null function pointer",
                )(1 as uint8_t, result as *mut zval, op1 as *mut zval, op2 as *mut zval)
                as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return SUCCESS
    }
    let mut op1_copy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut op2_copy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if (zendi_try_convert_scalar_to_number(op1, &raw mut op1_copy) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
        || (zendi_try_convert_scalar_to_number(op2, &raw mut op2_copy)
            as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
    {
        zend_binop_error(b"+\0" as *const u8 as *const ::core::ffi::c_char, op1, op2);
        if result != op1 {
            (*result).u1.type_info = IS_UNDEF as uint32_t;
        }
        return FAILURE;
    }
    if result == op1 {
        zval_ptr_dtor(result as *mut zval);
    }
    if add_function_fast(result, &raw mut op1_copy, &raw mut op2_copy)
        as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        return SUCCESS;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn add_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    if add_function_fast(result, op1, op2) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
    {
        return SUCCESS
    } else {
        return add_function_slow(result, op1, op2)
    };
}
#[inline(always)]
unsafe extern "C" fn sub_function_fast(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    let mut type_pair: uint8_t = ((zval_get_type(op1) as ::core::ffi::c_int)
        << 4 as ::core::ffi::c_int | zval_get_type(op2) as ::core::ffi::c_int)
        as uint8_t;
    if (type_pair as ::core::ffi::c_int
        == (4 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | 4 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        fast_long_sub_function(result as *mut zval, op1 as *mut zval, op2 as *mut zval);
        return SUCCESS;
    } else if (type_pair as ::core::ffi::c_int
        == (5 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | 5 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut __z: *mut zval = result;
        (*__z).value.dval = (*op1).value.dval - (*op2).value.dval;
        (*__z).u1.type_info = IS_DOUBLE as uint32_t;
        return SUCCESS;
    } else if (type_pair as ::core::ffi::c_int
        == (4 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | 5 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut __z_0: *mut zval = result;
        (*__z_0).value.dval = (*op1).value.lval as ::core::ffi::c_double
            - (*op2).value.dval;
        (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
        return SUCCESS;
    } else if (type_pair as ::core::ffi::c_int
        == (5 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | 4 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut __z_1: *mut zval = result;
        (*__z_1).value.dval = (*op1).value.dval
            - (*op2).value.lval as ::core::ffi::c_double;
        (*__z_1).u1.type_info = IS_DOUBLE as uint32_t;
        return SUCCESS;
    } else {
        return FAILURE
    };
}
#[inline(never)]
unsafe extern "C" fn sub_function_slow(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    if (zval_get_type(op1) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        op1 = &raw mut (*(*op1).value.ref_0).val as *mut zval;
    }
    if (zval_get_type(op2) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        op2 = &raw mut (*(*op2).value.ref_0).val as *mut zval;
    }
    if sub_function_fast(result, op1, op2) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
    {
        return SUCCESS;
    }
    if (zval_get_type(op1) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && (*(*(*op1).value.obj).handlers).do_operation.is_some() as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
    {
        if (SUCCESS as ::core::ffi::c_int
            == (*(*(*op1).value.obj).handlers)
                .do_operation
                .expect(
                    "non-null function pointer",
                )(2 as uint8_t, result as *mut zval, op1 as *mut zval, op2 as *mut zval)
                as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return SUCCESS;
        }
    } else if (zval_get_type(op2) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && (*(*(*op2).value.obj).handlers).do_operation.is_some() as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        && (SUCCESS as ::core::ffi::c_int
            == (*(*(*op2).value.obj).handlers)
                .do_operation
                .expect(
                    "non-null function pointer",
                )(2 as uint8_t, result as *mut zval, op1 as *mut zval, op2 as *mut zval)
                as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return SUCCESS
    }
    let mut op1_copy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut op2_copy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if (zendi_try_convert_scalar_to_number(op1, &raw mut op1_copy) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
        || (zendi_try_convert_scalar_to_number(op2, &raw mut op2_copy)
            as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
    {
        zend_binop_error(b"-\0" as *const u8 as *const ::core::ffi::c_char, op1, op2);
        if result != op1 {
            (*result).u1.type_info = IS_UNDEF as uint32_t;
        }
        return FAILURE;
    }
    if result == op1 {
        zval_ptr_dtor(result as *mut zval);
    }
    if sub_function_fast(result, &raw mut op1_copy, &raw mut op2_copy)
        as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        return SUCCESS;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn sub_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    if sub_function_fast(result, op1, op2) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
    {
        return SUCCESS
    } else {
        return sub_function_slow(result, op1, op2)
    };
}
#[inline(always)]
unsafe extern "C" fn mul_function_fast(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    let mut type_pair: uint8_t = ((zval_get_type(op1) as ::core::ffi::c_int)
        << 4 as ::core::ffi::c_int | zval_get_type(op2) as ::core::ffi::c_int)
        as uint8_t;
    if (type_pair as ::core::ffi::c_int
        == (4 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | 4 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut overflow: zend_long = 0;
        let mut __tmpvar: ::core::ffi::c_long = 0;
        let (fresh6, fresh7) = (*op1).value.lval.overflowing_mul((*op2).value.lval);
        *&raw mut __tmpvar = fresh6;
        overflow = fresh7 as zend_long;
        if overflow != 0 {
            (*result).value.dval = (*op1).value.lval as ::core::ffi::c_double
                * (*op2).value.lval as ::core::ffi::c_double;
        } else {
            (*result).value.lval = __tmpvar as zend_long;
        }
        (*result).u1.type_info = (if overflow != 0 { IS_DOUBLE } else { IS_LONG })
            as uint32_t;
        return SUCCESS;
    } else if (type_pair as ::core::ffi::c_int
        == (5 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | 5 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut __z: *mut zval = result;
        (*__z).value.dval = (*op1).value.dval * (*op2).value.dval;
        (*__z).u1.type_info = IS_DOUBLE as uint32_t;
        return SUCCESS;
    } else if (type_pair as ::core::ffi::c_int
        == (4 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | 5 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut __z_0: *mut zval = result;
        (*__z_0).value.dval = (*op1).value.lval as ::core::ffi::c_double
            * (*op2).value.dval;
        (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
        return SUCCESS;
    } else if (type_pair as ::core::ffi::c_int
        == (5 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | 4 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut __z_1: *mut zval = result;
        (*__z_1).value.dval = (*op1).value.dval
            * (*op2).value.lval as ::core::ffi::c_double;
        (*__z_1).u1.type_info = IS_DOUBLE as uint32_t;
        return SUCCESS;
    } else {
        return FAILURE
    };
}
#[inline(never)]
unsafe extern "C" fn mul_function_slow(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    if (zval_get_type(op1) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        op1 = &raw mut (*(*op1).value.ref_0).val as *mut zval;
    }
    if (zval_get_type(op2) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        op2 = &raw mut (*(*op2).value.ref_0).val as *mut zval;
    }
    if mul_function_fast(result, op1, op2) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
    {
        return SUCCESS;
    }
    if (zval_get_type(op1) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && (*(*(*op1).value.obj).handlers).do_operation.is_some() as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
    {
        if (SUCCESS as ::core::ffi::c_int
            == (*(*(*op1).value.obj).handlers)
                .do_operation
                .expect(
                    "non-null function pointer",
                )(3 as uint8_t, result as *mut zval, op1 as *mut zval, op2 as *mut zval)
                as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return SUCCESS;
        }
    } else if (zval_get_type(op2) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && (*(*(*op2).value.obj).handlers).do_operation.is_some() as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        && (SUCCESS as ::core::ffi::c_int
            == (*(*(*op2).value.obj).handlers)
                .do_operation
                .expect(
                    "non-null function pointer",
                )(3 as uint8_t, result as *mut zval, op1 as *mut zval, op2 as *mut zval)
                as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return SUCCESS
    }
    let mut op1_copy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut op2_copy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if (zendi_try_convert_scalar_to_number(op1, &raw mut op1_copy) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
        || (zendi_try_convert_scalar_to_number(op2, &raw mut op2_copy)
            as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
    {
        zend_binop_error(b"*\0" as *const u8 as *const ::core::ffi::c_char, op1, op2);
        if result != op1 {
            (*result).u1.type_info = IS_UNDEF as uint32_t;
        }
        return FAILURE;
    }
    if result == op1 {
        zval_ptr_dtor(result as *mut zval);
    }
    if mul_function_fast(result, &raw mut op1_copy, &raw mut op2_copy)
        as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        return SUCCESS;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn mul_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    if mul_function_fast(result, op1, op2) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
    {
        return SUCCESS
    } else {
        return mul_function_slow(result, op1, op2)
    };
}
unsafe extern "C" fn zend_power_base_0_exponent_lt_0_error() {
    zend_error(
        E_DEPRECATED,
        b"Power of base 0 and negative exponent is deprecated\0" as *const u8
            as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn safe_pow(
    mut base: ::core::ffi::c_double,
    mut exponent: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    if (base == 0.0f64 && exponent < 0.0f64) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_power_base_0_exponent_lt_0_error();
    }
    return pow(base, exponent);
}
unsafe extern "C" fn pow_function_base(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    let mut type_pair: uint8_t = ((zval_get_type(op1) as ::core::ffi::c_int)
        << 4 as ::core::ffi::c_int | zval_get_type(op2) as ::core::ffi::c_int)
        as uint8_t;
    if (type_pair as ::core::ffi::c_int
        == (4 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | 4 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if (*op2).value.lval >= 0 as zend_long {
            let mut l1: zend_long = 1 as zend_long;
            let mut l2: zend_long = (*op1).value.lval;
            let mut i: zend_long = (*op2).value.lval;
            if i == 0 as zend_long {
                let mut __z: *mut zval = result;
                (*__z).value.lval = 1 as ::core::ffi::c_long as zend_long;
                (*__z).u1.type_info = IS_LONG as uint32_t;
                return SUCCESS;
            } else if l2 == 0 as zend_long {
                let mut __z_0: *mut zval = result;
                (*__z_0).value.lval = 0 as zend_long;
                (*__z_0).u1.type_info = IS_LONG as uint32_t;
                return SUCCESS;
            }
            while i >= 1 as zend_long {
                let mut overflow: zend_long = 0;
                let mut dval: ::core::ffi::c_double = 0.0f64;
                if i % 2 as zend_long != 0 {
                    i -= 1;
                    let mut __tmpvar: ::core::ffi::c_long = 0;
                    let (fresh8, fresh9) = l1.overflowing_mul(l2);
                    *&raw mut __tmpvar = fresh8;
                    overflow = fresh9 as zend_long;
                    if overflow != 0 {
                        dval = l1 as ::core::ffi::c_double * l2 as ::core::ffi::c_double;
                    } else {
                        l1 = __tmpvar as zend_long;
                    }
                    if overflow != 0 {
                        let mut __z_1: *mut zval = result;
                        (*__z_1).value.dval = dval
                            * safe_pow(
                                l2 as ::core::ffi::c_double,
                                i as ::core::ffi::c_double,
                            );
                        (*__z_1).u1.type_info = IS_DOUBLE as uint32_t;
                        return SUCCESS;
                    }
                } else {
                    i /= 2 as zend_long;
                    let mut __tmpvar_0: ::core::ffi::c_long = 0;
                    let (fresh10, fresh11) = l2.overflowing_mul(l2);
                    *&raw mut __tmpvar_0 = fresh10;
                    overflow = fresh11 as zend_long;
                    if overflow != 0 {
                        dval = l2 as ::core::ffi::c_double * l2 as ::core::ffi::c_double;
                    } else {
                        l2 = __tmpvar_0 as zend_long;
                    }
                    if overflow != 0 {
                        let mut __z_2: *mut zval = result;
                        (*__z_2).value.dval = l1 as ::core::ffi::c_double
                            * safe_pow(dval, i as ::core::ffi::c_double);
                        (*__z_2).u1.type_info = IS_DOUBLE as uint32_t;
                        return SUCCESS;
                    }
                }
            }
            let mut __z_3: *mut zval = result;
            (*__z_3).value.lval = l1;
            (*__z_3).u1.type_info = IS_LONG as uint32_t;
        } else {
            let mut __z_4: *mut zval = result;
            (*__z_4).value.dval = safe_pow(
                (*op1).value.lval as ::core::ffi::c_double,
                (*op2).value.lval as ::core::ffi::c_double,
            );
            (*__z_4).u1.type_info = IS_DOUBLE as uint32_t;
        }
        return SUCCESS;
    } else if (type_pair as ::core::ffi::c_int
        == (5 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | 5 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut __z_5: *mut zval = result;
        (*__z_5).value.dval = safe_pow((*op1).value.dval, (*op2).value.dval);
        (*__z_5).u1.type_info = IS_DOUBLE as uint32_t;
        return SUCCESS;
    } else if (type_pair as ::core::ffi::c_int
        == (4 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | 5 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut __z_6: *mut zval = result;
        (*__z_6).value.dval = safe_pow(
            (*op1).value.lval as ::core::ffi::c_double,
            (*op2).value.dval,
        );
        (*__z_6).u1.type_info = IS_DOUBLE as uint32_t;
        return SUCCESS;
    } else if (type_pair as ::core::ffi::c_int
        == (5 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | 4 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut __z_7: *mut zval = result;
        (*__z_7).value.dval = safe_pow(
            (*op1).value.dval,
            (*op2).value.lval as ::core::ffi::c_double,
        );
        (*__z_7).u1.type_info = IS_DOUBLE as uint32_t;
        return SUCCESS;
    } else {
        return FAILURE
    };
}
#[no_mangle]
pub unsafe extern "C" fn pow_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    if (zval_get_type(op1) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        op1 = &raw mut (*(*op1).value.ref_0).val as *mut zval;
    }
    if (zval_get_type(op2) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        op2 = &raw mut (*(*op2).value.ref_0).val as *mut zval;
    }
    if pow_function_base(result, op1, op2) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
    {
        return SUCCESS;
    }
    if (zval_get_type(op1) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && (*(*(*op1).value.obj).handlers).do_operation.is_some() as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
    {
        if (SUCCESS as ::core::ffi::c_int
            == (*(*(*op1).value.obj).handlers)
                .do_operation
                .expect(
                    "non-null function pointer",
                )(12 as uint8_t, result as *mut zval, op1 as *mut zval, op2 as *mut zval)
                as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return SUCCESS;
        }
    } else if (zval_get_type(op2) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && (*(*(*op2).value.obj).handlers).do_operation.is_some() as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        && (SUCCESS as ::core::ffi::c_int
            == (*(*(*op2).value.obj).handlers)
                .do_operation
                .expect(
                    "non-null function pointer",
                )(12 as uint8_t, result as *mut zval, op1 as *mut zval, op2 as *mut zval)
                as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return SUCCESS
    }
    let mut op1_copy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut op2_copy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if (zendi_try_convert_scalar_to_number(op1, &raw mut op1_copy) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
        || (zendi_try_convert_scalar_to_number(op2, &raw mut op2_copy)
            as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
    {
        zend_binop_error(b"**\0" as *const u8 as *const ::core::ffi::c_char, op1, op2);
        if result != op1 {
            (*result).u1.type_info = IS_UNDEF as uint32_t;
        }
        return FAILURE;
    }
    if result == op1 {
        zval_ptr_dtor(result as *mut zval);
    }
    if pow_function_base(result, &raw mut op1_copy, &raw mut op2_copy)
        as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        return SUCCESS;
    }
    return FAILURE;
}
unsafe extern "C" fn div_function_base(
    mut result: *mut zval,
    mut op1: *const zval,
    mut op2: *const zval,
) -> zend_div_status {
    let mut type_pair: uint8_t = ((zval_get_type(op1) as ::core::ffi::c_int)
        << 4 as ::core::ffi::c_int | zval_get_type(op2) as ::core::ffi::c_int)
        as uint8_t;
    if (type_pair as ::core::ffi::c_int
        == (4 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | 4 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if (*op2).value.lval == 0 as zend_long {
            return DIV_BY_ZERO
        } else if (*op2).value.lval == -(1 as ::core::ffi::c_int) as zend_long
            && (*op1).value.lval == ZEND_LONG_MIN as zend_long
        {
            let mut __z: *mut zval = result;
            (*__z).value.dval = (-(9223372036854775807 as ::core::ffi::c_long)
                - 1 as ::core::ffi::c_long) as ::core::ffi::c_double
                / -(1 as ::core::ffi::c_int) as ::core::ffi::c_double;
            (*__z).u1.type_info = IS_DOUBLE as uint32_t;
            return DIV_SUCCESS;
        }
        if (*op1).value.lval % (*op2).value.lval == 0 as zend_long {
            let mut __z_0: *mut zval = result;
            (*__z_0).value.lval = (*op1).value.lval / (*op2).value.lval;
            (*__z_0).u1.type_info = IS_LONG as uint32_t;
        } else {
            let mut __z_1: *mut zval = result;
            (*__z_1).value.dval = (*op1).value.lval as ::core::ffi::c_double
                / (*op2).value.lval as ::core::ffi::c_double;
            (*__z_1).u1.type_info = IS_DOUBLE as uint32_t;
        }
        return DIV_SUCCESS;
    } else if (type_pair as ::core::ffi::c_int
        == (5 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | 5 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if (*op2).value.dval == 0 as ::core::ffi::c_int as ::core::ffi::c_double {
            return DIV_BY_ZERO;
        }
        let mut __z_2: *mut zval = result;
        (*__z_2).value.dval = (*op1).value.dval / (*op2).value.dval;
        (*__z_2).u1.type_info = IS_DOUBLE as uint32_t;
        return DIV_SUCCESS;
    } else if (type_pair as ::core::ffi::c_int
        == (5 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | 4 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if (*op2).value.lval == 0 as zend_long {
            return DIV_BY_ZERO;
        }
        let mut __z_3: *mut zval = result;
        (*__z_3).value.dval = (*op1).value.dval
            / (*op2).value.lval as ::core::ffi::c_double;
        (*__z_3).u1.type_info = IS_DOUBLE as uint32_t;
        return DIV_SUCCESS;
    } else if (type_pair as ::core::ffi::c_int
        == (4 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | 5 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if (*op2).value.dval == 0 as ::core::ffi::c_int as ::core::ffi::c_double {
            return DIV_BY_ZERO;
        }
        let mut __z_4: *mut zval = result;
        (*__z_4).value.dval = (*op1).value.lval as ::core::ffi::c_double
            / (*op2).value.dval;
        (*__z_4).u1.type_info = IS_DOUBLE as uint32_t;
        return DIV_SUCCESS;
    } else {
        return DIV_TYPES_NOT_HANDLED
    };
}
#[no_mangle]
pub unsafe extern "C" fn div_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    let mut result_copy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut op1_copy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut op2_copy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if (zval_get_type(op1) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        op1 = &raw mut (*(*op1).value.ref_0).val as *mut zval;
    }
    if (zval_get_type(op2) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        op2 = &raw mut (*(*op2).value.ref_0).val as *mut zval;
    }
    let mut retval: zend_div_status = div_function_base(result, op1, op2);
    if (retval as ::core::ffi::c_uint
        == DIV_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return SUCCESS;
    }
    if !((retval as ::core::ffi::c_uint
        == DIV_BY_ZERO as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0)
    {
        if (zval_get_type(op1) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && (*(*(*op1).value.obj).handlers).do_operation.is_some()
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            if (SUCCESS as ::core::ffi::c_int
                == (*(*(*op1).value.obj).handlers)
                    .do_operation
                    .expect(
                        "non-null function pointer",
                    )(
                    4 as uint8_t,
                    result as *mut zval,
                    op1 as *mut zval,
                    op2 as *mut zval,
                ) as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return SUCCESS;
            }
        } else if (zval_get_type(op2) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && (*(*(*op2).value.obj).handlers).do_operation.is_some()
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && (SUCCESS as ::core::ffi::c_int
                == (*(*(*op2).value.obj).handlers)
                    .do_operation
                    .expect(
                        "non-null function pointer",
                    )(
                    4 as uint8_t,
                    result as *mut zval,
                    op1 as *mut zval,
                    op2 as *mut zval,
                ) as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            return SUCCESS
        }
        result_copy = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        op1_copy = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        op2_copy = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        if (zendi_try_convert_scalar_to_number(op1, &raw mut op1_copy)
            as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
            || (zendi_try_convert_scalar_to_number(op2, &raw mut op2_copy)
                as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_binop_error(
                b"/\0" as *const u8 as *const ::core::ffi::c_char,
                op1,
                op2,
            );
            if result != op1 {
                (*result).u1.type_info = IS_UNDEF as uint32_t;
            }
            return FAILURE;
        }
        retval = div_function_base(
            &raw mut result_copy,
            &raw mut op1_copy,
            &raw mut op2_copy,
        );
        if retval as ::core::ffi::c_uint
            == DIV_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if result == op1 {
                zval_ptr_dtor(result as *mut zval);
            }
            let mut _z1: *mut zval = result;
            let mut _z2: *const zval = &raw mut result_copy;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            return SUCCESS;
        }
    }
    if result != op1 {
        (*result).u1.type_info = IS_UNDEF as uint32_t;
    }
    zend_throw_error(
        zend_ce_division_by_zero_error as *mut zend_class_entry,
        b"Division by zero\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn mod_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    let mut op1_lval: zend_long = 0;
    let mut op2_lval: zend_long = 0;
    let mut current_block_19: u64;
    if (zval_get_type(op1) as ::core::ffi::c_int != 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut failed: bool = false;
        if zval_get_type(op1) as ::core::ffi::c_int == IS_REFERENCE {
            op1 = &raw mut (*(*op1).value.ref_0).val as *mut zval;
            if zval_get_type(op1) as ::core::ffi::c_int == IS_LONG {
                op1_lval = (*op1).value.lval;
                current_block_19 = 224731115979188411;
            } else {
                current_block_19 = 15619007995458559411;
            }
        } else {
            current_block_19 = 15619007995458559411;
        }
        match current_block_19 {
            224731115979188411 => {}
            _ => {
                if (zval_get_type(op1) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    && (*(*(*op1).value.obj).handlers).do_operation.is_some()
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if (SUCCESS as ::core::ffi::c_int
                        == (*(*(*op1).value.obj).handlers)
                            .do_operation
                            .expect(
                                "non-null function pointer",
                            )(
                            5 as uint8_t,
                            result as *mut zval,
                            op1 as *mut zval,
                            op2 as *mut zval,
                        ) as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        return SUCCESS;
                    }
                }
                op1_lval = zendi_try_get_long(op1, &raw mut failed);
                if failed as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    zend_binop_error(
                        b"%\0" as *const u8 as *const ::core::ffi::c_char,
                        op1,
                        op2,
                    );
                    if result != op1 {
                        (*result).u1.type_info = IS_UNDEF as uint32_t;
                    }
                    return FAILURE;
                }
            }
        }
    } else {
        op1_lval = (*op1).value.lval;
    }
    let mut current_block_38: u64;
    if (zval_get_type(op2) as ::core::ffi::c_int != 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut failed_0: bool = false;
        if zval_get_type(op2) as ::core::ffi::c_int == IS_REFERENCE {
            op2 = &raw mut (*(*op2).value.ref_0).val as *mut zval;
            if zval_get_type(op2) as ::core::ffi::c_int == IS_LONG {
                op2_lval = (*op2).value.lval;
                current_block_38 = 7226443171521532240;
            } else {
                current_block_38 = 14763689060501151050;
            }
        } else {
            current_block_38 = 14763689060501151050;
        }
        match current_block_38 {
            7226443171521532240 => {}
            _ => {
                if (zval_get_type(op2) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    && (*(*(*op2).value.obj).handlers).do_operation.is_some()
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    && (SUCCESS as ::core::ffi::c_int
                        == (*(*(*op2).value.obj).handlers)
                            .do_operation
                            .expect(
                                "non-null function pointer",
                            )(
                            5 as uint8_t,
                            result as *mut zval,
                            op1 as *mut zval,
                            op2 as *mut zval,
                        ) as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                {
                    return SUCCESS;
                }
                op2_lval = zendi_try_get_long(op2, &raw mut failed_0);
                if failed_0 as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    zend_binop_error(
                        b"%\0" as *const u8 as *const ::core::ffi::c_char,
                        op1,
                        op2,
                    );
                    if result != op1 {
                        (*result).u1.type_info = IS_UNDEF as uint32_t;
                    }
                    return FAILURE;
                }
            }
        }
    } else {
        op2_lval = (*op2).value.lval;
    }
    if op2_lval == 0 as zend_long {
        if !executor_globals.current_execute_data.is_null()
            && !compiler_globals.in_compilation
        {
            zend_throw_exception_ex(
                zend_ce_division_by_zero_error,
                0 as zend_long,
                b"Modulo by zero\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            zend_error_noreturn(
                E_ERROR,
                b"Modulo by zero\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if op1 != result {
            (*result).u1.type_info = IS_UNDEF as uint32_t;
        }
        return FAILURE;
    }
    if op1 == result {
        zval_ptr_dtor(result as *mut zval);
    }
    if op2_lval == -(1 as ::core::ffi::c_int) as zend_long {
        let mut __z: *mut zval = result;
        (*__z).value.lval = 0 as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return SUCCESS;
    }
    let mut __z_0: *mut zval = result;
    (*__z_0).value.lval = op1_lval % op2_lval;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn boolean_xor_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    let mut op1_val: ::core::ffi::c_int = 0;
    let mut op2_val: ::core::ffi::c_int = 0;
    let mut current_block_13: u64;
    if zval_get_type(op1) as ::core::ffi::c_int == IS_FALSE {
        op1_val = 0 as ::core::ffi::c_int;
    } else if (zval_get_type(op1) as ::core::ffi::c_int == 3 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        op1_val = 1 as ::core::ffi::c_int;
    } else {
        if zval_get_type(op1) as ::core::ffi::c_int == IS_REFERENCE {
            op1 = &raw mut (*(*op1).value.ref_0).val as *mut zval;
            if zval_get_type(op1) as ::core::ffi::c_int == IS_FALSE {
                op1_val = 0 as ::core::ffi::c_int;
                current_block_13 = 5689001924483802034;
            } else if (zval_get_type(op1) as ::core::ffi::c_int
                == 3 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                op1_val = 1 as ::core::ffi::c_int;
                current_block_13 = 5689001924483802034;
            } else {
                current_block_13 = 7746791466490516765;
            }
        } else {
            current_block_13 = 7746791466490516765;
        }
        match current_block_13 {
            5689001924483802034 => {}
            _ => {
                if (zval_get_type(op1) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    && (*(*(*op1).value.obj).handlers).do_operation.is_some()
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if (SUCCESS as ::core::ffi::c_int
                        == (*(*(*op1).value.obj).handlers)
                            .do_operation
                            .expect(
                                "non-null function pointer",
                            )(
                            15 as uint8_t,
                            result as *mut zval,
                            op1 as *mut zval,
                            op2 as *mut zval,
                        ) as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        return SUCCESS;
                    }
                }
                op1_val = zend_is_true(op1) as ::core::ffi::c_int;
            }
        }
    }
    let mut current_block_26: u64;
    if zval_get_type(op2) as ::core::ffi::c_int == IS_FALSE {
        op2_val = 0 as ::core::ffi::c_int;
    } else if (zval_get_type(op2) as ::core::ffi::c_int == 3 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        op2_val = 1 as ::core::ffi::c_int;
    } else {
        if zval_get_type(op2) as ::core::ffi::c_int == IS_REFERENCE {
            op2 = &raw mut (*(*op2).value.ref_0).val as *mut zval;
            if zval_get_type(op2) as ::core::ffi::c_int == IS_FALSE {
                op2_val = 0 as ::core::ffi::c_int;
                current_block_26 = 9520865839495247062;
            } else if (zval_get_type(op2) as ::core::ffi::c_int
                == 3 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                op2_val = 1 as ::core::ffi::c_int;
                current_block_26 = 9520865839495247062;
            } else {
                current_block_26 = 5689316957504528238;
            }
        } else {
            current_block_26 = 5689316957504528238;
        }
        match current_block_26 {
            9520865839495247062 => {}
            _ => {
                if (zval_get_type(op2) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    && (*(*(*op2).value.obj).handlers).do_operation.is_some()
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    && (SUCCESS as ::core::ffi::c_int
                        == (*(*(*op2).value.obj).handlers)
                            .do_operation
                            .expect(
                                "non-null function pointer",
                            )(
                            15 as uint8_t,
                            result as *mut zval,
                            op1 as *mut zval,
                            op2 as *mut zval,
                        ) as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                {
                    return SUCCESS;
                }
                op2_val = zend_is_true(op2) as ::core::ffi::c_int;
            }
        }
    }
    (*result).u1.type_info = (if op1_val ^ op2_val != 0 { IS_TRUE } else { IS_FALSE })
        as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn boolean_not_function(
    mut result: *mut zval,
    mut op1: *mut zval,
) -> zend_result {
    if (zval_get_type(op1) as ::core::ffi::c_int) < IS_TRUE {
        (*result).u1.type_info = IS_TRUE as uint32_t;
    } else if (zval_get_type(op1) as ::core::ffi::c_int == 3 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*result).u1.type_info = IS_FALSE as uint32_t;
    } else {
        if zval_get_type(op1) as ::core::ffi::c_int == IS_REFERENCE {
            op1 = &raw mut (*(*op1).value.ref_0).val as *mut zval;
            if (zval_get_type(op1) as ::core::ffi::c_int) < IS_TRUE {
                (*result).u1.type_info = IS_TRUE as uint32_t;
                return SUCCESS;
            } else if (zval_get_type(op1) as ::core::ffi::c_int
                == 3 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                (*result).u1.type_info = IS_FALSE as uint32_t;
                return SUCCESS;
            }
        }
        if (zval_get_type(op1) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && (*(*(*op1).value.obj).handlers).do_operation.is_some()
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && (SUCCESS as ::core::ffi::c_int
                == (*(*(*op1).value.obj).handlers)
                    .do_operation
                    .expect(
                        "non-null function pointer",
                    )(
                    14 as uint8_t,
                    result as *mut zval,
                    op1 as *mut zval,
                    ::core::ptr::null_mut::<zval>(),
                ) as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            return SUCCESS;
        }
        (*result).u1.type_info = (if !zend_is_true(op1) { IS_TRUE } else { IS_FALSE })
            as uint32_t;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn bitwise_not_function(
    mut result: *mut zval,
    mut op1: *mut zval,
) -> zend_result {
    loop {
        match zval_get_type(op1) as ::core::ffi::c_int {
            IS_LONG => {
                let mut __z: *mut zval = result;
                (*__z).value.lval = !(*op1).value.lval;
                (*__z).u1.type_info = IS_LONG as uint32_t;
                return SUCCESS;
            }
            IS_DOUBLE => {
                let mut lval: zend_long = zend_dval_to_lval_safe((*op1).value.dval);
                if !executor_globals.exception.is_null() {
                    if result != op1 {
                        (*result).u1.type_info = IS_UNDEF as uint32_t;
                    }
                    return FAILURE;
                }
                let mut __z_0: *mut zval = result;
                (*__z_0).value.lval = !lval;
                (*__z_0).u1.type_info = IS_LONG as uint32_t;
                return SUCCESS;
            }
            IS_STRING => {
                let mut i: size_t = 0;
                if (*(*op1).value.str_0).len == 1 as size_t {
                    let mut not: zend_uchar = !(*(&raw mut (*(*op1).value.str_0).val
                        as *mut ::core::ffi::c_char) as ::core::ffi::c_int)
                        as zend_uchar;
                    let mut _c: ::core::ffi::c_char = not as ::core::ffi::c_char;
                    let mut __z_1: *mut zval = result;
                    let mut __s: *mut zend_string = zend_one_char_string[_c as zend_uchar
                        as usize];
                    (*__z_1).value.str_0 = __s as *mut zend_string;
                    (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                } else {
                    let mut __z_2: *mut zval = result;
                    let mut __s_0: *mut zend_string = zend_string_alloc(
                        (*(*op1).value.str_0).len,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_2).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
                    i = 0 as size_t;
                    while i < (*(*op1).value.str_0).len {
                        *(&raw mut (*(*result).value.str_0).val
                            as *mut ::core::ffi::c_char)
                            .offset(i as isize) = !(*(&raw mut (*(*op1).value.str_0).val
                            as *mut ::core::ffi::c_char)
                            .offset(i as isize) as ::core::ffi::c_int)
                            as ::core::ffi::c_char;
                        i = i.wrapping_add(1);
                    }
                    *(&raw mut (*(*result).value.str_0).val as *mut ::core::ffi::c_char)
                        .offset(i as isize) = 0 as ::core::ffi::c_char;
                }
                return SUCCESS;
            }
            IS_REFERENCE => {
                op1 = &raw mut (*(*op1).value.ref_0).val as *mut zval;
            }
            _ => {
                if (zval_get_type(op1) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    && (*(*(*op1).value.obj).handlers).do_operation.is_some()
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    && (SUCCESS as ::core::ffi::c_int
                        == (*(*(*op1).value.obj).handlers)
                            .do_operation
                            .expect(
                                "non-null function pointer",
                            )(
                            13 as uint8_t,
                            result as *mut zval,
                            op1 as *mut zval,
                            ::core::ptr::null_mut::<zval>(),
                        ) as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                {
                    return SUCCESS;
                }
                if result != op1 {
                    (*result).u1.type_info = IS_UNDEF as uint32_t;
                }
                zend_type_error(
                    b"Cannot perform bitwise not on %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    zend_zval_value_name(op1),
                );
                return FAILURE;
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn bitwise_or_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    let mut op1_lval: zend_long = 0;
    let mut op2_lval: zend_long = 0;
    if (zval_get_type(op1) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && (zval_get_type(op2) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut __z: *mut zval = result;
        (*__z).value.lval = (*op1).value.lval | (*op2).value.lval;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return SUCCESS;
    }
    if (zval_get_type(op1) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        op1 = &raw mut (*(*op1).value.ref_0).val as *mut zval;
    }
    if (zval_get_type(op2) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        op2 = &raw mut (*(*op2).value.ref_0).val as *mut zval;
    }
    if zval_get_type(op1) as ::core::ffi::c_int == IS_STRING
        && (zval_get_type(op2) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut longer: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut shorter: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut i: size_t = 0;
        if ((*(*op1).value.str_0).len >= (*(*op2).value.str_0).len) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            if ((*(*op1).value.str_0).len == (*(*op2).value.str_0).len)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                && (*(*op1).value.str_0).len == 1 as size_t
            {
                let mut or: zend_uchar = (*(&raw mut (*(*op1).value.str_0).val
                    as *mut ::core::ffi::c_char) as ::core::ffi::c_int
                    | *(&raw mut (*(*op2).value.str_0).val as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_int) as zend_uchar;
                if result == op1 {
                    zval_ptr_dtor_str(result as *mut zval);
                }
                let mut _c: ::core::ffi::c_char = or as ::core::ffi::c_char;
                let mut __z_0: *mut zval = result;
                let mut __s: *mut zend_string = zend_one_char_string[_c as zend_uchar
                    as usize];
                (*__z_0).value.str_0 = __s as *mut zend_string;
                (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                return SUCCESS;
            }
            longer = op1;
            shorter = op2;
        } else {
            longer = op2;
            shorter = op1;
        }
        str = zend_string_alloc(
            (*(*longer).value.str_0).len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        i = 0 as size_t;
        while i < (*(*shorter).value.str_0).len {
            *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(i as isize) = (*(&raw mut (*(*longer)
                .value
                .str_0)
                .val as *mut ::core::ffi::c_char)
                .offset(i as isize) as ::core::ffi::c_int
                | *(&raw mut (*(*shorter).value.str_0).val as *mut ::core::ffi::c_char)
                    .offset(i as isize) as ::core::ffi::c_int) as ::core::ffi::c_char;
            i = i.wrapping_add(1);
        }
        memcpy(
            (&raw mut (*str).val as *mut ::core::ffi::c_char).offset(i as isize)
                as *mut ::core::ffi::c_void,
            (&raw mut (*(*longer).value.str_0).val as *mut ::core::ffi::c_char)
                .offset(i as isize) as *const ::core::ffi::c_void,
            (*(*longer).value.str_0).len.wrapping_sub(i).wrapping_add(1 as size_t),
        );
        if result == op1 {
            zval_ptr_dtor_str(result as *mut zval);
        }
        let mut __z_1: *mut zval = result;
        let mut __s_0: *mut zend_string = str;
        (*__z_1).value.str_0 = __s_0 as *mut zend_string;
        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        return SUCCESS;
    }
    if (zval_get_type(op1) as ::core::ffi::c_int != 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut failed: bool = false;
        if (zval_get_type(op1) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && (*(*(*op1).value.obj).handlers).do_operation.is_some()
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            if (SUCCESS as ::core::ffi::c_int
                == (*(*(*op1).value.obj).handlers)
                    .do_operation
                    .expect(
                        "non-null function pointer",
                    )(
                    9 as uint8_t,
                    result as *mut zval,
                    op1 as *mut zval,
                    op2 as *mut zval,
                ) as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return SUCCESS;
            }
        }
        op1_lval = zendi_try_get_long(op1, &raw mut failed);
        if failed as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_binop_error(
                b"|\0" as *const u8 as *const ::core::ffi::c_char,
                op1,
                op2,
            );
            if result != op1 {
                (*result).u1.type_info = IS_UNDEF as uint32_t;
            }
            return FAILURE;
        }
    } else {
        op1_lval = (*op1).value.lval;
    }
    if (zval_get_type(op2) as ::core::ffi::c_int != 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut failed_0: bool = false;
        if (zval_get_type(op2) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && (*(*(*op2).value.obj).handlers).do_operation.is_some()
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && (SUCCESS as ::core::ffi::c_int
                == (*(*(*op2).value.obj).handlers)
                    .do_operation
                    .expect(
                        "non-null function pointer",
                    )(
                    9 as uint8_t,
                    result as *mut zval,
                    op1 as *mut zval,
                    op2 as *mut zval,
                ) as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            return SUCCESS;
        }
        op2_lval = zendi_try_get_long(op2, &raw mut failed_0);
        if failed_0 as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_binop_error(
                b"|\0" as *const u8 as *const ::core::ffi::c_char,
                op1,
                op2,
            );
            if result != op1 {
                (*result).u1.type_info = IS_UNDEF as uint32_t;
            }
            return FAILURE;
        }
    } else {
        op2_lval = (*op2).value.lval;
    }
    if op1 == result {
        zval_ptr_dtor(result as *mut zval);
    }
    let mut __z_2: *mut zval = result;
    (*__z_2).value.lval = op1_lval | op2_lval;
    (*__z_2).u1.type_info = IS_LONG as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn bitwise_and_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    let mut op1_lval: zend_long = 0;
    let mut op2_lval: zend_long = 0;
    if (zval_get_type(op1) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && (zval_get_type(op2) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut __z: *mut zval = result;
        (*__z).value.lval = (*op1).value.lval & (*op2).value.lval;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return SUCCESS;
    }
    if (zval_get_type(op1) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        op1 = &raw mut (*(*op1).value.ref_0).val as *mut zval;
    }
    if (zval_get_type(op2) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        op2 = &raw mut (*(*op2).value.ref_0).val as *mut zval;
    }
    if zval_get_type(op1) as ::core::ffi::c_int == IS_STRING
        && zval_get_type(op2) as ::core::ffi::c_int == IS_STRING
    {
        let mut longer: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut shorter: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut i: size_t = 0;
        if ((*(*op1).value.str_0).len >= (*(*op2).value.str_0).len) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            if ((*(*op1).value.str_0).len == (*(*op2).value.str_0).len)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                && (*(*op1).value.str_0).len == 1 as size_t
            {
                let mut and: zend_uchar = (*(&raw mut (*(*op1).value.str_0).val
                    as *mut ::core::ffi::c_char) as ::core::ffi::c_int
                    & *(&raw mut (*(*op2).value.str_0).val as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_int) as zend_uchar;
                if result == op1 {
                    zval_ptr_dtor_str(result as *mut zval);
                }
                let mut _c: ::core::ffi::c_char = and as ::core::ffi::c_char;
                let mut __z_0: *mut zval = result;
                let mut __s: *mut zend_string = zend_one_char_string[_c as zend_uchar
                    as usize];
                (*__z_0).value.str_0 = __s as *mut zend_string;
                (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                return SUCCESS;
            }
            longer = op1;
            shorter = op2;
        } else {
            longer = op2;
            shorter = op1;
        }
        str = zend_string_alloc(
            (*(*shorter).value.str_0).len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        i = 0 as size_t;
        while i < (*(*shorter).value.str_0).len {
            *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(i as isize) = (*(&raw mut (*(*shorter)
                .value
                .str_0)
                .val as *mut ::core::ffi::c_char)
                .offset(i as isize) as ::core::ffi::c_int
                & *(&raw mut (*(*longer).value.str_0).val as *mut ::core::ffi::c_char)
                    .offset(i as isize) as ::core::ffi::c_int) as ::core::ffi::c_char;
            i = i.wrapping_add(1);
        }
        *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(i as isize) = 0
            as ::core::ffi::c_char;
        if result == op1 {
            zval_ptr_dtor_str(result as *mut zval);
        }
        let mut __z_1: *mut zval = result;
        let mut __s_0: *mut zend_string = str;
        (*__z_1).value.str_0 = __s_0 as *mut zend_string;
        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        return SUCCESS;
    }
    if (zval_get_type(op1) as ::core::ffi::c_int != 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut failed: bool = false;
        if (zval_get_type(op1) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && (*(*(*op1).value.obj).handlers).do_operation.is_some()
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            if (SUCCESS as ::core::ffi::c_int
                == (*(*(*op1).value.obj).handlers)
                    .do_operation
                    .expect(
                        "non-null function pointer",
                    )(
                    10 as uint8_t,
                    result as *mut zval,
                    op1 as *mut zval,
                    op2 as *mut zval,
                ) as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return SUCCESS;
            }
        }
        op1_lval = zendi_try_get_long(op1, &raw mut failed);
        if failed as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_binop_error(
                b"&\0" as *const u8 as *const ::core::ffi::c_char,
                op1,
                op2,
            );
            if result != op1 {
                (*result).u1.type_info = IS_UNDEF as uint32_t;
            }
            return FAILURE;
        }
    } else {
        op1_lval = (*op1).value.lval;
    }
    if (zval_get_type(op2) as ::core::ffi::c_int != 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut failed_0: bool = false;
        if (zval_get_type(op2) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && (*(*(*op2).value.obj).handlers).do_operation.is_some()
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && (SUCCESS as ::core::ffi::c_int
                == (*(*(*op2).value.obj).handlers)
                    .do_operation
                    .expect(
                        "non-null function pointer",
                    )(
                    10 as uint8_t,
                    result as *mut zval,
                    op1 as *mut zval,
                    op2 as *mut zval,
                ) as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            return SUCCESS;
        }
        op2_lval = zendi_try_get_long(op2, &raw mut failed_0);
        if failed_0 as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_binop_error(
                b"&\0" as *const u8 as *const ::core::ffi::c_char,
                op1,
                op2,
            );
            if result != op1 {
                (*result).u1.type_info = IS_UNDEF as uint32_t;
            }
            return FAILURE;
        }
    } else {
        op2_lval = (*op2).value.lval;
    }
    if op1 == result {
        zval_ptr_dtor(result as *mut zval);
    }
    let mut __z_2: *mut zval = result;
    (*__z_2).value.lval = op1_lval & op2_lval;
    (*__z_2).u1.type_info = IS_LONG as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn bitwise_xor_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    let mut op1_lval: zend_long = 0;
    let mut op2_lval: zend_long = 0;
    if (zval_get_type(op1) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && (zval_get_type(op2) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut __z: *mut zval = result;
        (*__z).value.lval = (*op1).value.lval ^ (*op2).value.lval;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return SUCCESS;
    }
    if (zval_get_type(op1) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        op1 = &raw mut (*(*op1).value.ref_0).val as *mut zval;
    }
    if (zval_get_type(op2) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        op2 = &raw mut (*(*op2).value.ref_0).val as *mut zval;
    }
    if zval_get_type(op1) as ::core::ffi::c_int == IS_STRING
        && zval_get_type(op2) as ::core::ffi::c_int == IS_STRING
    {
        let mut longer: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut shorter: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut i: size_t = 0;
        if ((*(*op1).value.str_0).len >= (*(*op2).value.str_0).len) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            if ((*(*op1).value.str_0).len == (*(*op2).value.str_0).len)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                && (*(*op1).value.str_0).len == 1 as size_t
            {
                let mut xor: zend_uchar = (*(&raw mut (*(*op1).value.str_0).val
                    as *mut ::core::ffi::c_char) as ::core::ffi::c_int
                    ^ *(&raw mut (*(*op2).value.str_0).val as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_int) as zend_uchar;
                if result == op1 {
                    zval_ptr_dtor_str(result as *mut zval);
                }
                let mut _c: ::core::ffi::c_char = xor as ::core::ffi::c_char;
                let mut __z_0: *mut zval = result;
                let mut __s: *mut zend_string = zend_one_char_string[_c as zend_uchar
                    as usize];
                (*__z_0).value.str_0 = __s as *mut zend_string;
                (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                return SUCCESS;
            }
            longer = op1;
            shorter = op2;
        } else {
            longer = op2;
            shorter = op1;
        }
        str = zend_string_alloc(
            (*(*shorter).value.str_0).len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        i = 0 as size_t;
        while i < (*(*shorter).value.str_0).len {
            *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(i as isize) = (*(&raw mut (*(*shorter)
                .value
                .str_0)
                .val as *mut ::core::ffi::c_char)
                .offset(i as isize) as ::core::ffi::c_int
                ^ *(&raw mut (*(*longer).value.str_0).val as *mut ::core::ffi::c_char)
                    .offset(i as isize) as ::core::ffi::c_int) as ::core::ffi::c_char;
            i = i.wrapping_add(1);
        }
        *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(i as isize) = 0
            as ::core::ffi::c_char;
        if result == op1 {
            zval_ptr_dtor_str(result as *mut zval);
        }
        let mut __z_1: *mut zval = result;
        let mut __s_0: *mut zend_string = str;
        (*__z_1).value.str_0 = __s_0 as *mut zend_string;
        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        return SUCCESS;
    }
    if (zval_get_type(op1) as ::core::ffi::c_int != 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut failed: bool = false;
        if (zval_get_type(op1) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && (*(*(*op1).value.obj).handlers).do_operation.is_some()
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            if (SUCCESS as ::core::ffi::c_int
                == (*(*(*op1).value.obj).handlers)
                    .do_operation
                    .expect(
                        "non-null function pointer",
                    )(
                    11 as uint8_t,
                    result as *mut zval,
                    op1 as *mut zval,
                    op2 as *mut zval,
                ) as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return SUCCESS;
            }
        }
        op1_lval = zendi_try_get_long(op1, &raw mut failed);
        if failed as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_binop_error(
                b"^\0" as *const u8 as *const ::core::ffi::c_char,
                op1,
                op2,
            );
            if result != op1 {
                (*result).u1.type_info = IS_UNDEF as uint32_t;
            }
            return FAILURE;
        }
    } else {
        op1_lval = (*op1).value.lval;
    }
    if (zval_get_type(op2) as ::core::ffi::c_int != 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut failed_0: bool = false;
        if (zval_get_type(op2) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && (*(*(*op2).value.obj).handlers).do_operation.is_some()
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && (SUCCESS as ::core::ffi::c_int
                == (*(*(*op2).value.obj).handlers)
                    .do_operation
                    .expect(
                        "non-null function pointer",
                    )(
                    11 as uint8_t,
                    result as *mut zval,
                    op1 as *mut zval,
                    op2 as *mut zval,
                ) as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            return SUCCESS;
        }
        op2_lval = zendi_try_get_long(op2, &raw mut failed_0);
        if failed_0 as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_binop_error(
                b"^\0" as *const u8 as *const ::core::ffi::c_char,
                op1,
                op2,
            );
            if result != op1 {
                (*result).u1.type_info = IS_UNDEF as uint32_t;
            }
            return FAILURE;
        }
    } else {
        op2_lval = (*op2).value.lval;
    }
    if op1 == result {
        zval_ptr_dtor(result as *mut zval);
    }
    let mut __z_2: *mut zval = result;
    (*__z_2).value.lval = op1_lval ^ op2_lval;
    (*__z_2).u1.type_info = IS_LONG as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn shift_left_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    let mut op1_lval: zend_long = 0;
    let mut op2_lval: zend_long = 0;
    let mut current_block_19: u64;
    if (zval_get_type(op1) as ::core::ffi::c_int != 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut failed: bool = false;
        if zval_get_type(op1) as ::core::ffi::c_int == IS_REFERENCE {
            op1 = &raw mut (*(*op1).value.ref_0).val as *mut zval;
            if zval_get_type(op1) as ::core::ffi::c_int == IS_LONG {
                op1_lval = (*op1).value.lval;
                current_block_19 = 224731115979188411;
            } else {
                current_block_19 = 15619007995458559411;
            }
        } else {
            current_block_19 = 15619007995458559411;
        }
        match current_block_19 {
            224731115979188411 => {}
            _ => {
                if (zval_get_type(op1) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    && (*(*(*op1).value.obj).handlers).do_operation.is_some()
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if (SUCCESS as ::core::ffi::c_int
                        == (*(*(*op1).value.obj).handlers)
                            .do_operation
                            .expect(
                                "non-null function pointer",
                            )(
                            6 as uint8_t,
                            result as *mut zval,
                            op1 as *mut zval,
                            op2 as *mut zval,
                        ) as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        return SUCCESS;
                    }
                }
                op1_lval = zendi_try_get_long(op1, &raw mut failed);
                if failed as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    zend_binop_error(
                        b"<<\0" as *const u8 as *const ::core::ffi::c_char,
                        op1,
                        op2,
                    );
                    if result != op1 {
                        (*result).u1.type_info = IS_UNDEF as uint32_t;
                    }
                    return FAILURE;
                }
            }
        }
    } else {
        op1_lval = (*op1).value.lval;
    }
    let mut current_block_38: u64;
    if (zval_get_type(op2) as ::core::ffi::c_int != 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut failed_0: bool = false;
        if zval_get_type(op2) as ::core::ffi::c_int == IS_REFERENCE {
            op2 = &raw mut (*(*op2).value.ref_0).val as *mut zval;
            if zval_get_type(op2) as ::core::ffi::c_int == IS_LONG {
                op2_lval = (*op2).value.lval;
                current_block_38 = 7226443171521532240;
            } else {
                current_block_38 = 14763689060501151050;
            }
        } else {
            current_block_38 = 14763689060501151050;
        }
        match current_block_38 {
            7226443171521532240 => {}
            _ => {
                if (zval_get_type(op2) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    && (*(*(*op2).value.obj).handlers).do_operation.is_some()
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    && (SUCCESS as ::core::ffi::c_int
                        == (*(*(*op2).value.obj).handlers)
                            .do_operation
                            .expect(
                                "non-null function pointer",
                            )(
                            6 as uint8_t,
                            result as *mut zval,
                            op1 as *mut zval,
                            op2 as *mut zval,
                        ) as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                {
                    return SUCCESS;
                }
                op2_lval = zendi_try_get_long(op2, &raw mut failed_0);
                if failed_0 as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    zend_binop_error(
                        b"<<\0" as *const u8 as *const ::core::ffi::c_char,
                        op1,
                        op2,
                    );
                    if result != op1 {
                        (*result).u1.type_info = IS_UNDEF as uint32_t;
                    }
                    return FAILURE;
                }
            }
        }
    } else {
        op2_lval = (*op2).value.lval;
    }
    if (op2_lval as zend_ulong
        >= (8 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as zend_ulong)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if (op2_lval > 0 as zend_long) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            if op1 == result {
                zval_ptr_dtor(result as *mut zval);
            }
            let mut __z: *mut zval = result;
            (*__z).value.lval = 0 as zend_long;
            (*__z).u1.type_info = IS_LONG as uint32_t;
            return SUCCESS;
        } else {
            if !executor_globals.current_execute_data.is_null()
                && !compiler_globals.in_compilation
            {
                zend_throw_exception_ex(
                    zend_ce_arithmetic_error,
                    0 as zend_long,
                    b"Bit shift by negative number\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            } else {
                zend_error_noreturn(
                    E_ERROR,
                    b"Bit shift by negative number\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            if op1 != result {
                (*result).u1.type_info = IS_UNDEF as uint32_t;
            }
            return FAILURE;
        }
    }
    if op1 == result {
        zval_ptr_dtor(result as *mut zval);
    }
    let mut __z_0: *mut zval = result;
    (*__z_0).value.lval = ((op1_lval as zend_ulong) << op2_lval) as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn shift_right_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    let mut op1_lval: zend_long = 0;
    let mut op2_lval: zend_long = 0;
    let mut current_block_19: u64;
    if (zval_get_type(op1) as ::core::ffi::c_int != 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut failed: bool = false;
        if zval_get_type(op1) as ::core::ffi::c_int == IS_REFERENCE {
            op1 = &raw mut (*(*op1).value.ref_0).val as *mut zval;
            if zval_get_type(op1) as ::core::ffi::c_int == IS_LONG {
                op1_lval = (*op1).value.lval;
                current_block_19 = 224731115979188411;
            } else {
                current_block_19 = 15619007995458559411;
            }
        } else {
            current_block_19 = 15619007995458559411;
        }
        match current_block_19 {
            224731115979188411 => {}
            _ => {
                if (zval_get_type(op1) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    && (*(*(*op1).value.obj).handlers).do_operation.is_some()
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if (SUCCESS as ::core::ffi::c_int
                        == (*(*(*op1).value.obj).handlers)
                            .do_operation
                            .expect(
                                "non-null function pointer",
                            )(
                            7 as uint8_t,
                            result as *mut zval,
                            op1 as *mut zval,
                            op2 as *mut zval,
                        ) as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        return SUCCESS;
                    }
                }
                op1_lval = zendi_try_get_long(op1, &raw mut failed);
                if failed as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    zend_binop_error(
                        b">>\0" as *const u8 as *const ::core::ffi::c_char,
                        op1,
                        op2,
                    );
                    if result != op1 {
                        (*result).u1.type_info = IS_UNDEF as uint32_t;
                    }
                    return FAILURE;
                }
            }
        }
    } else {
        op1_lval = (*op1).value.lval;
    }
    let mut current_block_38: u64;
    if (zval_get_type(op2) as ::core::ffi::c_int != 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut failed_0: bool = false;
        if zval_get_type(op2) as ::core::ffi::c_int == IS_REFERENCE {
            op2 = &raw mut (*(*op2).value.ref_0).val as *mut zval;
            if zval_get_type(op2) as ::core::ffi::c_int == IS_LONG {
                op2_lval = (*op2).value.lval;
                current_block_38 = 7226443171521532240;
            } else {
                current_block_38 = 14763689060501151050;
            }
        } else {
            current_block_38 = 14763689060501151050;
        }
        match current_block_38 {
            7226443171521532240 => {}
            _ => {
                if (zval_get_type(op2) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    && (*(*(*op2).value.obj).handlers).do_operation.is_some()
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    && (SUCCESS as ::core::ffi::c_int
                        == (*(*(*op2).value.obj).handlers)
                            .do_operation
                            .expect(
                                "non-null function pointer",
                            )(
                            7 as uint8_t,
                            result as *mut zval,
                            op1 as *mut zval,
                            op2 as *mut zval,
                        ) as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                {
                    return SUCCESS;
                }
                op2_lval = zendi_try_get_long(op2, &raw mut failed_0);
                if failed_0 as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    zend_binop_error(
                        b">>\0" as *const u8 as *const ::core::ffi::c_char,
                        op1,
                        op2,
                    );
                    if result != op1 {
                        (*result).u1.type_info = IS_UNDEF as uint32_t;
                    }
                    return FAILURE;
                }
            }
        }
    } else {
        op2_lval = (*op2).value.lval;
    }
    if (op2_lval as zend_ulong
        >= (8 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as zend_ulong)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if (op2_lval > 0 as zend_long) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            if op1 == result {
                zval_ptr_dtor(result as *mut zval);
            }
            let mut __z: *mut zval = result;
            (*__z).value.lval = (if op1_lval < 0 as zend_long {
                -(1 as ::core::ffi::c_int)
            } else {
                0 as ::core::ffi::c_int
            }) as zend_long;
            (*__z).u1.type_info = IS_LONG as uint32_t;
            return SUCCESS;
        } else {
            if !executor_globals.current_execute_data.is_null()
                && !compiler_globals.in_compilation
            {
                zend_throw_exception_ex(
                    zend_ce_arithmetic_error,
                    0 as zend_long,
                    b"Bit shift by negative number\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            } else {
                zend_error_noreturn(
                    E_ERROR,
                    b"Bit shift by negative number\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            if op1 != result {
                (*result).u1.type_info = IS_UNDEF as uint32_t;
            }
            return FAILURE;
        }
    }
    if op1 == result {
        zval_ptr_dtor(result as *mut zval);
    }
    let mut __z_0: *mut zval = result;
    (*__z_0).value.lval = op1_lval >> op2_lval;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn concat_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    let mut current_block: u64;
    let mut orig_op1: *mut zval = op1;
    let mut op1_string: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut op2_string: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut free_op1_string: bool = false_0 != 0;
    let mut free_op2_string: bool = false_0 != 0;
    if (zval_get_type(op1) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        op1_string = (*op1).value.str_0 as *mut zend_string;
        current_block = 15925075030174552612;
    } else {
        if zval_get_type(op1) as ::core::ffi::c_int == IS_REFERENCE {
            op1 = &raw mut (*(*op1).value.ref_0).val as *mut zval;
            if zval_get_type(op1) as ::core::ffi::c_int == IS_STRING {
                op1_string = (*op1).value.str_0 as *mut zend_string;
                current_block = 15925075030174552612;
            } else {
                current_block = 17216689946888361452;
            }
        } else {
            current_block = 17216689946888361452;
        }
        match current_block {
            15925075030174552612 => {}
            _ => {
                if (zval_get_type(op1) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    && (*(*(*op1).value.obj).handlers).do_operation.is_some()
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if (SUCCESS as ::core::ffi::c_int
                        == (*(*(*op1).value.obj).handlers)
                            .do_operation
                            .expect(
                                "non-null function pointer",
                            )(
                            8 as uint8_t,
                            result as *mut zval,
                            op1 as *mut zval,
                            op2 as *mut zval,
                        ) as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        return SUCCESS;
                    }
                } else if (zval_get_type(op2) as ::core::ffi::c_int
                    == 8 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                    && (*(*(*op2).value.obj).handlers).do_operation.is_some()
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    && (SUCCESS as ::core::ffi::c_int
                        == (*(*(*op2).value.obj).handlers)
                            .do_operation
                            .expect(
                                "non-null function pointer",
                            )(
                            8 as uint8_t,
                            result as *mut zval,
                            op1 as *mut zval,
                            op2 as *mut zval,
                        ) as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                {
                    return SUCCESS
                }
                op1_string = zval_try_get_string_func(op1);
                if op1_string.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if orig_op1 != result {
                        (*result).u1.type_info = IS_UNDEF as uint32_t;
                    }
                    return FAILURE;
                }
                free_op1_string = true_0 != 0;
                if result == op1 {
                    if (op1 == op2) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        op2_string = op1_string;
                        current_block = 9627623479216730126;
                    } else {
                        current_block = 15925075030174552612;
                    }
                } else {
                    current_block = 15925075030174552612;
                }
            }
        }
    }
    match current_block {
        15925075030174552612 => {
            let mut current_block_46: u64;
            if (zval_get_type(op2) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                op2_string = (*op2).value.str_0 as *mut zend_string;
            } else {
                if zval_get_type(op2) as ::core::ffi::c_int == IS_REFERENCE {
                    op2 = &raw mut (*(*op2).value.ref_0).val as *mut zval;
                    if zval_get_type(op2) as ::core::ffi::c_int == IS_STRING {
                        op2_string = (*op2).value.str_0 as *mut zend_string;
                        current_block_46 = 3689906465960840878;
                    } else {
                        current_block_46 = 11385396242402735691;
                    }
                } else {
                    current_block_46 = 11385396242402735691;
                }
                match current_block_46 {
                    3689906465960840878 => {}
                    _ => {
                        if !free_op1_string {
                            op1_string = zend_string_copy(op1_string as *mut zend_string)
                                as *mut zend_string;
                            free_op1_string = true_0 != 0;
                        }
                        if (zval_get_type(op2) as ::core::ffi::c_int
                            == 8 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                            && (*(*(*op2).value.obj).handlers).do_operation.is_some()
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            && (SUCCESS as ::core::ffi::c_int
                                == (*(*(*op2).value.obj).handlers)
                                    .do_operation
                                    .expect(
                                        "non-null function pointer",
                                    )(
                                    8 as uint8_t,
                                    result as *mut zval,
                                    op1 as *mut zval,
                                    op2 as *mut zval,
                                ) as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                        {
                            return SUCCESS;
                        }
                        op2_string = zval_try_get_string_func(op2);
                        if op2_string.is_null() as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            zend_string_release_ex(
                                op1_string as *mut zend_string,
                                false_0 != 0,
                            );
                            if orig_op1 != result {
                                (*result).u1.type_info = IS_UNDEF as uint32_t;
                            }
                            return FAILURE;
                        }
                        free_op2_string = true_0 != 0;
                    }
                }
            }
        }
        _ => {}
    }
    if ((*op1_string).len == 0 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        if (result != op2
            || zval_get_type(result) as ::core::ffi::c_int != 6 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            if result == orig_op1 {
                i_zval_ptr_dtor(result as *mut zval);
            }
            if free_op2_string {
                let mut __z: *mut zval = result;
                let mut __s: *mut zend_string = op2_string;
                (*__z).value.str_0 = __s as *mut zend_string;
                (*__z).u1.type_info = (if zval_gc_flags((*__s).gc.u.type_info)
                    & IS_STR_INTERNED as uint32_t != 0
                {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
                free_op2_string = false_0 != 0;
            } else {
                let mut __z_0: *mut zval = result;
                let mut __s_0: *mut zend_string = op2_string;
                (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                if zval_gc_flags((*__s_0).gc.u.type_info) & IS_STR_INTERNED as uint32_t
                    != 0
                {
                    (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                } else {
                    zend_gc_addref(&raw mut (*__s_0).gc);
                    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
                }
            }
        }
    } else if ((*op2_string).len == 0 as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if (result != op1
            || zval_get_type(result) as ::core::ffi::c_int != 6 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            if result == orig_op1 {
                i_zval_ptr_dtor(result as *mut zval);
            }
            if free_op1_string {
                let mut __z_1: *mut zval = result;
                let mut __s_1: *mut zend_string = op1_string;
                (*__z_1).value.str_0 = __s_1 as *mut zend_string;
                (*__z_1).u1.type_info = (if zval_gc_flags((*__s_1).gc.u.type_info)
                    & IS_STR_INTERNED as uint32_t != 0
                {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
                free_op1_string = false_0 != 0;
            } else {
                let mut __z_2: *mut zval = result;
                let mut __s_2: *mut zend_string = op1_string;
                (*__z_2).value.str_0 = __s_2 as *mut zend_string;
                if zval_gc_flags((*__s_2).gc.u.type_info) & IS_STR_INTERNED as uint32_t
                    != 0
                {
                    (*__z_2).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                } else {
                    zend_gc_addref(&raw mut (*__s_2).gc);
                    (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
                }
            }
        }
    } else {
        let mut op1_len: size_t = (*op1_string).len;
        let mut op2_len: size_t = (*op2_string).len;
        let mut result_len: size_t = op1_len.wrapping_add(op2_len);
        let mut result_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut flags: uint32_t = zval_gc_flags((*op1_string).gc.u.type_info)
            & zval_gc_flags((*op2_string).gc.u.type_info)
            & ZSTR_COPYABLE_CONCAT_PROPERTIES as uint32_t;
        if (op1_len
            > (18446744073709551615 as size_t)
                .wrapping_sub(
                    (24 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
                .wrapping_sub(op2_len)) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            if free_op1_string {
                zend_string_release_ex(op1_string as *mut zend_string, false_0 != 0);
            }
            if free_op2_string {
                zend_string_release_ex(op2_string as *mut zend_string, false_0 != 0);
            }
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"String size overflow\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if orig_op1 != result {
                (*result).u1.type_info = IS_UNDEF as uint32_t;
            }
            return FAILURE;
        }
        if result == op1 {
            if free_op1_string {
                i_zval_ptr_dtor(result as *mut zval);
                (*result).u1.type_info = IS_NULL as uint32_t;
                free_op1_string = false_0 != 0;
            }
            result_str = zend_string_extend(
                op1_string as *mut zend_string,
                result_len,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            if op1_string == op2_string {
                if free_op2_string {
                    zend_string_release_ex(op2_string as *mut zend_string, false_0 != 0);
                    free_op2_string = false_0 != 0;
                }
                op2_string = result_str;
            }
        } else {
            result_str = zend_string_alloc(result_len, 0 as ::core::ffi::c_int != 0)
                as *mut zend_string;
            memcpy(
                &raw mut (*result_str).val as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                &raw mut (*op1_string).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                op1_len,
            );
            if result == orig_op1 {
                i_zval_ptr_dtor(result as *mut zval);
            }
        }
        (*result_str).gc.u.type_info |= flags << GC_FLAGS_SHIFT;
        let mut __z_3: *mut zval = result;
        let mut __s_3: *mut zend_string = result_str;
        (*__z_3).value.str_0 = __s_3 as *mut zend_string;
        (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
        memcpy(
            (&raw mut (*result_str).val as *mut ::core::ffi::c_char)
                .offset(op1_len as isize) as *mut ::core::ffi::c_void,
            &raw mut (*op2_string).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            op2_len,
        );
        *(&raw mut (*result_str).val as *mut ::core::ffi::c_char)
            .offset(result_len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
    if free_op1_string {
        zend_string_release_ex(op1_string as *mut zend_string, false_0 != 0);
    }
    if free_op2_string {
        zend_string_release_ex(op2_string as *mut zend_string, false_0 != 0);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn string_compare_function_ex(
    mut op1: *mut zval,
    mut op2: *mut zval,
    mut case_insensitive: bool,
) -> ::core::ffi::c_int {
    let mut tmp_str1: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut tmp_str2: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut str1: *mut zend_string = zval_get_tmp_string(
        op1 as *mut zval,
        &raw mut tmp_str1,
    );
    let mut str2: *mut zend_string = zval_get_tmp_string(
        op2 as *mut zval,
        &raw mut tmp_str2,
    );
    let mut ret: ::core::ffi::c_int = 0;
    if case_insensitive {
        ret = zend_binary_strcasecmp(
            &raw mut (*str1).val as *mut ::core::ffi::c_char,
            (*str1).len,
            &raw mut (*str2).val as *mut ::core::ffi::c_char,
            (*str2).len,
        );
    } else {
        ret = zend_binary_strcmp(
            &raw mut (*str1).val as *mut ::core::ffi::c_char,
            (*str1).len,
            &raw mut (*str2).val as *mut ::core::ffi::c_char,
            (*str2).len,
        );
    }
    zend_tmp_string_release(tmp_str1);
    zend_tmp_string_release(tmp_str2);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn string_compare_function(
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> ::core::ffi::c_int {
    if (zval_get_type(op1) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && (zval_get_type(op2) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if (*op1).value.str_0 == (*op2).value.str_0 {
            return 0 as ::core::ffi::c_int
        } else {
            return zend_binary_strcmp(
                &raw mut (*(*op1).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*op1).value.str_0).len,
                &raw mut (*(*op2).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*op2).value.str_0).len,
            )
        }
    } else {
        let mut tmp_str1: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut tmp_str2: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut str1: *mut zend_string = zval_get_tmp_string(
            op1 as *mut zval,
            &raw mut tmp_str1,
        );
        let mut str2: *mut zend_string = zval_get_tmp_string(
            op2 as *mut zval,
            &raw mut tmp_str2,
        );
        let mut ret: ::core::ffi::c_int = zend_binary_strcmp(
            &raw mut (*str1).val as *mut ::core::ffi::c_char,
            (*str1).len,
            &raw mut (*str2).val as *mut ::core::ffi::c_char,
            (*str2).len,
        );
        zend_tmp_string_release(tmp_str1);
        zend_tmp_string_release(tmp_str2);
        return ret;
    };
}
#[no_mangle]
pub unsafe extern "C" fn string_case_compare_function(
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> ::core::ffi::c_int {
    if (zval_get_type(op1) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && (zval_get_type(op2) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if (*op1).value.str_0 == (*op2).value.str_0 {
            return 0 as ::core::ffi::c_int
        } else {
            return zend_binary_strcasecmp(
                &raw mut (*(*op1).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*op1).value.str_0).len,
                &raw mut (*(*op2).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*op2).value.str_0).len,
            )
        }
    } else {
        let mut tmp_str1: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut tmp_str2: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut str1: *mut zend_string = zval_get_tmp_string(
            op1 as *mut zval,
            &raw mut tmp_str1,
        );
        let mut str2: *mut zend_string = zval_get_tmp_string(
            op2 as *mut zval,
            &raw mut tmp_str2,
        );
        let mut ret: ::core::ffi::c_int = zend_binary_strcasecmp(
            &raw mut (*str1).val as *mut ::core::ffi::c_char,
            (*str1).len,
            &raw mut (*str2).val as *mut ::core::ffi::c_char,
            (*str2).len,
        );
        zend_tmp_string_release(tmp_str1);
        zend_tmp_string_release(tmp_str2);
        return ret;
    };
}
#[no_mangle]
pub unsafe extern "C" fn string_locale_compare_function(
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> ::core::ffi::c_int {
    let mut tmp_str1: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut tmp_str2: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut str1: *mut zend_string = zval_get_tmp_string(
        op1 as *mut zval,
        &raw mut tmp_str1,
    );
    let mut str2: *mut zend_string = zval_get_tmp_string(
        op2 as *mut zval,
        &raw mut tmp_str2,
    );
    let mut ret: ::core::ffi::c_int = strcoll(
        &raw mut (*str1).val as *mut ::core::ffi::c_char,
        &raw mut (*str2).val as *mut ::core::ffi::c_char,
    );
    zend_tmp_string_release(tmp_str1);
    zend_tmp_string_release(tmp_str2);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn numeric_compare_function(
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> ::core::ffi::c_int {
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    d1 = zval_get_double(op1);
    d2 = zval_get_double(op2);
    return if d1 == d2 {
        0 as ::core::ffi::c_int
    } else if d1 < d2 {
        -(1 as ::core::ffi::c_int)
    } else {
        1 as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn compare_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    let mut __z: *mut zval = result;
    (*__z).value.lval = zend_compare(op1, op2) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return SUCCESS;
}
unsafe extern "C" fn compare_long_to_string(
    mut lval: zend_long,
    mut str: *mut zend_string,
) -> ::core::ffi::c_int {
    let mut str_lval: zend_long = 0;
    let mut str_dval: ::core::ffi::c_double = 0.;
    let mut type_0: uint8_t = is_numeric_string(
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len,
        &raw mut str_lval,
        &raw mut str_dval,
        0 as ::core::ffi::c_int != 0,
    );
    if type_0 as ::core::ffi::c_int == IS_LONG {
        return if lval > str_lval {
            1 as ::core::ffi::c_int
        } else if lval < str_lval {
            -(1 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        };
    }
    if type_0 as ::core::ffi::c_int == IS_DOUBLE {
        return if lval as ::core::ffi::c_double == str_dval {
            0 as ::core::ffi::c_int
        } else if (lval as ::core::ffi::c_double) < str_dval {
            -(1 as ::core::ffi::c_int)
        } else {
            1 as ::core::ffi::c_int
        };
    }
    let mut lval_as_str: *mut zend_string = zend_long_to_str(lval);
    let mut cmp_result: ::core::ffi::c_int = zend_binary_strcmp(
        &raw mut (*lval_as_str).val as *mut ::core::ffi::c_char,
        (*lval_as_str).len,
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len,
    );
    zend_string_release(lval_as_str as *mut zend_string);
    return if cmp_result != 0 {
        if cmp_result < 0 as ::core::ffi::c_int {
            -(1 as ::core::ffi::c_int)
        } else {
            1 as ::core::ffi::c_int
        }
    } else {
        0 as ::core::ffi::c_int
    };
}
unsafe extern "C" fn compare_double_to_string(
    mut dval: ::core::ffi::c_double,
    mut str: *mut zend_string,
) -> ::core::ffi::c_int {
    let mut str_lval: zend_long = 0;
    let mut str_dval: ::core::ffi::c_double = 0.;
    let mut type_0: uint8_t = is_numeric_string(
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len,
        &raw mut str_lval,
        &raw mut str_dval,
        0 as ::core::ffi::c_int != 0,
    );
    if type_0 as ::core::ffi::c_int == IS_LONG {
        return if dval == str_lval as ::core::ffi::c_double {
            0 as ::core::ffi::c_int
        } else if dval < str_lval as ::core::ffi::c_double {
            -(1 as ::core::ffi::c_int)
        } else {
            1 as ::core::ffi::c_int
        };
    }
    if type_0 as ::core::ffi::c_int == IS_DOUBLE {
        return if dval == str_dval {
            0 as ::core::ffi::c_int
        } else if dval < str_dval {
            -(1 as ::core::ffi::c_int)
        } else {
            1 as ::core::ffi::c_int
        };
    }
    let mut dval_as_str: *mut zend_string = zend_double_to_str(dval);
    let mut cmp_result: ::core::ffi::c_int = zend_binary_strcmp(
        &raw mut (*dval_as_str).val as *mut ::core::ffi::c_char,
        (*dval_as_str).len,
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len,
    );
    zend_string_release(dval_as_str as *mut zend_string);
    return if cmp_result != 0 {
        if cmp_result < 0 as ::core::ffi::c_int {
            -(1 as ::core::ffi::c_int)
        } else {
            1 as ::core::ffi::c_int
        }
    } else {
        0 as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_compare(
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> ::core::ffi::c_int {
    let mut converted: bool = false_0 != 0;
    let mut op1_copy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut op2_copy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    loop {
        match (zval_get_type(op1) as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | zval_get_type(op2) as ::core::ffi::c_int
        {
            68 => {
                return if (*op1).value.lval > (*op2).value.lval {
                    1 as ::core::ffi::c_int
                } else if (*op1).value.lval < (*op2).value.lval {
                    -(1 as ::core::ffi::c_int)
                } else {
                    0 as ::core::ffi::c_int
                };
            }
            84 => {
                return if (*op1).value.dval == (*op2).value.lval as ::core::ffi::c_double
                {
                    0 as ::core::ffi::c_int
                } else if (*op1).value.dval < (*op2).value.lval as ::core::ffi::c_double
                {
                    -(1 as ::core::ffi::c_int)
                } else {
                    1 as ::core::ffi::c_int
                };
            }
            69 => {
                return if (*op1).value.lval as ::core::ffi::c_double == (*op2).value.dval
                {
                    0 as ::core::ffi::c_int
                } else if ((*op1).value.lval as ::core::ffi::c_double)
                    < (*op2).value.dval
                {
                    -(1 as ::core::ffi::c_int)
                } else {
                    1 as ::core::ffi::c_int
                };
            }
            85 => {
                return if (*op1).value.dval == (*op2).value.dval {
                    0 as ::core::ffi::c_int
                } else if (*op1).value.dval < (*op2).value.dval {
                    -(1 as ::core::ffi::c_int)
                } else {
                    1 as ::core::ffi::c_int
                };
            }
            119 => return zend_compare_arrays(op1, op2),
            17 | 18 | 33 | 34 | 51 => return 0 as ::core::ffi::c_int,
            19 => return -(1 as ::core::ffi::c_int),
            49 => return 1 as ::core::ffi::c_int,
            102 => {
                if (*op1).value.str_0 == (*op2).value.str_0 {
                    return 0 as ::core::ffi::c_int;
                }
                return zendi_smart_strcmp(
                    (*op1).value.str_0 as *mut zend_string,
                    (*op2).value.str_0 as *mut zend_string,
                );
            }
            22 => {
                return if (*(*op2).value.str_0).len == 0 as size_t {
                    0 as ::core::ffi::c_int
                } else {
                    -(1 as ::core::ffi::c_int)
                };
            }
            97 => {
                return if (*(*op1).value.str_0).len == 0 as size_t {
                    0 as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                };
            }
            70 => {
                return compare_long_to_string(
                    (*op1).value.lval,
                    (*op2).value.str_0 as *mut zend_string,
                );
            }
            100 => {
                return -compare_long_to_string(
                    (*op2).value.lval,
                    (*op1).value.str_0 as *mut zend_string,
                );
            }
            86 => {
                if (*op1).value.dval.is_nan() as i32 != 0 {
                    return 1 as ::core::ffi::c_int;
                }
                return compare_double_to_string(
                    (*op1).value.dval,
                    (*op2).value.str_0 as *mut zend_string,
                );
            }
            101 => {
                if (*op2).value.dval.is_nan() as i32 != 0 {
                    return 1 as ::core::ffi::c_int;
                }
                return -compare_double_to_string(
                    (*op2).value.dval,
                    (*op1).value.str_0 as *mut zend_string,
                );
            }
            129 => return 1 as ::core::ffi::c_int,
            24 => return -(1 as ::core::ffi::c_int),
            _ => {
                if zval_get_type(op1) as ::core::ffi::c_int == IS_REFERENCE {
                    op1 = &raw mut (*(*op1).value.ref_0).val as *mut zval;
                } else if zval_get_type(op2) as ::core::ffi::c_int == IS_REFERENCE {
                    op2 = &raw mut (*(*op2).value.ref_0).val as *mut zval;
                } else {
                    if zval_get_type(op1) as ::core::ffi::c_int == IS_OBJECT
                        || zval_get_type(op2) as ::core::ffi::c_int == IS_OBJECT
                    {
                        let mut object: *mut zval = ::core::ptr::null_mut::<zval>();
                        let mut other: *mut zval = ::core::ptr::null_mut::<zval>();
                        if zval_get_type(op1) as ::core::ffi::c_int == IS_OBJECT {
                            object = op1;
                            other = op2;
                        } else {
                            object = op2;
                            other = op1;
                        }
                        if (zval_get_type(other) as ::core::ffi::c_int
                            == 8 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            if (*object).value.obj == (*other).value.obj {
                                return 0 as ::core::ffi::c_int;
                            }
                        } else if zval_get_type(other) as ::core::ffi::c_int == IS_TRUE
                            || zval_get_type(other) as ::core::ffi::c_int == IS_FALSE
                        {
                            let mut casted: zval = _zval_struct {
                                value: _zend_value { lval: 0 },
                                u1: C2RustUnnamed_0 { type_info: 0 },
                                u2: C2RustUnnamed { next: 0 },
                            };
                            if (*(*(*object).value.obj).handlers)
                                .cast_object
                                .expect(
                                    "non-null function pointer",
                                )(
                                (*object).value.obj as *mut zend_object,
                                &raw mut casted,
                                _IS_BOOL,
                            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
                            {
                                return if object == op1 {
                                    1 as ::core::ffi::c_int
                                } else {
                                    -(1 as ::core::ffi::c_int)
                                };
                            }
                            let mut ret: ::core::ffi::c_int = if object == op1 {
                                zend_compare(&raw mut casted, other)
                            } else {
                                zend_compare(other, &raw mut casted)
                            };
                            return ret;
                        }
                        return (*(*(*object).value.obj).handlers)
                            .compare
                            .expect(
                                "non-null function pointer",
                            )(op1 as *mut zval, op2 as *mut zval);
                    }
                    if !converted {
                        if (zval_get_type(op1) as ::core::ffi::c_int
                            == 5 as ::core::ffi::c_int
                            && (*op1).value.dval.is_nan() as i32 != 0
                            || zval_get_type(op2) as ::core::ffi::c_int
                                == 5 as ::core::ffi::c_int
                                && (*op2).value.dval.is_nan() as i32 != 0)
                            as ::core::ffi::c_int as ::core::ffi::c_long != 0
                        {
                            if (zval_get_type(op1) as ::core::ffi::c_int) < IS_TRUE {
                                return -(1 as ::core::ffi::c_int)
                            } else if zval_get_type(op1) as ::core::ffi::c_int == IS_TRUE
                                || zval_get_type(op2) as ::core::ffi::c_int == IS_TRUE
                            {
                                return 0 as ::core::ffi::c_int
                            } else if (zval_get_type(op2) as ::core::ffi::c_int)
                                < IS_TRUE
                            {
                                return 1 as ::core::ffi::c_int
                            } else if zval_get_type(op1) as ::core::ffi::c_int
                                != IS_DOUBLE
                            {
                                op1 = _zendi_convert_scalar_to_number_silent(
                                    op1,
                                    &raw mut op1_copy,
                                );
                                converted = true_0 != 0;
                            } else if zval_get_type(op2) as ::core::ffi::c_int
                                != IS_DOUBLE
                            {
                                op2 = _zendi_convert_scalar_to_number_silent(
                                    op2,
                                    &raw mut op2_copy,
                                );
                                converted = true_0 != 0;
                            }
                        } else if (zval_get_type(op1) as ::core::ffi::c_int) < IS_TRUE {
                            return if zend_is_true(op2) as ::core::ffi::c_int != 0 {
                                -(1 as ::core::ffi::c_int)
                            } else {
                                0 as ::core::ffi::c_int
                            }
                        } else if zval_get_type(op1) as ::core::ffi::c_int == IS_TRUE {
                            return if zend_is_true(op2) as ::core::ffi::c_int != 0 {
                                0 as ::core::ffi::c_int
                            } else {
                                1 as ::core::ffi::c_int
                            }
                        } else if (zval_get_type(op2) as ::core::ffi::c_int) < IS_TRUE {
                            return if zend_is_true(op1) as ::core::ffi::c_int != 0 {
                                1 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }
                        } else if zval_get_type(op2) as ::core::ffi::c_int == IS_TRUE {
                            return if zend_is_true(op1) as ::core::ffi::c_int != 0 {
                                0 as ::core::ffi::c_int
                            } else {
                                -(1 as ::core::ffi::c_int)
                            }
                        } else {
                            op1 = _zendi_convert_scalar_to_number_silent(
                                op1,
                                &raw mut op1_copy,
                            );
                            op2 = _zendi_convert_scalar_to_number_silent(
                                op2,
                                &raw mut op2_copy,
                            );
                            if !executor_globals.exception.is_null() {
                                return 1 as ::core::ffi::c_int;
                            }
                            converted = true_0 != 0;
                        }
                    } else if zval_get_type(op1) as ::core::ffi::c_int == IS_ARRAY {
                        return 1 as ::core::ffi::c_int
                    } else if zval_get_type(op2) as ::core::ffi::c_int == IS_ARRAY {
                        return -(1 as ::core::ffi::c_int)
                    } else {
                        unreachable!();
                    }
                }
            }
        }
    };
}
unsafe extern "C" fn hash_zval_identical_function(
    mut z1: *mut zval,
    mut z2: *mut zval,
) -> ::core::ffi::c_int {
    if (zval_get_type(z1) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        z1 = &raw mut (*(*z1).value.ref_0).val as *mut zval;
    }
    if (zval_get_type(z2) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        z2 = &raw mut (*(*z2).value.ref_0).val as *mut zval;
    }
    return fast_is_not_identical_function(z1 as *mut zval, z2 as *mut zval)
        as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zend_is_identical(
    mut op1: *const zval,
    mut op2: *const zval,
) -> bool {
    if zval_get_type(op1) as ::core::ffi::c_int
        != zval_get_type(op2) as ::core::ffi::c_int
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    match zval_get_type(op1) as ::core::ffi::c_int {
        IS_NULL | IS_FALSE | IS_TRUE => return 1 as ::core::ffi::c_int != 0,
        IS_LONG => return (*op1).value.lval == (*op2).value.lval,
        IS_RESOURCE => return (*op1).value.res == (*op2).value.res,
        IS_DOUBLE => return (*op1).value.dval == (*op2).value.dval,
        IS_STRING => return zend_string_equals((*op1).value.str_0, (*op2).value.str_0),
        IS_ARRAY => {
            return (*op1).value.arr == (*op2).value.arr
                || zend_hash_compare(
                    (*op1).value.arr as *mut HashTable,
                    (*op2).value.arr as *mut HashTable,
                    ::core::mem::transmute::<
                        Option<
                            unsafe extern "C" fn(
                                *mut zval,
                                *mut zval,
                            ) -> ::core::ffi::c_int,
                        >,
                        compare_func_t,
                    >(
                        Some(
                            hash_zval_identical_function
                                as unsafe extern "C" fn(
                                    *mut zval,
                                    *mut zval,
                                ) -> ::core::ffi::c_int,
                        ),
                    ),
                    1 as ::core::ffi::c_int != 0,
                ) == 0 as ::core::ffi::c_int;
        }
        IS_OBJECT => return (*op1).value.obj == (*op2).value.obj,
        _ => return 0 as ::core::ffi::c_int != 0,
    };
}
#[no_mangle]
pub unsafe extern "C" fn is_identical_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    (*result).u1.type_info = (if zend_is_identical(op1, op2) as ::core::ffi::c_int != 0 {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn is_not_identical_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    (*result).u1.type_info = (if !zend_is_identical(op1, op2) {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn is_equal_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    (*result).u1.type_info = (if zend_compare(op1, op2) == 0 as ::core::ffi::c_int {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn is_not_equal_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    (*result).u1.type_info = (if zend_compare(op1, op2) != 0 as ::core::ffi::c_int {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn is_smaller_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    (*result).u1.type_info = (if zend_compare(op1, op2) < 0 as ::core::ffi::c_int {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn is_smaller_or_equal_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    (*result).u1.type_info = (if zend_compare(op1, op2) <= 0 as ::core::ffi::c_int {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_class_implements_interface(
    mut class_ce: *const zend_class_entry,
    mut interface_ce: *const zend_class_entry,
) -> bool {
    let mut i: uint32_t = 0;
    if (*class_ce).num_interfaces != 0 {
        i = 0 as uint32_t;
        while i < (*class_ce).num_interfaces {
            if *(*class_ce).c2rust_unnamed_1.interfaces.offset(i as isize)
                == interface_ce as *mut zend_class_entry
            {
                return 1 as ::core::ffi::c_int != 0;
            }
            i = i.wrapping_add(1);
        }
    }
    return 0 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn instanceof_function_slow(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    if (*ce).ce_flags & ZEND_ACC_INTERFACE as uint32_t != 0 {
        let mut i: uint32_t = 0;
        if (*instance_ce).num_interfaces != 0 {
            i = 0 as uint32_t;
            while i < (*instance_ce).num_interfaces {
                if *(*instance_ce).c2rust_unnamed_1.interfaces.offset(i as isize)
                    == ce as *mut zend_class_entry
                {
                    return 1 as ::core::ffi::c_int != 0;
                }
                i = i.wrapping_add(1);
            }
        }
        return 0 as ::core::ffi::c_int != 0;
    } else {
        loop {
            instance_ce = (*instance_ce).c2rust_unnamed.parent;
            if instance_ce == ce {
                return 1 as ::core::ffi::c_int != 0;
            }
            if instance_ce.is_null() {
                return 0 as ::core::ffi::c_int != 0;
            }
        }
    };
}
pub const LOWER_CASE: ::core::ffi::c_int = 1;
pub const UPPER_CASE: ::core::ffi::c_int = 2;
pub const NUMERIC: ::core::ffi::c_int = 3;
#[no_mangle]
pub unsafe extern "C" fn zend_string_only_has_ascii_alphanumeric(
    mut str: *const zend_string,
) -> bool {
    let mut p: *const ::core::ffi::c_char = &raw const (*str).val
        as *const ::core::ffi::c_char;
    let mut e: *const ::core::ffi::c_char = (&raw const (*str).val
        as *const ::core::ffi::c_char)
        .offset((*str).len as isize);
    while p < e {
        let fresh12 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_char = *fresh12;
        if ((c as ::core::ffi::c_int) < '0' as i32
            || c as ::core::ffi::c_int > 'z' as i32
            || (c as ::core::ffi::c_int) < 'a' as i32
                && c as ::core::ffi::c_int > 'Z' as i32
            || (c as ::core::ffi::c_int) < 'A' as i32
                && c as ::core::ffi::c_int > '9' as i32) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return false_0 != 0;
        }
    }
    return true_0 != 0;
}
unsafe extern "C" fn increment_string(mut str: *mut zval) -> bool {
    let mut carry: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut pos: size_t = (*(*str).value.str_0).len.wrapping_sub(1 as size_t);
    let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut t: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut last: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ch: ::core::ffi::c_int = 0;
    let mut zstr: *mut zend_string = (*str).value.str_0 as *mut zend_string;
    zend_string_addref(zstr as *mut zend_string);
    zend_error(
        E_DEPRECATED,
        b"Increment on non-numeric string is deprecated, use str_increment() instead\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    if !executor_globals.exception.is_null() {
        zend_string_release(zstr as *mut zend_string);
        return false_0 != 0;
    }
    zval_ptr_dtor(str as *mut zval);
    let mut __z: *mut zval = str;
    let mut __s: *mut zend_string = zstr;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if zval_gc_flags((*__s).gc.u.type_info)
        & IS_STR_INTERNED as uint32_t != 0
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    if ((*(*str).value.str_0).len == 0 as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zval_ptr_dtor(str as *mut zval);
        let mut _c: ::core::ffi::c_char = '1' as i32 as ::core::ffi::c_char;
        let mut __z_0: *mut zval = str;
        let mut __s_0: *mut zend_string = zend_one_char_string[_c as zend_uchar
            as usize];
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return true_0 != 0;
    }
    if !((*str).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int) {
        (*str).value.str_0 = zend_string_init(
            &raw mut (*(*str).value.str_0).val as *mut ::core::ffi::c_char,
            (*(*str).value.str_0).len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*str).u1.type_info = IS_STRING_EX as uint32_t;
    } else if zval_refcount_p(str) > 1 as uint32_t {
        let mut orig_str: *mut zend_string = (*str).value.str_0 as *mut zend_string;
        (*str).value.str_0 = zend_string_init(
            &raw mut (*(*str).value.str_0).val as *mut ::core::ffi::c_char,
            (*(*str).value.str_0).len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        zend_gc_delref(&raw mut (*orig_str).gc);
    } else {
        zend_string_forget_hash_val((*str).value.str_0 as *mut zend_string);
    }
    s = &raw mut (*(*str).value.str_0).val as *mut ::core::ffi::c_char;
    loop {
        ch = *s.offset(pos as isize) as ::core::ffi::c_int;
        if ch >= 'a' as i32 && ch <= 'z' as i32 {
            if ch == 'z' as i32 {
                *s.offset(pos as isize) = 'a' as i32 as ::core::ffi::c_char;
                carry = 1 as ::core::ffi::c_int;
            } else {
                let ref mut fresh13 = *s.offset(pos as isize);
                *fresh13 += 1;
                carry = 0 as ::core::ffi::c_int;
            }
            last = LOWER_CASE;
        } else if ch >= 'A' as i32 && ch <= 'Z' as i32 {
            if ch == 'Z' as i32 {
                *s.offset(pos as isize) = 'A' as i32 as ::core::ffi::c_char;
                carry = 1 as ::core::ffi::c_int;
            } else {
                let ref mut fresh14 = *s.offset(pos as isize);
                *fresh14 += 1;
                carry = 0 as ::core::ffi::c_int;
            }
            last = UPPER_CASE;
        } else if ch >= '0' as i32 && ch <= '9' as i32 {
            if ch == '9' as i32 {
                *s.offset(pos as isize) = '0' as i32 as ::core::ffi::c_char;
                carry = 1 as ::core::ffi::c_int;
            } else {
                let ref mut fresh15 = *s.offset(pos as isize);
                *fresh15 += 1;
                carry = 0 as ::core::ffi::c_int;
            }
            last = NUMERIC;
        } else {
            carry = 0 as ::core::ffi::c_int;
            break;
        }
        if carry == 0 as ::core::ffi::c_int {
            break;
        }
        let fresh16 = pos;
        pos = pos.wrapping_sub(1);
        if !(fresh16 > 0 as size_t) {
            break;
        }
    }
    if carry != 0 {
        t = zend_string_alloc(
            (*(*str).value.str_0).len.wrapping_add(1 as size_t),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        memcpy(
            (&raw mut (*t).val as *mut ::core::ffi::c_char)
                .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
            &raw mut (*(*str).value.str_0).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            (*(*str).value.str_0).len,
        );
        *(&raw mut (*t).val as *mut ::core::ffi::c_char)
            .offset((*(*str).value.str_0).len.wrapping_add(1 as size_t) as isize) = '\0'
            as i32 as ::core::ffi::c_char;
        match last {
            NUMERIC => {
                *(&raw mut (*t).val as *mut ::core::ffi::c_char)
                    .offset(0 as ::core::ffi::c_int as isize) = '1' as i32
                    as ::core::ffi::c_char;
            }
            UPPER_CASE => {
                *(&raw mut (*t).val as *mut ::core::ffi::c_char)
                    .offset(0 as ::core::ffi::c_int as isize) = 'A' as i32
                    as ::core::ffi::c_char;
            }
            LOWER_CASE => {
                *(&raw mut (*t).val as *mut ::core::ffi::c_char)
                    .offset(0 as ::core::ffi::c_int as isize) = 'a' as i32
                    as ::core::ffi::c_char;
            }
            _ => {}
        }
        zend_string_free((*str).value.str_0 as *mut zend_string);
        let mut __z_1: *mut zval = str;
        let mut __s_1: *mut zend_string = t;
        (*__z_1).value.str_0 = __s_1 as *mut zend_string;
        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn increment_function(mut op1: *mut zval) -> zend_result {
    let mut current_block: u64;
    loop {
        match zval_get_type(op1) as ::core::ffi::c_int {
            IS_LONG => {
                fast_long_increment_function(op1 as *mut zval);
                current_block = 17239133558811367971;
                break;
            }
            IS_DOUBLE => {
                (*op1).value.dval = (*op1).value.dval
                    + 1 as ::core::ffi::c_int as ::core::ffi::c_double;
                current_block = 17239133558811367971;
                break;
            }
            IS_NULL => {
                let mut __z: *mut zval = op1;
                (*__z).value.lval = 1 as zend_long;
                (*__z).u1.type_info = IS_LONG as uint32_t;
                current_block = 17239133558811367971;
                break;
            }
            IS_STRING => {
                let mut lval: zend_long = 0;
                let mut dval: ::core::ffi::c_double = 0.;
                match is_numeric_str_function(
                    (*op1).value.str_0,
                    &raw mut lval,
                    &raw mut dval,
                ) as ::core::ffi::c_int
                {
                    IS_LONG => {
                        zval_ptr_dtor_str(op1 as *mut zval);
                        if lval == ZEND_LONG_MAX as zend_long {
                            let mut d: ::core::ffi::c_double = lval
                                as ::core::ffi::c_double;
                            let mut __z_0: *mut zval = op1;
                            (*__z_0).value.dval = d
                                + 1 as ::core::ffi::c_int as ::core::ffi::c_double;
                            (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
                        } else {
                            let mut __z_1: *mut zval = op1;
                            (*__z_1).value.lval = lval + 1 as zend_long;
                            (*__z_1).u1.type_info = IS_LONG as uint32_t;
                        }
                    }
                    IS_DOUBLE => {
                        zval_ptr_dtor_str(op1 as *mut zval);
                        let mut __z_2: *mut zval = op1;
                        (*__z_2).value.dval = dval
                            + 1 as ::core::ffi::c_int as ::core::ffi::c_double;
                        (*__z_2).u1.type_info = IS_DOUBLE as uint32_t;
                    }
                    _ => {
                        increment_string(op1);
                        if !executor_globals.exception.is_null() {
                            return FAILURE;
                        }
                    }
                }
                current_block = 17239133558811367971;
                break;
            }
            IS_FALSE | IS_TRUE => {
                let mut copy: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut _z1: *mut zval = &raw mut copy;
                let mut _z2: *const zval = op1;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                zend_error(
                    E_WARNING,
                    b"Increment on type bool has no effect, this will change in the next major version of PHP\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                zval_ptr_dtor(op1 as *mut zval);
                let mut _z1_0: *mut zval = op1;
                let mut _z2_0: *const zval = &raw mut copy;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if !executor_globals.exception.is_null() {
                    return FAILURE;
                }
                current_block = 17239133558811367971;
                break;
            }
            IS_REFERENCE => {
                op1 = &raw mut (*(*op1).value.ref_0).val as *mut zval;
            }
            IS_OBJECT => {
                if (*(*(*op1).value.obj).handlers).do_operation.is_some() {
                    let mut op2: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut __z_3: *mut zval = &raw mut op2;
                    (*__z_3).value.lval = 1 as zend_long;
                    (*__z_3).u1.type_info = IS_LONG as uint32_t;
                    if (*(*(*op1).value.obj).handlers)
                        .do_operation
                        .expect(
                            "non-null function pointer",
                        )(
                        ZEND_ADD as uint8_t,
                        op1 as *mut zval,
                        op1 as *mut zval,
                        &raw mut op2,
                    ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
                    {
                        return SUCCESS;
                    }
                }
                let mut tmp: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                if !((*(*(*op1).value.obj).handlers)
                    .cast_object
                    .expect(
                        "non-null function pointer",
                    )((*op1).value.obj as *mut zend_object, &raw mut tmp, _IS_NUMBER)
                    as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int)
                {
                    current_block = 6548954709582466594;
                    break;
                }
                zval_ptr_dtor(op1 as *mut zval);
                let mut _z1_1: *mut zval = op1;
                let mut _z2_1: *const zval = &raw mut tmp;
                let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                (*_z1_1).value.counted = _gc_1;
                (*_z1_1).u1.type_info = _t_1;
            }
            IS_RESOURCE | IS_ARRAY => {
                current_block = 6548954709582466594;
                break;
            }
            _ => {
                unreachable!();
            }
        }
    }
    match current_block {
        17239133558811367971 => return SUCCESS,
        _ => {
            zend_type_error(
                b"Cannot increment %s\0" as *const u8 as *const ::core::ffi::c_char,
                zend_zval_value_name(op1),
            );
            return FAILURE;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn decrement_function(mut op1: *mut zval) -> zend_result {
    let mut current_block: u64;
    let mut lval: zend_long = 0;
    let mut dval: ::core::ffi::c_double = 0.;
    loop {
        match zval_get_type(op1) as ::core::ffi::c_int {
            IS_LONG => {
                fast_long_decrement_function(op1 as *mut zval);
                current_block = 2220405792722996547;
                break;
            }
            IS_DOUBLE => {
                (*op1).value.dval = (*op1).value.dval
                    - 1 as ::core::ffi::c_int as ::core::ffi::c_double;
                current_block = 2220405792722996547;
                break;
            }
            IS_STRING => {
                if (*(*op1).value.str_0).len == 0 as size_t {
                    current_block = 735147466149431745;
                    break;
                } else {
                    current_block = 1856101646708284338;
                    break;
                }
            }
            IS_NULL => {
                let mut copy: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut _z1: *mut zval = &raw mut copy;
                let mut _z2: *const zval = op1;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                zend_error(
                    E_WARNING,
                    b"Decrement on type null has no effect, this will change in the next major version of PHP\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                zval_ptr_dtor(op1 as *mut zval);
                let mut _z1_0: *mut zval = op1;
                let mut _z2_0: *const zval = &raw mut copy;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if !executor_globals.exception.is_null() {
                    return FAILURE;
                }
                current_block = 2220405792722996547;
                break;
            }
            IS_FALSE | IS_TRUE => {
                let mut copy_0: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut _z1_1: *mut zval = &raw mut copy_0;
                let mut _z2_1: *const zval = op1;
                let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                (*_z1_1).value.counted = _gc_1;
                (*_z1_1).u1.type_info = _t_1;
                zend_error(
                    E_WARNING,
                    b"Decrement on type bool has no effect, this will change in the next major version of PHP\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                zval_ptr_dtor(op1 as *mut zval);
                let mut _z1_2: *mut zval = op1;
                let mut _z2_2: *const zval = &raw mut copy_0;
                let mut _gc_2: *mut zend_refcounted = (*_z2_2).value.counted;
                let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
                (*_z1_2).value.counted = _gc_2;
                (*_z1_2).u1.type_info = _t_2;
                if !executor_globals.exception.is_null() {
                    return FAILURE;
                }
                current_block = 2220405792722996547;
                break;
            }
            IS_REFERENCE => {
                op1 = &raw mut (*(*op1).value.ref_0).val as *mut zval;
            }
            IS_OBJECT => {
                if (*(*(*op1).value.obj).handlers).do_operation.is_some() {
                    let mut op2: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut __z_4: *mut zval = &raw mut op2;
                    (*__z_4).value.lval = 1 as zend_long;
                    (*__z_4).u1.type_info = IS_LONG as uint32_t;
                    if (*(*(*op1).value.obj).handlers)
                        .do_operation
                        .expect(
                            "non-null function pointer",
                        )(
                        ZEND_SUB as uint8_t,
                        op1 as *mut zval,
                        op1 as *mut zval,
                        &raw mut op2,
                    ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
                    {
                        return SUCCESS;
                    }
                }
                let mut tmp: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                if !((*(*(*op1).value.obj).handlers)
                    .cast_object
                    .expect(
                        "non-null function pointer",
                    )((*op1).value.obj as *mut zend_object, &raw mut tmp, _IS_NUMBER)
                    as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int)
                {
                    current_block = 6485337191799250355;
                    break;
                }
                zval_ptr_dtor(op1 as *mut zval);
                let mut _z1_3: *mut zval = op1;
                let mut _z2_3: *const zval = &raw mut tmp;
                let mut _gc_3: *mut zend_refcounted = (*_z2_3).value.counted;
                let mut _t_3: uint32_t = (*_z2_3).u1.type_info;
                (*_z1_3).value.counted = _gc_3;
                (*_z1_3).u1.type_info = _t_3;
            }
            IS_RESOURCE | IS_ARRAY => {
                current_block = 6485337191799250355;
                break;
            }
            _ => {
                unreachable!();
            }
        }
    }
    match current_block {
        735147466149431745 => {
            zend_error(
                E_DEPRECATED,
                b"Decrement on empty string is deprecated as non-numeric\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            if !executor_globals.exception.is_null() {
                return FAILURE;
            }
            zval_ptr_dtor(op1 as *mut zval);
            let mut __z: *mut zval = op1;
            (*__z).value.lval = -(1 as ::core::ffi::c_int) as zend_long;
            (*__z).u1.type_info = IS_LONG as uint32_t;
        }
        6485337191799250355 => {
            zend_type_error(
                b"Cannot decrement %s\0" as *const u8 as *const ::core::ffi::c_char,
                zend_zval_value_name(op1),
            );
            return FAILURE;
        }
        1856101646708284338 => {
            match is_numeric_str_function(
                (*op1).value.str_0,
                &raw mut lval,
                &raw mut dval,
            ) as ::core::ffi::c_int
            {
                IS_LONG => {
                    zval_ptr_dtor_str(op1 as *mut zval);
                    if lval == ZEND_LONG_MIN as zend_long {
                        let mut d: ::core::ffi::c_double = lval as ::core::ffi::c_double;
                        let mut __z_0: *mut zval = op1;
                        (*__z_0).value.dval = d
                            - 1 as ::core::ffi::c_int as ::core::ffi::c_double;
                        (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
                    } else {
                        let mut __z_1: *mut zval = op1;
                        (*__z_1).value.lval = lval - 1 as zend_long;
                        (*__z_1).u1.type_info = IS_LONG as uint32_t;
                    }
                }
                IS_DOUBLE => {
                    zval_ptr_dtor_str(op1 as *mut zval);
                    let mut __z_2: *mut zval = op1;
                    (*__z_2).value.dval = dval
                        - 1 as ::core::ffi::c_int as ::core::ffi::c_double;
                    (*__z_2).u1.type_info = IS_DOUBLE as uint32_t;
                }
                _ => {
                    let mut zstr: *mut zend_string = (*op1).value.str_0
                        as *mut zend_string;
                    zend_string_addref(zstr as *mut zend_string);
                    zend_error(
                        E_DEPRECATED,
                        b"Decrement on non-numeric string has no effect and is deprecated\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    if !executor_globals.exception.is_null() {
                        zend_string_release(zstr as *mut zend_string);
                        return FAILURE;
                    }
                    zval_ptr_dtor(op1 as *mut zval);
                    let mut __z_3: *mut zval = op1;
                    let mut __s: *mut zend_string = zstr;
                    (*__z_3).value.str_0 = __s as *mut zend_string;
                    (*__z_3).u1.type_info = (if zval_gc_flags((*__s).gc.u.type_info)
                        & IS_STR_INTERNED as uint32_t != 0
                    {
                        IS_INTERNED_STRING_EX
                    } else {
                        IS_STRING_EX
                    }) as uint32_t;
                }
            }
        }
        _ => {}
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_is_true(mut op: *const zval) -> bool {
    return i_zend_is_true(op as *const zval);
}
#[no_mangle]
pub unsafe extern "C" fn zend_object_is_true(mut op: *const zval) -> bool {
    let mut zobj: *mut zend_object = (*op).value.obj as *mut zend_object;
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if (*(*zobj).handlers)
        .cast_object
        .expect("non-null function pointer")(zobj, &raw mut tmp, _IS_BOOL)
        as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        return zval_get_type(&raw mut tmp) as ::core::ffi::c_int == IS_TRUE;
    }
    zend_error(
        E_RECOVERABLE_ERROR,
        b"Object of class %s could not be converted to bool\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut (*(*(*zobj).ce).name).val as *mut ::core::ffi::c_char,
    );
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_current_locale() {
    if __ctype_get_mb_cur_max() > 1 as size_t {
        let mut charmap: *const ::core::ffi::c_char = nl_langinfo(
            CODESET as ::core::ffi::c_int as nl_item,
        );
        compiler_globals.variable_width_locale = 1 as ::core::ffi::c_int != 0;
        compiler_globals.ascii_compatible_locale = 0 as ::core::ffi::c_int != 0;
        if !charmap.is_null() {
            let mut len: size_t = strlen(charmap);
            static mut ascii_compatible_charmaps: [*const ::core::ffi::c_char; 3] = [
                b"utf-8\0" as *const u8 as *const ::core::ffi::c_char,
                b"utf8\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            ];
            let mut p: *mut *const ::core::ffi::c_char = ::core::ptr::null_mut::<
                *const ::core::ffi::c_char,
            >();
            p = &raw mut ascii_compatible_charmaps as *mut *const ::core::ffi::c_char;
            while !(*p).is_null() {
                if zend_binary_strcasecmp(charmap, len, *p, strlen(*p))
                    == 0 as ::core::ffi::c_int
                {
                    compiler_globals.ascii_compatible_locale = 1 as ::core::ffi::c_int
                        != 0;
                    break;
                } else {
                    p = p.offset(1);
                }
            }
        }
    } else {
        compiler_globals.variable_width_locale = 0 as ::core::ffi::c_int != 0;
        compiler_globals.ascii_compatible_locale = 1 as ::core::ffi::c_int != 0;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_reset_lc_ctype_locale() {
    if setlocale(LC_CTYPE, b"C.UTF-8\0" as *const u8 as *const ::core::ffi::c_char)
        .is_null()
    {
        setlocale(LC_CTYPE, b"C\0" as *const u8 as *const ::core::ffi::c_char);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_str_tolower_impl(
    mut dest: *mut ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    let mut p: *mut ::core::ffi::c_uchar = str as *mut ::core::ffi::c_uchar;
    let mut q: *mut ::core::ffi::c_uchar = dest as *mut ::core::ffi::c_uchar;
    let mut end: *mut ::core::ffi::c_uchar = p.offset(length as isize);
    if length >= BLOCKCONV_STRIDE {
        let blconv_offset: __m128i = _mm_set1_epi8(
            (SCHAR_MIN - 'A' as i32) as ::core::ffi::c_schar as ::core::ffi::c_char,
        ) as __m128i;
        let blconv_threshold: __m128i = _mm_set1_epi8(
            (SCHAR_MIN + ('Z' as i32 - 'A' as i32) + 1 as ::core::ffi::c_int)
                as ::core::ffi::c_char,
        ) as __m128i;
        let blconv_delta: __m128i = _mm_set1_epi8(
            ('a' as i32 - 'A' as i32) as ::core::ffi::c_char,
        ) as __m128i;
        loop {
            let mut blconv_operand: __m128i = _mm_loadu_si128(p as *mut __m128i);
            let mut blconv_mask: __m128i = _mm_cmplt_epi8(
                _mm_add_epi8(blconv_operand, blconv_offset),
                blconv_threshold,
            );
            let mut blconv_add: __m128i = _mm_and_si128(blconv_mask, blconv_delta);
            let mut blconv_result: __m128i = _mm_add_epi8(blconv_operand, blconv_add);
            _mm_storeu_si128(q as *mut __m128i_u, blconv_result);
            p = p.offset(BLOCKCONV_STRIDE as isize);
            q = q.offset(BLOCKCONV_STRIDE as isize);
            if !(p.offset(BLOCKCONV_STRIDE as isize) <= end) {
                break;
            }
        }
    }
    while p < end {
        let fresh24 = p;
        p = p.offset(1);
        let fresh25 = q;
        q = q.offset(1);
        *fresh25 = zend_tolower_map[*fresh24 as usize];
    }
}
#[inline(always)]
unsafe extern "C" fn zend_str_toupper_impl(
    mut dest: *mut ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    let mut p: *mut ::core::ffi::c_uchar = str as *mut ::core::ffi::c_uchar;
    let mut q: *mut ::core::ffi::c_uchar = dest as *mut ::core::ffi::c_uchar;
    let mut end: *mut ::core::ffi::c_uchar = p.offset(length as isize);
    if length >= BLOCKCONV_STRIDE {
        let blconv_offset: __m128i = _mm_set1_epi8(
            (SCHAR_MIN - 'a' as i32) as ::core::ffi::c_schar as ::core::ffi::c_char,
        ) as __m128i;
        let blconv_threshold: __m128i = _mm_set1_epi8(
            (SCHAR_MIN + ('z' as i32 - 'a' as i32) + 1 as ::core::ffi::c_int)
                as ::core::ffi::c_char,
        ) as __m128i;
        let blconv_delta: __m128i = _mm_set1_epi8(
            ('A' as i32 - 'a' as i32) as ::core::ffi::c_char,
        ) as __m128i;
        loop {
            let mut blconv_operand: __m128i = _mm_loadu_si128(p as *mut __m128i);
            let mut blconv_mask: __m128i = _mm_cmplt_epi8(
                _mm_add_epi8(blconv_operand, blconv_offset),
                blconv_threshold,
            );
            let mut blconv_add: __m128i = _mm_and_si128(blconv_mask, blconv_delta);
            let mut blconv_result: __m128i = _mm_add_epi8(blconv_operand, blconv_add);
            _mm_storeu_si128(q as *mut __m128i_u, blconv_result);
            p = p.offset(BLOCKCONV_STRIDE as isize);
            q = q.offset(BLOCKCONV_STRIDE as isize);
            if !(p.offset(BLOCKCONV_STRIDE as isize) <= end) {
                break;
            }
        }
    }
    while p < end {
        let fresh26 = p;
        p = p.offset(1);
        let fresh27 = q;
        q = q.offset(1);
        *fresh27 = zend_toupper_map[*fresh26 as usize];
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_str_tolower_copy(
    mut dest: *mut ::core::ffi::c_char,
    mut source: *const ::core::ffi::c_char,
    mut length: size_t,
) -> *mut ::core::ffi::c_char {
    zend_str_tolower_impl(dest, source, length);
    *dest.offset(length as isize) = '\0' as i32 as ::core::ffi::c_char;
    return dest;
}
#[no_mangle]
pub unsafe extern "C" fn zend_str_toupper_copy(
    mut dest: *mut ::core::ffi::c_char,
    mut source: *const ::core::ffi::c_char,
    mut length: size_t,
) -> *mut ::core::ffi::c_char {
    zend_str_toupper_impl(dest, source, length);
    *dest.offset(length as isize) = '\0' as i32 as ::core::ffi::c_char;
    return dest;
}
#[no_mangle]
pub unsafe extern "C" fn zend_str_tolower_dup(
    mut source: *const ::core::ffi::c_char,
    mut length: size_t,
) -> *mut ::core::ffi::c_char {
    return zend_str_tolower_copy(
        (if 0 != 0 {
            if length.wrapping_add(1 as size_t) <= 8 as size_t {
                _emalloc_8()
            } else if length.wrapping_add(1 as size_t) <= 16 as size_t {
                _emalloc_16()
            } else if length.wrapping_add(1 as size_t) <= 24 as size_t {
                _emalloc_24()
            } else if length.wrapping_add(1 as size_t) <= 32 as size_t {
                _emalloc_32()
            } else if length.wrapping_add(1 as size_t) <= 40 as size_t {
                _emalloc_40()
            } else if length.wrapping_add(1 as size_t) <= 48 as size_t {
                _emalloc_48()
            } else if length.wrapping_add(1 as size_t) <= 56 as size_t {
                _emalloc_56()
            } else if length.wrapping_add(1 as size_t) <= 64 as size_t {
                _emalloc_64()
            } else if length.wrapping_add(1 as size_t) <= 80 as size_t {
                _emalloc_80()
            } else if length.wrapping_add(1 as size_t) <= 96 as size_t {
                _emalloc_96()
            } else if length.wrapping_add(1 as size_t) <= 112 as size_t {
                _emalloc_112()
            } else if length.wrapping_add(1 as size_t) <= 128 as size_t {
                _emalloc_128()
            } else if length.wrapping_add(1 as size_t) <= 160 as size_t {
                _emalloc_160()
            } else if length.wrapping_add(1 as size_t) <= 192 as size_t {
                _emalloc_192()
            } else if length.wrapping_add(1 as size_t) <= 224 as size_t {
                _emalloc_224()
            } else if length.wrapping_add(1 as size_t) <= 256 as size_t {
                _emalloc_256()
            } else if length.wrapping_add(1 as size_t) <= 320 as size_t {
                _emalloc_320()
            } else if length.wrapping_add(1 as size_t) <= 384 as size_t {
                _emalloc_384()
            } else if length.wrapping_add(1 as size_t) <= 448 as size_t {
                _emalloc_448()
            } else if length.wrapping_add(1 as size_t) <= 512 as size_t {
                _emalloc_512()
            } else if length.wrapping_add(1 as size_t) <= 640 as size_t {
                _emalloc_640()
            } else if length.wrapping_add(1 as size_t) <= 768 as size_t {
                _emalloc_768()
            } else if length.wrapping_add(1 as size_t) <= 896 as size_t {
                _emalloc_896()
            } else if length.wrapping_add(1 as size_t) <= 1024 as size_t {
                _emalloc_1024()
            } else if length.wrapping_add(1 as size_t) <= 1280 as size_t {
                _emalloc_1280()
            } else if length.wrapping_add(1 as size_t) <= 1536 as size_t {
                _emalloc_1536()
            } else if length.wrapping_add(1 as size_t) <= 1792 as size_t {
                _emalloc_1792()
            } else if length.wrapping_add(1 as size_t) <= 2048 as size_t {
                _emalloc_2048()
            } else if length.wrapping_add(1 as size_t) <= 2560 as size_t {
                _emalloc_2560()
            } else if length.wrapping_add(1 as size_t) <= 3072 as size_t {
                _emalloc_3072()
            } else if length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(length.wrapping_add(1 as size_t))
            } else {
                _emalloc_huge(length.wrapping_add(1 as size_t))
            }
        } else {
            _emalloc(length.wrapping_add(1 as size_t))
        }) as *mut ::core::ffi::c_char,
        source,
        length,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_str_toupper_dup(
    mut source: *const ::core::ffi::c_char,
    mut length: size_t,
) -> *mut ::core::ffi::c_char {
    return zend_str_toupper_copy(
        (if 0 != 0 {
            if length.wrapping_add(1 as size_t) <= 8 as size_t {
                _emalloc_8()
            } else if length.wrapping_add(1 as size_t) <= 16 as size_t {
                _emalloc_16()
            } else if length.wrapping_add(1 as size_t) <= 24 as size_t {
                _emalloc_24()
            } else if length.wrapping_add(1 as size_t) <= 32 as size_t {
                _emalloc_32()
            } else if length.wrapping_add(1 as size_t) <= 40 as size_t {
                _emalloc_40()
            } else if length.wrapping_add(1 as size_t) <= 48 as size_t {
                _emalloc_48()
            } else if length.wrapping_add(1 as size_t) <= 56 as size_t {
                _emalloc_56()
            } else if length.wrapping_add(1 as size_t) <= 64 as size_t {
                _emalloc_64()
            } else if length.wrapping_add(1 as size_t) <= 80 as size_t {
                _emalloc_80()
            } else if length.wrapping_add(1 as size_t) <= 96 as size_t {
                _emalloc_96()
            } else if length.wrapping_add(1 as size_t) <= 112 as size_t {
                _emalloc_112()
            } else if length.wrapping_add(1 as size_t) <= 128 as size_t {
                _emalloc_128()
            } else if length.wrapping_add(1 as size_t) <= 160 as size_t {
                _emalloc_160()
            } else if length.wrapping_add(1 as size_t) <= 192 as size_t {
                _emalloc_192()
            } else if length.wrapping_add(1 as size_t) <= 224 as size_t {
                _emalloc_224()
            } else if length.wrapping_add(1 as size_t) <= 256 as size_t {
                _emalloc_256()
            } else if length.wrapping_add(1 as size_t) <= 320 as size_t {
                _emalloc_320()
            } else if length.wrapping_add(1 as size_t) <= 384 as size_t {
                _emalloc_384()
            } else if length.wrapping_add(1 as size_t) <= 448 as size_t {
                _emalloc_448()
            } else if length.wrapping_add(1 as size_t) <= 512 as size_t {
                _emalloc_512()
            } else if length.wrapping_add(1 as size_t) <= 640 as size_t {
                _emalloc_640()
            } else if length.wrapping_add(1 as size_t) <= 768 as size_t {
                _emalloc_768()
            } else if length.wrapping_add(1 as size_t) <= 896 as size_t {
                _emalloc_896()
            } else if length.wrapping_add(1 as size_t) <= 1024 as size_t {
                _emalloc_1024()
            } else if length.wrapping_add(1 as size_t) <= 1280 as size_t {
                _emalloc_1280()
            } else if length.wrapping_add(1 as size_t) <= 1536 as size_t {
                _emalloc_1536()
            } else if length.wrapping_add(1 as size_t) <= 1792 as size_t {
                _emalloc_1792()
            } else if length.wrapping_add(1 as size_t) <= 2048 as size_t {
                _emalloc_2048()
            } else if length.wrapping_add(1 as size_t) <= 2560 as size_t {
                _emalloc_2560()
            } else if length.wrapping_add(1 as size_t) <= 3072 as size_t {
                _emalloc_3072()
            } else if length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(length.wrapping_add(1 as size_t))
            } else {
                _emalloc_huge(length.wrapping_add(1 as size_t))
            }
        } else {
            _emalloc(length.wrapping_add(1 as size_t))
        }) as *mut ::core::ffi::c_char,
        source,
        length,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_str_tolower(
    mut str: *mut ::core::ffi::c_char,
    mut length: size_t,
) {
    zend_str_tolower_impl(str, str as *const ::core::ffi::c_char, length);
}
#[no_mangle]
pub unsafe extern "C" fn zend_str_toupper(
    mut str: *mut ::core::ffi::c_char,
    mut length: size_t,
) {
    zend_str_toupper_impl(str, str as *const ::core::ffi::c_char, length);
}
#[no_mangle]
pub unsafe extern "C" fn zend_str_tolower_dup_ex(
    mut source: *const ::core::ffi::c_char,
    mut length: size_t,
) -> *mut ::core::ffi::c_char {
    let mut p: *const ::core::ffi::c_uchar = source as *const ::core::ffi::c_uchar;
    let mut end: *const ::core::ffi::c_uchar = p.offset(length as isize);
    while p < end {
        if *p as ::core::ffi::c_int
            != zend_tolower_map[*p as usize] as ::core::ffi::c_int
        {
            let mut res: *mut ::core::ffi::c_char = (if 0 != 0 {
                if length.wrapping_add(1 as size_t) <= 8 as size_t {
                    _emalloc_8()
                } else if length.wrapping_add(1 as size_t) <= 16 as size_t {
                    _emalloc_16()
                } else if length.wrapping_add(1 as size_t) <= 24 as size_t {
                    _emalloc_24()
                } else if length.wrapping_add(1 as size_t) <= 32 as size_t {
                    _emalloc_32()
                } else if length.wrapping_add(1 as size_t) <= 40 as size_t {
                    _emalloc_40()
                } else if length.wrapping_add(1 as size_t) <= 48 as size_t {
                    _emalloc_48()
                } else if length.wrapping_add(1 as size_t) <= 56 as size_t {
                    _emalloc_56()
                } else if length.wrapping_add(1 as size_t) <= 64 as size_t {
                    _emalloc_64()
                } else if length.wrapping_add(1 as size_t) <= 80 as size_t {
                    _emalloc_80()
                } else if length.wrapping_add(1 as size_t) <= 96 as size_t {
                    _emalloc_96()
                } else if length.wrapping_add(1 as size_t) <= 112 as size_t {
                    _emalloc_112()
                } else if length.wrapping_add(1 as size_t) <= 128 as size_t {
                    _emalloc_128()
                } else if length.wrapping_add(1 as size_t) <= 160 as size_t {
                    _emalloc_160()
                } else if length.wrapping_add(1 as size_t) <= 192 as size_t {
                    _emalloc_192()
                } else if length.wrapping_add(1 as size_t) <= 224 as size_t {
                    _emalloc_224()
                } else if length.wrapping_add(1 as size_t) <= 256 as size_t {
                    _emalloc_256()
                } else if length.wrapping_add(1 as size_t) <= 320 as size_t {
                    _emalloc_320()
                } else if length.wrapping_add(1 as size_t) <= 384 as size_t {
                    _emalloc_384()
                } else if length.wrapping_add(1 as size_t) <= 448 as size_t {
                    _emalloc_448()
                } else if length.wrapping_add(1 as size_t) <= 512 as size_t {
                    _emalloc_512()
                } else if length.wrapping_add(1 as size_t) <= 640 as size_t {
                    _emalloc_640()
                } else if length.wrapping_add(1 as size_t) <= 768 as size_t {
                    _emalloc_768()
                } else if length.wrapping_add(1 as size_t) <= 896 as size_t {
                    _emalloc_896()
                } else if length.wrapping_add(1 as size_t) <= 1024 as size_t {
                    _emalloc_1024()
                } else if length.wrapping_add(1 as size_t) <= 1280 as size_t {
                    _emalloc_1280()
                } else if length.wrapping_add(1 as size_t) <= 1536 as size_t {
                    _emalloc_1536()
                } else if length.wrapping_add(1 as size_t) <= 1792 as size_t {
                    _emalloc_1792()
                } else if length.wrapping_add(1 as size_t) <= 2048 as size_t {
                    _emalloc_2048()
                } else if length.wrapping_add(1 as size_t) <= 2560 as size_t {
                    _emalloc_2560()
                } else if length.wrapping_add(1 as size_t) <= 3072 as size_t {
                    _emalloc_3072()
                } else if length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                    _emalloc_large(length.wrapping_add(1 as size_t))
                } else {
                    _emalloc_huge(length.wrapping_add(1 as size_t))
                }
            } else {
                _emalloc(length.wrapping_add(1 as size_t))
            }) as *mut ::core::ffi::c_char;
            let mut r: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
                ::core::ffi::c_uchar,
            >();
            if p != source as *const ::core::ffi::c_uchar {
                memcpy(
                    res as *mut ::core::ffi::c_void,
                    source as *const ::core::ffi::c_void,
                    p.offset_from(source as *const ::core::ffi::c_uchar)
                        as ::core::ffi::c_long as size_t,
                );
            }
            r = (p as *mut ::core::ffi::c_uchar)
                .offset(res.offset_from(source) as ::core::ffi::c_long as isize);
            zend_str_tolower_impl(
                r as *mut ::core::ffi::c_char,
                p as *const ::core::ffi::c_char,
                end.offset_from(p) as ::core::ffi::c_long as size_t,
            );
            *res.offset(length as isize) = '\0' as i32 as ::core::ffi::c_char;
            return res;
        }
        p = p.offset(1);
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_str_toupper_dup_ex(
    mut source: *const ::core::ffi::c_char,
    mut length: size_t,
) -> *mut ::core::ffi::c_char {
    let mut p: *const ::core::ffi::c_uchar = source as *const ::core::ffi::c_uchar;
    let mut end: *const ::core::ffi::c_uchar = p.offset(length as isize);
    while p < end {
        if *p as ::core::ffi::c_int
            != zend_toupper_map[*p as usize] as ::core::ffi::c_int
        {
            let mut res: *mut ::core::ffi::c_char = (if 0 != 0 {
                if length.wrapping_add(1 as size_t) <= 8 as size_t {
                    _emalloc_8()
                } else if length.wrapping_add(1 as size_t) <= 16 as size_t {
                    _emalloc_16()
                } else if length.wrapping_add(1 as size_t) <= 24 as size_t {
                    _emalloc_24()
                } else if length.wrapping_add(1 as size_t) <= 32 as size_t {
                    _emalloc_32()
                } else if length.wrapping_add(1 as size_t) <= 40 as size_t {
                    _emalloc_40()
                } else if length.wrapping_add(1 as size_t) <= 48 as size_t {
                    _emalloc_48()
                } else if length.wrapping_add(1 as size_t) <= 56 as size_t {
                    _emalloc_56()
                } else if length.wrapping_add(1 as size_t) <= 64 as size_t {
                    _emalloc_64()
                } else if length.wrapping_add(1 as size_t) <= 80 as size_t {
                    _emalloc_80()
                } else if length.wrapping_add(1 as size_t) <= 96 as size_t {
                    _emalloc_96()
                } else if length.wrapping_add(1 as size_t) <= 112 as size_t {
                    _emalloc_112()
                } else if length.wrapping_add(1 as size_t) <= 128 as size_t {
                    _emalloc_128()
                } else if length.wrapping_add(1 as size_t) <= 160 as size_t {
                    _emalloc_160()
                } else if length.wrapping_add(1 as size_t) <= 192 as size_t {
                    _emalloc_192()
                } else if length.wrapping_add(1 as size_t) <= 224 as size_t {
                    _emalloc_224()
                } else if length.wrapping_add(1 as size_t) <= 256 as size_t {
                    _emalloc_256()
                } else if length.wrapping_add(1 as size_t) <= 320 as size_t {
                    _emalloc_320()
                } else if length.wrapping_add(1 as size_t) <= 384 as size_t {
                    _emalloc_384()
                } else if length.wrapping_add(1 as size_t) <= 448 as size_t {
                    _emalloc_448()
                } else if length.wrapping_add(1 as size_t) <= 512 as size_t {
                    _emalloc_512()
                } else if length.wrapping_add(1 as size_t) <= 640 as size_t {
                    _emalloc_640()
                } else if length.wrapping_add(1 as size_t) <= 768 as size_t {
                    _emalloc_768()
                } else if length.wrapping_add(1 as size_t) <= 896 as size_t {
                    _emalloc_896()
                } else if length.wrapping_add(1 as size_t) <= 1024 as size_t {
                    _emalloc_1024()
                } else if length.wrapping_add(1 as size_t) <= 1280 as size_t {
                    _emalloc_1280()
                } else if length.wrapping_add(1 as size_t) <= 1536 as size_t {
                    _emalloc_1536()
                } else if length.wrapping_add(1 as size_t) <= 1792 as size_t {
                    _emalloc_1792()
                } else if length.wrapping_add(1 as size_t) <= 2048 as size_t {
                    _emalloc_2048()
                } else if length.wrapping_add(1 as size_t) <= 2560 as size_t {
                    _emalloc_2560()
                } else if length.wrapping_add(1 as size_t) <= 3072 as size_t {
                    _emalloc_3072()
                } else if length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                    _emalloc_large(length.wrapping_add(1 as size_t))
                } else {
                    _emalloc_huge(length.wrapping_add(1 as size_t))
                }
            } else {
                _emalloc(length.wrapping_add(1 as size_t))
            }) as *mut ::core::ffi::c_char;
            let mut r: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
                ::core::ffi::c_uchar,
            >();
            if p != source as *const ::core::ffi::c_uchar {
                memcpy(
                    res as *mut ::core::ffi::c_void,
                    source as *const ::core::ffi::c_void,
                    p.offset_from(source as *const ::core::ffi::c_uchar)
                        as ::core::ffi::c_long as size_t,
                );
            }
            r = (p as *mut ::core::ffi::c_uchar)
                .offset(res.offset_from(source) as ::core::ffi::c_long as isize);
            zend_str_toupper_impl(
                r as *mut ::core::ffi::c_char,
                p as *const ::core::ffi::c_char,
                end.offset_from(p) as ::core::ffi::c_long as size_t,
            );
            *res.offset(length as isize) = '\0' as i32 as ::core::ffi::c_char;
            return res;
        }
        p = p.offset(1);
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
#[inline(always)]
unsafe extern "C" fn _zend_string_ftolower_ex(
    mut str: *mut zend_string,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut length: size_t = (*str).len;
    let mut p: *mut ::core::ffi::c_uchar = &raw mut (*str).val
        as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar;
    let mut end: *mut ::core::ffi::c_uchar = p.offset(length as isize);
    let blconv_offset: __m128i = _mm_set1_epi8(
        (SCHAR_MIN - 'A' as i32) as ::core::ffi::c_schar as ::core::ffi::c_char,
    ) as __m128i;
    let blconv_threshold: __m128i = _mm_set1_epi8(
        (SCHAR_MIN + ('Z' as i32 - 'A' as i32) + 1 as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    ) as __m128i;
    while p.offset(BLOCKCONV_STRIDE as isize) <= end {
        let mut blconv_operand: __m128i = _mm_loadu_si128(p as *mut __m128i);
        let mut blconv_mask: __m128i = _mm_cmplt_epi8(
            _mm_add_epi8(blconv_operand, blconv_offset),
            blconv_threshold,
        );
        if _mm_movemask_epi8(blconv_mask) != 0 {
            let mut res: *mut zend_string = zend_string_falloc(
                length,
                persistent,
                fallible,
            ) as *mut zend_string;
            if (if 0 != 0 {
                fallible as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            }) != 0 && res.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            memcpy(
                &raw mut (*res).val as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                &raw mut (*str).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                p
                    .offset_from(
                        &raw mut (*str).val as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_uchar,
                    ) as ::core::ffi::c_long as size_t,
            );
            let mut q: *mut ::core::ffi::c_uchar = (&raw mut (*res).val
                as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar)
                .offset(
                    p
                        .offset_from(
                            &raw mut (*str).val as *mut ::core::ffi::c_char
                                as *mut ::core::ffi::c_uchar,
                        ) as ::core::ffi::c_long as isize,
                );
            let blconv_delta: __m128i = _mm_set1_epi8(
                ('a' as i32 - 'A' as i32) as ::core::ffi::c_char,
            ) as __m128i;
            let mut blconv_add: __m128i = _mm_and_si128(blconv_mask, blconv_delta);
            let mut blconv_result: __m128i = _mm_add_epi8(blconv_operand, blconv_add);
            _mm_storeu_si128(q as *mut __m128i_u, blconv_result);
            p = p.offset(BLOCKCONV_STRIDE as isize);
            q = q.offset(BLOCKCONV_STRIDE as isize);
            zend_str_tolower_impl(
                q as *mut ::core::ffi::c_char,
                p as *const ::core::ffi::c_char,
                end.offset_from(p) as ::core::ffi::c_long as size_t,
            );
            *(&raw mut (*res).val as *mut ::core::ffi::c_char).offset(length as isize) = '\0'
                as i32 as ::core::ffi::c_char;
            return res;
        }
        p = p.offset(BLOCKCONV_STRIDE as isize);
    }
    while p < end {
        if *p as ::core::ffi::c_int
            != zend_tolower_map[*p as usize] as ::core::ffi::c_int
        {
            let mut res_0: *mut zend_string = zend_string_falloc(
                length,
                persistent,
                fallible,
            ) as *mut zend_string;
            if (if 0 != 0 {
                fallible as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            }) != 0 && res_0.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            memcpy(
                &raw mut (*res_0).val as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                &raw mut (*str).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                p
                    .offset_from(
                        &raw mut (*str).val as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_uchar,
                    ) as ::core::ffi::c_long as size_t,
            );
            let mut q_0: *mut ::core::ffi::c_uchar = (&raw mut (*res_0).val
                as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar)
                .offset(
                    p
                        .offset_from(
                            &raw mut (*str).val as *mut ::core::ffi::c_char
                                as *mut ::core::ffi::c_uchar,
                        ) as ::core::ffi::c_long as isize,
                );
            while p < end {
                let fresh28 = p;
                p = p.offset(1);
                let fresh29 = q_0;
                q_0 = q_0.offset(1);
                *fresh29 = zend_tolower_map[*fresh28 as usize];
            }
            *(&raw mut (*res_0).val as *mut ::core::ffi::c_char)
                .offset(length as isize) = '\0' as i32 as ::core::ffi::c_char;
            return res_0;
        }
        p = p.offset(1);
    }
    return zend_string_copy(str as *mut zend_string) as *mut zend_string;
}
#[no_mangle]
pub unsafe extern "C" fn zend_string_tolower_ex(
    mut str: *mut zend_string,
    mut persistent: bool,
) -> *mut zend_string {
    return _zend_string_ftolower_ex(str, persistent, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zend_string_ftolower_ex(
    mut str: *mut zend_string,
    mut persistent: bool,
) -> *mut zend_string {
    return _zend_string_ftolower_ex(str, persistent, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zend_string_toupper_ex(
    mut str: *mut zend_string,
    mut persistent: bool,
) -> *mut zend_string {
    let mut length: size_t = (*str).len;
    let mut p: *mut ::core::ffi::c_uchar = &raw mut (*str).val
        as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar;
    let mut end: *mut ::core::ffi::c_uchar = p.offset(length as isize);
    let blconv_offset: __m128i = _mm_set1_epi8(
        (SCHAR_MIN - 'a' as i32) as ::core::ffi::c_schar as ::core::ffi::c_char,
    ) as __m128i;
    let blconv_threshold: __m128i = _mm_set1_epi8(
        (SCHAR_MIN + ('z' as i32 - 'a' as i32) + 1 as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    ) as __m128i;
    while p.offset(BLOCKCONV_STRIDE as isize) <= end {
        let mut blconv_operand: __m128i = _mm_loadu_si128(p as *mut __m128i);
        let mut blconv_mask: __m128i = _mm_cmplt_epi8(
            _mm_add_epi8(blconv_operand, blconv_offset),
            blconv_threshold,
        );
        if _mm_movemask_epi8(blconv_mask) != 0 {
            let mut res: *mut zend_string = zend_string_alloc(length, persistent)
                as *mut zend_string;
            memcpy(
                &raw mut (*res).val as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                &raw mut (*str).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                p
                    .offset_from(
                        &raw mut (*str).val as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_uchar,
                    ) as ::core::ffi::c_long as size_t,
            );
            let mut q: *mut ::core::ffi::c_uchar = (&raw mut (*res).val
                as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar)
                .offset(
                    p
                        .offset_from(
                            &raw mut (*str).val as *mut ::core::ffi::c_char
                                as *mut ::core::ffi::c_uchar,
                        ) as ::core::ffi::c_long as isize,
                );
            let blconv_delta: __m128i = _mm_set1_epi8(
                ('A' as i32 - 'a' as i32) as ::core::ffi::c_char,
            ) as __m128i;
            let mut blconv_add: __m128i = _mm_and_si128(blconv_mask, blconv_delta);
            let mut blconv_result: __m128i = _mm_add_epi8(blconv_operand, blconv_add);
            _mm_storeu_si128(q as *mut __m128i_u, blconv_result);
            p = p.offset(BLOCKCONV_STRIDE as isize);
            q = q.offset(BLOCKCONV_STRIDE as isize);
            zend_str_toupper_impl(
                q as *mut ::core::ffi::c_char,
                p as *const ::core::ffi::c_char,
                end.offset_from(p) as ::core::ffi::c_long as size_t,
            );
            *(&raw mut (*res).val as *mut ::core::ffi::c_char).offset(length as isize) = '\0'
                as i32 as ::core::ffi::c_char;
            return res;
        }
        p = p.offset(BLOCKCONV_STRIDE as isize);
    }
    while p < end {
        if *p as ::core::ffi::c_int
            != zend_toupper_map[*p as usize] as ::core::ffi::c_int
        {
            let mut res_0: *mut zend_string = zend_string_alloc(length, persistent)
                as *mut zend_string;
            memcpy(
                &raw mut (*res_0).val as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                &raw mut (*str).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                p
                    .offset_from(
                        &raw mut (*str).val as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_uchar,
                    ) as ::core::ffi::c_long as size_t,
            );
            let mut q_0: *mut ::core::ffi::c_uchar = (&raw mut (*res_0).val
                as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar)
                .offset(
                    p
                        .offset_from(
                            &raw mut (*str).val as *mut ::core::ffi::c_char
                                as *mut ::core::ffi::c_uchar,
                        ) as ::core::ffi::c_long as isize,
                );
            while p < end {
                let fresh30 = p;
                p = p.offset(1);
                let fresh31 = q_0;
                q_0 = q_0.offset(1);
                *fresh31 = zend_toupper_map[*fresh30 as usize];
            }
            *(&raw mut (*res_0).val as *mut ::core::ffi::c_char)
                .offset(length as isize) = '\0' as i32 as ::core::ffi::c_char;
            return res_0;
        }
        p = p.offset(1);
    }
    return zend_string_copy(str as *mut zend_string) as *mut zend_string;
}
#[no_mangle]
pub unsafe extern "C" fn zend_binary_strcmp(
    mut s1: *const ::core::ffi::c_char,
    mut len1: size_t,
    mut s2: *const ::core::ffi::c_char,
    mut len2: size_t,
) -> ::core::ffi::c_int {
    let mut retval: ::core::ffi::c_int = 0;
    if s1 == s2 {
        return 0 as ::core::ffi::c_int;
    }
    retval = memcmp(
        s1 as *const ::core::ffi::c_void,
        s2 as *const ::core::ffi::c_void,
        if len1 < len2 { len1 } else { len2 },
    );
    if retval == 0 {
        return if len1 == len2 {
            0 as ::core::ffi::c_int
        } else if len1 < len2 {
            -(1 as ::core::ffi::c_int)
        } else {
            1 as ::core::ffi::c_int
        }
    } else {
        return retval
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_binary_strncmp(
    mut s1: *const ::core::ffi::c_char,
    mut len1: size_t,
    mut s2: *const ::core::ffi::c_char,
    mut len2: size_t,
    mut length: size_t,
) -> ::core::ffi::c_int {
    let mut retval: ::core::ffi::c_int = 0;
    if s1 == s2 {
        return 0 as ::core::ffi::c_int;
    }
    retval = memcmp(
        s1 as *const ::core::ffi::c_void,
        s2 as *const ::core::ffi::c_void,
        if length < (if len1 < len2 { len1 } else { len2 }) {
            length
        } else if len1 < len2 {
            len1
        } else {
            len2
        },
    );
    if retval == 0 {
        return if (if length < len1 { length } else { len1 })
            == (if length < len2 { length } else { len2 })
        {
            0 as ::core::ffi::c_int
        } else if (if length < len1 { length } else { len1 })
            < (if length < len2 { length } else { len2 })
        {
            -(1 as ::core::ffi::c_int)
        } else {
            1 as ::core::ffi::c_int
        }
    } else {
        return retval
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_binary_strcasecmp(
    mut s1: *const ::core::ffi::c_char,
    mut len1: size_t,
    mut s2: *const ::core::ffi::c_char,
    mut len2: size_t,
) -> ::core::ffi::c_int {
    let mut len: size_t = 0;
    let mut c1: ::core::ffi::c_int = 0;
    let mut c2: ::core::ffi::c_int = 0;
    if s1 == s2 {
        return 0 as ::core::ffi::c_int;
    }
    len = if len1 < len2 { len1 } else { len2 };
    loop {
        let fresh21 = len;
        len = len.wrapping_sub(1);
        if !(fresh21 != 0) {
            break;
        }
        let fresh22 = s1;
        s1 = s1.offset(1);
        c1 = zend_tolower_map[*(fresh22 as *mut ::core::ffi::c_uchar) as usize]
            as ::core::ffi::c_int;
        let fresh23 = s2;
        s2 = s2.offset(1);
        c2 = zend_tolower_map[*(fresh23 as *mut ::core::ffi::c_uchar) as usize]
            as ::core::ffi::c_int;
        if c1 != c2 {
            return c1 - c2;
        }
    }
    return if len1 == len2 {
        0 as ::core::ffi::c_int
    } else if len1 < len2 {
        -(1 as ::core::ffi::c_int)
    } else {
        1 as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_binary_strncasecmp(
    mut s1: *const ::core::ffi::c_char,
    mut len1: size_t,
    mut s2: *const ::core::ffi::c_char,
    mut len2: size_t,
    mut length: size_t,
) -> ::core::ffi::c_int {
    let mut len: size_t = 0;
    let mut c1: ::core::ffi::c_int = 0;
    let mut c2: ::core::ffi::c_int = 0;
    if s1 == s2 {
        return 0 as ::core::ffi::c_int;
    }
    len = if length < (if len1 < len2 { len1 } else { len2 }) {
        length
    } else if len1 < len2 {
        len1
    } else {
        len2
    };
    loop {
        let fresh32 = len;
        len = len.wrapping_sub(1);
        if !(fresh32 != 0) {
            break;
        }
        let fresh33 = s1;
        s1 = s1.offset(1);
        c1 = zend_tolower_map[*(fresh33 as *mut ::core::ffi::c_uchar) as usize]
            as ::core::ffi::c_int;
        let fresh34 = s2;
        s2 = s2.offset(1);
        c2 = zend_tolower_map[*(fresh34 as *mut ::core::ffi::c_uchar) as usize]
            as ::core::ffi::c_int;
        if c1 != c2 {
            return c1 - c2;
        }
    }
    return if (if length < len1 { length } else { len1 })
        == (if length < len2 { length } else { len2 })
    {
        0 as ::core::ffi::c_int
    } else if (if length < len1 { length } else { len1 })
        < (if length < len2 { length } else { len2 })
    {
        -(1 as ::core::ffi::c_int)
    } else {
        1 as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_binary_strcasecmp_l(
    mut s1: *const ::core::ffi::c_char,
    mut len1: size_t,
    mut s2: *const ::core::ffi::c_char,
    mut len2: size_t,
) -> ::core::ffi::c_int {
    let mut len: size_t = 0;
    let mut c1: ::core::ffi::c_int = 0;
    let mut c2: ::core::ffi::c_int = 0;
    if s1 == s2 {
        return 0 as ::core::ffi::c_int;
    }
    len = if len1 < len2 { len1 } else { len2 };
    loop {
        let fresh35 = len;
        len = len.wrapping_sub(1);
        if !(fresh35 != 0) {
            break;
        }
        c1 = ({
            let mut __res: ::core::ffi::c_int = 0;
            if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize {
                if 0 != 0 {
                    let fresh36 = s1;
                    s1 = s1.offset(1);
                    let mut __c: ::core::ffi::c_int = *fresh36 as ::core::ffi::c_uchar
                        as ::core::ffi::c_int;
                    __res = (if __c < -(128 as ::core::ffi::c_int)
                        || __c > 255 as ::core::ffi::c_int
                    {
                        __c as __int32_t
                    } else {
                        *(*__ctype_tolower_loc()).offset(__c as isize)
                    }) as ::core::ffi::c_int;
                } else {
                    let fresh37 = s1;
                    s1 = s1.offset(1);
                    __res = tolower(
                        *fresh37 as ::core::ffi::c_uchar as ::core::ffi::c_int,
                    );
                }
            } else {
                let fresh38 = s1;
                s1 = s1.offset(1);
                __res = *(*__ctype_tolower_loc())
                    .offset(
                        *fresh38 as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                    ) as ::core::ffi::c_int;
            }
            __res
        });
        c2 = ({
            let mut __res: ::core::ffi::c_int = 0;
            if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize {
                if 0 != 0 {
                    let fresh39 = s2;
                    s2 = s2.offset(1);
                    let mut __c: ::core::ffi::c_int = *fresh39 as ::core::ffi::c_uchar
                        as ::core::ffi::c_int;
                    __res = (if __c < -(128 as ::core::ffi::c_int)
                        || __c > 255 as ::core::ffi::c_int
                    {
                        __c as __int32_t
                    } else {
                        *(*__ctype_tolower_loc()).offset(__c as isize)
                    }) as ::core::ffi::c_int;
                } else {
                    let fresh40 = s2;
                    s2 = s2.offset(1);
                    __res = tolower(
                        *fresh40 as ::core::ffi::c_uchar as ::core::ffi::c_int,
                    );
                }
            } else {
                let fresh41 = s2;
                s2 = s2.offset(1);
                __res = *(*__ctype_tolower_loc())
                    .offset(
                        *fresh41 as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                    ) as ::core::ffi::c_int;
            }
            __res
        });
        if c1 != c2 {
            return c1 - c2;
        }
    }
    return if len1 == len2 {
        0 as ::core::ffi::c_int
    } else if len1 < len2 {
        -(1 as ::core::ffi::c_int)
    } else {
        1 as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_binary_strncasecmp_l(
    mut s1: *const ::core::ffi::c_char,
    mut len1: size_t,
    mut s2: *const ::core::ffi::c_char,
    mut len2: size_t,
    mut length: size_t,
) -> ::core::ffi::c_int {
    let mut len: size_t = 0;
    let mut c1: ::core::ffi::c_int = 0;
    let mut c2: ::core::ffi::c_int = 0;
    if s1 == s2 {
        return 0 as ::core::ffi::c_int;
    }
    len = if length < (if len1 < len2 { len1 } else { len2 }) {
        length
    } else if len1 < len2 {
        len1
    } else {
        len2
    };
    loop {
        let fresh42 = len;
        len = len.wrapping_sub(1);
        if !(fresh42 != 0) {
            break;
        }
        c1 = ({
            let mut __res: ::core::ffi::c_int = 0;
            if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize {
                if 0 != 0 {
                    let fresh43 = s1;
                    s1 = s1.offset(1);
                    let mut __c: ::core::ffi::c_int = *fresh43 as ::core::ffi::c_uchar
                        as ::core::ffi::c_int;
                    __res = (if __c < -(128 as ::core::ffi::c_int)
                        || __c > 255 as ::core::ffi::c_int
                    {
                        __c as __int32_t
                    } else {
                        *(*__ctype_tolower_loc()).offset(__c as isize)
                    }) as ::core::ffi::c_int;
                } else {
                    let fresh44 = s1;
                    s1 = s1.offset(1);
                    __res = tolower(
                        *fresh44 as ::core::ffi::c_uchar as ::core::ffi::c_int,
                    );
                }
            } else {
                let fresh45 = s1;
                s1 = s1.offset(1);
                __res = *(*__ctype_tolower_loc())
                    .offset(
                        *fresh45 as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                    ) as ::core::ffi::c_int;
            }
            __res
        });
        c2 = ({
            let mut __res: ::core::ffi::c_int = 0;
            if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize {
                if 0 != 0 {
                    let fresh46 = s2;
                    s2 = s2.offset(1);
                    let mut __c: ::core::ffi::c_int = *fresh46 as ::core::ffi::c_uchar
                        as ::core::ffi::c_int;
                    __res = (if __c < -(128 as ::core::ffi::c_int)
                        || __c > 255 as ::core::ffi::c_int
                    {
                        __c as __int32_t
                    } else {
                        *(*__ctype_tolower_loc()).offset(__c as isize)
                    }) as ::core::ffi::c_int;
                } else {
                    let fresh47 = s2;
                    s2 = s2.offset(1);
                    __res = tolower(
                        *fresh47 as ::core::ffi::c_uchar as ::core::ffi::c_int,
                    );
                }
            } else {
                let fresh48 = s2;
                s2 = s2.offset(1);
                __res = *(*__ctype_tolower_loc())
                    .offset(
                        *fresh48 as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                    ) as ::core::ffi::c_int;
            }
            __res
        });
        if c1 != c2 {
            return c1 - c2;
        }
    }
    return if (if length < len1 { length } else { len1 })
        == (if length < len2 { length } else { len2 })
    {
        0 as ::core::ffi::c_int
    } else if (if length < len1 { length } else { len1 })
        < (if length < len2 { length } else { len2 })
    {
        -(1 as ::core::ffi::c_int)
    } else {
        1 as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_binary_zval_strcmp(
    mut s1: *mut zval,
    mut s2: *mut zval,
) -> ::core::ffi::c_int {
    return zend_binary_strcmp(
        &raw mut (*(*s1).value.str_0).val as *mut ::core::ffi::c_char,
        (*(*s1).value.str_0).len,
        &raw mut (*(*s2).value.str_0).val as *mut ::core::ffi::c_char,
        (*(*s2).value.str_0).len,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_binary_zval_strncmp(
    mut s1: *mut zval,
    mut s2: *mut zval,
    mut s3: *mut zval,
) -> ::core::ffi::c_int {
    return zend_binary_strncmp(
        &raw mut (*(*s1).value.str_0).val as *mut ::core::ffi::c_char,
        (*(*s1).value.str_0).len,
        &raw mut (*(*s2).value.str_0).val as *mut ::core::ffi::c_char,
        (*(*s2).value.str_0).len,
        (*s3).value.lval as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zendi_smart_streq(
    mut s1: *mut zend_string,
    mut s2: *mut zend_string,
) -> bool {
    let mut current_block: u64;
    let mut ret1: uint8_t = 0;
    let mut ret2: uint8_t = 0;
    let mut oflow1: ::core::ffi::c_int = 0;
    let mut oflow2: ::core::ffi::c_int = 0;
    let mut lval1: zend_long = 0 as zend_long;
    let mut lval2: zend_long = 0 as zend_long;
    let mut dval1: ::core::ffi::c_double = 0.0f64;
    let mut dval2: ::core::ffi::c_double = 0.0f64;
    ret1 = is_numeric_string_ex(
        &raw mut (*s1).val as *mut ::core::ffi::c_char,
        (*s1).len,
        &raw mut lval1,
        &raw mut dval1,
        false_0 != 0,
        &raw mut oflow1,
        ::core::ptr::null_mut::<bool>(),
    );
    if ret1 as ::core::ffi::c_int != 0
        && {
            ret2 = is_numeric_string_ex(
                &raw mut (*s2).val as *mut ::core::ffi::c_char,
                (*s2).len,
                &raw mut lval2,
                &raw mut dval2,
                false_0 != 0,
                &raw mut oflow2,
                ::core::ptr::null_mut::<bool>(),
            );
            ret2 as ::core::ffi::c_int != 0
        }
    {
        if !(oflow1 != 0 as ::core::ffi::c_int && oflow1 == oflow2
            && dval1 - dval2 == 0.0f64)
        {
            if ret1 as ::core::ffi::c_int == IS_DOUBLE
                || ret2 as ::core::ffi::c_int == IS_DOUBLE
            {
                if ret1 as ::core::ffi::c_int != IS_DOUBLE {
                    if oflow2 != 0 {
                        return 0 as ::core::ffi::c_int != 0;
                    }
                    dval1 = lval1 as ::core::ffi::c_double;
                    current_block = 10048703153582371463;
                } else if ret2 as ::core::ffi::c_int != IS_DOUBLE {
                    if oflow1 != 0 {
                        return 0 as ::core::ffi::c_int != 0;
                    }
                    dval2 = lval2 as ::core::ffi::c_double;
                    current_block = 10048703153582371463;
                } else if dval1 == dval2 && dval1.is_finite() as i32 == 0 {
                    current_block = 6955583201436067108;
                } else {
                    current_block = 10048703153582371463;
                }
                match current_block {
                    6955583201436067108 => {}
                    _ => return dval1 == dval2,
                }
            } else {
                return lval1 == lval2
            }
        }
    }
    return zend_string_equal_content(s1, s2);
}
#[no_mangle]
pub unsafe extern "C" fn zendi_smart_strcmp(
    mut s1: *mut zend_string,
    mut s2: *mut zend_string,
) -> ::core::ffi::c_int {
    let mut strcmp_ret: ::core::ffi::c_int = 0;
    let mut current_block: u64;
    let mut ret1: uint8_t = 0;
    let mut ret2: uint8_t = 0;
    let mut oflow1: ::core::ffi::c_int = 0;
    let mut oflow2: ::core::ffi::c_int = 0;
    let mut lval1: zend_long = 0 as zend_long;
    let mut lval2: zend_long = 0 as zend_long;
    let mut dval1: ::core::ffi::c_double = 0.0f64;
    let mut dval2: ::core::ffi::c_double = 0.0f64;
    ret1 = is_numeric_string_ex(
        &raw mut (*s1).val as *mut ::core::ffi::c_char,
        (*s1).len,
        &raw mut lval1,
        &raw mut dval1,
        false_0 != 0,
        &raw mut oflow1,
        ::core::ptr::null_mut::<bool>(),
    );
    if ret1 as ::core::ffi::c_int != 0
        && {
            ret2 = is_numeric_string_ex(
                &raw mut (*s2).val as *mut ::core::ffi::c_char,
                (*s2).len,
                &raw mut lval2,
                &raw mut dval2,
                false_0 != 0,
                &raw mut oflow2,
                ::core::ptr::null_mut::<bool>(),
            );
            ret2 as ::core::ffi::c_int != 0
        }
    {
        if !(oflow1 != 0 as ::core::ffi::c_int && oflow1 == oflow2
            && dval1 - dval2 == 0.0f64)
        {
            if ret1 as ::core::ffi::c_int == IS_DOUBLE
                || ret2 as ::core::ffi::c_int == IS_DOUBLE
            {
                if ret1 as ::core::ffi::c_int != IS_DOUBLE {
                    if oflow2 != 0 {
                        return -(1 as ::core::ffi::c_int) * oflow2;
                    }
                    dval1 = lval1 as ::core::ffi::c_double;
                    current_block = 10048703153582371463;
                } else if ret2 as ::core::ffi::c_int != IS_DOUBLE {
                    if oflow1 != 0 {
                        return oflow1;
                    }
                    dval2 = lval2 as ::core::ffi::c_double;
                    current_block = 10048703153582371463;
                } else if dval1 == dval2 && dval1.is_finite() as i32 == 0 {
                    current_block = 4775586643243053766;
                } else {
                    current_block = 10048703153582371463;
                }
                match current_block {
                    4775586643243053766 => {}
                    _ => {
                        dval1 = dval1 - dval2;
                        return if dval1 != 0. {
                            if dval1 < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
                                -(1 as ::core::ffi::c_int)
                            } else {
                                1 as ::core::ffi::c_int
                            }
                        } else {
                            0 as ::core::ffi::c_int
                        };
                    }
                }
            } else {
                return if lval1 > lval2 {
                    1 as ::core::ffi::c_int
                } else if lval1 < lval2 {
                    -(1 as ::core::ffi::c_int)
                } else {
                    0 as ::core::ffi::c_int
                }
            }
        }
    } else {
        strcmp_ret = 0;
    }
    strcmp_ret = zend_binary_strcmp(
        &raw mut (*s1).val as *mut ::core::ffi::c_char,
        (*s1).len,
        &raw mut (*s2).val as *mut ::core::ffi::c_char,
        (*s2).len,
    );
    return if strcmp_ret != 0 {
        if strcmp_ret < 0 as ::core::ffi::c_int {
            -(1 as ::core::ffi::c_int)
        } else {
            1 as ::core::ffi::c_int
        }
    } else {
        0 as ::core::ffi::c_int
    };
}
unsafe extern "C" fn hash_zval_compare_function(
    mut z1: *mut zval,
    mut z2: *mut zval,
) -> ::core::ffi::c_int {
    return zend_compare(z1, z2);
}
#[no_mangle]
pub unsafe extern "C" fn zend_compare_symbol_tables(
    mut ht1: *mut HashTable,
    mut ht2: *mut HashTable,
) -> ::core::ffi::c_int {
    if ht1 == ht2 {
        return 0 as ::core::ffi::c_int;
    }
    zend_gc_try_addref(&raw mut (*ht1).gc);
    zend_gc_try_addref(&raw mut (*ht2).gc);
    let mut ret: ::core::ffi::c_int = zend_hash_compare(
        ht1,
        ht2,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int>,
            compare_func_t,
        >(
            Some(
                hash_zval_compare_function
                    as unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
            ),
        ),
        0 as ::core::ffi::c_int != 0,
    );
    let mut _p: *mut zend_refcounted_h = &raw mut (*ht1).gc;
    if (*_p).u.type_info & GC_IMMUTABLE as uint32_t == 0 {
        if zend_gc_delref(_p) == 0 as uint32_t {
            rc_dtor_func(_p as *mut zend_refcounted);
        } else {
            gc_check_possible_root_no_ref(_p as *mut zend_refcounted);
        }
    }
    let mut _p_0: *mut zend_refcounted_h = &raw mut (*ht2).gc;
    if (*_p_0).u.type_info & GC_IMMUTABLE as uint32_t == 0 {
        if zend_gc_delref(_p_0) == 0 as uint32_t {
            rc_dtor_func(_p_0 as *mut zend_refcounted);
        } else {
            gc_check_possible_root_no_ref(_p_0 as *mut zend_refcounted);
        }
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn zend_compare_arrays(
    mut a1: *mut zval,
    mut a2: *mut zval,
) -> ::core::ffi::c_int {
    return zend_compare_symbol_tables(
        (*a1).value.arr as *mut HashTable,
        (*a2).value.arr as *mut HashTable,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_compare_objects(
    mut o1: *mut zval,
    mut o2: *mut zval,
) -> ::core::ffi::c_int {
    if (*o1).value.obj == (*o2).value.obj {
        return 0 as ::core::ffi::c_int;
    }
    if (*(*(*o1).value.obj).handlers).compare.is_none() {
        return 1 as ::core::ffi::c_int
    } else {
        return (*(*(*o1).value.obj).handlers)
            .compare
            .expect("non-null function pointer")(o1 as *mut zval, o2 as *mut zval)
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_long_to_str(mut num: zend_long) -> *mut zend_string {
    if num as zend_ulong <= 9 as zend_ulong {
        return zend_one_char_string[('0' as i32 as zend_uchar as ::core::ffi::c_int
            + num as zend_uchar as ::core::ffi::c_int) as usize]
    } else {
        let mut buf: [::core::ffi::c_char; 21] = [0; 21];
        let mut res: *mut ::core::ffi::c_char = zend_print_long_to_buf(
            (&raw mut buf as *mut ::core::ffi::c_char)
                .offset(
                    ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize as isize,
                )
                .offset(-(1 as ::core::ffi::c_int as isize)),
            num,
        );
        let mut str: *mut zend_string = zend_string_init(
            res,
            (&raw mut buf as *mut ::core::ffi::c_char)
                .offset(
                    ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize as isize,
                )
                .offset(-(1 as ::core::ffi::c_int as isize))
                .offset_from(res) as ::core::ffi::c_long as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*str).gc.u.type_info
            |= (((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                as uint32_t;
        return str;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_ulong_to_str(mut num: zend_ulong) -> *mut zend_string {
    if num <= 9 as zend_ulong {
        return zend_one_char_string[('0' as i32 as zend_uchar as ::core::ffi::c_int
            + num as zend_uchar as ::core::ffi::c_int) as usize]
    } else {
        let mut buf: [::core::ffi::c_char; 21] = [0; 21];
        let mut res: *mut ::core::ffi::c_char = zend_print_ulong_to_buf(
            (&raw mut buf as *mut ::core::ffi::c_char)
                .offset(
                    ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize as isize,
                )
                .offset(-(1 as ::core::ffi::c_int as isize)),
            num,
        );
        let mut str: *mut zend_string = zend_string_init(
            res,
            (&raw mut buf as *mut ::core::ffi::c_char)
                .offset(
                    ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize as isize,
                )
                .offset(-(1 as ::core::ffi::c_int as isize))
                .offset_from(res) as ::core::ffi::c_long as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*str).gc.u.type_info
            |= (((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                as uint32_t;
        return str;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_print_u64_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num64: uint64_t,
) -> *mut ::core::ffi::c_char {
    return zend_print_ulong_to_buf(buf, num64 as zend_ulong);
}
#[inline(always)]
unsafe extern "C" fn zend_print_i64_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: int64_t,
) -> *mut ::core::ffi::c_char {
    if num < 0 as int64_t {
        let mut result: *mut ::core::ffi::c_char = zend_print_u64_to_buf(
            buf,
            (!(num as uint64_t)).wrapping_add(1 as uint64_t),
        );
        result = result.offset(-1);
        *result = '-' as i32 as ::core::ffi::c_char;
        return result;
    } else {
        return zend_print_u64_to_buf(buf, num as uint64_t)
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_u64_to_str(mut num: uint64_t) -> *mut zend_string {
    if num <= 9 as uint64_t {
        return zend_one_char_string[('0' as i32 as zend_uchar as ::core::ffi::c_int
            + num as zend_uchar as ::core::ffi::c_int) as usize]
    } else {
        let mut buf: [::core::ffi::c_char; 21] = [0; 21];
        let mut res: *mut ::core::ffi::c_char = zend_print_u64_to_buf(
            (&raw mut buf as *mut ::core::ffi::c_char)
                .offset(
                    ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize as isize,
                )
                .offset(-(1 as ::core::ffi::c_int as isize)),
            num,
        );
        let mut str: *mut zend_string = zend_string_init(
            res,
            (&raw mut buf as *mut ::core::ffi::c_char)
                .offset(
                    ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize as isize,
                )
                .offset(-(1 as ::core::ffi::c_int as isize))
                .offset_from(res) as ::core::ffi::c_long as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*str).gc.u.type_info
            |= (((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                as uint32_t;
        return str;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_i64_to_str(mut num: int64_t) -> *mut zend_string {
    if num as uint64_t <= 9 as uint64_t {
        return zend_one_char_string[('0' as i32 as zend_uchar as ::core::ffi::c_int
            + num as zend_uchar as ::core::ffi::c_int) as usize]
    } else {
        let mut buf: [::core::ffi::c_char; 21] = [0; 21];
        let mut res: *mut ::core::ffi::c_char = zend_print_i64_to_buf(
            (&raw mut buf as *mut ::core::ffi::c_char)
                .offset(
                    ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize as isize,
                )
                .offset(-(1 as ::core::ffi::c_int as isize)),
            num,
        );
        let mut str: *mut zend_string = zend_string_init(
            res,
            (&raw mut buf as *mut ::core::ffi::c_char)
                .offset(
                    ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize as isize,
                )
                .offset(-(1 as ::core::ffi::c_int as isize))
                .offset_from(res) as ::core::ffi::c_long as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*str).gc.u.type_info
            |= (((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                as uint32_t;
        return str;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_double_to_str(
    mut num: ::core::ffi::c_double,
) -> *mut zend_string {
    let mut buf: [::core::ffi::c_char; 1077] = [0; 1077];
    let mut precision: ::core::ffi::c_int = executor_globals.precision
        as ::core::ffi::c_int;
    zend_gcvt(
        num,
        if precision != 0 { precision } else { 1 as ::core::ffi::c_int },
        '.' as i32 as ::core::ffi::c_char,
        'E' as i32 as ::core::ffi::c_char,
        &raw mut buf as *mut ::core::ffi::c_char,
    );
    let mut str: *mut zend_string = zend_string_init(
        &raw mut buf as *mut ::core::ffi::c_char,
        strlen(&raw mut buf as *mut ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    if (num.is_nan() as i32 != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_nan_coerced_to_type_warning(IS_STRING as uint8_t);
    }
    (*str).gc.u.type_info
        |= (((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
            as uint32_t;
    return str;
}
#[no_mangle]
pub unsafe extern "C" fn is_numeric_str_function(
    mut str: *const zend_string,
    mut lval: *mut zend_long,
    mut dval: *mut ::core::ffi::c_double,
) -> uint8_t {
    return is_numeric_string(
        &raw const (*str).val as *const ::core::ffi::c_char,
        (*str).len,
        lval,
        dval,
        false_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn _is_numeric_string_ex(
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
    mut lval: *mut zend_long,
    mut dval: *mut ::core::ffi::c_double,
    mut allow_errors: bool,
    mut oflow_info: *mut ::core::ffi::c_int,
    mut trailing_data: *mut bool,
) -> uint8_t {
    let mut current_block: u64;
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut digits: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut dp_or_e: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut local_dval: ::core::ffi::c_double = 0.0f64;
    let mut type_0: uint8_t = 0;
    let mut tmp_lval: zend_ulong = 0 as zend_ulong;
    let mut neg: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if length == 0 {
        return 0 as uint8_t;
    }
    if !oflow_info.is_null() {
        *oflow_info = 0 as ::core::ffi::c_int;
    }
    if !trailing_data.is_null() {
        *trailing_data = false_0 != 0;
    }
    while *str as ::core::ffi::c_int == ' ' as i32
        || *str as ::core::ffi::c_int == '\t' as i32
        || *str as ::core::ffi::c_int == '\n' as i32
        || *str as ::core::ffi::c_int == '\r' as i32
        || *str as ::core::ffi::c_int == '\u{b}' as i32
        || *str as ::core::ffi::c_int == '\u{c}' as i32
    {
        str = str.offset(1);
        length = length.wrapping_sub(1);
    }
    ptr = str;
    if *ptr as ::core::ffi::c_int == '-' as i32 {
        neg = 1 as ::core::ffi::c_int;
        ptr = ptr.offset(1);
    } else if *ptr as ::core::ffi::c_int == '+' as i32 {
        ptr = ptr.offset(1);
    }
    if *ptr as ::core::ffi::c_int >= '0' as i32
        && *ptr as ::core::ffi::c_int <= '9' as i32
    {
        while *ptr as ::core::ffi::c_int == '0' as i32 {
            ptr = ptr.offset(1);
        }
        type_0 = IS_LONG as uint8_t;
        current_block = 11042950489265723346;
    } else if *ptr as ::core::ffi::c_int == '.' as i32
        && (*ptr.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            >= '0' as i32
            && *ptr.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                <= '9' as i32)
    {
        current_block = 8028079373048471178;
    } else {
        return 0 as uint8_t
    }
    loop {
        match current_block {
            11042950489265723346 => {
                if !(digits >= MAX_LENGTH_OF_LONG
                    && (!dval.is_null() || allow_errors as ::core::ffi::c_int != 0))
                {
                    current_block = 7897494190774984906;
                } else {
                    current_block = 18153031941552419006;
                }
            }
            _ => {
                type_0 = IS_DOUBLE as uint8_t;
                if !dval.is_null() {
                    local_dval = zend_strtod(str, &raw mut ptr);
                    break;
                } else {
                    if !(!allow_errors && dp_or_e != -(1 as ::core::ffi::c_int)) {
                        break;
                    }
                    let fresh3 = ptr;
                    ptr = ptr.offset(1);
                    dp_or_e = if *fresh3 as ::core::ffi::c_int == '.' as i32 {
                        1 as ::core::ffi::c_int
                    } else {
                        2 as ::core::ffi::c_int
                    };
                }
                current_block = 7897494190774984906;
            }
        }
        match current_block {
            7897494190774984906 => {
                if *ptr as ::core::ffi::c_int >= '0' as i32
                    && *ptr as ::core::ffi::c_int <= '9' as i32
                {
                    tmp_lval = tmp_lval
                        .wrapping_mul(10 as zend_ulong)
                        .wrapping_add(*ptr as zend_ulong)
                        .wrapping_sub('0' as i32 as zend_ulong);
                    digits += 1;
                    ptr = ptr.offset(1);
                    current_block = 11042950489265723346;
                    continue;
                } else {
                    if *ptr as ::core::ffi::c_int == '.' as i32
                        && dp_or_e < 1 as ::core::ffi::c_int
                    {
                        current_block = 8028079373048471178;
                        continue;
                    }
                    if (*ptr as ::core::ffi::c_int == 'e' as i32
                        || *ptr as ::core::ffi::c_int == 'E' as i32)
                        && dp_or_e < 2 as ::core::ffi::c_int
                    {
                        let mut e: *const ::core::ffi::c_char = ptr
                            .offset(1 as ::core::ffi::c_int as isize);
                        if *e as ::core::ffi::c_int == '-' as i32
                            || *e as ::core::ffi::c_int == '+' as i32
                        {
                            let fresh2 = e;
                            e = e.offset(1);
                            ptr = fresh2;
                        }
                        if *e as ::core::ffi::c_int >= '0' as i32
                            && *e as ::core::ffi::c_int <= '9' as i32
                        {
                            current_block = 8028079373048471178;
                            continue;
                        }
                    }
                }
            }
            _ => {}
        }
        if !(digits >= MAX_LENGTH_OF_LONG) {
            break;
        }
        if !oflow_info.is_null() {
            *oflow_info = if *str as ::core::ffi::c_int == '-' as i32 {
                -(1 as ::core::ffi::c_int)
            } else {
                1 as ::core::ffi::c_int
            };
        }
        dp_or_e = -(1 as ::core::ffi::c_int);
        current_block = 8028079373048471178;
    }
    if ptr != str.offset(length as isize) {
        let mut endptr: *const ::core::ffi::c_char = ptr;
        while *endptr as ::core::ffi::c_int == ' ' as i32
            || *endptr as ::core::ffi::c_int == '\t' as i32
            || *endptr as ::core::ffi::c_int == '\n' as i32
            || *endptr as ::core::ffi::c_int == '\r' as i32
            || *endptr as ::core::ffi::c_int == '\u{b}' as i32
            || *endptr as ::core::ffi::c_int == '\u{c}' as i32
        {
            endptr = endptr.offset(1);
            length = length.wrapping_sub(1);
        }
        if ptr != str.offset(length as isize) {
            if !allow_errors {
                return 0 as uint8_t;
            }
            if !trailing_data.is_null() {
                *trailing_data = true_0 != 0;
            }
        }
    }
    if type_0 as ::core::ffi::c_int == IS_LONG {
        if digits == MAX_LENGTH_OF_LONG - 1 as ::core::ffi::c_int {
            let mut cmp: ::core::ffi::c_int = strcmp(
                ptr.offset(-digits as isize) as *const ::core::ffi::c_char,
                &raw const long_min_digits as *const ::core::ffi::c_char,
            );
            if !(cmp < 0 as ::core::ffi::c_int
                || cmp == 0 as ::core::ffi::c_int
                    && *str as ::core::ffi::c_int == '-' as i32)
            {
                if !dval.is_null() {
                    *dval = zend_strtod(
                        str,
                        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
                    );
                }
                if !oflow_info.is_null() {
                    *oflow_info = if *str as ::core::ffi::c_int == '-' as i32 {
                        -(1 as ::core::ffi::c_int)
                    } else {
                        1 as ::core::ffi::c_int
                    };
                }
                return IS_DOUBLE as uint8_t;
            }
        }
        if !lval.is_null() {
            if neg != 0 {
                tmp_lval = tmp_lval.wrapping_neg();
            }
            *lval = tmp_lval as zend_long;
        }
        return IS_LONG as uint8_t;
    } else {
        if !dval.is_null() {
            *dval = local_dval;
        }
        return IS_DOUBLE as uint8_t;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_memnstr_ex_pre(
    mut td: *mut ::core::ffi::c_uint,
    mut needle: *const ::core::ffi::c_char,
    mut needle_len: size_t,
    mut reverse: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < 256 as ::core::ffi::c_int {
        *td.offset(i as isize) = needle_len.wrapping_add(1 as size_t)
            as ::core::ffi::c_uint;
        i += 1;
    }
    if reverse != 0 {
        i = needle_len.wrapping_sub(1 as size_t) as ::core::ffi::c_int;
        while i >= 0 as ::core::ffi::c_int {
            *td.offset(*needle.offset(i as isize) as ::core::ffi::c_uchar as isize) = (i
                + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
            i -= 1;
        }
    } else {
        let mut i_0: size_t = 0;
        i_0 = 0 as size_t;
        while i_0 < needle_len {
            *td.offset(*needle.offset(i_0 as isize) as ::core::ffi::c_uchar as isize) = (needle_len
                as ::core::ffi::c_int as size_t)
                .wrapping_sub(i_0) as ::core::ffi::c_uint;
            i_0 = i_0.wrapping_add(1);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_memnstr_ex(
    mut haystack: *const ::core::ffi::c_char,
    mut needle: *const ::core::ffi::c_char,
    mut needle_len: size_t,
    mut end: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut td: [::core::ffi::c_uint; 256] = [0; 256];
    let mut i: size_t = 0;
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if needle_len == 0 as size_t
        || (end.offset_from(haystack) as ::core::ffi::c_long as size_t) < needle_len
    {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    zend_memnstr_ex_pre(
        &raw mut td as *mut ::core::ffi::c_uint,
        needle,
        needle_len,
        0 as ::core::ffi::c_int,
    );
    p = haystack;
    end = end.offset(-(needle_len as isize));
    while p <= end {
        i = 0 as size_t;
        while i < needle_len {
            if *needle.offset(i as isize) as ::core::ffi::c_int
                != *p.offset(i as isize) as ::core::ffi::c_int
            {
                break;
            }
            i = i.wrapping_add(1);
        }
        if i == needle_len {
            return p;
        }
        if (p == end) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        p = p
            .offset(
                td[*p.offset(needle_len as isize) as ::core::ffi::c_uchar as usize]
                    as isize,
            );
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_memnrstr_ex(
    mut haystack: *const ::core::ffi::c_char,
    mut needle: *const ::core::ffi::c_char,
    mut needle_len: size_t,
    mut end: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut td: [::core::ffi::c_uint; 256] = [0; 256];
    let mut i: size_t = 0;
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if needle_len == 0 as size_t
        || (end.offset_from(haystack) as ::core::ffi::c_long as size_t) < needle_len
    {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    zend_memnstr_ex_pre(
        &raw mut td as *mut ::core::ffi::c_uint,
        needle,
        needle_len,
        1 as ::core::ffi::c_int,
    );
    p = end;
    p = p.offset(-(needle_len as isize));
    while p >= haystack {
        i = 0 as size_t;
        while i < needle_len {
            if *needle.offset(i as isize) as ::core::ffi::c_int
                != *p.offset(i as isize) as ::core::ffi::c_int
            {
                break;
            }
            i = i.wrapping_add(1);
        }
        if i == needle_len {
            return p;
        }
        if (p == haystack) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        p = p
            .offset(
                -(td[*p.offset(-(1 as ::core::ffi::c_int) as isize)
                    as ::core::ffi::c_uchar as usize] as isize),
            );
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_dval_to_lval_slow(
    mut d: ::core::ffi::c_double,
) -> zend_long {
    let mut two_pow_64: ::core::ffi::c_double = pow(2.0f64, 64.0f64);
    let mut dmod: ::core::ffi::c_double = 0.;
    dmod = fmod(d, two_pow_64);
    if dmod < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
        dmod += two_pow_64;
    }
    return dmod as zend_ulong as zend_long;
}
#[inline(always)]
unsafe extern "C" fn zend_dval_to_lval(mut d: ::core::ffi::c_double) -> zend_long {
    if (d.is_finite() as i32 == 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_oob_double_to_long_error(d);
        return 0 as zend_long;
    } else if d >= ZEND_LONG_MAX as ::core::ffi::c_double
        || d < ZEND_LONG_MIN as ::core::ffi::c_double
    {
        zend_oob_double_to_long_error(d);
        return zend_dval_to_lval_slow(d);
    }
    return d as zend_long;
}
#[inline(always)]
unsafe extern "C" fn zend_dval_to_lval_cap(
    mut d: ::core::ffi::c_double,
    mut s: *const zend_string,
) -> zend_long {
    ({
        let mut __x: *const zend_string = s as *const zend_string;
    });
    if (d.is_finite() as i32 == 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return 0 as zend_long
    } else if d >= ZEND_LONG_MAX as ::core::ffi::c_double
        || d < ZEND_LONG_MIN as ::core::ffi::c_double
    {
        return if d > 0 as ::core::ffi::c_int as ::core::ffi::c_double {
            ZEND_LONG_MAX as zend_long
        } else {
            ZEND_LONG_MIN as zend_long
        }
    }
    return d as zend_long;
}
#[inline(always)]
unsafe extern "C" fn zend_is_long_compatible(
    mut d: ::core::ffi::c_double,
    mut l: zend_long,
) -> bool {
    return l as ::core::ffi::c_double == d;
}
#[inline(always)]
unsafe extern "C" fn zend_dval_to_lval_safe(mut d: ::core::ffi::c_double) -> zend_long {
    let mut l: zend_long = zend_dval_to_lval(d);
    if !zend_is_long_compatible(d, l)
        && !(d >= ZEND_LONG_MAX as ::core::ffi::c_double
            || d < ZEND_LONG_MIN as ::core::ffi::c_double)
    {
        zend_incompatible_double_to_long_error(d);
    }
    return l;
}
#[inline(always)]
unsafe extern "C" fn is_numeric_string_ex(
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
    mut lval: *mut zend_long,
    mut dval: *mut ::core::ffi::c_double,
    mut allow_errors: bool,
    mut oflow_info: *mut ::core::ffi::c_int,
    mut trailing_data: *mut bool,
) -> uint8_t {
    if *str as ::core::ffi::c_int > '9' as i32 {
        return 0 as uint8_t;
    }
    return _is_numeric_string_ex(
        str,
        length,
        lval,
        dval,
        allow_errors,
        oflow_info,
        trailing_data,
    );
}
#[inline(always)]
unsafe extern "C" fn is_numeric_string(
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
    mut lval: *mut zend_long,
    mut dval: *mut ::core::ffi::c_double,
    mut allow_errors: bool,
) -> uint8_t {
    return is_numeric_string_ex(
        str,
        length,
        lval,
        dval,
        allow_errors,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ::core::ptr::null_mut::<bool>(),
    );
}
#[inline(always)]
unsafe extern "C" fn zval_get_long(mut op: *const zval) -> zend_long {
    return if (zval_get_type(op) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*op).value.lval
    } else {
        zval_get_long_func(op as *const zval, false_0 != 0)
    };
}
#[inline(always)]
unsafe extern "C" fn zval_get_double(mut op: *const zval) -> ::core::ffi::c_double {
    return if (zval_get_type(op) as ::core::ffi::c_int == 5 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*op).value.dval
    } else {
        zval_get_double_func(op as *const zval)
    };
}
#[inline(always)]
unsafe extern "C" fn zval_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *tmp = ::core::ptr::null_mut::<zend_string>();
        return (*op).value.str_0 as *mut zend_string;
    } else {
        *tmp = zval_get_string_func(op as *mut zval);
        return *tmp;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_tmp_string_release(mut tmp: *mut zend_string) {
    if !tmp.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_string_release_ex(tmp as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
}
#[inline(always)]
unsafe extern "C" fn i_zend_is_true(mut op: *const zval) -> bool {
    let mut result: bool = 0 as ::core::ffi::c_int != 0;
    loop {
        match zval_get_type(op) as ::core::ffi::c_int {
            IS_TRUE => {
                result = 1 as ::core::ffi::c_int != 0;
                break;
            }
            IS_LONG => {
                if (*op).value.lval != 0 {
                    result = 1 as ::core::ffi::c_int != 0;
                }
                break;
            }
            IS_DOUBLE => {
                if ((*op).value.dval.is_nan() as i32 != 0) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_nan_coerced_to_type_warning(_IS_BOOL as uint8_t);
                }
                if (*op).value.dval != 0. {
                    result = 1 as ::core::ffi::c_int != 0;
                }
                break;
            }
            IS_STRING => {
                if (*(*op).value.str_0).len > 1 as size_t
                    || (*(*op).value.str_0).len != 0
                        && *(&raw mut (*(*op).value.str_0).val
                            as *mut ::core::ffi::c_char)
                            .offset(0 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int != '0' as i32
                {
                    result = 1 as ::core::ffi::c_int != 0;
                }
                break;
            }
            IS_ARRAY => {
                if zend_hash_num_elements((*op).value.arr) != 0 {
                    result = 1 as ::core::ffi::c_int != 0;
                }
                break;
            }
            IS_OBJECT => {
                if ((*(*(*op).value.obj).handlers).cast_object
                    == Some(
                        zend_std_cast_object_tostring
                            as unsafe extern "C" fn(
                                *mut zend_object,
                                *mut zval,
                                ::core::ffi::c_int,
                            ) -> zend_result,
                    )) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    result = 1 as ::core::ffi::c_int != 0;
                } else {
                    result = zend_object_is_true(op as *const zval);
                }
                break;
            }
            IS_RESOURCE => {
                if ((*(*op).value.res).handle != 0) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    result = 1 as ::core::ffi::c_int != 0;
                }
                break;
            }
            IS_REFERENCE => {
                op = &raw mut (*(*op).value.ref_0).val;
            }
            _ => {
                break;
            }
        }
    }
    return result;
}
#[inline(always)]
unsafe extern "C" fn fast_long_increment_function(mut op1: *mut zval) {
    let mut lresult: ::core::ffi::c_long = 0;
    let (fresh17, fresh18) = (*op1)
        .value
        .lval
        .overflowing_add(1 as ::core::ffi::c_int as ::core::ffi::c_long);
    *&raw mut lresult = fresh17;
    if fresh18 as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut __z: *mut zval = op1;
        (*__z).value.dval = 9223372036854775807 as ::core::ffi::c_long
            as ::core::ffi::c_double + 1.0f64;
        (*__z).u1.type_info = IS_DOUBLE as uint32_t;
    } else {
        (*op1).value.lval = lresult as zend_long;
    };
}
#[inline(always)]
unsafe extern "C" fn fast_long_decrement_function(mut op1: *mut zval) {
    let mut lresult: ::core::ffi::c_long = 0;
    let (fresh19, fresh20) = (*op1)
        .value
        .lval
        .overflowing_sub(1 as ::core::ffi::c_int as ::core::ffi::c_long);
    *&raw mut lresult = fresh19;
    if fresh20 as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut __z: *mut zval = op1;
        (*__z).value.dval = (-(9223372036854775807 as ::core::ffi::c_long)
            - 1 as ::core::ffi::c_long) as ::core::ffi::c_double - 1.0f64;
        (*__z).u1.type_info = IS_DOUBLE as uint32_t;
    } else {
        (*op1).value.lval = lresult as zend_long;
    };
}
#[inline(always)]
unsafe extern "C" fn fast_long_add_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) {
    let mut lresult: ::core::ffi::c_long = 0;
    let (fresh0, fresh1) = (*op1).value.lval.overflowing_add((*op2).value.lval);
    *&raw mut lresult = fresh0;
    if fresh1 as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut __z: *mut zval = result;
        (*__z).value.dval = (*op1).value.lval as ::core::ffi::c_double
            + (*op2).value.lval as ::core::ffi::c_double;
        (*__z).u1.type_info = IS_DOUBLE as uint32_t;
    } else {
        let mut __z_0: *mut zval = result;
        (*__z_0).value.lval = lresult as zend_long;
        (*__z_0).u1.type_info = IS_LONG as uint32_t;
    };
}
#[inline(always)]
unsafe extern "C" fn fast_long_sub_function(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) {
    let mut lresult: ::core::ffi::c_long = 0;
    let (fresh4, fresh5) = (*op1).value.lval.overflowing_sub((*op2).value.lval);
    *&raw mut lresult = fresh4;
    if fresh5 as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut __z: *mut zval = result;
        (*__z).value.dval = (*op1).value.lval as ::core::ffi::c_double
            - (*op2).value.lval as ::core::ffi::c_double;
        (*__z).u1.type_info = IS_DOUBLE as uint32_t;
    } else {
        let mut __z_0: *mut zval = result;
        (*__z_0).value.lval = lresult as zend_long;
        (*__z_0).u1.type_info = IS_LONG as uint32_t;
    };
}
#[inline(always)]
unsafe extern "C" fn fast_is_not_identical_function(
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> bool {
    if zval_get_type(op1) as ::core::ffi::c_int
        != zval_get_type(op2) as ::core::ffi::c_int
    {
        return 1 as ::core::ffi::c_int != 0
    } else if zval_get_type(op1) as ::core::ffi::c_int <= IS_TRUE {
        return 0 as ::core::ffi::c_int != 0
    }
    return !zend_is_identical(op1, op2);
}
#[inline(always)]
unsafe extern "C" fn zend_print_ulong_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_ulong,
) -> *mut ::core::ffi::c_char {
    *buf = '\0' as i32 as ::core::ffi::c_char;
    loop {
        buf = buf.offset(-1);
        *buf = (num.wrapping_rem(10 as zend_ulong) as ::core::ffi::c_char
            as ::core::ffi::c_int + '0' as i32) as ::core::ffi::c_char;
        num = num.wrapping_div(10 as zend_ulong);
        if !(num > 0 as zend_ulong) {
            break;
        }
    }
    return buf;
}
#[inline(always)]
unsafe extern "C" fn zend_print_long_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_long,
) -> *mut ::core::ffi::c_char {
    if num < 0 as zend_long {
        let mut result: *mut ::core::ffi::c_char = zend_print_ulong_to_buf(
            buf,
            (!(num as zend_ulong)).wrapping_add(1 as zend_ulong),
        );
        result = result.offset(-1);
        *result = '-' as i32 as ::core::ffi::c_char;
        return result;
    } else {
        return zend_print_ulong_to_buf(buf, num as zend_ulong)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_unwrap_reference(mut op: *mut zval) {
    if zval_refcount_p(op) == 1 as uint32_t {
        let mut _z: *mut zval = op;
        let mut ref_0: *mut zend_reference = ::core::ptr::null_mut::<zend_reference>();
        ref_0 = (*_z).value.ref_0;
        let mut _z1: *mut zval = _z;
        let mut _z2: *const zval = &raw mut (*ref_0).val;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if 0 != 0 {
            if ::core::mem::size_of::<zend_reference>() as usize <= 8 as usize {
                _efree_8(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 16 as usize {
                _efree_16(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 24 as usize {
                _efree_24(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 32 as usize {
                _efree_32(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 40 as usize {
                _efree_40(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 48 as usize {
                _efree_48(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 56 as usize {
                _efree_56(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 64 as usize {
                _efree_64(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 80 as usize {
                _efree_80(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 96 as usize {
                _efree_96(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 112 as usize {
                _efree_112(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 128 as usize {
                _efree_128(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 160 as usize {
                _efree_160(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 192 as usize {
                _efree_192(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 224 as usize {
                _efree_224(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 256 as usize {
                _efree_256(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 320 as usize {
                _efree_320(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 384 as usize {
                _efree_384(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 448 as usize {
                _efree_448(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 512 as usize {
                _efree_512(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 640 as usize {
                _efree_640(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 768 as usize {
                _efree_768(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 896 as usize {
                _efree_896(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 1024 as usize
            {
                _efree_1024(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 1280 as usize
            {
                _efree_1280(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 1536 as usize
            {
                _efree_1536(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 1792 as usize
            {
                _efree_1792(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 2048 as usize
            {
                _efree_2048(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 2560 as usize
            {
                _efree_2560(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 3072 as usize
            {
                _efree_3072(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _efree_large(
                    ref_0 as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<zend_reference>() as size_t,
                );
            } else {
                _efree_huge(
                    ref_0 as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<zend_reference>() as size_t,
                );
            }
        } else {
            _efree(ref_0 as *mut ::core::ffi::c_void);
        }
    } else {
        zval_delref_p(op as *mut zval);
        let mut _z1_0: *mut zval = op;
        let mut _z2_0: *const zval = &raw mut (*(*op).value.ref_0).val;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
        if _t_0 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc_0).gc);
        }
    };
}
#[inline(always)]
unsafe extern "C" fn zend_object_release(mut obj: *mut zend_object) {
    if zend_gc_delref(&raw mut (*obj).gc) == 0 as uint32_t {
        zend_objects_store_del(obj);
    } else if ((*(obj as *mut zend_refcounted)).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as uint32_t) == 0 as uint32_t)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        gc_possible_root(obj as *mut zend_refcounted);
    }
}
pub const LC_CTYPE: ::core::ffi::c_int = __LC_CTYPE;
pub const SCHAR_MIN: ::core::ffi::c_int = -__SCHAR_MAX__ - 1 as ::core::ffi::c_int;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_RECOVERABLE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 12 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_long;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const __LC_CTYPE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const __SCHAR_MAX__: ::core::ffi::c_int = 127 as ::core::ffi::c_int;
