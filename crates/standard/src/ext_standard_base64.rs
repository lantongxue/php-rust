#[cfg(target_arch = "x86")]
pub use ::core::arch::x86::{
    __m128i, __m256i, __m512i, _mm_add_epi8, _mm_madd_epi16, _mm_mulhi_epu16, _mm_mullo_epi16,
    _mm_sub_epi8, _mm_subs_epu8, _mm_and_si128, _mm_or_si128, _mm_srli_epi32,
    _mm_cmpeq_epi8, _mm_cmpgt_epi8, _mm_loadu_si128, _mm_set_epi32, _mm_set_epi8,
    _mm_set1_epi32, _mm_set1_epi8, _mm_setr_epi8, _mm_storeu_si128, _mm_movemask_epi8,
    _mm_setzero_si128, _mm_shuffle_epi8, _mm_maddubs_epi16, _mm256_setzero_si256,
    _mm256_loadu_si256, _mm256_storeu_si256, _mm256_setr_epi32, _mm256_set_epi32,
    _mm256_permutevar8x32_epi32, _mm256_setr_epi8, _mm256_set_epi8, _mm256_shuffle_epi8,
    _mm256_set1_epi32, _mm256_madd_epi16, _mm256_maddubs_epi16, _mm256_add_epi8,
    _mm256_set1_epi8, _mm256_cmpeq_epi8, _mm256_testz_si256, _mm256_and_si256,
    _mm256_srli_epi32, _mm256_sub_epi8, _mm256_cmpgt_epi8, _mm256_subs_epu8,
    _mm256_or_si256, _mm256_mullo_epi16, _mm256_mulhi_epu16, _mm512_set4_epi32,
    _mm512_loadu_si512, _mm512_shuffle_epi8, _mm512_set_epi32, _mm512_permutexvar_epi32,
    _mm512_storeu_si512, _mm512_set1_epi32, _mm512_maddubs_epi16, _mm512_madd_epi16,
    _mm512_set1_epi8, _mm512_srli_epi32, _mm512_and_si512, _mm512_mask_mov_epi8,
    _mm512_add_epi8, _mm512_test_epi8_mask, _mm512_setzero_si512, _mm512_and_epi32,
    _mm512_subs_epu8, _mm512_srlv_epi16, _mm512_sllv_epi16, _mm512_permutex2var_epi8,
    _mm512_permutexvar_epi8, _mm512_or_epi64, _mm512_movepi8_mask, _mm512_set1_epi64,
    _mm512_multishift_epi64_epi8,
};
#[cfg(target_arch = "x86_64")]
pub use ::core::arch::x86_64::{
    __m128i, __m256i, __m512i, _mm_add_epi8, _mm_madd_epi16, _mm_mulhi_epu16, _mm_mullo_epi16,
    _mm_sub_epi8, _mm_subs_epu8, _mm_and_si128, _mm_or_si128, _mm_srli_epi32,
    _mm_cmpeq_epi8, _mm_cmpgt_epi8, _mm_loadu_si128, _mm_set_epi32, _mm_set_epi8,
    _mm_set1_epi32, _mm_set1_epi8, _mm_setr_epi8, _mm_storeu_si128, _mm_movemask_epi8,
    _mm_setzero_si128, _mm_shuffle_epi8, _mm_maddubs_epi16, _mm256_setzero_si256,
    _mm256_loadu_si256, _mm256_storeu_si256, _mm256_setr_epi32, _mm256_set_epi32,
    _mm256_permutevar8x32_epi32, _mm256_setr_epi8, _mm256_set_epi8, _mm256_shuffle_epi8,
    _mm256_set1_epi32, _mm256_madd_epi16, _mm256_maddubs_epi16, _mm256_add_epi8,
    _mm256_set1_epi8, _mm256_cmpeq_epi8, _mm256_testz_si256, _mm256_and_si256,
    _mm256_srli_epi32, _mm256_sub_epi8, _mm256_cmpgt_epi8, _mm256_subs_epu8,
    _mm256_or_si256, _mm256_mullo_epi16, _mm256_mulhi_epu16, _mm512_set4_epi32,
    _mm512_loadu_si512, _mm512_shuffle_epi8, _mm512_set_epi32, _mm512_permutexvar_epi32,
    _mm512_storeu_si512, _mm512_set1_epi32, _mm512_maddubs_epi16, _mm512_madd_epi16,
    _mm512_set1_epi8, _mm512_srli_epi32, _mm512_and_si512, _mm512_mask_mov_epi8,
    _mm512_add_epi8, _mm512_test_epi8_mask, _mm512_setzero_si512, _mm512_and_epi32,
    _mm512_subs_epu8, _mm512_srlv_epi16, _mm512_sllv_epi16, _mm512_permutex2var_epi8,
    _mm512_permutexvar_epi8, _mm512_or_epi64, _mm512_movepi8_mask, _mm512_set1_epi64,
    _mm512_multishift_epi64_epi8,
};

// c2rust skipped the emmintrin.h typedefs (vector types);
// the landed SSSE3/AVX2 code uses the _u spellings.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub type __m128i_u = __m128i;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub type __m256i_u = __m256i;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub type __m512i_u = __m512i;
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
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}

extern "C" {
    fn zend_cpu_supports_ssse3() -> ::core::ffi::c_int;
    fn zend_cpu_supports_avx2() -> ::core::ffi::c_int;
    fn zend_cpu_supports_avx512() -> ::core::ffi::c_int;
    fn zend_cpu_supports_avx512_vbmi() -> ::core::ffi::c_int;
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_parse_arg_bool_slow(
        arg: *const zval,
        dest: *mut bool,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_bool_slow(
        arg: *const zval,
        dest: *mut bool,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct __loadu_si128 {
    pub __v: __m128i_u,
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct __storeu_si128 {
    pub __v: __m128i_u,
}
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
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct __loadu_si256 {
    pub __v: __m256i_u,
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct __storeu_si256 {
    pub __v: __m256i_u,
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct __loadu_si512 {
    pub __v: __m512i_u,
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct __storeu_si512 {
    pub __v: __m512i_u,
}
pub type __mmask64 = ::core::ffi::c_ulonglong;
pub const _MM_CMPINT_EQ: C2RustUnnamed_15 = 0;
pub const _MM_CMPINT_NE: C2RustUnnamed_15 = 4;
pub const _MM_CMPINT_NLE: C2RustUnnamed_15 = 6;
pub type __mmask16 = ::core::ffi::c_ushort;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const _MM_CMPINT_NLT: C2RustUnnamed_15 = 5;
pub const _MM_CMPINT_UNUSED: C2RustUnnamed_15 = 3;
pub const _MM_CMPINT_LE: C2RustUnnamed_15 = 2;
pub const _MM_CMPINT_LT: C2RustUnnamed_15 = 1;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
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
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    let mut current_block_3: u64;
    if (*p).u.type_info & GC_IMMUTABLE as uint32_t == 0 {
        current_block_3 = 18088007599891946824;
    } else {
        current_block_3 = 4644295000439058019;
    }
    match current_block_3 {
        18088007599891946824 => {
            (*p).refcount = (*p).refcount.wrapping_sub(1);
        }
        _ => {}
    };
}
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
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
    let mut current_block_1: u64;
    if check_null {
        current_block_1 = 18088007599891946824;
    } else {
        current_block_1 = 6239978542346980191;
    }
    match current_block_1 {
        18088007599891946824 => {
            *is_null = 0 as ::core::ffi::c_int != 0;
        }
        _ => {}
    }
    let mut current_block_17: u64;
    if (zval_get_type(arg) as ::core::ffi::c_int == 3 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_17 = 14916268686031723178;
    } else {
        current_block_17 = 14155750587950065367;
    }
    match current_block_17 {
        14155750587950065367 => {
            let mut current_block_16: u64;
            if (zval_get_type(arg) as ::core::ffi::c_int == 2 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                current_block_16 = 735147466149431745;
            } else {
                current_block_16 = 7502529970979898288;
            }
            match current_block_16 {
                7502529970979898288 => {
                    let mut current_block_15: u64;
                    if check_null as ::core::ffi::c_int != 0
                        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
                    {
                        current_block_15 = 2473556513754201174;
                    } else {
                        current_block_15 = 4906268039856690917;
                    }
                    match current_block_15 {
                        4906268039856690917 => {
                            let mut current_block_13: u64;
                            if frameless {
                                current_block_13 = 13183875560443969876;
                            } else {
                                current_block_13 = 1394248824506584008;
                            }
                            match current_block_13 {
                                1394248824506584008 => {
                                    return zend_parse_arg_bool_slow(arg, dest, arg_num);
                                }
                                _ => return zend_flf_parse_arg_bool_slow(arg, dest, arg_num),
                            }
                        }
                        _ => {
                            *is_null = 1 as ::core::ffi::c_int != 0;
                            *dest = 0 as ::core::ffi::c_int != 0;
                        }
                    }
                }
                _ => {
                    *dest = 0 as ::core::ffi::c_int != 0;
                }
            }
        }
        _ => {
            *dest = 1 as ::core::ffi::c_int != 0;
        }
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
unsafe extern "C" fn zend_parse_arg_str_ex(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    let mut current_block_10: u64;
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_10 = 18088007599891946824;
    } else {
        current_block_10 = 9188997750422900590;
    }
    match current_block_10 {
        9188997750422900590 => {
            let mut current_block_9: u64;
            if check_null as ::core::ffi::c_int != 0
                && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
            {
                current_block_9 = 8258075665625361029;
            } else {
                current_block_9 = 4988723283678924448;
            }
            match current_block_9 {
                4988723283678924448 => {
                    let mut current_block_7: u64;
                    if frameless {
                        current_block_7 = 715039052867723359;
                    } else {
                        current_block_7 = 735147466149431745;
                    }
                    match current_block_7 {
                        735147466149431745 => {
                            return zend_parse_arg_str_slow(arg, dest, arg_num);
                        }
                        _ => return zend_flf_parse_arg_str_slow(arg, dest, arg_num),
                    }
                }
                _ => {
                    *dest = ::core::ptr::null_mut::<zend_string>();
                }
            }
        }
        _ => {
            *dest = (*arg).value.str_0 as *mut zend_string;
        }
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
unsafe extern "C" fn zend_parse_arg_string(
    mut arg: *mut zval,
    mut dest: *mut *mut ::core::ffi::c_char,
    mut dest_len: *mut size_t,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut current_block_1: u64;
    if !zend_parse_arg_str(arg, &raw mut str, check_null, arg_num) {
        current_block_1 = 792017965103506125;
    } else {
        current_block_1 = 6239978542346980191;
    }
    match current_block_1 {
        6239978542346980191 => {}
        _ => return 0 as ::core::ffi::c_int != 0,
    }
    let mut current_block_8: u64;
    if check_null as ::core::ffi::c_int != 0
        && str.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_8 = 14916268686031723178;
    } else {
        current_block_8 = 14155750587950065367;
    }
    match current_block_8 {
        14155750587950065367 => {
            *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
            *dest_len = (*str).len;
        }
        _ => {
            *dest = ::core::ptr::null_mut::<::core::ffi::c_char>();
            *dest_len = 0 as size_t;
        }
    }
    return 1 as ::core::ffi::c_int != 0;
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
    let mut current_block_1: u64;
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_1 = 792017965103506125;
    } else {
        current_block_1 = 6239978542346980191;
    }
    match current_block_1 {
        6239978542346980191 => {}
        _ => return ret,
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
    let mut current_block_1: u64;
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_1 = 792017965103506125;
    } else {
        current_block_1 = 6239978542346980191;
    }
    match current_block_1 {
        6239978542346980191 => {}
        _ => return ret,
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
unsafe extern "C" fn zend_string_safe_alloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_safe_falloc(n, m, l, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_efree(mut s: *mut zend_string) {
    _efree(s as *mut ::core::ffi::c_void);
}
static mut base64_table: [::core::ffi::c_char; 65] = [
    'A' as i32 as ::core::ffi::c_char,
    'B' as i32 as ::core::ffi::c_char,
    'C' as i32 as ::core::ffi::c_char,
    'D' as i32 as ::core::ffi::c_char,
    'E' as i32 as ::core::ffi::c_char,
    'F' as i32 as ::core::ffi::c_char,
    'G' as i32 as ::core::ffi::c_char,
    'H' as i32 as ::core::ffi::c_char,
    'I' as i32 as ::core::ffi::c_char,
    'J' as i32 as ::core::ffi::c_char,
    'K' as i32 as ::core::ffi::c_char,
    'L' as i32 as ::core::ffi::c_char,
    'M' as i32 as ::core::ffi::c_char,
    'N' as i32 as ::core::ffi::c_char,
    'O' as i32 as ::core::ffi::c_char,
    'P' as i32 as ::core::ffi::c_char,
    'Q' as i32 as ::core::ffi::c_char,
    'R' as i32 as ::core::ffi::c_char,
    'S' as i32 as ::core::ffi::c_char,
    'T' as i32 as ::core::ffi::c_char,
    'U' as i32 as ::core::ffi::c_char,
    'V' as i32 as ::core::ffi::c_char,
    'W' as i32 as ::core::ffi::c_char,
    'X' as i32 as ::core::ffi::c_char,
    'Y' as i32 as ::core::ffi::c_char,
    'Z' as i32 as ::core::ffi::c_char,
    'a' as i32 as ::core::ffi::c_char,
    'b' as i32 as ::core::ffi::c_char,
    'c' as i32 as ::core::ffi::c_char,
    'd' as i32 as ::core::ffi::c_char,
    'e' as i32 as ::core::ffi::c_char,
    'f' as i32 as ::core::ffi::c_char,
    'g' as i32 as ::core::ffi::c_char,
    'h' as i32 as ::core::ffi::c_char,
    'i' as i32 as ::core::ffi::c_char,
    'j' as i32 as ::core::ffi::c_char,
    'k' as i32 as ::core::ffi::c_char,
    'l' as i32 as ::core::ffi::c_char,
    'm' as i32 as ::core::ffi::c_char,
    'n' as i32 as ::core::ffi::c_char,
    'o' as i32 as ::core::ffi::c_char,
    'p' as i32 as ::core::ffi::c_char,
    'q' as i32 as ::core::ffi::c_char,
    'r' as i32 as ::core::ffi::c_char,
    's' as i32 as ::core::ffi::c_char,
    't' as i32 as ::core::ffi::c_char,
    'u' as i32 as ::core::ffi::c_char,
    'v' as i32 as ::core::ffi::c_char,
    'w' as i32 as ::core::ffi::c_char,
    'x' as i32 as ::core::ffi::c_char,
    'y' as i32 as ::core::ffi::c_char,
    'z' as i32 as ::core::ffi::c_char,
    '0' as i32 as ::core::ffi::c_char,
    '1' as i32 as ::core::ffi::c_char,
    '2' as i32 as ::core::ffi::c_char,
    '3' as i32 as ::core::ffi::c_char,
    '4' as i32 as ::core::ffi::c_char,
    '5' as i32 as ::core::ffi::c_char,
    '6' as i32 as ::core::ffi::c_char,
    '7' as i32 as ::core::ffi::c_char,
    '8' as i32 as ::core::ffi::c_char,
    '9' as i32 as ::core::ffi::c_char,
    '+' as i32 as ::core::ffi::c_char,
    '/' as i32 as ::core::ffi::c_char,
    '\0' as i32 as ::core::ffi::c_char,
];
static mut base64_pad: ::core::ffi::c_char = '=' as i32 as ::core::ffi::c_char;
static mut base64_reverse_table: [::core::ffi::c_short; 256] = [
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    62 as ::core::ffi::c_int as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    63 as ::core::ffi::c_int as ::core::ffi::c_short,
    52 as ::core::ffi::c_int as ::core::ffi::c_short,
    53 as ::core::ffi::c_int as ::core::ffi::c_short,
    54 as ::core::ffi::c_int as ::core::ffi::c_short,
    55 as ::core::ffi::c_int as ::core::ffi::c_short,
    56 as ::core::ffi::c_int as ::core::ffi::c_short,
    57 as ::core::ffi::c_int as ::core::ffi::c_short,
    58 as ::core::ffi::c_int as ::core::ffi::c_short,
    59 as ::core::ffi::c_int as ::core::ffi::c_short,
    60 as ::core::ffi::c_int as ::core::ffi::c_short,
    61 as ::core::ffi::c_int as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    0 as ::core::ffi::c_int as ::core::ffi::c_short,
    1 as ::core::ffi::c_int as ::core::ffi::c_short,
    2 as ::core::ffi::c_int as ::core::ffi::c_short,
    3 as ::core::ffi::c_int as ::core::ffi::c_short,
    4 as ::core::ffi::c_int as ::core::ffi::c_short,
    5 as ::core::ffi::c_int as ::core::ffi::c_short,
    6 as ::core::ffi::c_int as ::core::ffi::c_short,
    7 as ::core::ffi::c_int as ::core::ffi::c_short,
    8 as ::core::ffi::c_int as ::core::ffi::c_short,
    9 as ::core::ffi::c_int as ::core::ffi::c_short,
    10 as ::core::ffi::c_int as ::core::ffi::c_short,
    11 as ::core::ffi::c_int as ::core::ffi::c_short,
    12 as ::core::ffi::c_int as ::core::ffi::c_short,
    13 as ::core::ffi::c_int as ::core::ffi::c_short,
    14 as ::core::ffi::c_int as ::core::ffi::c_short,
    15 as ::core::ffi::c_int as ::core::ffi::c_short,
    16 as ::core::ffi::c_int as ::core::ffi::c_short,
    17 as ::core::ffi::c_int as ::core::ffi::c_short,
    18 as ::core::ffi::c_int as ::core::ffi::c_short,
    19 as ::core::ffi::c_int as ::core::ffi::c_short,
    20 as ::core::ffi::c_int as ::core::ffi::c_short,
    21 as ::core::ffi::c_int as ::core::ffi::c_short,
    22 as ::core::ffi::c_int as ::core::ffi::c_short,
    23 as ::core::ffi::c_int as ::core::ffi::c_short,
    24 as ::core::ffi::c_int as ::core::ffi::c_short,
    25 as ::core::ffi::c_int as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    26 as ::core::ffi::c_int as ::core::ffi::c_short,
    27 as ::core::ffi::c_int as ::core::ffi::c_short,
    28 as ::core::ffi::c_int as ::core::ffi::c_short,
    29 as ::core::ffi::c_int as ::core::ffi::c_short,
    30 as ::core::ffi::c_int as ::core::ffi::c_short,
    31 as ::core::ffi::c_int as ::core::ffi::c_short,
    32 as ::core::ffi::c_int as ::core::ffi::c_short,
    33 as ::core::ffi::c_int as ::core::ffi::c_short,
    34 as ::core::ffi::c_int as ::core::ffi::c_short,
    35 as ::core::ffi::c_int as ::core::ffi::c_short,
    36 as ::core::ffi::c_int as ::core::ffi::c_short,
    37 as ::core::ffi::c_int as ::core::ffi::c_short,
    38 as ::core::ffi::c_int as ::core::ffi::c_short,
    39 as ::core::ffi::c_int as ::core::ffi::c_short,
    40 as ::core::ffi::c_int as ::core::ffi::c_short,
    41 as ::core::ffi::c_int as ::core::ffi::c_short,
    42 as ::core::ffi::c_int as ::core::ffi::c_short,
    43 as ::core::ffi::c_int as ::core::ffi::c_short,
    44 as ::core::ffi::c_int as ::core::ffi::c_short,
    45 as ::core::ffi::c_int as ::core::ffi::c_short,
    46 as ::core::ffi::c_int as ::core::ffi::c_short,
    47 as ::core::ffi::c_int as ::core::ffi::c_short,
    48 as ::core::ffi::c_int as ::core::ffi::c_short,
    49 as ::core::ffi::c_int as ::core::ffi::c_short,
    50 as ::core::ffi::c_int as ::core::ffi::c_short,
    51 as ::core::ffi::c_int as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
];
#[inline(always)]
unsafe extern "C" fn php_base64_encode_impl(
    mut in_0: *const ::core::ffi::c_uchar,
    mut inl: size_t,
    mut out: *mut ::core::ffi::c_uchar,
    mut flags: zend_long,
) -> *mut ::core::ffi::c_uchar {
    while inl > 2 as size_t {
        let fresh8 = out;
        out = out.offset(1);
        *fresh8 = base64_table[(*in_0.offset(0 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as usize]
            as ::core::ffi::c_uchar;
        let fresh9 = out;
        out = out.offset(1);
        *fresh9 = base64_table[(((*in_0.offset(0 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int & 0x3 as ::core::ffi::c_int)
            << 4 as ::core::ffi::c_int)
            + (*in_0.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                >> 4 as ::core::ffi::c_int)) as usize] as ::core::ffi::c_uchar;
        let fresh10 = out;
        out = out.offset(1);
        *fresh10 = base64_table[(((*in_0.offset(1 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int & 0xf as ::core::ffi::c_int)
            << 2 as ::core::ffi::c_int)
            + (*in_0.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                >> 6 as ::core::ffi::c_int)) as usize] as ::core::ffi::c_uchar;
        let fresh11 = out;
        out = out.offset(1);
        *fresh11 = base64_table[(*in_0.offset(2 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int) as usize]
            as ::core::ffi::c_uchar;
        in_0 = in_0.offset(3 as ::core::ffi::c_int as isize);
        inl = inl.wrapping_sub(3 as size_t);
    }
    let mut current_block_22: u64;
    if inl != 0 as size_t {
        current_block_22 = 6873731126896040597;
    } else {
        current_block_22 = 15652330335145281839;
    }
    match current_block_22 {
        6873731126896040597 => {
            let fresh12 = out;
            out = out.offset(1);
            *fresh12 = base64_table[(*in_0.offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as usize]
                as ::core::ffi::c_uchar;
            let mut current_block_20: u64;
            if inl > 1 as size_t {
                current_block_20 = 10879442775620481940;
            } else {
                current_block_20 = 11006700562992250127;
            }
            match current_block_20 {
                11006700562992250127 => {
                    let fresh16 = out;
                    out = out.offset(1);
                    *fresh16 = base64_table[((*in_0
                        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        & 0x3 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        as usize] as ::core::ffi::c_uchar;
                    let mut current_block_18: u64;
                    if flags & PHP_BASE64_NO_PADDING as zend_long == 0 as zend_long {
                        current_block_18 = 2979737022853876585;
                    } else {
                        current_block_18 = 17860125682698302841;
                    }
                    match current_block_18 {
                        2979737022853876585 => {
                            let fresh17 = out;
                            out = out.offset(1);
                            *fresh17 = base64_pad as ::core::ffi::c_uchar;
                            let fresh18 = out;
                            out = out.offset(1);
                            *fresh18 = base64_pad as ::core::ffi::c_uchar;
                        }
                        _ => {}
                    }
                }
                _ => {
                    let fresh13 = out;
                    out = out.offset(1);
                    *fresh13 = base64_table[(((*in_0
                        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        & 0x3 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        + (*in_0.offset(1 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int >> 4 as ::core::ffi::c_int)) as usize]
                        as ::core::ffi::c_uchar;
                    let fresh14 = out;
                    out = out.offset(1);
                    *fresh14 = base64_table[((*in_0
                        .offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        & 0xf as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                        as usize] as ::core::ffi::c_uchar;
                    let mut current_block_12: u64;
                    if flags & PHP_BASE64_NO_PADDING as zend_long == 0 as zend_long {
                        current_block_12 = 5720623009719927633;
                    } else {
                        current_block_12 = 2868539653012386629;
                    }
                    match current_block_12 {
                        5720623009719927633 => {
                            let fresh15 = out;
                            out = out.offset(1);
                            *fresh15 = base64_pad as ::core::ffi::c_uchar;
                        }
                        _ => {}
                    }
                }
            }
        }
        _ => {}
    }
    *out = '\0' as i32 as ::core::ffi::c_uchar;
    return out;
}
#[inline(always)]
unsafe extern "C" fn php_base64_decode_impl(
    mut in_0: *const ::core::ffi::c_uchar,
    mut inl: size_t,
    mut out: *mut ::core::ffi::c_uchar,
    mut outl: *mut size_t,
    mut strict: bool,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut ch: ::core::ffi::c_int = 0;
    let mut i: size_t = 0 as size_t;
    let mut padding: size_t = 0 as size_t;
    let mut j: size_t = *outl;
    loop {
        let fresh0 = inl;
        inl = inl.wrapping_sub(1);
        if fresh0 > 0 as size_t {
            current_block = 16668937799742929182;
        } else {
            current_block = 26972500619410423;
        }
        match current_block {
            26972500619410423 => {
                if strict as ::core::ffi::c_int != 0
                    && i.wrapping_rem(4 as size_t) == 1 as size_t
                {
                    current_block = 2626983522064882429;
                    break;
                } else {
                    current_block = 5783071609795492627;
                    break;
                }
            }
            _ => {
                let fresh1 = in_0;
                in_0 = in_0.offset(1);
                ch = *fresh1 as ::core::ffi::c_int;
                if ch == base64_pad as ::core::ffi::c_int {
                    current_block = 14916268686031723178;
                } else {
                    current_block = 17778012151635330486;
                }
                match current_block {
                    14916268686031723178 => {
                        padding = padding.wrapping_add(1);
                    }
                    _ => {
                        ch = base64_reverse_table[ch as usize] as ::core::ffi::c_int;
                        if !strict {
                            current_block = 15240798224410183470;
                        } else {
                            current_block = 7351195479953500246;
                        }
                        match current_block {
                            15240798224410183470 => {
                                if ch < 0 as ::core::ffi::c_int {
                                    continue;
                                }
                            }
                            _ => {
                                if ch == -(1 as ::core::ffi::c_int) {
                                    continue;
                                }
                                if ch == -(2 as ::core::ffi::c_int) || padding != 0 {
                                    current_block = 2626983522064882429;
                                    break;
                                }
                            }
                        }
                        let mut current_block_8: u64;
                        match i.wrapping_rem(4 as size_t) {
                            0 => {
                                current_block_8 = 3535464993184167114;
                            }
                            1 => {
                                current_block_8 = 1759192247035930097;
                            }
                            2 => {
                                current_block_8 = 10216809962061794194;
                            }
                            3 => {
                                current_block_8 = 3228553190540723887;
                            }
                            _ => {
                                current_block_8 = 15904375183555213903;
                            }
                        }
                        match current_block_8 {
                            10216809962061794194 => {
                                let fresh4 = j;
                                j = j.wrapping_add(1);
                                let ref mut fresh5 = *out.offset(fresh4 as isize);
                                *fresh5 = (*fresh5 as ::core::ffi::c_int
                                    | ch >> 2 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
                                *out.offset(j as isize) = ((ch & 0x3 as ::core::ffi::c_int)
                                    << 6 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
                            }
                            1759192247035930097 => {
                                let fresh2 = j;
                                j = j.wrapping_add(1);
                                let ref mut fresh3 = *out.offset(fresh2 as isize);
                                *fresh3 = (*fresh3 as ::core::ffi::c_int
                                    | ch >> 4 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
                                *out.offset(j as isize) = ((ch & 0xf as ::core::ffi::c_int)
                                    << 4 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
                            }
                            3535464993184167114 => {
                                *out.offset(j as isize) = (ch << 2 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar;
                            }
                            3228553190540723887 => {
                                let fresh6 = j;
                                j = j.wrapping_add(1);
                                let ref mut fresh7 = *out.offset(fresh6 as isize);
                                *fresh7 = (*fresh7 as ::core::ffi::c_int | ch)
                                    as ::core::ffi::c_uchar;
                            }
                            _ => {}
                        }
                        i = i.wrapping_add(1);
                    }
                }
            }
        }
    }
    match current_block {
        5783071609795492627 => {
            if strict as ::core::ffi::c_int != 0 && padding != 0
                && (padding > 2 as size_t
                    || i.wrapping_add(padding).wrapping_rem(4 as size_t) != 0 as size_t)
            {
                current_block = 2626983522064882429;
            } else {
                current_block = 5634871135123216486;
            }
            match current_block {
                2626983522064882429 => {}
                _ => {
                    *outl = j;
                    *out.offset(j as isize) = '\0' as i32 as ::core::ffi::c_uchar;
                    return 1 as ::core::ffi::c_int;
                }
            }
        }
        _ => {}
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub static mut php_base64_encode_ptr: Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_uchar,
        size_t,
        zend_long,
    ) -> *mut zend_string,
> = None;
#[no_mangle]
pub static mut php_base64_decode_ex_ptr: Option<
    unsafe extern "C" fn(*const ::core::ffi::c_uchar, size_t, bool) -> *mut zend_string,
> = None;
// The AVX512 (+VBMI) encode/decode entry points could not be
// translated (c2rust: "Unsupported vector default initializer"),
// but `zm_startup_base64_intrin` dispatches to them on AVX512
// CPUs — and this machine has AVX512F/VBMI. Scalar fallbacks
// delegating to the _default implementations: identical output,
// only the SIMD acceleration is missing (same approach as the
// crc32_x86 scalar fallback in this round).
#[no_mangle]
pub unsafe extern "C" fn php_base64_encode_avx512(
    mut str: *const ::core::ffi::c_uchar,
    mut length: size_t,
    mut flags: zend_long,
) -> *mut zend_string {
    php_base64_encode_default(str, length, flags)
}
#[no_mangle]
pub unsafe extern "C" fn php_base64_decode_ex_avx512(
    mut str: *const ::core::ffi::c_uchar,
    mut length: size_t,
    mut strict: bool,
) -> *mut zend_string {
    php_base64_decode_ex_default(str, length, strict)
}
#[no_mangle]
pub unsafe extern "C" fn php_base64_encode_avx512_vbmi(
    mut str: *const ::core::ffi::c_uchar,
    mut length: size_t,
    mut flags: zend_long,
) -> *mut zend_string {
    php_base64_encode_default(str, length, flags)
}
#[no_mangle]
pub unsafe extern "C" fn php_base64_decode_ex_avx512_vbmi(
    mut str: *const ::core::ffi::c_uchar,
    mut length: size_t,
    mut strict: bool,
) -> *mut zend_string {
    php_base64_decode_ex_default(str, length, strict)
}

#[no_mangle]
pub unsafe extern "C" fn php_base64_encode_ex(
    mut str: *const ::core::ffi::c_uchar,
    mut length: size_t,
    mut flags: zend_long,
) -> *mut zend_string {
    return php_base64_encode_ptr.expect("non-null function pointer")(str, length, flags);
}
#[no_mangle]
pub unsafe extern "C" fn php_base64_decode_ex(
    mut str: *const ::core::ffi::c_uchar,
    mut length: size_t,
    mut strict: bool,
) -> *mut zend_string {
    return php_base64_decode_ex_ptr
        .expect("non-null function pointer")(str, length, strict);
}
#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
#[no_mangle]
pub unsafe extern "C" fn zm_startup_base64_intrin(
    _type: ::core::ffi::c_int,
    _module_number: ::core::ffi::c_int,
) -> zend_result {
    // The same scalar implementations used when x86 SIMD is unavailable.
    php_base64_encode_ptr = Some(php_base64_encode_default);
    php_base64_decode_ex_ptr = Some(php_base64_decode_ex_default);
    SUCCESS
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[no_mangle]
pub unsafe extern "C" fn zm_startup_base64_intrin(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    let mut current_block_17: u64;
    if zend_cpu_supports_avx512_vbmi() != 0 {
        current_block_17 = 18088007599891946824;
    } else {
        current_block_17 = 9188997750422900590;
    }
    match current_block_17 {
        9188997750422900590 => {
            let mut current_block_16: u64;
            if zend_cpu_supports_avx512() != 0 {
                current_block_16 = 14155750587950065367;
            } else {
                current_block_16 = 12517898123489920830;
            }
            match current_block_16 {
                12517898123489920830 => {
                    let mut current_block_15: u64;
                    if zend_cpu_supports_avx2() != 0 {
                        current_block_15 = 15240798224410183470;
                    } else {
                        current_block_15 = 15427931788582360902;
                    }
                    match current_block_15 {
                        15427931788582360902 => {
                            let mut current_block_14: u64;
                            if zend_cpu_supports_ssse3() != 0 {
                                current_block_14 = 10886091980245723256;
                            } else {
                                current_block_14 = 14523784380283086299;
                            }
                            match current_block_14 {
                                14523784380283086299 => {
                                    php_base64_encode_ptr = Some(
                                        php_base64_encode_default
                                            as unsafe extern "C" fn(
                                                *const ::core::ffi::c_uchar,
                                                size_t,
                                                zend_long,
                                            ) -> *mut zend_string,
                                    )
                                        as Option<
                                            unsafe extern "C" fn(
                                                *const ::core::ffi::c_uchar,
                                                size_t,
                                                zend_long,
                                            ) -> *mut zend_string,
                                        >;
                                    php_base64_decode_ex_ptr = Some(
                                        php_base64_decode_ex_default
                                            as unsafe extern "C" fn(
                                                *const ::core::ffi::c_uchar,
                                                size_t,
                                                bool,
                                            ) -> *mut zend_string,
                                    )
                                        as Option<
                                            unsafe extern "C" fn(
                                                *const ::core::ffi::c_uchar,
                                                size_t,
                                                bool,
                                            ) -> *mut zend_string,
                                        >;
                                }
                                _ => {
                                    php_base64_encode_ptr = Some(
                                        php_base64_encode_ssse3
                                            as unsafe extern "C" fn(
                                                *const ::core::ffi::c_uchar,
                                                size_t,
                                                zend_long,
                                            ) -> *mut zend_string,
                                    )
                                        as Option<
                                            unsafe extern "C" fn(
                                                *const ::core::ffi::c_uchar,
                                                size_t,
                                                zend_long,
                                            ) -> *mut zend_string,
                                        >;
                                    php_base64_decode_ex_ptr = Some(
                                        php_base64_decode_ex_ssse3
                                            as unsafe extern "C" fn(
                                                *const ::core::ffi::c_uchar,
                                                size_t,
                                                bool,
                                            ) -> *mut zend_string,
                                    )
                                        as Option<
                                            unsafe extern "C" fn(
                                                *const ::core::ffi::c_uchar,
                                                size_t,
                                                bool,
                                            ) -> *mut zend_string,
                                        >;
                                }
                            }
                        }
                        _ => {
                            php_base64_encode_ptr = Some(
                                php_base64_encode_avx2
                                    as unsafe extern "C" fn(
                                        *const ::core::ffi::c_uchar,
                                        size_t,
                                        zend_long,
                                    ) -> *mut zend_string,
                            )
                                as Option<
                                    unsafe extern "C" fn(
                                        *const ::core::ffi::c_uchar,
                                        size_t,
                                        zend_long,
                                    ) -> *mut zend_string,
                                >;
                            php_base64_decode_ex_ptr = Some(
                                php_base64_decode_ex_avx2
                                    as unsafe extern "C" fn(
                                        *const ::core::ffi::c_uchar,
                                        size_t,
                                        bool,
                                    ) -> *mut zend_string,
                            )
                                as Option<
                                    unsafe extern "C" fn(
                                        *const ::core::ffi::c_uchar,
                                        size_t,
                                        bool,
                                    ) -> *mut zend_string,
                                >;
                        }
                    }
                }
                _ => {
                    php_base64_encode_ptr = Some(
                        php_base64_encode_avx512
                            as unsafe extern "C" fn(
                                *const ::core::ffi::c_uchar,
                                size_t,
                                zend_long,
                            ) -> *mut zend_string,
                    )
                        as Option<
                            unsafe extern "C" fn(
                                *const ::core::ffi::c_uchar,
                                size_t,
                                zend_long,
                            ) -> *mut zend_string,
                        >;
                    php_base64_decode_ex_ptr = Some(
                        php_base64_decode_ex_avx512
                            as unsafe extern "C" fn(
                                *const ::core::ffi::c_uchar,
                                size_t,
                                bool,
                            ) -> *mut zend_string,
                    )
                        as Option<
                            unsafe extern "C" fn(
                                *const ::core::ffi::c_uchar,
                                size_t,
                                bool,
                            ) -> *mut zend_string,
                        >;
                }
            }
        }
        _ => {
            php_base64_encode_ptr = Some(
                php_base64_encode_avx512_vbmi
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_uchar,
                        size_t,
                        zend_long,
                    ) -> *mut zend_string,
            )
                as Option<
                    unsafe extern "C" fn(
                        *const ::core::ffi::c_uchar,
                        size_t,
                        zend_long,
                    ) -> *mut zend_string,
                >;
            php_base64_decode_ex_ptr = Some(
                php_base64_decode_ex_avx512_vbmi
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_uchar,
                        size_t,
                        bool,
                    ) -> *mut zend_string,
            )
                as Option<
                    unsafe extern "C" fn(
                        *const ::core::ffi::c_uchar,
                        size_t,
                        bool,
                    ) -> *mut zend_string,
                >;
        }
    }
    return SUCCESS;
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
unsafe extern "C" fn php_base64_encode_avx2_reshuffle(mut in_0: __m256i) -> __m256i {
    let mut t0: __m256i = _mm256_setzero_si256();
    let mut t1: __m256i = _mm256_setzero_si256();
    let mut t2: __m256i = _mm256_setzero_si256();
    let mut t3: __m256i = _mm256_setzero_si256();
    in_0 = _mm256_shuffle_epi8(
        in_0,
        _mm256_set_epi8(
            10 as ::core::ffi::c_char,
            11 as ::core::ffi::c_char,
            9 as ::core::ffi::c_char,
            10 as ::core::ffi::c_char,
            7 as ::core::ffi::c_char,
            8 as ::core::ffi::c_char,
            6 as ::core::ffi::c_char,
            7 as ::core::ffi::c_char,
            4 as ::core::ffi::c_char,
            5 as ::core::ffi::c_char,
            3 as ::core::ffi::c_char,
            4 as ::core::ffi::c_char,
            1 as ::core::ffi::c_char,
            2 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            1 as ::core::ffi::c_char,
            14 as ::core::ffi::c_char,
            15 as ::core::ffi::c_char,
            13 as ::core::ffi::c_char,
            14 as ::core::ffi::c_char,
            11 as ::core::ffi::c_char,
            12 as ::core::ffi::c_char,
            10 as ::core::ffi::c_char,
            11 as ::core::ffi::c_char,
            8 as ::core::ffi::c_char,
            9 as ::core::ffi::c_char,
            7 as ::core::ffi::c_char,
            8 as ::core::ffi::c_char,
            5 as ::core::ffi::c_char,
            6 as ::core::ffi::c_char,
            4 as ::core::ffi::c_char,
            5 as ::core::ffi::c_char,
        ),
    );
    t0 = _mm256_and_si256(in_0, _mm256_set1_epi32(0xfc0fc00 as ::core::ffi::c_int));
    t1 = _mm256_mulhi_epu16(t0, _mm256_set1_epi32(0x4000040 as ::core::ffi::c_int));
    t2 = _mm256_and_si256(in_0, _mm256_set1_epi32(0x3f03f0 as ::core::ffi::c_int));
    t3 = _mm256_mullo_epi16(t2, _mm256_set1_epi32(0x1000010 as ::core::ffi::c_int));
    return _mm256_or_si256(t1, t3);
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
unsafe extern "C" fn php_base64_encode_avx2_translate(mut in_0: __m256i) -> __m256i {
    let mut lut: __m256i = _mm256_setzero_si256();
    let mut indices: __m256i = _mm256_setzero_si256();
    let mut mask: __m256i = _mm256_setzero_si256();
    lut = _mm256_setr_epi8(
        65 as ::core::ffi::c_char,
        71 as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(19 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(16 as ::core::ffi::c_int) as ::core::ffi::c_char,
        0 as ::core::ffi::c_char,
        0 as ::core::ffi::c_char,
        65 as ::core::ffi::c_char,
        71 as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(19 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(16 as ::core::ffi::c_int) as ::core::ffi::c_char,
        0 as ::core::ffi::c_char,
        0 as ::core::ffi::c_char,
    );
    indices = _mm256_subs_epu8(in_0, _mm256_set1_epi8(51 as ::core::ffi::c_char));
    mask = _mm256_cmpgt_epi8(in_0, _mm256_set1_epi8(25 as ::core::ffi::c_char));
    indices = _mm256_sub_epi8(indices, mask);
    return _mm256_add_epi8(in_0, _mm256_shuffle_epi8(lut, indices));
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "ssse3")]
unsafe extern "C" fn php_base64_encode_ssse3_reshuffle(mut in_0: __m128i) -> __m128i {
    let mut t0: __m128i = _mm_setzero_si128();
    let mut t1: __m128i = _mm_setzero_si128();
    let mut t2: __m128i = _mm_setzero_si128();
    let mut t3: __m128i = _mm_setzero_si128();
    in_0 = _mm_shuffle_epi8(
        in_0,
        _mm_set_epi8(
            10 as ::core::ffi::c_char,
            11 as ::core::ffi::c_char,
            9 as ::core::ffi::c_char,
            10 as ::core::ffi::c_char,
            7 as ::core::ffi::c_char,
            8 as ::core::ffi::c_char,
            6 as ::core::ffi::c_char,
            7 as ::core::ffi::c_char,
            4 as ::core::ffi::c_char,
            5 as ::core::ffi::c_char,
            3 as ::core::ffi::c_char,
            4 as ::core::ffi::c_char,
            1 as ::core::ffi::c_char,
            2 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            1 as ::core::ffi::c_char,
        ),
    );
    t0 = _mm_and_si128(in_0, _mm_set1_epi32(0xfc0fc00 as ::core::ffi::c_int));
    t1 = _mm_mulhi_epu16(t0, _mm_set1_epi32(0x4000040 as ::core::ffi::c_int));
    t2 = _mm_and_si128(in_0, _mm_set1_epi32(0x3f03f0 as ::core::ffi::c_int));
    t3 = _mm_mullo_epi16(t2, _mm_set1_epi32(0x1000010 as ::core::ffi::c_int));
    return _mm_or_si128(t1, t3);
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "ssse3")]
unsafe extern "C" fn php_base64_encode_ssse3_translate(mut in_0: __m128i) -> __m128i {
    let mut mask: __m128i = _mm_setzero_si128();
    let mut indices: __m128i = _mm_setzero_si128();
    let mut lut: __m128i = _mm_setr_epi8(
        65 as ::core::ffi::c_char,
        71 as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(4 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(19 as ::core::ffi::c_int) as ::core::ffi::c_char,
        -(16 as ::core::ffi::c_int) as ::core::ffi::c_char,
        0 as ::core::ffi::c_char,
        0 as ::core::ffi::c_char,
    );
    indices = _mm_subs_epu8(in_0, _mm_set1_epi8(51 as ::core::ffi::c_char));
    mask = _mm_cmpgt_epi8(in_0, _mm_set1_epi8(25 as ::core::ffi::c_char));
    indices = _mm_sub_epi8(indices, mask);
    return _mm_add_epi8(in_0, _mm_shuffle_epi8(lut, indices));
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
#[no_mangle]
pub unsafe extern "C" fn php_base64_encode_avx2(
    mut str: *const ::core::ffi::c_uchar,
    mut length: size_t,
    mut flags: zend_long,
) -> *mut zend_string {
    let mut c: *const ::core::ffi::c_uchar = str;
    let mut o: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    result = zend_string_safe_alloc(
        length.wrapping_add(2 as size_t).wrapping_div(3 as size_t),
        (4 as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
        0 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    o = &raw mut (*result).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar;
    let mut current_block_11: u64;
    if length > 31 as size_t {
        current_block_11 = 14916268686031723178;
    } else {
        current_block_11 = 1841672684692190573;
    }
    match current_block_11 {
        14916268686031723178 => {
            let mut s: __m256i = _mm256_loadu_si256(c as *mut __m256i);
            s = _mm256_permutevar8x32_epi32(
                s,
                _mm256_setr_epi32(
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                    1 as ::core::ffi::c_int,
                    2 as ::core::ffi::c_int,
                    3 as ::core::ffi::c_int,
                    4 as ::core::ffi::c_int,
                    5 as ::core::ffi::c_int,
                    6 as ::core::ffi::c_int,
                ),
            );
            loop {
                s = php_base64_encode_avx2_reshuffle(s);
                s = php_base64_encode_avx2_translate(s);
                _mm256_storeu_si256(o as *mut __m256i_u, s);
                c = c.offset(24 as ::core::ffi::c_int as isize);
                o = o.offset(32 as ::core::ffi::c_int as isize);
                length = length.wrapping_sub(24 as size_t);
                if length < 28 as size_t {
                    break;
                }
                s = _mm256_loadu_si256(
                    c.offset(-(4 as ::core::ffi::c_int as isize)) as *mut __m256i,
                );
            }
        }
        _ => {}
    }
    o = php_base64_encode_impl(c, length, o, flags);
    (*result).len = o
        .offset_from(
            &raw mut (*result).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
        ) as ::core::ffi::c_long as size_t;
    return result;
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "ssse3")]
#[no_mangle]
pub unsafe extern "C" fn php_base64_encode_ssse3(
    mut str: *const ::core::ffi::c_uchar,
    mut length: size_t,
    mut flags: zend_long,
) -> *mut zend_string {
    let mut c: *const ::core::ffi::c_uchar = str;
    let mut o: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    result = zend_string_safe_alloc(
        length.wrapping_add(2 as size_t).wrapping_div(3 as size_t),
        (4 as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
        0 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    o = &raw mut (*result).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar;
    while length > 15 as size_t {
        let mut s: __m128i = _mm_loadu_si128(c as *mut __m128i);
        s = php_base64_encode_ssse3_reshuffle(s);
        s = php_base64_encode_ssse3_translate(s);
        _mm_storeu_si128(o as *mut __m128i_u, s);
        c = c.offset(12 as ::core::ffi::c_int as isize);
        o = o.offset(16 as ::core::ffi::c_int as isize);
        length = length.wrapping_sub(12 as size_t);
    }
    o = php_base64_encode_impl(c, length, o, flags);
    (*result).len = o
        .offset_from(
            &raw mut (*result).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
        ) as ::core::ffi::c_long as size_t;
    return result;
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
unsafe extern "C" fn php_base64_decode_avx2_reshuffle(mut in_0: __m256i) -> __m256i {
    let mut merge_ab_and_bc: __m256i = _mm256_setzero_si256();
    let mut out: __m256i = _mm256_setzero_si256();
    merge_ab_and_bc = _mm256_maddubs_epi16(
        in_0,
        _mm256_set1_epi32(0x1400140 as ::core::ffi::c_int),
    );
    out = _mm256_madd_epi16(
        merge_ab_and_bc,
        _mm256_set1_epi32(0x11000 as ::core::ffi::c_int),
    );
    out = _mm256_shuffle_epi8(
        out,
        _mm256_setr_epi8(
            2 as ::core::ffi::c_char,
            1 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            6 as ::core::ffi::c_char,
            5 as ::core::ffi::c_char,
            4 as ::core::ffi::c_char,
            10 as ::core::ffi::c_char,
            9 as ::core::ffi::c_char,
            8 as ::core::ffi::c_char,
            14 as ::core::ffi::c_char,
            13 as ::core::ffi::c_char,
            12 as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            2 as ::core::ffi::c_char,
            1 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            6 as ::core::ffi::c_char,
            5 as ::core::ffi::c_char,
            4 as ::core::ffi::c_char,
            10 as ::core::ffi::c_char,
            9 as ::core::ffi::c_char,
            8 as ::core::ffi::c_char,
            14 as ::core::ffi::c_char,
            13 as ::core::ffi::c_char,
            12 as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
        ),
    );
    return _mm256_permutevar8x32_epi32(
        out,
        _mm256_setr_epi32(
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
            4 as ::core::ffi::c_int,
            5 as ::core::ffi::c_int,
            6 as ::core::ffi::c_int,
            -(1 as ::core::ffi::c_int),
            -(1 as ::core::ffi::c_int),
        ),
    );
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "ssse3")]
unsafe extern "C" fn php_base64_decode_ssse3_reshuffle(mut in_0: __m128i) -> __m128i {
    let mut merge_ab_and_bc: __m128i = _mm_setzero_si128();
    let mut out: __m128i = _mm_setzero_si128();
    merge_ab_and_bc = _mm_maddubs_epi16(
        in_0,
        _mm_set1_epi32(0x1400140 as ::core::ffi::c_int),
    );
    out = _mm_madd_epi16(merge_ab_and_bc, _mm_set1_epi32(0x11000 as ::core::ffi::c_int));
    return _mm_shuffle_epi8(
        out,
        _mm_setr_epi8(
            2 as ::core::ffi::c_char,
            1 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            6 as ::core::ffi::c_char,
            5 as ::core::ffi::c_char,
            4 as ::core::ffi::c_char,
            10 as ::core::ffi::c_char,
            9 as ::core::ffi::c_char,
            8 as ::core::ffi::c_char,
            14 as ::core::ffi::c_char,
            13 as ::core::ffi::c_char,
            12 as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
        ),
    );
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
#[no_mangle]
pub unsafe extern "C" fn php_base64_decode_ex_avx2(
    mut str: *const ::core::ffi::c_uchar,
    mut length: size_t,
    mut strict: bool,
) -> *mut zend_string {
    let mut c: *const ::core::ffi::c_uchar = str;
    let mut o: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut outl: size_t = 0 as size_t;
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    result = zend_string_alloc(length, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    o = &raw mut (*result).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar;
    while length
        > (31 as ::core::ffi::c_int + 11 as ::core::ffi::c_int + 2 as ::core::ffi::c_int)
            as size_t
    {
        let mut lut_lo: __m256i = _mm256_setzero_si256();
        let mut lut_hi: __m256i = _mm256_setzero_si256();
        let mut lut_roll: __m256i = _mm256_setzero_si256();
        let mut hi_nibbles: __m256i = _mm256_setzero_si256();
        let mut lo_nibbles: __m256i = _mm256_setzero_si256();
        let mut hi: __m256i = _mm256_setzero_si256();
        let mut lo: __m256i = _mm256_setzero_si256();
        let mut str_0: __m256i = _mm256_loadu_si256(c as *mut __m256i);
        lut_lo = _mm256_setr_epi8(
            0x15 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x13 as ::core::ffi::c_char,
            0x1a as ::core::ffi::c_char,
            0x1b as ::core::ffi::c_char,
            0x1b as ::core::ffi::c_char,
            0x1b as ::core::ffi::c_char,
            0x1a as ::core::ffi::c_char,
            0x15 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x13 as ::core::ffi::c_char,
            0x1a as ::core::ffi::c_char,
            0x1b as ::core::ffi::c_char,
            0x1b as ::core::ffi::c_char,
            0x1b as ::core::ffi::c_char,
            0x1a as ::core::ffi::c_char,
        );
        lut_hi = _mm256_setr_epi8(
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x1 as ::core::ffi::c_char,
            0x2 as ::core::ffi::c_char,
            0x4 as ::core::ffi::c_char,
            0x8 as ::core::ffi::c_char,
            0x4 as ::core::ffi::c_char,
            0x8 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x1 as ::core::ffi::c_char,
            0x2 as ::core::ffi::c_char,
            0x4 as ::core::ffi::c_char,
            0x8 as ::core::ffi::c_char,
            0x4 as ::core::ffi::c_char,
            0x8 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
        );
        lut_roll = _mm256_setr_epi8(
            0 as ::core::ffi::c_char,
            16 as ::core::ffi::c_char,
            19 as ::core::ffi::c_char,
            4 as ::core::ffi::c_char,
            -(65 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(65 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(71 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(71 as ::core::ffi::c_int) as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            16 as ::core::ffi::c_char,
            19 as ::core::ffi::c_char,
            4 as ::core::ffi::c_char,
            -(65 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(65 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(71 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(71 as ::core::ffi::c_int) as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
        );
        hi_nibbles = _mm256_and_si256(
            _mm256_srli_epi32(str_0, 4 as ::core::ffi::c_int),
            _mm256_set1_epi8(0x2f as ::core::ffi::c_char),
        );
        lo_nibbles = _mm256_and_si256(
            str_0,
            _mm256_set1_epi8(0x2f as ::core::ffi::c_char),
        );
        hi = _mm256_shuffle_epi8(lut_hi, hi_nibbles);
        lo = _mm256_shuffle_epi8(lut_lo, lo_nibbles);
        if _mm256_testz_si256(lo, hi) == 0 {
            break;
        }
        let mut eq_2f: __m256i = _mm256_setzero_si256();
        let mut roll: __m256i = _mm256_setzero_si256();
        eq_2f = _mm256_cmpeq_epi8(str_0, _mm256_set1_epi8(0x2f as ::core::ffi::c_char));
        roll = _mm256_shuffle_epi8(lut_roll, _mm256_add_epi8(eq_2f, hi_nibbles));
        str_0 = _mm256_add_epi8(str_0, roll);
        str_0 = php_base64_decode_avx2_reshuffle(str_0);
        _mm256_storeu_si256(o as *mut __m256i_u, str_0);
        c = c.offset(32 as ::core::ffi::c_int as isize);
        o = o.offset(24 as ::core::ffi::c_int as isize);
        outl = outl.wrapping_add(24 as size_t);
        length = length.wrapping_sub(32 as size_t);
    }
    let mut current_block_22: u64;
    if php_base64_decode_impl(
        c,
        length,
        &raw mut (*result).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
        &raw mut outl,
        strict,
    ) == 0
    {
        current_block_22 = 5948590327928692120;
    } else {
        current_block_22 = 4808432441040389987;
    }
    match current_block_22 {
        4808432441040389987 => {}
        _ => {
            zend_string_efree(result as *mut zend_string);
            return ::core::ptr::null_mut::<zend_string>();
        }
    }
    (*result).len = outl;
    return result;
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "ssse3")]
#[no_mangle]
pub unsafe extern "C" fn php_base64_decode_ex_ssse3(
    mut str: *const ::core::ffi::c_uchar,
    mut length: size_t,
    mut strict: bool,
) -> *mut zend_string {
    let mut c: *const ::core::ffi::c_uchar = str;
    let mut o: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut outl: size_t = 0 as size_t;
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    result = zend_string_alloc(length, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    o = &raw mut (*result).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar;
    while length
        > (15 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 2 as ::core::ffi::c_int)
            as size_t
    {
        let mut lut_lo: __m128i = _mm_setzero_si128();
        let mut lut_hi: __m128i = _mm_setzero_si128();
        let mut lut_roll: __m128i = _mm_setzero_si128();
        let mut hi_nibbles: __m128i = _mm_setzero_si128();
        let mut lo_nibbles: __m128i = _mm_setzero_si128();
        let mut hi: __m128i = _mm_setzero_si128();
        let mut lo: __m128i = _mm_setzero_si128();
        let mut s: __m128i = _mm_loadu_si128(c as *mut __m128i);
        lut_lo = _mm_setr_epi8(
            0x15 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x11 as ::core::ffi::c_char,
            0x13 as ::core::ffi::c_char,
            0x1a as ::core::ffi::c_char,
            0x1b as ::core::ffi::c_char,
            0x1b as ::core::ffi::c_char,
            0x1b as ::core::ffi::c_char,
            0x1a as ::core::ffi::c_char,
        );
        lut_hi = _mm_setr_epi8(
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x1 as ::core::ffi::c_char,
            0x2 as ::core::ffi::c_char,
            0x4 as ::core::ffi::c_char,
            0x8 as ::core::ffi::c_char,
            0x4 as ::core::ffi::c_char,
            0x8 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
            0x10 as ::core::ffi::c_char,
        );
        lut_roll = _mm_setr_epi8(
            0 as ::core::ffi::c_char,
            16 as ::core::ffi::c_char,
            19 as ::core::ffi::c_char,
            4 as ::core::ffi::c_char,
            -(65 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(65 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(71 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(71 as ::core::ffi::c_int) as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
        );
        hi_nibbles = _mm_and_si128(
            _mm_srli_epi32(s, 4 as ::core::ffi::c_int),
            _mm_set1_epi8(0x2f as ::core::ffi::c_char),
        );
        lo_nibbles = _mm_and_si128(s, _mm_set1_epi8(0x2f as ::core::ffi::c_char));
        hi = _mm_shuffle_epi8(lut_hi, hi_nibbles);
        lo = _mm_shuffle_epi8(lut_lo, lo_nibbles);
        if (_mm_movemask_epi8(
            _mm_cmpgt_epi8(
                _mm_and_si128(lo, hi),
                _mm_set1_epi8(0 as ::core::ffi::c_char),
            ),
        ) != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            break;
        }
        let mut eq_2f: __m128i = _mm_setzero_si128();
        let mut roll: __m128i = _mm_setzero_si128();
        eq_2f = _mm_cmpeq_epi8(s, _mm_set1_epi8(0x2f as ::core::ffi::c_char));
        roll = _mm_shuffle_epi8(lut_roll, _mm_add_epi8(eq_2f, hi_nibbles));
        s = _mm_add_epi8(s, roll);
        s = php_base64_decode_ssse3_reshuffle(s);
        _mm_storeu_si128(o as *mut __m128i_u, s);
        c = c.offset(16 as ::core::ffi::c_int as isize);
        o = o.offset(12 as ::core::ffi::c_int as isize);
        outl = outl.wrapping_add(12 as size_t);
        length = length.wrapping_sub(16 as size_t);
    }
    let mut current_block_23: u64;
    if php_base64_decode_impl(
        c,
        length,
        &raw mut (*result).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
        &raw mut outl,
        strict,
    ) == 0
    {
        current_block_23 = 2370887241019905314;
    } else {
        current_block_23 = 12147880666119273379;
    }
    match current_block_23 {
        12147880666119273379 => {}
        _ => {
            zend_string_efree(result as *mut zend_string);
            return ::core::ptr::null_mut::<zend_string>();
        }
    }
    (*result).len = outl;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn php_base64_encode_default(
    mut str: *const ::core::ffi::c_uchar,
    mut length: size_t,
    mut flags: zend_long,
) -> *mut zend_string {
    let mut p: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    result = zend_string_safe_alloc(
        length.wrapping_add(2 as size_t).wrapping_div(3 as size_t),
        (4 as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
        0 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    p = &raw mut (*result).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar;
    p = php_base64_encode_impl(str, length, p, flags);
    (*result).len = p
        .offset_from(
            &raw mut (*result).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
        ) as ::core::ffi::c_long as size_t;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn php_base64_decode_ex_default(
    mut str: *const ::core::ffi::c_uchar,
    mut length: size_t,
    mut strict: bool,
) -> *mut zend_string {
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut outl: size_t = 0 as size_t;
    result = zend_string_alloc(length, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    let mut current_block_3: u64;
    if php_base64_decode_impl(
        str,
        length,
        &raw mut (*result).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
        &raw mut outl,
        strict,
    ) == 0
    {
        current_block_3 = 12237857397564741460;
    } else {
        current_block_3 = 16658872821858055392;
    }
    match current_block_3 {
        16658872821858055392 => {}
        _ => {
            zend_string_efree(result as *mut zend_string);
            return ::core::ptr::null_mut::<zend_string>();
        }
    }
    (*result).len = outl;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn zif_base64_encode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut str_len: size_t = 0;
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_41 = 12209867499936983673;
    } else {
        current_block_41 = 17407779659766490442;
    }
    match current_block_41 {
        12209867499936983673 => {
            let mut current_block_8: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_8 = 5399440093318478209;
            } else {
                current_block_8 = 4166486009154926805;
            }
            match current_block_8 {
                5399440093318478209 => {
                    zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
                }
                _ => {}
            }
            _error_code = ZPP_ERROR_FAILURE;
        }
        _ => {
            _real_arg = (execute_data as *mut zval)
                .offset(
                    (ZEND_CALL_FRAME_SLOT
                        + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
                );
            _i = _i.wrapping_add(1);
            if _optional {
                current_block_41 = 15904375183555213903;
            } else {
                current_block_41 = 26972500619410423;
            }
            match current_block_41 {
                15904375183555213903 => {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_41 = 12381812505308290051;
                    } else {
                        current_block_41 = 26972500619410423;
                    }
                }
                _ => {}
            }
            match current_block_41 {
                12381812505308290051 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    if !zend_parse_arg_string(
                        _arg,
                        &raw mut str,
                        &raw mut str_len,
                        0 as ::core::ffi::c_int != 0,
                        _i,
                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_41 = 10758786907990354186;
                    } else {
                        current_block_41 = 12381812505308290051;
                    }
                    match current_block_41 {
                        12381812505308290051 => {}
                        _ => {
                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                            } else {
                                Z_EXPECTED_STRING as ::core::ffi::c_int
                            }) as zend_expected_type;
                            _error_code = ZPP_ERROR_WRONG_ARG;
                        }
                    }
                }
            }
        }
    }
    let mut current_block_47: u64;
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_47 = 3160140712158701372;
    } else {
        current_block_47 = 14945149239039849694;
    }
    match current_block_47 {
        14945149239039849694 => {}
        _ => {
            let mut current_block_44: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_44 = 14775119014532381840;
            } else {
                current_block_44 = 16738040538446813684;
            }
            match current_block_44 {
                14775119014532381840 => {
                    zend_wrong_parameter_error(
                        _error_code,
                        _i,
                        _error,
                        _expected_type,
                        _arg,
                    );
                }
                _ => {}
            }
            return;
        }
    }
    result = php_base64_encode(str as *mut ::core::ffi::c_uchar, str_len);
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = result;
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info = (if zval_gc_flags((*__s).gc.u.type_info)
        & IS_STR_INTERNED as uint32_t != 0
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_base64_decode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut strict: bool = 0 as ::core::ffi::c_int != 0;
    let mut str_len: size_t = 0;
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_71: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_71 = 5399440093318478209;
    } else {
        current_block_71 = 1054647088692577877;
    }
    match current_block_71 {
        5399440093318478209 => {
            let mut current_block_8: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_8 = 1856101646708284338;
            } else {
                current_block_8 = 12599329904712511516;
            }
            match current_block_8 {
                1856101646708284338 => {
                    zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
                }
                _ => {}
            }
            _error_code = ZPP_ERROR_FAILURE;
        }
        _ => {
            _real_arg = (execute_data as *mut zval)
                .offset(
                    (ZEND_CALL_FRAME_SLOT
                        + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
                );
            _i = _i.wrapping_add(1);
            if _optional {
                current_block_71 = 2370887241019905314;
            } else {
                current_block_71 = 12147880666119273379;
            }
            match current_block_71 {
                2370887241019905314 => {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_71 = 17020603795727957434;
                    } else {
                        current_block_71 = 12147880666119273379;
                    }
                }
                _ => {}
            }
            match current_block_71 {
                17020603795727957434 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    if !zend_parse_arg_string(
                        _arg,
                        &raw mut str,
                        &raw mut str_len,
                        0 as ::core::ffi::c_int != 0,
                        _i,
                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_71 = 2543120759711851213;
                    } else {
                        current_block_71 = 14447253356787937536;
                    }
                    match current_block_71 {
                        2543120759711851213 => {
                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                            } else {
                                Z_EXPECTED_STRING as ::core::ffi::c_int
                            }) as zend_expected_type;
                            _error_code = ZPP_ERROR_WRONG_ARG;
                        }
                        _ => {
                            _optional = 1 as ::core::ffi::c_int != 0;
                            _i = _i.wrapping_add(1);
                            if _optional {
                                current_block_71 = 11763295167351361500;
                            } else {
                                current_block_71 = 13678349939556791712;
                            }
                            match current_block_71 {
                                11763295167351361500 => {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_71 = 17020603795727957434;
                                    } else {
                                        current_block_71 = 13678349939556791712;
                                    }
                                }
                                _ => {}
                            }
                            match current_block_71 {
                                17020603795727957434 => {}
                                _ => {
                                    _real_arg = _real_arg.offset(1);
                                    _arg = _real_arg;
                                    if !zend_parse_arg_bool(
                                        _arg,
                                        &raw mut strict,
                                        &raw mut _dummy,
                                        0 as ::core::ffi::c_int != 0,
                                        _i,
                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                    {
                                        current_block_71 = 12961834331865314435;
                                    } else {
                                        current_block_71 = 17020603795727957434;
                                    }
                                    match current_block_71 {
                                        17020603795727957434 => {}
                                        _ => {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_BOOL as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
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
    let mut current_block_77: u64;
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_77 = 17441561948628420366;
    } else {
        current_block_77 = 16231175055492490595;
    }
    match current_block_77 {
        16231175055492490595 => {}
        _ => {
            let mut current_block_74: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_74 = 11052029508375673978;
            } else {
                current_block_74 = 7318352876044315808;
            }
            match current_block_74 {
                11052029508375673978 => {
                    zend_wrong_parameter_error(
                        _error_code,
                        _i,
                        _error,
                        _expected_type,
                        _arg,
                    );
                }
                _ => {}
            }
            return;
        }
    }
    result = php_base64_decode_ex(str as *mut ::core::ffi::c_uchar, str_len, strict);
    let mut current_block_96: u64;
    if !result.is_null() {
        current_block_96 = 54079586644752974;
    } else {
        current_block_96 = 18383263831861166299;
    }
    match current_block_96 {
        18383263831861166299 => {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        _ => {
            let mut __z_1: *mut zval = return_value;
            let mut __s: *mut zend_string = result;
            (*__z_1).value.str_0 = __s as *mut zend_string;
            (*__z_1).u1.type_info = (if zval_gc_flags((*__s).gc.u.type_info)
                & IS_STR_INTERNED as uint32_t != 0
            {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
            return;
        }
    };
}
pub const PHP_BASE64_NO_PADDING: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn php_base64_encode(
    mut str: *const ::core::ffi::c_uchar,
    mut len: size_t,
) -> *mut zend_string {
    return php_base64_encode_ex(str, len, 0 as zend_long);
}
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
